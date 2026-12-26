use crate::{
    assets::TextureId, block::BlockType, cube::Vertex, mesh_builder::MeshBuilder, world::World,
};
use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt;

const MAX_SHEEP: usize = if cfg!(target_os = "android") { 24 } else { 64 };
/// Одна овца — до 8 коробок по 6 граней (4 вершины на грань).
const MAX_SHEEP_QUADS: usize = MAX_SHEEP * 96;
/// Сколько овец стараемся держать рядом с игроком.
const NEARBY_SHEEP_TARGET: usize = 10;
const SHEEP_HALF_WIDTH: f32 = 0.45;
const SHEEP_HEIGHT: f32 = 1.35;
const SHEEP_WALK_SPEED: f32 = 1.1;

struct Sheep {
    pos: Vec3,
    vel: Vec3,
    yaw: f32,
    target_yaw: f32,
    walk_phase: f32,
    walking: bool,
    wander_timer: f32,
    on_ground: bool,
    sheared: bool,
    wool_timer: f32,
}

/// Стадо овец: простая физика, блуждание и стрижка ножницами.
pub struct MobSystem {
    sheep: Vec<Sheep>,
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub num_indices: u32,
    scratch_vertices: Vec<Vertex>,
    spawn_timer: f32,
    rng_state: u32,
}

#[inline]
fn next_rand(state: &mut u32) -> u32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    x
}

#[inline]
fn rand_f32(state: &mut u32) -> f32 {
    (next_rand(state) >> 8) as f32 / 16_777_216.0
}

/// Пересечение луча с AABB. Возвращает расстояние до входа (0, если начало внутри).
fn ray_aabb(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let mut t_min = 0.0_f32;
    let mut t_max = f32::INFINITY;
    for axis in 0..3 {
        let o = origin[axis];
        let d = dir[axis];
        let lo = min[axis];
        let hi = max[axis];
        if d.abs() < 1e-6 {
            if o < lo || o > hi {
                return None;
            }
        } else {
            let mut t0 = (lo - o) / d;
            let mut t1 = (hi - o) / d;
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
            }
            t_min = t_min.max(t0);
            t_max = t_max.min(t1);
            if t_min > t_max {
                return None;
            }
        }
    }
    Some(t_min)
}

impl MobSystem {
    pub fn new(device: &wgpu::Device) -> Self {
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Mobs Vertex Buffer"),
            size: (MAX_SHEEP_QUADS * 4 * std::mem::size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut indices = Vec::with_capacity(MAX_SHEEP_QUADS * 6);
        for quad_idx in 0..MAX_SHEEP_QUADS as u32 {
            let base = quad_idx * 4;
            indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
        }
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Mobs Index Buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            sheep: Vec::with_capacity(MAX_SHEEP),
            vertex_buffer,
            index_buffer,
            num_indices: 0,
            scratch_vertices: Vec::with_capacity(MAX_SHEEP * 48),
            spawn_timer: 1.5,
            rng_state: 0x9E37_79B9,
        }
    }

    /// Заселяет окрестности спавна несколькими овцами на траве.
    pub fn spawn_initial(&mut self, world: &World, center: Vec3) {
        for _ in 0..40 {
            if self.sheep.len() >= 6 {
                break;
            }
            let seed = next_rand(&mut self.rng_state);
            if let Some(pos) = Self::find_spawn_pos(world, center, seed) {
                let yaw = (seed % 628) as f32 / 100.0;
                self.push_sheep(pos, yaw);
            }
        }
    }

    fn push_sheep(&mut self, pos: Vec3, yaw: f32) -> usize {
        if self.sheep.len() >= MAX_SHEEP {
            self.sheep.remove(0);
        }
        self.sheep.push(Sheep {
            pos,
            vel: Vec3::ZERO,
            yaw,
            target_yaw: yaw,
            walk_phase: 0.0,
            walking: false,
            wander_timer: 1.0 + (yaw.abs() % 2.0),
            on_ground: true,
            sheared: false,
            wool_timer: 0.0,
        });
        self.sheep.len() - 1
    }

    /// Ищет траву с двумя свободными клетками сверху в кольце вокруг игрока.
    fn find_spawn_pos(world: &World, center: Vec3, seed: u32) -> Option<Vec3> {
        let angle = (seed & 0xFFFF) as f32 / 65536.0 * std::f32::consts::TAU;
        let dist = 8.0 + ((seed >> 16) & 0x7FFF) as f32 / 32768.0 * 28.0;
        let x = (center.x + angle.cos() * dist).floor() as i32;
        let z = (center.z + angle.sin() * dist).floor() as i32;
        let top = (center.y as i32 + 10).min(crate::chunk::CHUNK_HEIGHT as i32 - 3);
        let bottom = (center.y as i32 - 18).max(1);
        for y in (bottom..=top).rev() {
            if world.get_block(x, y, z) == BlockType::Grass
                && world.get_block(x, y + 1, z) == BlockType::Air
                && world.get_block(x, y + 2, z) == BlockType::Air
            {
                return Some(Vec3::new(x as f32 + 0.5, y as f32 + 1.0, z as f32 + 0.5));
            }
        }
        None
    }

    fn collides(pos: Vec3, world: &World) -> bool {
        let eps = 0.001;
        let min_x = (pos.x - SHEEP_HALF_WIDTH + eps).floor() as i32;
        let max_x = (pos.x + SHEEP_HALF_WIDTH - eps).floor() as i32;
        let min_y = (pos.y + eps).floor() as i32;
        let max_y = (pos.y + SHEEP_HEIGHT - eps).floor() as i32;
        let min_z = (pos.z - SHEEP_HALF_WIDTH + eps).floor() as i32;
        let max_z = (pos.z + SHEEP_HALF_WIDTH - eps).floor() as i32;
        for bx in min_x..=max_x {
            for by in min_y..=max_y {
                for bz in min_z..=max_z {
                    if world.is_solid(bx, by, bz) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Ближайшая овца под прицелом луча: индекс и расстояние до неё.
    pub fn ray_hit(&self, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<(usize, f32)> {
        let dir = dir.normalize_or_zero();
        if dir == Vec3::ZERO {
            return None;
        }
        let mut best = None;
        let mut best_t = max_dist;
        for (i, sheep) in self.sheep.iter().enumerate() {
            let min = sheep.pos - Vec3::new(SHEEP_HALF_WIDTH, 0.0, SHEEP_HALF_WIDTH);
            let max = sheep.pos + Vec3::new(SHEEP_HALF_WIDTH, SHEEP_HEIGHT, SHEEP_HALF_WIDTH);
            if let Some(t) = ray_aabb(origin, dir, min, max) {
                if t <= best_t {
                    best_t = t;
                    best = Some((i, t));
                }
            }
        }
        best
    }

    /// Стрижёт овцу: снимает шерсть и возвращает её позицию для дропа.
    pub fn shear(&mut self, index: usize) -> Option<Vec3> {
        let sheep = self.sheep.get_mut(index)?;
        if sheep.sheared {
            return None;
        }
        sheep.sheared = true;
        sheep.wool_timer = 60.0;
        Some(sheep.pos)
    }

    pub fn update(&mut self, queue: &wgpu::Queue, dt: f32, world: &World, player_pos: Vec3) {
        let mut seed = self.rng_state;

        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            self.spawn_timer = 4.0;
            self.sheep
                .retain(|sheep| sheep.pos.distance(player_pos) < 128.0);
            if self.sheep.len() < NEARBY_SHEEP_TARGET {
                let s = next_rand(&mut seed);
                if let Some(pos) = Self::find_spawn_pos(world, player_pos, s) {
                    let yaw = (s % 628) as f32 / 100.0;
                    self.push_sheep(pos, yaw);
                }
            }
        }

        for sheep in &mut self.sheep {
            if sheep.sheared {
                sheep.wool_timer -= dt;
                if sheep.wool_timer <= 0.0 {
                    sheep.sheared = false;
                }
            }

            sheep.wander_timer -= dt;
            if sheep.wander_timer <= 0.0 {
                sheep.wander_timer = 1.5 + rand_f32(&mut seed) * 3.5;
                sheep.walking = rand_f32(&mut seed) < 0.65;
                if sheep.walking {
                    sheep.target_yaw = rand_f32(&mut seed) * std::f32::consts::TAU;
                }
            }

            let mut dyaw = sheep.target_yaw - sheep.yaw;
            while dyaw > std::f32::consts::PI {
                dyaw -= std::f32::consts::TAU;
            }
            while dyaw < -std::f32::consts::PI {
                dyaw += std::f32::consts::TAU;
            }
            sheep.yaw += dyaw * (6.0 * dt).min(1.0);

            let dir = Vec3::new(-sheep.yaw.sin(), 0.0, -sheep.yaw.cos());
            let wish = if sheep.walking {
                dir * SHEEP_WALK_SPEED
            } else {
                Vec3::ZERO
            };
            let blend = (6.0 * dt).min(1.0);
            sheep.vel.x += (wish.x - sheep.vel.x) * blend;
            sheep.vel.z += (wish.z - sheep.vel.z) * blend;

            sheep.vel.y = (sheep.vel.y - 18.0 * dt).max(-40.0);

            let mut blocked = false;
            let next_x = Vec3::new(sheep.pos.x + sheep.vel.x * dt, sheep.pos.y, sheep.pos.z);
            if !Self::collides(next_x, world) {
                sheep.pos.x = next_x.x;
            } else {
                sheep.vel.x = 0.0;
                blocked = true;
            }
            let next_z = Vec3::new(sheep.pos.x, sheep.pos.y, sheep.pos.z + sheep.vel.z * dt);
            if !Self::collides(next_z, world) {
                sheep.pos.z = next_z.z;
            } else {
                sheep.vel.z = 0.0;
                blocked = true;
            }
            if blocked {
                sheep.walking = false;
                sheep.wander_timer = sheep.wander_timer.min(1.0);
            }

            let next_y = Vec3::new(sheep.pos.x, sheep.pos.y + sheep.vel.y * dt, sheep.pos.z);
            if !Self::collides(next_y, world) {
                sheep.pos.y = next_y.y;
                sheep.on_ground = false;
            } else {
                if sheep.vel.y < 0.0 && sheep.pos.y > next_y.y {
                    sheep.pos.y = next_y.y.floor() + 1.0;
                    sheep.on_ground = true;
                }
                sheep.vel.y = 0.0;
            }

            let horiz = (sheep.vel.x * sheep.vel.x + sheep.vel.z * sheep.vel.z).sqrt();
            sheep.walk_phase += horiz * dt * 4.0;
        }
        self.rng_state = seed;

        if self.sheep.is_empty() {
            self.num_indices = 0;
            return;
        }

        let mut vertices = std::mem::take(&mut self.scratch_vertices);
        vertices.clear();
        for sheep in &self.sheep {
            let moving = ((sheep.vel.x * sheep.vel.x + sheep.vel.z * sheep.vel.z).sqrt()
                / SHEEP_WALK_SPEED)
                .clamp(0.0, 1.0);
            Self::append_sheep(
                &mut vertices,
                sheep.pos,
                sheep.yaw,
                sheep.walk_phase,
                moving,
                sheep.sheared,
            );
        }

        let max_verts = MAX_SHEEP_QUADS * 4;
        if vertices.len() > max_verts {
            vertices.truncate(max_verts);
        }
        self.num_indices = (vertices.len() / 4 * 6) as u32;
        if !vertices.is_empty() {
            queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        }
        self.scratch_vertices = vertices;
    }

    fn append_sheep(
        vertices: &mut Vec<Vertex>,
        pos: Vec3,
        yaw: f32,
        walk_phase: f32,
        moving: f32,
        sheared: bool,
    ) {
        let root = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw);
        let skin = TextureId::Sheep.layer();
        let wool = TextureId::SheepWool.layer();

        let uv = |x: f32, y: f32, w: f32, h: f32| -> [f32; 4] {
            let e = 0.04;
            [
                (x + e) / 64.0,
                (y + e) / 32.0,
                (x + w - e) / 64.0,
                (y + h - e) / 32.0,
            ]
        };

        // Тело: 8×16×6 пикселей, лежит вдоль Z.
        let body_uvs = [
            uv(34.0, 14.0, 8.0, 16.0), // верх
            uv(34.0, 14.0, 8.0, 16.0), // низ
            uv(34.0, 8.0, 8.0, 6.0),   // спина (+Z)
            uv(42.0, 8.0, 8.0, 6.0),   // грудь (-Z)
            uv(28.0, 14.0, 6.0, 16.0), // левый бок (+X)
            uv(42.0, 14.0, 6.0, 16.0), // правый бок (-X)
        ];
        let body_mat = root * Mat4::from_translation(Vec3::new(0.0, 0.95, 0.0));
        MeshBuilder::push_box(
            vertices,
            body_mat,
            Vec3::new(0.25, 0.20, 0.5),
            body_uvs,
            skin,
        );
        if !sheared {
            MeshBuilder::push_box(
                vertices,
                body_mat,
                Vec3::new(0.30, 0.25, 0.55),
                body_uvs,
                wool,
            );
        }

        // Голова: 6×6×6 пикселей, морда смотрит в -Z.
        let head_mat = root * Mat4::from_translation(Vec3::new(0.0, 1.02, -0.62));
        let head_uvs = [
            uv(8.0, 0.0, 6.0, 6.0),  // верх
            uv(14.0, 2.0, 6.0, 6.0), // низ
            uv(20.0, 8.0, 6.0, 6.0), // затылок (+Z)
            uv(8.0, 8.0, 6.0, 6.0),  // морда (-Z)
            uv(14.0, 8.0, 6.0, 6.0), // левая щека (+X)
            uv(2.0, 8.0, 6.0, 6.0),  // правая щека (-X)
        ];
        MeshBuilder::push_box(vertices, head_mat, Vec3::splat(0.1875), head_uvs, skin);
        if !sheared {
            let head_wool_uvs = [
                uv(6.0, 0.0, 6.0, 6.0),
                uv(12.0, 0.0, 6.0, 6.0),
                uv(18.0, 6.0, 6.0, 6.0),
                uv(6.0, 6.0, 6.0, 6.0),
                uv(12.0, 6.0, 6.0, 6.0),
                uv(0.0, 6.0, 6.0, 6.0),
            ];
            MeshBuilder::push_box(vertices, head_mat, Vec3::splat(0.215), head_wool_uvs, wool);
        }

        // Четыре ноги: 4×12×4 пикселя, качаются при ходьбе.
        let leg_uvs = [
            uv(4.0, 16.0, 4.0, 4.0),
            uv(8.0, 16.0, 4.0, 4.0),
            uv(12.0, 20.0, 4.0, 12.0),
            uv(4.0, 20.0, 4.0, 12.0),
            uv(8.0, 20.0, 4.0, 12.0),
            uv(0.0, 20.0, 4.0, 12.0),
        ];
        let leg_wool_uvs = [
            uv(4.0, 16.0, 4.0, 4.0),
            uv(8.0, 16.0, 4.0, 4.0),
            uv(12.0, 20.0, 4.0, 6.0),
            uv(4.0, 20.0, 4.0, 6.0),
            uv(8.0, 20.0, 4.0, 6.0),
            uv(0.0, 20.0, 4.0, 6.0),
        ];
        let swing = walk_phase.sin() * 0.55 * moving;
        let legs = [
            (-0.19, -0.32, swing),
            (0.19, -0.32, -swing),
            (-0.19, 0.32, -swing),
            (0.19, 0.32, swing),
        ];
        for (lx, lz, angle) in legs {
            let leg_mat = root
                * Mat4::from_translation(Vec3::new(lx, 0.75, lz))
                * Mat4::from_rotation_x(angle);
            let center = leg_mat * Mat4::from_translation(Vec3::new(0.0, -0.375, 0.0));
            MeshBuilder::push_box(
                vertices,
                center,
                Vec3::new(0.125, 0.375, 0.125),
                leg_uvs,
                skin,
            );
            if !sheared {
                let wool_mat = leg_mat * Mat4::from_translation(Vec3::new(0.0, -0.1875, 0.0));
                MeshBuilder::push_box(
                    vertices,
                    wool_mat,
                    Vec3::new(0.16, 0.1875, 0.16),
                    leg_wool_uvs,
                    wool,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_intersects_sheep_box() {
        let min = Vec3::new(-0.45, 0.0, -0.45);
        let max = Vec3::new(0.45, 1.35, 0.45);
        let hit = ray_aabb(Vec3::new(0.0, 0.7, -3.0), Vec3::Z, min, max);
        assert!(hit.is_some());
        assert!((hit.unwrap() - 2.55).abs() < 1e-4);
        assert!(ray_aabb(Vec3::new(2.0, 0.7, -3.0), Vec3::Z, min, max).is_none());
        assert_eq!(
            ray_aabb(Vec3::new(0.0, 0.7, 0.0), Vec3::Z, min, max),
            Some(0.0)
        );
    }
}
