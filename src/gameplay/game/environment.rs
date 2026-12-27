use super::GameState;
use crate::{
    camera::{CameraUniform, CameraUniformParams},
    chunk::{Chunk, CHUNK_MAX_Y, CHUNK_MIN_Y},
    player::GameMode,
};
use glam::Vec3;

/// Доля суток (0.0 — полночь, 0.5 — полдень) → тики Minecraft
/// (0 — 06:00, 6000 — полдень, 18000 — полночь).
pub fn time_of_day_to_ticks(time_of_day: f32) -> i64 {
    ((time_of_day.rem_euclid(1.0) as f64 * 24_000.0).round() as i64 + 18_000).rem_euclid(24_000)
}

/// Тики Minecraft → доля суток 0.0..1.0 (обратное к `time_of_day_to_ticks`).
pub fn ticks_to_time_of_day(ticks: i64) -> f32 {
    ((ticks.rem_euclid(24_000) - 18_000).rem_euclid(24_000) as f32 / 24_000.0).rem_euclid(1.0)
}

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
        let next = match self.game_mode {
            GameMode::Survival => GameMode::Creative,
            GameMode::Creative => GameMode::Spectator,
            GameMode::Spectator => GameMode::Survival,
        };
        self.set_game_mode(next);
    }

    /// Меняет игровой режим (клавиша F3+G, команда /gamemode) и приводит
    /// связанное состояние игрока в порядок: добыча и еда прерываются,
    /// в наблюдении игрок летает, в выживании — нет.
    pub fn set_game_mode(&mut self, mode: GameMode) {
        if self.game_mode == mode {
            return;
        }
        self.game_mode = mode;
        self.is_mining = false;
        self.mining_block = None;
        self.mining_progress = 0.0;
        self.stop_eating();

        match mode {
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

    /// Время суток в тиках Minecraft (0 — 06:00, 6000 — полдень,
    /// 18000 — полночь): 24000 тиков = одни игровые сутки.
    pub fn mc_time_ticks(&self) -> i64 {
        time_of_day_to_ticks(self.time_of_day)
    }

    /// Установить время суток по тикам Minecraft (0..24000).
    pub fn set_mc_time_ticks(&mut self, ticks: i64) {
        self.time_of_day = ticks_to_time_of_day(ticks);
    }

    /// Установить время суток долей суток (0.0 — полночь, 0.5 — полдень).
    pub fn set_time_of_day(&mut self, time_of_day: f32) {
        self.time_of_day = time_of_day.rem_euclid(1.0);
    }

    /// Применить пресет времени из меню F3+T (см. `commands::TIME_PRESETS`).
    pub fn apply_time_preset(&mut self, index: usize) {
        if let Some(&(_, value)) = crate::game::commands::TIME_PRESETS.get(index) {
            self.set_time_of_day(value);
        }
    }

    /// Название биома в точке для отладочного экрана F3.
    pub fn biome_name_at(&self, wx: i32, wz: i32) -> &'static str {
        self.world.biome_name_at(wx, wz)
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

    /// Строки отладочного экрана F3: координаты, чанк, направление взгляда,
    /// биом, время, режим, семя и загруженные чанки.
    pub fn debug_lines(&self, fps: u32) -> Vec<String> {
        let p = self.player.position;
        let bx = p.x.floor() as i32;
        let by = p.y.floor() as i32;
        let bz = p.z.floor() as i32;
        let (cx, cz) = crate::world::World::world_to_chunk_coords(p);
        let (lx, lz) = crate::chunk::local_coord_xz(bx, bz);
        let fwd = self.player.camera.forward_flat();
        let facing = if fwd.x.abs() >= fwd.z.abs() {
            if fwd.x >= 0.0 {
                "Восток (+X)"
            } else {
                "Запад (-X)"
            }
        } else if fwd.z >= 0.0 {
            "Юг (+Z)"
        } else {
            "Север (-Z)"
        };
        vec![
            format!("RustCraft 1.0 ({} FPS)", fps),
            format!("XYZ: {:.3} / {:.3} / {:.3}", p.x, p.y, p.z),
            format!("Блок: {bx} {by} {bz}"),
            format!("Чанк: {cx} {cz} (локально {lx} {lz})"),
            format!("Взгляд: {facing}"),
            format!("Биом: {}", self.biome_name_at(bx, bz)),
            format!(
                "Время: {} ({:.3} суток, {} тиков)",
                self.formatted_time(),
                self.time_of_day,
                self.mc_time_ticks()
            ),
            format!("Режим: {}", self.game_mode_name()),
            format!("Семя: {}", self.seed),
            format!("Загружено чанков: {}", self.world.chunks.len()),
        ]
    }

    /// Вычисляет открытость неба (0.0 в глубокой пещере .. 1.0 на открытой поверхности)
    pub(super) fn compute_sky_exposure(&self) -> f32 {
        if self.game_mode == GameMode::Spectator {
            return 1.0;
        }

        let eye = self.player.eye_position();
        let px = eye.x.floor() as i32;
        let py = (eye.y.floor() as i32 + 1).max(CHUNK_MIN_Y);
        let pz = eye.z.floor() as i32;

        if py >= CHUNK_MAX_Y {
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
            for y in py..CHUNK_MAX_Y {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minecraft_ticks_and_day_fraction_agree() {
        // 0 тиков — 06:00 (0.25 суток), 6000 — полдень, 18000 — полночь.
        assert_eq!(time_of_day_to_ticks(0.25), 0);
        assert_eq!(time_of_day_to_ticks(0.5), 6_000);
        assert_eq!(time_of_day_to_ticks(0.75), 12_000);
        assert_eq!(time_of_day_to_ticks(0.0), 18_000);
        assert!((ticks_to_time_of_day(0) - 0.25).abs() < 1e-6);
        assert!((ticks_to_time_of_day(6_000) - 0.5).abs() < 1e-6);
        assert!((ticks_to_time_of_day(18_000) - 0.0).abs() < 1e-6);

        // Обратный переход и нормализация отрицательных/больших значений.
        for t in [0.0, 0.1, 0.25, 0.333, 0.5, 0.9, 0.999] {
            let back = ticks_to_time_of_day(time_of_day_to_ticks(t));
            assert!((back - t).abs() < 1e-4, "{t} -> {back}");
        }
        assert!((ticks_to_time_of_day(24_000) - 0.25).abs() < 1e-6);
        // -6000 тиков = 18000 тиков = полночь.
        assert!((ticks_to_time_of_day(-6_000) - 0.0).abs() < 1e-6);
        assert!((ticks_to_time_of_day(-12_000) - 0.75).abs() < 1e-6);
        assert_eq!(time_of_day_to_ticks(1.25), 0);
        assert_eq!(time_of_day_to_ticks(-0.75), 0);
    }
}
