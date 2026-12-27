//! Настройки игры, загружаемые из файла и сохраняемые между запусками.

use std::path::Path;

#[derive(Debug, Clone)]
pub struct GameConfig {
    pub render_distance: i32,
    pub fov_degrees: f32,
    pub master_volume: f32,
    pub vsync: bool,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            render_distance: 8,
            fov_degrees: 70.0,
            master_volume: 1.0,
            vsync: true,
        }
    }
}

impl GameConfig {
    pub fn load(_path: &Path) -> Self {
        // Чтение файла конфигурации пока не реализовано: возвращаем
        // значения по умолчанию. Парсер добавится позже.
        Self::default()
    }

    pub fn save(&self, _path: &Path) -> crate::errors::GameResult<()> {
        Ok(())
    }
}
