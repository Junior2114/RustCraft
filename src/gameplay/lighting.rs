//! Игровые источники света.
//!
//! Сейчас единственный источник — горящая печь. Сбор света вынесен из
//! `GameState`, чтобы добавление новых источников не раздувало игровой цикл:
//! достаточно добавить функцию-кандидат и вызвать её из `collect_point_lights`.

use super::game::GameState;
use crate::lighting::{PointLight, PointLightSet, MAX_POINT_LIGHTS};
use glam::Vec3;

/// Радиус, в котором заметен свет печи.
pub const FURNACE_LIGHT_RADIUS: f32 = 14.0;
/// Стандартный тёплый цвет огня.
pub const FURNACE_LIGHT_COLOR: Vec3 = Vec3::new(1.0, 0.63, 0.28);
/// На таком расстоянии от камеры печи ещё имеют смысл для рендера.
const MAX_FURNACE_DISTANCE: f32 = 48.0;

#[inline]
fn furnace_center([x, y, z]: [i32; 3]) -> Vec3 {
    Vec3::new(x as f32 + 0.5, y as f32 + 0.55, z as f32 + 0.5)
}

impl GameState {
    /// Собирает активные источники света вокруг игрока.
    ///
    /// Печи сортируются по расстоянию, поэтому при большом количестве
    /// источников в кадр попадают самые близкие. Небольшая пульсация
    /// интенсивности имитирует живое пламя.
    pub fn collect_point_lights(&self) -> PointLightSet {
        let eye = self.player.eye_position();
        let mut candidates: Vec<(f32, [i32; 3])> = self
            .furnaces
            .iter()
            .filter(|(_, furnace)| furnace.is_burning())
            .map(|(&coord, _)| (eye.distance_squared(furnace_center(coord)), coord))
            .filter(|(distance_sq, _)| *distance_sq <= MAX_FURNACE_DISTANCE * MAX_FURNACE_DISTANCE)
            .collect();

        candidates.sort_by(|a, b| a.0.total_cmp(&b.0));

        let mut set = PointLightSet::EMPTY;
        for (index, (_, coord)) in candidates.into_iter().take(MAX_POINT_LIGHTS).enumerate() {
            let phase = coord[0] as f32 * 1.7
                + coord[1] as f32 * 2.3
                + coord[2] as f32 * 3.1
                + self.elapsed_time * 3.7;
            set.lights[index] = PointLight {
                position: furnace_center(coord),
                color: FURNACE_LIGHT_COLOR,
                radius: FURNACE_LIGHT_RADIUS,
                intensity: 1.55 + phase.sin() * 0.12,
            };
            set.count = index as u32 + 1;
        }

        set
    }
}
