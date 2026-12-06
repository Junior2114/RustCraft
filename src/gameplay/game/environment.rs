use super::GameState;
use crate::{camera::CameraUniform, player::GameMode};

impl GameState {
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

    pub fn build_camera_uniform(&self) -> CameraUniform {
        let break_state = if let Some([bx, by, bz]) = self.mining_block {
            [bx as f32, by as f32, bz as f32, self.mining_progress]
        } else {
            [0.0; 4]
        };

        self.player.camera.build_uniform(
            self.settings.render_distance,
            self.settings.fog_enabled,
            self.settings.shadows_enabled,
            self.settings.shadow_resolution,
            self.time_of_day,
            break_state,
            self.settings.brightness,
        )
    }
}