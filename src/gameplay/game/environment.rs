use super::GameState;
use crate::{
    camera::{CameraUniform, CameraUniformParams},
    chunk::{Chunk, CHUNK_HEIGHT},
    player::GameMode,
};
use glam::Vec3;

impl GameState {
    /// Возрождает игрока на спавне, сбрасывает добычу и возвращает
    /// предметы, зажатые курсором/в сетке крафта, в мир.
    pub fn respawn_player(&mut self) {
        let (spawn_x, spawn_y, spawn_z) = Chunk::spawn_point();
        self.player.respawn(Vec3::new(
            spawn_x as f32 + 0.5,
            spawn_y as f32 + 1.0,
            spawn_z as f32 + 0.5,
        ));
        self.is_mining = false;
        self.mining_block = None;
        self.mining_progress = 0.0;
        let overflow = self.hotbar.return_cursor_item();
        self.drop_overflow_items(overflow);
    }

    pub fn cycle_game_mode(&mut self) {
        self.game_mode = match self.game_mode {
            GameMode::Survival => GameMode::Creative,
            GameMode::Creative => GameMode::Spectator,
            GameMode::Spectator => GameMode::Survival,
        };
        self.is_mining = false;
        self.mining_block = None;
        self.mining_progress = 0.0;

        match self.game_mode {
            GameMode::Spectator => {
                self.player.is_flying = true;
                self.player.is_sneaking = false;
            }
            GameMode::Survival => {
                self.player.is_flying = false;
            }
            GameMode::Creative => {}
        }
    }

    pub fn advance_time_hours(&mut self, hours: f32) {
        self.time_of_day = (self.time_of_day + hours / 24.0).rem_euclid(1.0);
    }

    pub fn formatted_time(&self) -> String {
        let total_minutes = (self.time_of_day * 24.0 * 60.0) as u32;
        let hours = (total_minutes / 60) % 24;
        let minutes = total_minutes % 60;
        format!("{:02}:{:02}", hours, minutes)
    }

    pub fn game_mode_name(&self) -> &'static str {
        match self.game_mode {
            GameMode::Survival => "Выживание",
            GameMode::Creative => "Творческий",
            GameMode::Spectator => "Наблюдатель",
        }
    }

    pub fn selected_block_name(&self) -> &'static str {
        self.hotbar
            .active_block(self.game_mode)
            .map(|b| b.name_only())
            .unwrap_or("Пусто")
    }

    pub fn block_count(&self) -> u32 {
        self.world.total_blocks
    }

    /// Вычисляет открытость неба (0.0 в глубокой пещере .. 1.0 на открытой поверхности)
    pub(super) fn compute_sky_exposure(&self) -> f32 {
        if self.game_mode == GameMode::Spectator {
            return 1.0;
        }

        let eye = self.player.eye_position();
        let px = eye.x.floor() as i32;
        let py = (eye.y.floor() as i32 + 1).max(0);
        let pz = eye.z.floor() as i32;

        if py >= CHUNK_HEIGHT as i32 {
            return 1.0;
        }

        let offsets = [
            (0, 0, 1.0f32),
            (1, 0, 0.5),
            (-1, 0, 0.5),
            (0, 1, 0.5),
            (0, -1, 0.5),
            (2, 0, 0.25),
            (-2, 0, 0.25),
            (0, 2, 0.25),
            (0, -2, 0.25),
        ];

        let mut open_weight = 0.0f32;
        let mut total_weight = 0.0f32;

        for (dx, dz, weight) in offsets {
            total_weight += weight;
            let mut roof_thickness = 0u32;
            for y in py..(CHUNK_HEIGHT as i32) {
                if self.world.get_block(px + dx, y, pz + dz).is_opaque() {
                    roof_thickness += 1;
                    if roof_thickness >= 4 {
                        break;
                    }
                }
            }
            let col_open = match roof_thickness {
                0 => 1.0,
                1 => 0.45,
                2 => 0.18,
                3 => 0.06,
                _ => 0.0,
            };
            open_weight += col_open * weight;
        }

        (open_weight / total_weight).clamp(0.0, 1.0)
    }

    pub fn build_camera_uniform(&self) -> CameraUniform {
        let break_state = if let Some([bx, by, bz]) = self.mining_block {
            [bx as f32, by as f32, bz as f32, self.mining_progress]
        } else {
            [0.0; 4]
        };

        let point_lights = self.collect_point_lights();
        self.player.camera.build_uniform(CameraUniformParams {
            render_distance: self.settings.render_distance,
            fog_enabled: self.settings.fog_enabled,
            shadows_enabled: self.settings.shadows_enabled,
            shadow_resolution: self.settings.shadow_resolution,
            time_of_day: self.time_of_day,
            break_state,
            brightness: self.settings.brightness,
            sky_exposure: self.sky_exposure,
            elapsed_time: self.elapsed_time,
            point_lights: &point_lights,
        })
    }
}
