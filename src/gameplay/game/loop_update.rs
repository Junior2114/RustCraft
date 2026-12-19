use super::GameState;
use crate::{
    audio::{Material, SoundEvent},
    first_person_hand::HandUpdateParams,
    player::{CameraPerspective, GameMode, FALL_BIG_SOUND_DISTANCE, FALL_SOUND_MIN_DISTANCE},
};
use glam::Vec3;

const DAY_LENGTH_SECONDS: f32 = 1200.0;

impl GameState {
    pub fn update(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, dt: f32) {
        self.elapsed_time += dt;
        self.time_of_day = (self.time_of_day + dt / DAY_LENGTH_SECONDS) % 1.0;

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
        self.world
            .update(device, self.player.position, self.settings.render_distance);

        // Вода течёт и песок падают отдельными шагами (5 игровых тиков =
        // 0.25 с, как в Minecraft), чтобы поток не перегружал кадр на телефоне.
        const FLUID_TICK_SECONDS: f32 = 0.25;
        self.fluid_tick_timer += dt;
        if self.fluid_tick_timer >= FLUID_TICK_SECONDS {
            self.fluid_tick_timer -= FLUID_TICK_SECONDS;
            let max_updates = if cfg!(target_os = "android") {
                128
            } else {
                256
            };
            self.world.tick_fluids(device, max_updates);
        }

        let target_exposure = self.compute_sky_exposure();
        self.sky_exposure += (target_exposure - self.sky_exposure) * (4.5 * dt).min(1.0);

        self.grass_tick_timer += dt;
        if self.grass_tick_timer >= 0.4 {
            self.grass_tick_counter = self.grass_tick_counter.wrapping_add(1);
            self.world
                .tick_grass_growth(device, self.grass_tick_counter, self.grass_tick_timer);
            self.grass_tick_timer = 0.0;
        }

        if self.game_mode == GameMode::Spectator {
            self.is_mining = false;
            self.mining_block = None;
            self.mining_progress = 0.0;
        } else {
            self.update_mining(device, dt);
        }

        if !self.furnaces.is_empty() {
            let mut lit_changes = Vec::new();
            for (&coord, furnace) in &mut self.furnaces {
                if furnace.tick(dt) {
                    lit_changes.push((coord, furnace.is_burning()));
                }
            }
            for ([fx, fy, fz], burning) in lit_changes {
                let cur = self.world.get_block(fx, fy, fz);
                if cur.is_furnace() {
                    let target = cur.with_furnace_lit(burning);
                    if cur != target {
                        self.world.set_block(device, fx, fy, fz, target);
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
        self.spawn_torch_embers(dt);
        self.particles.update(queue, dt, &self.world);

        if self.player.perspective != CameraPerspective::FirstPerson {
            self.steve_model.update(queue, &self.player);
        }

        if self.player.perspective == CameraPerspective::FirstPerson {
            let held_block = self.hotbar.active_block(self.game_mode);
            self.hand_model.update(
                queue,
                &self.assets,
                HandUpdateParams {
                    camera_pos: self.player.eye_position(),
                    camera_forward: self.player.camera.forward(),
                    walk_phase: self.player.walk_phase,
                    limb_swing: self.player.limb_swing,
                    punch_progress: self.player.punch_timer,
                    eat_timer: self.player.eat_timer,
                    hand_sway: self.player.hand_away,
                    held_block,
                },
            );
        }
    }
}
