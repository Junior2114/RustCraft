use super::GameState;
use crate::player::{CameraPerspective, GameMode};
use glam::Vec3;

const DAY_LENGTH_SECONDS: f32 = 1200.0;

impl GameState {
    pub fn update(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, dt: f32) {
        self.elapsed_time += dt;
        self.time_of_day = (self.time_of_day + dt / DAY_LENGTH_SECONDS) % 1.0;

        self.hotbar.update_timer(dt);
        self.player.update(
            dt,
            &self.world,
            self.settings.fov,
            self.settings.view_bobbing,
            self.game_mode,
        );
        self.world
            .update(device, self.player.position, self.settings.render_distance);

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

        let player_center = self.player.position + Vec3::new(0.0, 0.9, 0.0);
        self.dropped_items.update(
            queue,
            &self.assets,
            dt,
            &self.world,
            player_center,
            &mut self.hotbar,
        );
        self.particles.update(queue, dt, &self.world);

        if self.player.perspective != CameraPerspective::FirstPerson {
            self.steve_model.update(queue, &self.player);
        }

        if self.player.perspective == CameraPerspective::FirstPerson {
            let held_block = self.hotbar.active_block(self.game_mode);
            self.hand_model.update(
                queue,
                &self.assets,
                self.player.eye_position(),
                self.player.camera.forward(),
                self.player.walk_phase,
                self.player.limb_swing,
                self.player.punch_timer,
                self.player.hand_away,
                held_block,
            );
        }
    }
}