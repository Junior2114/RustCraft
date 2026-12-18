//! Игровые источники света.
//!
//! Сейчас единственный источник — горящая печь. Сбор света вынесен из
//! `GameState`, чтобы добавление новых источников не раздувало игровой цикл:
//! достаточно добавить функцию-кандидат и вызвать её из `collect_point_lights`.

use super::game::GameState;
use crate::{
    block::BlockType,
    lighting::{PointLight, PointLightSet, MAX_POINT_LIGHTS},
};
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
        let max_dist_sq = MAX_FURNACE_DISTANCE * MAX_FURNACE_DISTANCE;
        #[derive(Clone, Copy)]
        enum LightKind {
            Furnace([i32; 3]),
            Torch([i32; 3]),
        }
        let mut candidates: Vec<(f32, LightKind)> = Vec::new();
        for (&coord, furnace) in self.furnaces.iter() {
            if !furnace.is_burning() {
                continue;
            }
            let d2 = eye.distance_squared(furnace_center(coord));
            if d2 <= max_dist_sq {
                candidates.push((d2, LightKind::Furnace(coord)));
            }
        }
        let pcx = (self.player.position.x.floor() as i32).div_euclid(16);
        let pcz = (self.player.position.z.floor() as i32).div_euclid(16);
        for dz in -1..=1 {
            for dx in -1..=1 {
                let Some(loaded) = self.world.chunks.get(&(pcx + dx, pcz + dz)) else {
                    continue;
                };
                let base_x = (pcx + dx) * 16;
                let base_z = (pcz + dz) * 16;
                for y in 0..crate::chunk::CHUNK_HEIGHT {
                    for z in 0..16usize {
                        for x in 0..16usize {
                            if loaded.chunk.get_block(x, y, z) == BlockType::Torch {
                                let coord = [base_x + x as i32, y as i32, base_z + z as i32];
                                let c = Vec3::new(
                                    coord[0] as f32 + 0.5,
                                    coord[1] as f32 + 0.85,
                                    coord[2] as f32 + 0.5,
                                );
                                let d2 = eye.distance_squared(c);
                                if d2 <= max_dist_sq {
                                    candidates.push((d2, LightKind::Torch(coord)));
                                }
                            }
                        }
                    }
                }
            }
        }
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut set = PointLightSet::EMPTY;
        for (index, (_, kind)) in candidates.into_iter().take(MAX_POINT_LIGHTS).enumerate() {
            let (position, radius, intensity) = match kind {
                LightKind::Furnace(coord) => {
                    let phase = coord[0] as f32 * 1.7
                        + coord[1] as f32 * 2.3
                        + coord[2] as f32 * 3.1
                        + self.elapsed_time * 3.7;
                    (
                        furnace_center(coord),
                        FURNACE_LIGHT_RADIUS,
                        1.55 + phase.sin() * 0.12,
                    )
                }
                LightKind::Torch(coord) => {
                    let phase = coord[0] as f32 * 2.1
                        + coord[1] as f32 * 1.3
                        + coord[2] as f32 * 2.7
                        + self.elapsed_time * 4.3;
                    (
                        Vec3::new(
                            coord[0] as f32 + 0.5,
                            coord[1] as f32 + 0.62,
                            coord[2] as f32 + 0.5,
                        ),
                        12.0,
                        1.35 + phase.sin() * 0.10,
                    )
                }
            };
            set.push(PointLight {
                position,
                color: FURNACE_LIGHT_COLOR,
                radius,
                intensity,
            });
            let _ = index;
        }
        set
    }

    /// Периодически поднимает искры над ближайшими факелами.
    ///
    /// Скан ограничен тремя чанками вокруг игрока и окном ±20 блоков по высоте,
    /// вызывается не чаще ~10 раз в секунду, поэтому не влияет на FPS.
    pub fn spawn_torch_embers(&mut self, dt: f32) {
        self.torch_glow_timer -= dt;
        if self.torch_glow_timer > 0.0 {
            return;
        }
        self.torch_glow_timer = 0.10;

        let eye = self.player.eye_position();
        let pcx = (self.player.position.x.floor() as i32).div_euclid(16);
        let pcz = (self.player.position.z.floor() as i32).div_euclid(16);
        let eye_y = eye.y.floor() as i32;
        let y_lo = (eye_y - 20).max(0) as usize;
        let y_hi = (eye_y + 20).min(crate::chunk::CHUNK_HEIGHT as i32 - 1) as usize;

        for dz in -1..=1 {
            for dx in -1..=1 {
                let Some(loaded) = self.world.chunks.get(&(pcx + dx, pcz + dz)) else {
                    continue;
                };
                let base_x = (pcx + dx) * 16;
                let base_z = (pcz + dz) * 16;
                for y in y_lo..=y_hi {
                    for z in 0..16usize {
                        for x in 0..16usize {
                            if loaded.chunk.get_block(x, y, z) == BlockType::Torch {
                                let coord = [base_x + x as i32, y as i32, base_z + z as i32];
                                let center = Vec3::new(
                                    coord[0] as f32 + 0.5,
                                    coord[1] as f32 + 0.5,
                                    coord[2] as f32 + 0.5,
                                );
                                if eye.distance_squared(center) > 28.0 * 28.0 {
                                    continue;
                                }
                                self.torch_glow_seed = self
                                    .torch_glow_seed
                                    .wrapping_mul(1_664_525)
                                    .wrapping_add(1_013_904_223);
                                // Не каждый тик: искры редкие, как в Minecraft.
                                if self.torch_glow_seed.is_multiple_of(5) {
                                    self.particles.spawn_torch_glow(coord, self.torch_glow_seed);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
