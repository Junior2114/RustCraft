use super::GameState;
use crate::{
    audio::{Material, SoundEvent},
    block::{BlockType, HorizontalFacing},
    chunk::{y_in_range, CHUNK_MAX_Y},
    items::ItemStack,
    mobs::MobKind,
    player::GameMode,
};
use glam::Vec3;

pub(crate) const REACH_DISTANCE: f32 = 5.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractResult {
    None,
    OpenCraftingTable,
    OpenFurnace([i32; 3]),
    OpenChest([i32; 3]),
}

impl GameState {
    /// Заметная обратная связь в момент выпадения яблока из листвы:
    /// красные частицы яблока и крупное уведомление над хотбаром.
    fn trigger_apple_drop_feedback(&mut self, coord: [i32; 3], seed: u32) {
        self.hotbar.show_drop_notice("С листьев упало яблоко!");
        self.particles
            .spawn_break(BlockType::Apple, coord, seed ^ 0x00A9_91E5);
    }

    /// Роняет столько яблок, сколько их висит на листве (1..4), с лёгкой
    /// задержкой подбора, чтобы яблоки успели вылететь из кроны.
    fn drop_apple_leaves(&mut self, coord: [i32; 3], block: BlockType, seed: u32) {
        let count = block.apple_count().unwrap_or(1) as u32;
        self.trigger_apple_drop_feedback(coord, seed);
        for i in 0..count {
            let item_seed = seed.wrapping_add(i.wrapping_mul(0x045D_9F3B));
            self.dropped_items.spawn_with_delay(
                BlockType::Apple,
                coord,
                item_seed,
                0.65 + i as f32 * 0.12,
            );
        }
    }

    /// Срубает всё дерево целиком: ствол, листву и яблоки на ней.
    /// `drop_loot = false` в творческом режиме — блоки просто исчезают.
    /// Возвращает число срубленных брёвен (для расхода прочности инструмента).
    fn break_tree(
        &mut self,
        hit_coord: [i32; 3],
        log_block: BlockType,
        held_tool: Option<BlockType>,
        seed: u32,
        drop_loot: bool,
    ) -> u32 {
        let blocks = self.world.tree_blocks(hit_coord);
        self.audio
            .play(SoundEvent::BlockBreak(Material::of(log_block)));
        let mut logs_broken = 0u32;
        for (idx, pos) in blocks.into_iter().enumerate() {
            let block = self.world.get_block(pos[0], pos[1], pos[2]);
            if block == BlockType::Air {
                continue;
            }
            let item_seed = seed.wrapping_add((idx as u32).wrapping_mul(0x9E37_79B1));
            self.particles.spawn_break(block, pos, item_seed);
            if block.is_log() {
                logs_broken += 1;
            }
            if drop_loot {
                if block.is_log() {
                    if let Some(drop) = block.drop_item_with_tool(held_tool) {
                        self.dropped_items.spawn(drop, pos, item_seed);
                    }
                } else if block.is_apple_leaves() {
                    self.drop_apple_leaves(pos, block, item_seed);
                }
            }
            self.on_block_removed(pos, item_seed);
            self.world.set_block(pos[0], pos[1], pos[2], BlockType::Air);
        }
        logs_broken
    }

    fn on_block_removed(&mut self, coord: [i32; 3], seed: u32) {
        // Сам разрушенный блок выпадает через `drop_item_with_tool`; здесь
        // обрабатываем только зависимые блоки, иначе лестница выпадала дважды.
        // Вторая половина двери исчезает вместе с разрушенной.
        let removed = self.world.get_block(coord[0], coord[1], coord[2]);
        if removed.is_door() {
            let other_y = if removed.is_door_upper() {
                coord[1] - 1
            } else {
                coord[1] + 1
            };
            let other = self.world.get_block(coord[0], other_y, coord[2]);
            if other.is_door() {
                self.world
                    .set_block(coord[0], other_y, coord[2], BlockType::Air);
            }
        }
        // Факел или трава на разрушенном блоке опоры выпадают предметом.
        let above = [coord[0], coord[1] + 1, coord[2]];
        let above_block = self.world.get_block(above[0], above[1], above[2]);
        if above_block == BlockType::Torch || above_block.is_cross_plant() {
            self.world
                .set_block(above[0], above[1], above[2], BlockType::Air);
            self.dropped_items.spawn(above_block, above, seed);
        }
        // Дверь без твёрдой опоры снизу выпадает предметом (как в Minecraft).
        if above_block.is_door() && !above_block.is_door_upper() {
            let top = [above[0], above[1] + 1, above[2]];
            let top_block = self.world.get_block(top[0], top[1], top[2]);
            self.world
                .set_block(above[0], above[1], above[2], BlockType::Air);
            if top_block.is_door() {
                self.world.set_block(top[0], top[1], top[2], BlockType::Air);
            }
            self.dropped_items
                .spawn(above_block.canonical_item(), above, seed);
        }
        // Лестницы, прикреплённые к разрушенному блоку, падают предметом.
        for normal in [[0, 0, 1], [0, 0, -1], [1, 0, 0], [-1, 0, 0]] {
            let p = [coord[0] + normal[0], coord[1], coord[2] + normal[2]];
            let ladder = self.world.get_block(p[0], p[1], p[2]);
            if ladder.ladder_facing() == Some((normal[0], normal[2])) {
                self.world.set_block(p[0], p[1], p[2], BlockType::Air);
                self.dropped_items.spawn(BlockType::Ladder, p, seed);
            }
        }
        if let Some(furnace) = self.furnaces.remove(&coord) {
            for stack in [furnace.input, furnace.fuel, furnace.output]
                .into_iter()
                .flatten()
            {
                for _ in 0..stack.count {
                    self.dropped_items.spawn(stack.block, coord, seed);
                }
            }
        }
        if let Some(chest) = self.chests.remove(&coord) {
            for stack in chest.slots.into_iter().flatten() {
                for _ in 0..stack.count {
                    self.dropped_items.spawn(stack.block, coord, seed);
                }
            }
        }
    }

    /// ЛКМ по мобу: бьёт его, если моб ближе блока под прицелом.
    /// Возвращает true, если попал по мобу (тогда копание не начинается).
    fn try_attack_mob(&mut self) -> bool {
        let eye = self.player.eye_position();
        let dir = self.player.camera.forward();
        let Some((index, dist)) = self.mobs.ray_hit(eye, dir, REACH_DISTANCE) else {
            return false;
        };
        let block_dist = self
            .world
            .raycast(eye, dir, REACH_DISTANCE)
            .map(|h| h.dist)
            .unwrap_or(f32::INFINITY);
        if dist > block_dist {
            return false;
        }

        let seed = (self.elapsed_time * 1000.0) as u32 ^ (index as u32).wrapping_mul(0x9E37_79B1);
        self.player.trigger_punch();
        self.audio.play(SoundEvent::Swing);
        let damage = self
            .hotbar
            .active_block(self.game_mode)
            .map(|b| b.attack_damage())
            .unwrap_or(2);
        if let Some((pos, kind)) = self.mobs.attack(index, self.player.position, damage) {
            let coord = [
                pos.x.floor() as i32,
                pos.y.floor() as i32,
                pos.z.floor() as i32,
            ];
            let drop = kind.drop_item();
            let count = 1 + (seed & 1);
            for i in 0..count {
                self.dropped_items.spawn(
                    drop,
                    coord,
                    seed.wrapping_add(i.wrapping_mul(0x045D_9F3B)),
                );
            }
        }
        self.audio.play(SoundEvent::Hurt);
        true
    }

    pub fn set_mining(&mut self, mining: bool) {
        if self.game_mode == GameMode::Spectator {
            self.is_mining = false;
            return;
        }
        if mining && self.try_attack_mob() {
            self.is_mining = false;
            return;
        }
        self.is_mining = mining;
        if !mining {
            self.mining_block = None;
            self.mining_progress = 0.0;
            self.dig_particle_timer = 0.0;
        } else {
            self.player.trigger_punch();
            // Взмах рукой на старте добычи (если цель не блок — это свинг в воздух).
            self.audio.play(SoundEvent::Swing);
            if self.game_mode == GameMode::Creative {
                self.update_mining(0.0);
            }
        }
    }

    pub(super) fn update_mining(&mut self, dt: f32) {
        if !self.is_mining {
            return;
        }

        let eye = self.player.eye_position();
        let dir = self.player.camera.forward();

        let Some(hit) = self.world.raycast(eye, dir, REACH_DISTANCE) else {
            self.mining_block = None;
            self.mining_progress = 0.0;
            return;
        };

        if self.player.punch_timer <= 0.05 {
            self.player.trigger_punch();
        }

        if self.game_mode == GameMode::Creative {
            let block = self
                .world
                .get_block(hit.block[0], hit.block[1], hit.block[2]);
            let seed = (self.elapsed_time * 1000.0) as u32;
            if self.feller_mode && block.is_log() {
                self.break_tree(hit.block, block, None, seed, false);
            } else {
                self.particles.spawn_break(block, hit.block, seed);
                self.audio.play(SoundEvent::BlockBreak(Material::of(block)));
                self.on_block_removed(hit.block, seed);
                self.world
                    .set_block(hit.block[0], hit.block[1], hit.block[2], BlockType::Air);
            }
            self.is_mining = false;
            self.mining_block = None;
            self.mining_progress = 0.0;
            return;
        }

        if self.mining_block != Some(hit.block) {
            self.mining_block = Some(hit.block);
            self.mining_progress = 0.0;
            self.dig_particle_timer = 0.0;
        }

        let block = self
            .world
            .get_block(hit.block[0], hit.block[1], hit.block[2]);
        let held_tool = self.hotbar.active_block(self.game_mode);
        let break_time = block.break_time_with_tool(held_tool);
        if break_time <= 0.0 {
            return;
        }

        self.dig_particle_timer += dt;
        if self.dig_particle_timer >= 0.14 {
            self.dig_particle_timer = 0.0;
            let seed = (self.elapsed_time * 10000.0) as u32;
            self.particles
                .spawn_dig_chip(block, hit.block, hit.normal, seed);
            // Периодический удар по блоку при копании.
            self.audio.play(SoundEvent::DigHit(Material::of(block)));
        }

        self.mining_progress += dt / break_time;
        if self.mining_progress >= 1.0 {
            let seed = (self.elapsed_time * 1000.0) as u32;
            // Срубка дерева тратит прочность за каждое срубленное бревно.
            let tool_uses: u32 = if self.feller_mode && block.is_log() {
                self.break_tree(hit.block, block, held_tool, seed, true)
                    .max(1)
            } else {
                self.particles.spawn_break(block, hit.block, seed);
                self.audio.play(SoundEvent::BlockBreak(Material::of(block)));

                if let Some(drop) = block.drop_item_with_tool(held_tool) {
                    if block.is_apple_leaves() {
                        self.drop_apple_leaves(hit.block, block, seed);
                    } else if drop == BlockType::Apple {
                        self.trigger_apple_drop_feedback(hit.block, seed);
                        self.dropped_items
                            .spawn_with_delay(drop, hit.block, seed, 0.65);
                    } else {
                        self.dropped_items.spawn(drop, hit.block, seed);
                    }
                } else if block == BlockType::Leaves {
                    // Как в Java Edition: дубовые листья с шансом 1/200 роняют яблоко.
                    let mut hash = seed
                        ^ (hit.block[0] as u32).wrapping_mul(73_856_093)
                        ^ (hit.block[1] as u32).wrapping_mul(19_349_663)
                        ^ (hit.block[2] as u32).wrapping_mul(83_492_791);
                    hash ^= hash >> 13;
                    hash = hash.wrapping_mul(1_274_126_177);
                    hash ^= hash >> 16;
                    if hash.is_multiple_of(200) {
                        let drop_seed = seed ^ 0x5A17;
                        self.trigger_apple_drop_feedback(hit.block, drop_seed);
                        self.dropped_items.spawn_with_delay(
                            BlockType::Apple,
                            hit.block,
                            drop_seed,
                            0.9,
                        );
                    }
                }
                self.on_block_removed(hit.block, seed);

                self.world
                    .set_block(hit.block[0], hit.block[1], hit.block[2], BlockType::Air);
                1
            };

            let mut tool_broke = false;
            for _ in 0..tool_uses {
                if self.hotbar.damage_selected_tool(self.game_mode) {
                    tool_broke = true;
                    break;
                }
            }
            if tool_broke {
                self.audio.play(SoundEvent::ToolBreak);
            }

            self.mining_block = None;
            self.mining_progress = 0.0;
            self.dig_particle_timer = 0.0;
        }
    }

    /// Превращает ведро в выбранном слоте в противоположное (пустое ↔ с водой).
    /// Стопка не теряется: одна единица меняется, остальные остаются в слоте,
    /// а новое ведро уходит в рюкзак (при забитом инвентаре — падает в мир).
    fn swap_selected_bucket(&mut self, to: BlockType, coord: [i32; 3]) {
        let Some(stack) = self.hotbar.slots[self.hotbar.selected] else {
            return;
        };
        if stack.count > 1 {
            self.hotbar.slots[self.hotbar.selected] = Some(ItemStack {
                count: stack.count - 1,
                ..stack
            });
            let leftover =
                self.hotbar
                    .add_item_returning_remainder(to, 1, to.max_durability().unwrap_or(0));
            if leftover > 0 {
                let seed = (self.elapsed_time * 1000.0) as u32;
                self.dropped_items.spawn(to, coord, seed);
            }
        } else {
            self.hotbar.slots[self.hotbar.selected] = Some(ItemStack::new(to, 1));
        }
    }

    /// Ванильный выбор стороны петель `DoorBlock.getHinge`: баланс
    /// твёрдых блоков слева и справа на обеих половинах двери; при
    /// равенстве — сторона, противоположная точке клика.
    fn door_hinge_for_placement(
        world: &crate::world::World,
        pos: [i32; 3],
        facing: HorizontalFacing,
        click: Vec3,
    ) -> bool {
        let left = facing.counter_clockwise();
        let right = facing.clockwise();
        let (ldx, ldz) = left.dir();
        let (rdx, rdz) = right.dir();
        let full = |dx: i32, dy: i32, dz: i32| -> bool {
            world
                .get_block(pos[0] + dx, pos[1] + dy, pos[2] + dz)
                .is_full_cube()
        };
        let balance = -(full(ldx, 0, ldz) as i32) - (full(ldx, 1, ldz) as i32)
            + (full(rdx, 0, rdz) as i32)
            + (full(rdx, 1, rdz) as i32);
        let lower_door = |dx: i32, dz: i32| -> bool {
            let b = world.get_block(pos[0] + dx, pos[1], pos[2] + dz);
            b.is_door() && !b.is_door_upper()
        };
        let door_left = lower_door(ldx, ldz);
        let door_right = lower_door(rdx, rdz);
        if (!door_left || door_right) && balance <= 0 {
            if (!door_right || door_left) && balance >= 0 {
                let (sx, sz) = facing.dir();
                let cx = click.x - pos[0] as f32;
                let cz = click.z - pos[2] as f32;
                let hinge_left = (sx >= 0 || cz >= 0.5)
                    && (sx <= 0 || cz <= 0.5)
                    && (sz >= 0 || cx <= 0.5)
                    && (sz <= 0 || cx >= 0.5);
                !hinge_left
            } else {
                false
            }
        } else {
            true
        }
    }

    pub fn place_block(&mut self) -> InteractResult {
        if self.game_mode == GameMode::Spectator {
            return InteractResult::None;
        }

        let eye = self.player.eye_position();
        let dir = self.player.camera.forward();

        let hit = self.world.raycast(eye, dir, REACH_DISTANCE);

        // Ножницы стригут овцу под прицелом: с неё падает шерсть.
        if self.hotbar.active_block(self.game_mode) == Some(BlockType::Shears) {
            if let Some((index, dist)) = self.mobs.ray_hit(eye, dir, REACH_DISTANCE) {
                let block_dist = hit.map(|h| h.dist).unwrap_or(f32::INFINITY);
                if dist <= block_dist {
                    if let Some(sheep_pos) = self.mobs.shear(index) {
                        let seed = (self.elapsed_time * 1000.0) as u32;
                        let coord = [
                            sheep_pos.x.floor() as i32,
                            sheep_pos.y.floor() as i32,
                            sheep_pos.z.floor() as i32,
                        ];
                        // В Minecraft овца даёт 1–3 шерсти, ножницы теряют
                        // 1 прочность за стрижку.
                        let count = 1 + seed % 3;
                        for i in 0..count {
                            let item_seed = seed.wrapping_add(i.wrapping_mul(0x045D_9F3B));
                            self.dropped_items
                                .spawn(BlockType::WhiteWool, coord, item_seed);
                        }
                        if self.hotbar.damage_selected_tool(self.game_mode) {
                            self.audio.play(SoundEvent::ToolBreak);
                        }
                        self.player.trigger_punch();
                        self.audio.play(SoundEvent::Swing);
                        self.hotbar.show_drop_notice("С овцы снята шерсть");
                    }
                }
                return InteractResult::None;
            }
        }

        let target_block = hit
            .map(|hit| {
                self.world
                    .get_block(hit.block[0], hit.block[1], hit.block[2])
            })
            .unwrap_or(BlockType::Air);
        if let Some(hit) = hit {
            if !self.player.is_sneaking {
                if target_block == BlockType::CraftingTable {
                    self.player.trigger_punch();
                    self.audio.play(SoundEvent::DoorOpen);
                    return InteractResult::OpenCraftingTable;
                }
                if target_block.is_furnace() {
                    self.player.trigger_punch();
                    self.audio.play(SoundEvent::DoorOpen);
                    self.furnaces.entry(hit.block).or_default();
                    return InteractResult::OpenFurnace(hit.block);
                }
                if target_block.is_chest() {
                    self.player.trigger_punch();
                    self.audio.play(SoundEvent::ContainerOpen);
                    self.chests.entry(hit.block).or_default();
                    return InteractResult::OpenChest(hit.block);
                }
                // Двери и люки: ПКМ переключает состояние открыто/закрыто.
                // Обе половины двери всегда синхронизированы, как в Minecraft.
                if target_block.is_door() {
                    let open = target_block.is_door_open();
                    let new_block = target_block.door_with_open(!open);
                    if new_block != target_block {
                        self.player.trigger_punch();
                        self.audio.play(if open {
                            SoundEvent::DoorClose
                        } else {
                            SoundEvent::DoorOpen
                        });
                        self.world
                            .set_block(hit.block[0], hit.block[1], hit.block[2], new_block);
                        let other_y = if target_block.is_door_upper() {
                            hit.block[1] - 1
                        } else {
                            hit.block[1] + 1
                        };
                        let other = self.world.get_block(hit.block[0], other_y, hit.block[2]);
                        if other.is_door() {
                            let new_other = other.door_with_open(!open);
                            self.world
                                .set_block(hit.block[0], other_y, hit.block[2], new_other);
                        }
                    }
                    return InteractResult::None;
                }
                if target_block.is_trapdoor() {
                    let open = target_block.is_trapdoor_open();
                    let new_block = target_block.trapdoor_with_open(!open);
                    if new_block != target_block {
                        self.player.trigger_punch();
                        self.audio.play(if open {
                            SoundEvent::DoorClose
                        } else {
                            SoundEvent::DoorOpen
                        });
                        self.world
                            .set_block(hit.block[0], hit.block[1], hit.block[2], new_block);
                    }
                    return InteractResult::None;
                }
            }
        }

        let Some(selected_block) = self.hotbar.active_block(self.game_mode) else {
            return InteractResult::None;
        };

        // Яйцо спавна: ставит моба на клетку у блока под прицелом.
        if let Some(kind) = MobKind::from_spawn_egg(selected_block) {
            if let Some(hit) = hit {
                let free = |c: [i32; 3]| -> bool {
                    c[1] >= crate::chunk::CHUNK_MIN_Y
                        && c[1] + 1 < CHUNK_MAX_Y
                        && matches!(
                            self.world.get_block(c[0], c[1], c[2]),
                            BlockType::Air | BlockType::ShortGrass
                        )
                        && matches!(
                            self.world.get_block(c[0], c[1] + 1, c[2]),
                            BlockType::Air | BlockType::ShortGrass
                        )
                };
                let adjacent = [
                    hit.block[0] + hit.normal[0],
                    hit.block[1] + hit.normal[1],
                    hit.block[2] + hit.normal[2],
                ];
                let above = [hit.block[0], hit.block[1] + 1, hit.block[2]];
                let spawn_cell = if free(adjacent) {
                    Some(adjacent)
                } else if free(above) {
                    Some(above)
                } else {
                    None
                };
                if let Some(c) = spawn_cell {
                    let pos = Vec3::new(c[0] as f32 + 0.5, c[1] as f32, c[2] as f32 + 0.5);
                    let yaw = self.player.camera.yaw;
                    self.mobs.spawn_at(kind, pos, yaw);
                    self.player.trigger_punch();
                    self.audio.play(SoundEvent::Swing);
                    self.hotbar.consume_selected(self.game_mode);
                }
            }
            return InteractResult::None;
        }

        // ПКМ яблоком по листьям: яблоко «вешается» на дерево, на одном
        // блоке листвы можно повесить до 4 яблок. Разрушение таких листьев
        // роняет столько яблок, сколько на них висит.
        if selected_block == BlockType::Apple {
            if let Some(hit) = hit {
                let is_leaves = matches!(target_block, BlockType::Leaves | BlockType::BirchLeaves)
                    || target_block.is_apple_leaves();
                if is_leaves {
                    let current = target_block.apple_count().unwrap_or(0);
                    if current >= 4 {
                        return InteractResult::None;
                    }
                    let seed = (self.elapsed_time * 1000.0) as u32
                        ^ (hit.block[0] as u32).wrapping_mul(73_856_093)
                        ^ (hit.block[1] as u32).wrapping_mul(19_349_663)
                        ^ (hit.block[2] as u32).wrapping_mul(83_492_791)
                        ^ (self.hotbar.selected as u32).wrapping_mul(2_654_435_761);
                    let birch = target_block == BlockType::BirchLeaves
                        || target_block.is_birch_apple_leaves();
                    let next = if birch {
                        BlockType::birch_apple_leaves_with_count(current + 1, seed)
                    } else {
                        BlockType::oak_apple_leaves_with_count(current + 1, seed)
                    };
                    if let Some(variant) = next {
                        self.player.trigger_punch();
                        self.audio.play(SoundEvent::BlockPlace(Material::Leaf));
                        self.world
                            .set_block(hit.block[0], hit.block[1], hit.block[2], variant);
                        self.hotbar.consume_selected(self.game_mode);
                    }
                    return InteractResult::None;
                }
            }
        }

        // Еду можно есть, даже глядя в небо или на блок без цели.
        // Как в Minecraft: ПКМ нужно удерживать EAT_USE_SECONDS, пока идёт
        // анимация поедания; еда применится в конце удержания.
        if let Some(food) = selected_block.food_info() {
            if self.game_mode == GameMode::Survival && self.player.start_eating(food) {
                self.eating_block = Some(selected_block);
                self.eat_sound_timer = 0.2;
                self.eat_crumb_timer = 0.15;
            }
            return InteractResult::None;
        }

        // Ведро с водой: поставить источник воды в целевую клетку.
        if selected_block == BlockType::WaterBucket {
            let Some(hit) = hit else {
                return InteractResult::None;
            };
            let tx = hit.block[0] + hit.normal[0];
            let ty = hit.block[1] + hit.normal[1];
            let tz = hit.block[2] + hit.normal[2];
            if !y_in_range(ty) {
                return InteractResult::None;
            }
            let existing = self.world.get_block(tx, ty, tz);
            // Источник уже стоит — ведро остаётся полным (как в Minecraft).
            if existing == BlockType::Water {
                return InteractResult::None;
            }
            // Вода занимает только пустую клетку, траву или текущую воду:
            // твёрдый блок, факел и лестницу она не трогает.
            if !matches!(existing, BlockType::Air | BlockType::ShortGrass) && !existing.is_water() {
                return InteractResult::None;
            }
            // В творческом режиме ведро не тратится — льём из него бесконечно.
            if self.game_mode != GameMode::Creative {
                self.swap_selected_bucket(BlockType::EmptyBucket, [tx, ty, tz]);
            }
            self.player.trigger_punch();
            self.audio.play(SoundEvent::BlockPlace(Material::Water));
            self.world.set_block(tx, ty, tz, BlockType::Water);
            return InteractResult::None;
        }

        // Пустое ведро: набрать воду из источника под прицелом. Обычный
        // рейкаст воду пропускает, поэтому целиться приходится с учётом воды.
        if selected_block == BlockType::EmptyBucket {
            let water_hit = self.world.raycast_touching_water(eye, dir, REACH_DISTANCE);
            if let Some(hit) = water_hit {
                let target = self
                    .world
                    .get_block(hit.block[0], hit.block[1], hit.block[2]);
                // Набираем только источник: текущую воду ведро не берёт.
                if target == BlockType::Water {
                    self.swap_selected_bucket(BlockType::WaterBucket, hit.block);
                    self.player.trigger_punch();
                    self.audio.play(SoundEvent::BlockPlace(Material::Water));
                    // Источник исчезает, соседняя течь перестаёт им питаться.
                    self.world
                        .set_block(hit.block[0], hit.block[1], hit.block[2], BlockType::Air);
                }
            }
            return InteractResult::None;
        }

        let Some(hit) = hit else {
            return InteractResult::None;
        };

        if !selected_block.is_placeable_block() {
            return InteractResult::None;
        }

        let look_flat = self.player.camera.forward_flat();
        let mut placed_block = if selected_block == BlockType::Furnace {
            BlockType::furnace_facing_player(look_flat.x, look_flat.z)
        } else if selected_block == BlockType::Chest {
            BlockType::chest_facing_player(look_flat.x, look_flat.z)
        } else {
            selected_block
        };

        // Как в ванильном Minecraft: если присесть и кликнуть по боку
        // сундука, новый сундук принимает его ориентацию и может
        // соединиться в большой.
        if selected_block == BlockType::Chest
            && self.player.is_sneaking
            && hit.normal[1] == 0
            && target_block.is_chest()
        {
            placed_block = target_block;
        }

        // Дверь ставится двумя блоками: нижняя и верхняя половины.
        // Ориентация — по взгляду игрока, петли — по ванильному алгоритму
        // `DoorBlock.getHinge` (стены слева/справа и точка клика).
        if selected_block.is_door() {
            let tx = hit.block[0] + hit.normal[0];
            let ty = hit.block[1] + hit.normal[1];
            let tz = hit.block[2] + hit.normal[2];
            if !self.world.is_solid(tx, ty, tz)
                && ty + 1 < crate::chunk::CHUNK_MAX_Y
                && !self.world.is_solid(tx, ty + 1, tz)
            {
                let support = self.world.get_block(tx, ty - 1, tz);
                if support.is_full_cube() {
                    let facing = HorizontalFacing::from_look(look_flat.x, look_flat.z);
                    let hinge_right = Self::door_hinge_for_placement(
                        &self.world,
                        [tx, ty, tz],
                        facing,
                        hit.point,
                    );
                    let state = crate::block::door_state(facing, hinge_right);
                    let lower = selected_block.canonical_item().door_lower();
                    let upper = lower.door_upper();
                    self.player.trigger_punch();
                    self.audio.play(SoundEvent::BlockPlace(Material::of(lower)));
                    self.world.set_block(tx, ty, tz, lower);
                    self.world.set_state(tx, ty, tz, state);
                    self.world.set_block(tx, ty + 1, tz, upper);
                    self.world.set_state(tx, ty + 1, tz, state);
                    self.hotbar.consume_selected(self.game_mode);
                }
            }
            return InteractResult::None;
        }

        // Люк ставится так же, как в `TrapDoorBlock.getStateForPlacement`:
        // на боковой грани — направлением грани и половиной по точке клика,
        // на верхней/нижней грани — направлением, обратным взгляду игрока.
        if selected_block.is_trapdoor() {
            let tx = hit.block[0] + hit.normal[0];
            let ty = hit.block[1] + hit.normal[1];
            let tz = hit.block[2] + hit.normal[2];
            if y_in_range(ty) {
                let existing = self.world.get_block(tx, ty, tz);
                let replaceable = matches!(existing, BlockType::Air | BlockType::ShortGrass);
                if replaceable && !self.world.is_solid(tx, ty, tz) {
                    let player_facing = HorizontalFacing::from_look(look_flat.x, look_flat.z);
                    let (facing, top) = if let Some(side) =
                        HorizontalFacing::from_dir(hit.normal[0], hit.normal[2])
                    {
                        (side, hit.point.y - ty as f32 > 0.5)
                    } else {
                        (player_facing.opposite(), hit.normal[1] < 0)
                    };
                    let state = crate::block::trapdoor_state(facing, top);
                    let block = selected_block.canonical_item();
                    self.player.trigger_punch();
                    self.audio.play(SoundEvent::BlockPlace(Material::of(block)));
                    self.world.set_block(tx, ty, tz, block);
                    self.world.set_state(tx, ty, tz, state);
                    self.hotbar.consume_selected(self.game_mode);
                }
            }
            return InteractResult::None;
        }

        // Факел и трава ставятся только на верхнюю грань твёрдой опоры.
        if selected_block.is_torch() || selected_block.is_cross_plant() {
            let support = self
                .world
                .get_block(hit.block[0], hit.block[1], hit.block[2]);
            if hit.normal != [0, 1, 0] || !support.is_collision_solid() {
                return InteractResult::None;
            }
        }

        // Лестница крепится к горизонтальной грани твёрдого блока.
        if selected_block.is_ladder() {
            if hit.normal[1] != 0 || !target_block.is_collision_solid() {
                return InteractResult::None;
            }
            let Some(ladder) = BlockType::ladder_for_normal(hit.normal) else {
                return InteractResult::None;
            };
            placed_block = ladder;
        }

        let tx = hit.block[0] + hit.normal[0];
        let ty = hit.block[1] + hit.normal[1];
        let tz = hit.block[2] + hit.normal[2];

        if !self.world.is_solid(tx, ty, tz) {
            // Лестница не имеет коллизии, поэтому её можно ставить даже
            // вплотную к себе (как в ванильном Minecraft).
            if placed_block.is_ladder() {
                self.player.trigger_punch();
                self.audio
                    .play(SoundEvent::BlockPlace(Material::of(placed_block)));
                self.world.set_block(tx, ty, tz, placed_block);
                self.hotbar.consume_selected(self.game_mode);
                return InteractResult::None;
            }

            let block_top = ty as f32 + 1.0;
            let feet_overlap = block_top - self.player.position.y;

            if !self.player.intersects_block(tx, ty, tz) {
                self.player.trigger_punch();
                self.audio
                    .play(SoundEvent::BlockPlace(Material::of(placed_block)));
                self.world.set_block(tx, ty, tz, placed_block);
                self.hotbar.consume_selected(self.game_mode);
            } else if feet_overlap > 0.0 && feet_overlap <= 0.65 {
                let new_pos = Vec3::new(self.player.position.x, block_top, self.player.position.z);
                if !self.player.collides_at(new_pos, &self.world) {
                    self.player.position.y = block_top;
                    self.player.on_ground = true;
                    if self.player.velocity.y < 0.0 {
                        self.player.velocity.y = 0.0;
                    }
                    self.player.trigger_punch();
                    self.audio
                        .play(SoundEvent::BlockPlace(Material::of(placed_block)));
                    self.world.set_block(tx, ty, tz, placed_block);
                    self.hotbar.consume_selected(self.game_mode);
                }
            }
        }

        InteractResult::None
    }

    pub fn drop_held_item(&mut self) {
        if self.game_mode == GameMode::Spectator {
            return;
        }
        if let Some((block, durability)) = self.hotbar.drop_selected(self.game_mode) {
            self.player.trigger_punch();
            self.audio.play(SoundEvent::DropThrow);
            let origin = self.player.eye_position() - Vec3::new(0.0, 0.25, 0.0);
            let dir = self.player.camera.forward();
            self.dropped_items
                .spawn_thrown(block, durability, origin, dir);
        }
    }
    pub fn drop_overflow_items(&mut self, items: Vec<crate::items::ItemStack>) {
        if items.is_empty() || self.game_mode == GameMode::Spectator {
            return;
        }
        self.audio.play(SoundEvent::DropThrow);
        let origin = self.player.eye_position() - Vec3::new(0.0, 0.25, 0.0);
        let dir = self.player.camera.forward();
        for stack in items {
            for _ in 0..stack.count {
                self.dropped_items
                    .spawn_thrown(stack.block, stack.durability, origin, dir);
            }
        }
    }
}
