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

#[derive(Clone, Copy)]
enum LightKind {
    Furnace([i32; 3]),
    Torch([i32; 3]),
    Lantern,
}

/// Держит `MAX_POINT_LIGHTS` ближайших кандидатов в отсортированном массиве
/// без выделения памяти в куче каждый кадр.
fn consider_nearest(
    best: &mut [(f32, LightKind); MAX_POINT_LIGHTS],
    count: &mut usize,
    d2: f32,
    kind: LightKind,
) {
    let mut insert_at = if *count < MAX_POINT_LIGHTS {
        let idx = *count;
        *count += 1;
        idx
    } else if d2 < best[MAX_POINT_LIGHTS - 1].0 {
        MAX_POINT_LIGHTS - 1
    } else {
        return;
    };
    best[insert_at] = (d2, kind);
    while insert_at > 0 && best[insert_at].0 < best[insert_at - 1].0 {
        best.swap(insert_at, insert_at - 1);
        insert_at -= 1;
    }
}

impl GameState {
    /// Собирает активные источники света вокруг игрока.
    ///
    /// Печи и факелы выбираются по расстоянию из пространственного индекса
    /// факелов, поэтому в кадр попадают самые близкие источники. Небольшая
    /// пульсация интенсивности имитирует живое пламя.
    pub fn collect_point_lights(&self) -> PointLightSet {
        let eye = self.player.eye_position();
        let max_dist_sq = MAX_FURNACE_DISTANCE * MAX_FURNACE_DISTANCE;
        let empty_candidate = (f32::INFINITY, LightKind::Furnace([0, 0, 0]));
        let mut best = [empty_candidate; MAX_POINT_LIGHTS];
        let mut count = 0usize;

        for (&coord, furnace) in self.furnaces.iter() {
            if !furnace.is_burning() {
                continue;
            }
            let d2 = eye.distance_squared(furnace_center(coord));
            if d2 <= max_dist_sq {
                consider_nearest(&mut best, &mut count, d2, LightKind::Furnace(coord));
            }
        }
        for &coord in self.world.torch_positions.iter() {
            let center = Vec3::new(
                coord[0] as f32 + 0.5,
                coord[1] as f32 + 0.85,
                coord[2] as f32 + 0.5,
            );
            let d2 = eye.distance_squared(center);
            if d2 <= max_dist_sq {
                consider_nearest(&mut best, &mut count, d2, LightKind::Torch(coord));
            }
        }

        // Фонарь в слоте фонаря: свет всегда рядом с игроком (в правой руке).
        if self.hotbar.has_lantern() {
            consider_nearest(&mut best, &mut count, 0.0, LightKind::Lantern);
        }

        let mut set = PointLightSet::EMPTY;
        for (_, kind) in best.iter().take(count) {
            let kind = *kind;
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
                LightKind::Lantern => {
                    let fwd = self.player.camera.forward();
                    let right = fwd.cross(Vec3::Y).normalize_or_zero();
                    let pos =
                        self.player.eye_position() + fwd * 0.55 + right * 0.28 - Vec3::Y * 0.28;
                    let phase = self.elapsed_time * 5.1;
                    (pos, 15.0, 1.45 + phase.sin() * 0.08)
                }
            };
            set.push(PointLight {
                position,
                color: FURNACE_LIGHT_COLOR,
                radius,
                intensity,
            });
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
        let eye_y = eye.y.floor() as i32;
        let y_lo = (eye_y - 20).max(0);
        let y_hi = (eye_y + 20).min(crate::chunk::CHUNK_MAX_Y - 1);

        let positions = &self.world.torch_positions;
        let seed = &mut self.torch_glow_seed;
        let particles = &mut self.particles;
        for &coord in positions {
            if coord[1] < y_lo || coord[1] > y_hi {
                continue;
            }
            let center = Vec3::new(
                coord[0] as f32 + 0.5,
                coord[1] as f32 + 0.5,
                coord[2] as f32 + 0.5,
            );
            if eye.distance_squared(center) > 28.0 * 28.0 {
                continue;
            }
            *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            // Не каждый тик: искры редкие, как в Minecraft.
            if seed.is_multiple_of(5) {
                particles.spawn_torch_glow(coord, *seed);
            }
        }
    }
}
