use super::GameState;
use crate::{
    audio::{Material, SoundEvent},
    block::BlockType,
    first_person_hand::HandUpdateParams,
    player::{CameraPerspective, GameMode, FALL_BIG_SOUND_DISTANCE, FALL_SOUND_MIN_DISTANCE},
};
use glam::Vec3;

const DAY_LENGTH_SECONDS: f32 = 1200.0;
/// Шаг симуляции мира — 20 тиков в секунду, как в Minecraft. Кадровая
/// частота больше не меняет скорость мира: на слабой машине тики догоняют.
const TICK_SECONDS: f32 = 1.0 / 20.0;
/// Вода и песок обновляются раз в 5 тиков (0.25 с) — как задержка
/// обновления жидкости в Minecraft.
const FLUID_TICK_EVERY: u32 = 5;
/// Зарастание земли травой — раз в 8 тиков (0.4 с).
const GRASS_TICK_EVERY: u32 = 8;
/// Потолок догоняющих тиков за кадр: после долгого простоя или
/// сворачивания окна не отыгрываем сотни тиков подряд и не подвешиваем кадр.
const MAX_CATCH_UP_TICKS: u32 = 10;

/// Сколько игровых тиков нужно отыграть в этом кадре. Копит `dt` до
/// `TICK_SECONDS`; если накопилось больше `MAX_CATCH_UP_TICKS`, лишнее
/// отбрасывается (остаток меньше одного тика), чтобы после простоя мир
/// не «догонял» реальное время бесконечной очередью тиков.
fn collect_ticks(accumulator: &mut f32, dt: f32) -> u32 {
    const EPS: f32 = 1e-6;
    *accumulator += dt.max(0.0);
    let mut ticks = 0;
    while *accumulator + EPS >= TICK_SECONDS && ticks < MAX_CATCH_UP_TICKS {
        *accumulator = (*accumulator - TICK_SECONDS).max(0.0);
        ticks += 1;
    }
    if *accumulator + EPS >= TICK_SECONDS {
        // Упёрлись в потолок догоняющих тиков — выравниваем фазу.
        *accumulator %= TICK_SECONDS;
    }
    ticks
}

impl GameState {
    /// Прервать поедание (отпущена ПКМ, открыт экран, сменён предмет).
    pub fn stop_eating(&mut self) {
        self.player.stop_eating();
        self.eating_block = None;
        self.eat_sound_timer = 0.0;
        self.eat_crumb_timer = 0.0;
    }

    /// Удержание ПКМ на еде: анимация, звук, крошки и применение еды
    /// через `EAT_USE_SECONDS`, как в Minecraft.
    fn update_eating(&mut self, dt: f32) {
        if !self.player.eating {
            self.eating_block = None;
            return;
        }
        let Some(block) = self.eating_block else {
            self.stop_eating();
            return;
        };
        let Some(food) = block.food_info() else {
            self.stop_eating();
            return;
        };
        if self.game_mode != GameMode::Survival
            || self.hotbar.active_block(self.game_mode) != Some(block)
            || !self.player.can_eat(food)
        {
            self.stop_eating();
            return;
        }

        self.eat_sound_timer -= dt;
        if self.eat_sound_timer <= 0.0 {
            self.eat_sound_timer += 0.2;
            self.audio.play(SoundEvent::Eat);
        }
        self.eat_crumb_timer -= dt;
        if self.eat_crumb_timer <= 0.0 {
            self.eat_crumb_timer += 0.2;
            let fwd = self.player.camera.forward();
            let right = fwd.cross(Vec3::Y).normalize_or_zero();
            let mouth = self.player.eye_position() + fwd * 0.32 - Vec3::Y * 0.12 + right * 0.04;
            let seed = (self.elapsed_time * 7919.0) as u32 ^ self.tick_counter;
            self.particles.spawn_eat_crumbs(block, mouth, fwd, seed);
        }

        if self.player.advance_eating(dt) {
            if self.player.eat(food) {
                self.audio.play(SoundEvent::Eat);
                self.hotbar.consume_selected(self.game_mode);
            }
            self.stop_eating();
        }
    }

    /// Один тик мира: вода/песок каждые 5 тиков, трава каждые 8.
    fn world_tick(&mut self) {
        self.tick_counter = self.tick_counter.wrapping_add(1);
        if self.tick_counter.is_multiple_of(FLUID_TICK_EVERY) {
            let max_updates = if cfg!(target_os = "android") {
                128
            } else {
                256
            };
            self.world.tick_fluids(max_updates);
        }
        if self.tick_counter.is_multiple_of(GRASS_TICK_EVERY) {
            let elapsed = TICK_SECONDS * GRASS_TICK_EVERY as f32;
            self.world.tick_grass_growth(self.tick_counter, elapsed);
        }
    }

    pub fn update(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, dt: f32) {
        // Симуляция мира идёт фиксированными тиками 20 раз в секунду;
        // рендер, анимации и ввод по-прежнему сглажены по реальному dt.
        let ticks = collect_ticks(&mut self.tick_accumulator, dt);
        for _ in 0..ticks {
            self.world_tick();
        }
        let simulated_dt = ticks as f32 * TICK_SECONDS;
        // Время суток и анимационные таймеры остаются плавными по кадровому dt.
        self.elapsed_time += dt;
        if self.settings.day_night_cycle {
            self.time_of_day = (self.time_of_day + dt / DAY_LENGTH_SECONDS) % 1.0;
        }

        // Крышка открытого сундука плавно поднимается/опускается.
        let chest_target = if self.open_chest.is_some() { 1.0 } else { 0.0 };
        let chest_blend = (10.0 * dt).min(1.0);
        self.chest_open_amount += (chest_target - self.chest_open_amount) * chest_blend;
        if (chest_target - self.chest_open_amount).abs() < 0.002 {
            self.chest_open_amount = chest_target;
            if chest_target == 0.0 {
                self.chest_anim_coord = None;
            }
        }

        self.hotbar.update_timer(dt);
        self.chat.tick(dt);
        self.player.armor_points = self.hotbar.total_armor_points();
        let health_before = self.player.health;
        self.player.update(
            dt,
            &self.world,
            self.settings.fov,
            self.settings.view_bobbing,
            self.game_mode,
        );
        if let Some(fall) = self.player.take_fall_impact() {
            if fall >= FALL_SOUND_MIN_DISTANCE {
                let sound = if fall >= FALL_BIG_SOUND_DISTANCE {
                    SoundEvent::FallBig
                } else {
                    SoundEvent::FallSmall
                };
                self.audio.play(sound);
            }
        }
        if self.player.health < health_before {
            self.audio.play(SoundEvent::Hurt);
        }
        self.update_eating(dt);
        self.world
            .update(device, self.player.position, self.settings.render_distance);

        let target_exposure = self.compute_sky_exposure();
        self.sky_exposure += (target_exposure - self.sky_exposure) * (4.5 * dt).min(1.0);

        if self.game_mode == GameMode::Spectator {
            self.is_mining = false;
            self.mining_block = None;
            self.mining_progress = 0.0;
        } else {
            self.update_mining(dt);
        }

        if !self.furnaces.is_empty() {
            let mut lit_changes = Vec::new();
            for (&coord, furnace) in &mut self.furnaces {
                if furnace.tick(simulated_dt) {
                    lit_changes.push((coord, furnace.is_burning()));
                }
            }
            for ([fx, fy, fz], burning) in lit_changes {
                let cur = self.world.get_block(fx, fy, fz);
                if cur.is_furnace() {
                    let target = cur.with_furnace_lit(burning);
                    if cur != target {
                        self.world.set_block(fx, fy, fz, target);
                    }
                }
            }
        }

        // Шаги по фазе ходьбы, когда игрок на земле и не в полёте.
        if self.player.on_ground && !self.player.is_flying && self.player.limb_swing > 0.05 {
            let phase = self.player.walk_phase;
            if (phase / std::f32::consts::PI).floor()
                > (self.last_step_phase / std::f32::consts::PI).floor()
            {
                let ground = self.world.get_block(
                    self.player.position.x.floor() as i32,
                    (self.player.position.y - 0.05).floor() as i32,
                    self.player.position.z.floor() as i32,
                );
                self.audio.play(SoundEvent::Step(Material::of(ground)));
            }
            self.last_step_phase = phase;
        }

        let player_center = self.player.position + Vec3::new(0.0, 0.9, 0.0);
        let pickups_before = self.hotbar.pickups_total;
        self.dropped_items.update(
            queue,
            &self.assets,
            dt,
            &self.world,
            player_center,
            &mut self.hotbar,
        );
        if self.hotbar.pickups_total > pickups_before {
            self.audio.play(SoundEvent::Pickup);
        }
        let mut push = self
            .mobs
            .update(queue, dt, &self.world, self.player.position);
        // Мобы толкают игрока, как сущности в Minecraft.
        if push != glam::Vec3::ZERO && self.game_mode != GameMode::Spectator {
            push.y = 0.0;
            let candidate = self.player.position + push;
            if !self.player.collides_at(candidate, &self.world) {
                self.player.position = candidate;
            }
        }
        self.spawn_torch_embers(dt);
        if self.settings.particles_enabled {
            self.particles.update(queue, dt, &self.world);
        } else {
            self.particles.clear();
        }

        if self.player.perspective != CameraPerspective::FirstPerson {
            self.steve_model.update(
                queue,
                &self.player,
                self.hotbar.armor_mask(),
                self.player.eat_pose_weight(),
                self.hotbar.has_lantern(),
            );
        }

        if self.player.perspective == CameraPerspective::FirstPerson {
            // Фонарь в слоте фонаря занимает правую руку и светит.
            let held_block = if self.hotbar.has_lantern() {
                Some(BlockType::Lantern)
            } else {
                self.hotbar.active_block(self.game_mode)
            };
            self.hand_model.update(
                queue,
                &self.assets,
                HandUpdateParams {
                    camera_pos: self.player.eye_position(),
                    camera_forward: self.player.camera.forward(),
                    walk_phase: self.player.walk_phase,
                    limb_swing: self.player.limb_swing,
                    punch_progress: self.player.punch_timer,
                    eating: self.player.eating,
                    eat_elapsed: self.player.eat_elapsed,
                    hand_sway: self.player.hand_away,
                    held_block,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_accumulate_to_fixed_step() {
        let mut acc = 0.0;
        assert_eq!(collect_ticks(&mut acc, 0.01), 0);
        assert!(acc > 0.0);
        assert_eq!(collect_ticks(&mut acc, 0.04), 1);
        assert!(acc.abs() < 1e-4);
        // 0.1 с = ровно два тика по 0.05 с.
        assert_eq!(collect_ticks(&mut acc, 0.1), 2);
        assert!(acc.abs() < 1e-4);
        // Мелкие кадры 120 Гц копятся до тиков, а не теряются.
        let mut acc = 0.0;
        let mut total = 0;
        for _ in 0..12 {
            total += collect_ticks(&mut acc, 1.0 / 120.0);
        }
        assert_eq!(total, 2);
    }

    #[test]
    fn catch_up_is_capped_and_drops_backlog() {
        let mut acc = 0.0;
        assert_eq!(collect_ticks(&mut acc, 5.0), MAX_CATCH_UP_TICKS);
        assert!(acc < TICK_SECONDS, "остаток должен быть меньше тика: {acc}");
        // После потолка следующий обычный кадр не продолжает догонять.
        assert_eq!(collect_ticks(&mut acc, TICK_SECONDS), 1);
        assert!(acc < TICK_SECONDS);
    }

    #[test]
    fn negative_or_zero_dt_does_nothing() {
        let mut acc = 0.0;
        assert_eq!(collect_ticks(&mut acc, 0.0), 0);
        assert_eq!(collect_ticks(&mut acc, -1.0), 0);
        assert_eq!(acc, 0.0);
    }

    #[test]
    fn fluid_and_grass_cadence_follows_tick_counter() {
        // Проверяем расписание без GPU: тик 5/10/... — жидкость, 8/16/... — трава.
        let fluid_ticks: Vec<u32> = (1..=40).filter(|t| t % FLUID_TICK_EVERY == 0).collect();
        assert_eq!(fluid_ticks, vec![5, 10, 15, 20, 25, 30, 35, 40]);
        let grass_ticks: Vec<u32> = (1..=40).filter(|t| t % GRASS_TICK_EVERY == 0).collect();
        assert_eq!(grass_ticks, vec![8, 16, 24, 32, 40]);
        assert!((TICK_SECONDS * GRASS_TICK_EVERY as f32 - 0.4).abs() < 1e-6);
        assert!((TICK_SECONDS * FLUID_TICK_EVERY as f32 - 0.25).abs() < 1e-6);
    }
}
