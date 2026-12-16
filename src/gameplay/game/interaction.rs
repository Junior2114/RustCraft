use super::GameState;
use crate::{
    audio::{Material, SoundEvent},
    block::BlockType,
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
    fn on_block_removed(&mut self, device: &wgpu::Device, coord: [i32; 3], seed: u32) {
        // Разрушенная лестница выпадает предметом.
        let removed_block = self.world.get_block(coord[0], coord[1], coord[2]);
        if removed_block.is_ladder() {
            self.dropped_items.spawn(removed_block, coord, seed);
        }
        // Факел или трава на разрушенном блоке опоры выпадают предметом.
        let above = [coord[0], coord[1] + 1, coord[2]];
        let above_block = self.world.get_block(above[0], above[1], above[2]);
        if above_block == BlockType::Torch || above_block.is_cross_plant() {
            self.world
                .set_block(device, above[0], above[1], above[2], BlockType::Air);
            self.dropped_items.spawn(above_block, above, seed);
        }
        // Лестницы, прикреплённые к разрушенному блоку, падают предметом.
        for normal in [[0, 0, 1], [0, 0, -1], [1, 0, 0], [-1, 0, 0]] {
            let p = [coord[0] + normal[0], coord[1], coord[2] + normal[2]];
            let ladder = self.world.get_block(p[0], p[1], p[2]);
            if ladder.ladder_facing() == Some((normal[0], normal[2])) {
                self.world
                    .set_block(device, p[0], p[1], p[2], BlockType::Air);
                self.dropped_items.spawn(ladder, p, seed);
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

    pub fn set_mining(&mut self, device: &wgpu::Device, mining: bool) {
        if self.game_mode == GameMode::Spectator {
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
                self.update_mining(device, 0.0);
            }
        }
    }

    pub(super) fn update_mining(&mut self, device: &wgpu::Device, dt: f32) {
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
            self.particles.spawn_break(block, hit.block, seed);
            self.audio.play(SoundEvent::BlockBreak(Material::of(block)));
            self.on_block_removed(device, hit.block, seed);
            self.world.set_block(
                device,
                hit.block[0],
                hit.block[1],
                hit.block[2],
                BlockType::Air,
            );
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
            self.particles.spawn_break(block, hit.block, seed);
            self.audio.play(SoundEvent::BlockBreak(Material::of(block)));

            if let Some(drop) = block.drop_item_with_tool(held_tool) {
                self.dropped_items.spawn(drop, hit.block, seed);
            }
            self.on_block_removed(device, hit.block, seed);

            if self.hotbar.damage_selected_tool(self.game_mode) {
                self.audio.play(SoundEvent::ToolBreak);
            }

            self.world.set_block(
                device,
                hit.block[0],
                hit.block[1],
                hit.block[2],
                BlockType::Air,
            );
            self.mining_block = None;
            self.mining_progress = 0.0;
            self.dig_particle_timer = 0.0;
        }
    }

    pub fn place_block(&mut self, device: &wgpu::Device) -> InteractResult {
        if self.game_mode == GameMode::Spectator {
            return InteractResult::None;
        }

        let eye = self.player.eye_position();
        let dir = self.player.camera.forward();

        let Some(hit) = self.world.raycast(eye, dir, REACH_DISTANCE) else {
            return InteractResult::None;
        };

        let target_block = self
            .world
            .get_block(hit.block[0], hit.block[1], hit.block[2]);
        if !self.player.is_sneaking {
            if target_block == BlockType::CraftingTable {
                self.player.trigger_punch();
                self.audio.play(SoundEvent::ContainerOpen);
                return InteractResult::OpenCraftingTable;
            }
            if target_block.is_furnace() {
                self.player.trigger_punch();
                self.audio.play(SoundEvent::ContainerOpen);
                self.furnaces.entry(hit.block).or_default();
                return InteractResult::OpenFurnace(hit.block);
            }
            if target_block.is_chest() {
                self.player.trigger_punch();
                self.audio.play(SoundEvent::ContainerOpen);
                self.chests.entry(hit.block).or_default();
                return InteractResult::OpenChest(hit.block);
            }
        }

        let Some(selected_block) = self.hotbar.active_block(self.game_mode) else {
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
                self.world.set_block(device, tx, ty, tz, placed_block);
                self.hotbar.consume_selected(self.game_mode);
                return InteractResult::None;
            }

            let block_top = ty as f32 + 1.0;
            let feet_overlap = block_top - self.player.position.y;

            if !self.player.intersects_block(tx, ty, tz) {
                self.player.trigger_punch();
                self.audio
                    .play(SoundEvent::BlockPlace(Material::of(placed_block)));
                self.world.set_block(device, tx, ty, tz, placed_block);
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
                    self.world.set_block(device, tx, ty, tz, placed_block);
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
}
