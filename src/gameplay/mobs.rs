use crate::{
    assets::TextureId, block::BlockType, cube::Vertex, mesh_builder::MeshBuilder, world::World,
};
use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt;

const MAX_MOBS: usize = if cfg!(target_os = "android") { 32 } else { 64 };
/// Один моб — до 8–12 коробок по 6 граней (4 вершины на грань).
const MAX_MOB_QUADS: usize = MAX_MOBS * 96;
/// Сколько мобов стараемся держать рядом с игроком.
const NEARBY_MOBS_TARGET: usize = 16;
/// Скорость прыжка: хватает, чтобы запрыгнуть на 1 блок.
const JUMP_SPEED: f32 = 6.8;

/// Виды мобов.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MobKind {
    Sheep,
    Cow,
    Chicken,
}

impl MobKind {
    pub const ALL: [Self; 3] = [Self::Sheep, Self::Cow, Self::Chicken];

    /// Моб, который создаётся яйцом спавна.
    pub const fn from_spawn_egg(block: BlockType) -> Option<Self> {
        match block {
            BlockType::SheepSpawnEgg => Some(Self::Sheep),
            BlockType::CowSpawnEgg => Some(Self::Cow),
            BlockType::ChickenSpawnEgg => Some(Self::Chicken),
            _ => None,
        }
    }

    #[inline]
    const fn half_width(self) -> f32 {
        match self {
            Self::Sheep => 0.45,
            Self::Cow => 0.45,
            Self::Chicken => 0.2,
        }
    }

    #[inline]
    const fn height(self) -> f32 {
        match self {
            Self::Sheep => 1.35,
            Self::Cow => 1.4,
            Self::Chicken => 0.9,
        }
    }

    #[inline]
    const fn walk_speed(self) -> f32 {
        match self {
            Self::Sheep => 1.1,
            Self::Cow => 1.0,
            Self::Chicken => 1.25,
        }
    }
}

struct Mob {
    kind: MobKind,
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
    anim_time: f32,
}

/// Стадо мобов: простая физика, блуждание, стрижка овец и спавн яйцами.
pub struct MobSystem {
    mobs: Vec<Mob>,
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
            size: (MAX_MOB_QUADS * 4 * std::mem::size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut indices = Vec::with_capacity(MAX_MOB_QUADS * 6);
        for quad_idx in 0..MAX_MOB_QUADS as u32 {
            let base = quad_idx * 4;
            indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
        }
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Mobs Index Buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            mobs: Vec::with_capacity(MAX_MOBS),
            vertex_buffer,
            index_buffer,
            num_indices: 0,
            scratch_vertices: Vec::with_capacity(MAX_MOBS * 48),
            spawn_timer: 1.0,
            rng_state: 0x9E37_79B9,
        }
    }

    /// Заселяет окрестности спавна овцами, коровами и курицами на траве.
    pub fn spawn_initial(&mut self, world: &World, center: Vec3) {
        let plans = [
            (MobKind::Sheep, 4),
            (MobKind::Cow, 3),
            (MobKind::Chicken, 3),
        ];
        for (kind, count) in plans {
            let mut placed = 0;
            for _ in 0..40 {
                if placed >= count {
                    break;
                }
                let seed = next_rand(&mut self.rng_state);
                if let Some(pos) = Self::find_spawn_pos(world, center, seed) {
                    let yaw = (seed % 628) as f32 / 100.0;
                    self.push_mob(kind, pos, yaw);
                    placed += 1;
                }
            }
        }
    }

    fn push_mob(&mut self, kind: MobKind, pos: Vec3, yaw: f32) -> usize {
        if self.mobs.len() >= MAX_MOBS {
            self.mobs.remove(0);
        }
        self.mobs.push(Mob {
            kind,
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
            anim_time: yaw,
        });
        self.mobs.len() - 1
    }

    /// Создаёт моба в заданной точке (например, яйцом спавна).
    pub fn spawn_at(&mut self, kind: MobKind, pos: Vec3, yaw: f32) -> usize {
        self.push_mob(kind, pos, yaw)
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

    fn collides(kind: MobKind, pos: Vec3, world: &World) -> bool {
        let eps = 0.001;
        let hw = kind.half_width();
        let h = kind.height();
        let min_x = (pos.x - hw + eps).floor() as i32;
        let max_x = (pos.x + hw - eps).floor() as i32;
        let min_y = (pos.y + eps).floor() as i32;
        let max_y = (pos.y + h - eps).floor() as i32;
        let min_z = (pos.z - hw + eps).floor() as i32;
        let max_z = (pos.z + hw - eps).floor() as i32;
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

    /// Ближайший моб под прицелом луча: индекс и расстояние до него.
    pub fn ray_hit(&self, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<(usize, f32)> {
        let dir = dir.normalize_or_zero();
        if dir == Vec3::ZERO {
            return None;
        }
        let mut best = None;
        let mut best_t = max_dist;
        for (i, mob) in self.mobs.iter().enumerate() {
            let hw = mob.kind.half_width();
            let h = mob.kind.height();
            let min = mob.pos - Vec3::new(hw, 0.0, hw);
            let max = mob.pos + Vec3::new(hw, h, hw);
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
        let mob = self.mobs.get_mut(index)?;
        if mob.kind != MobKind::Sheep || mob.sheared {
            return None;
        }
        mob.sheared = true;
        mob.wool_timer = 60.0;
        Some(mob.pos)
    }

    pub fn update(&mut self, queue: &wgpu::Queue, dt: f32, world: &World, player_pos: Vec3) {
        let mut seed = self.rng_state;

        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            self.spawn_timer = 2.5;
            self.mobs.retain(|mob| mob.pos.distance(player_pos) < 128.0);
            if self.mobs.len() < NEARBY_MOBS_TARGET {
                let s = next_rand(&mut seed);
                let kind = MobKind::ALL[(s % MobKind::ALL.len() as u32) as usize];
                if let Some(pos) = Self::find_spawn_pos(world, player_pos, s) {
                    let yaw = (s % 628) as f32 / 100.0;
                    self.push_mob(kind, pos, yaw);
                }
            }
        }

        for mob in &mut self.mobs {
            if mob.sheared {
                mob.wool_timer -= dt;
                if mob.wool_timer <= 0.0 {
                    mob.sheared = false;
                }
            }

            mob.wander_timer -= dt;
            if mob.wander_timer <= 0.0 {
                mob.wander_timer = 1.5 + rand_f32(&mut seed) * 3.5;
                mob.walking = rand_f32(&mut seed) < 0.65;
                if mob.walking {
                    mob.target_yaw = rand_f32(&mut seed) * std::f32::consts::TAU;
                }
            }

            let mut dyaw = mob.target_yaw - mob.yaw;
            while dyaw > std::f32::consts::PI {
                dyaw -= std::f32::consts::TAU;
            }
            while dyaw < -std::f32::consts::PI {
                dyaw += std::f32::consts::TAU;
            }
            mob.yaw += dyaw * (6.0 * dt).min(1.0);

            let dir = Vec3::new(-mob.yaw.sin(), 0.0, -mob.yaw.cos());
            let speed = mob.kind.walk_speed();
            let wish = if mob.walking { dir * speed } else { Vec3::ZERO };
            let blend = (6.0 * dt).min(1.0);
            mob.vel.x += (wish.x - mob.vel.x) * blend;
            mob.vel.z += (wish.z - mob.vel.z) * blend;

            mob.vel.y = (mob.vel.y - 18.0 * dt).max(-40.0);

            let mut blocked = false;
            let next_x = Vec3::new(mob.pos.x + mob.vel.x * dt, mob.pos.y, mob.pos.z);
            if !Self::collides(mob.kind, next_x, world) {
                mob.pos.x = next_x.x;
            } else {
                mob.vel.x = 0.0;
                blocked = true;
            }
            let next_z = Vec3::new(mob.pos.x, mob.pos.y, mob.pos.z + mob.vel.z * dt);
            if !Self::collides(mob.kind, next_z, world) {
                mob.pos.z = next_z.z;
            } else {
                mob.vel.z = 0.0;
                blocked = true;
            }
            if blocked {
                // Если на земле — пробуем запрыгнуть на препятствие.
                if mob.on_ground {
                    mob.vel.y = JUMP_SPEED;
                    mob.on_ground = false;
                } else if mob.vel.y <= 0.0 {
                    mob.walking = false;
                    mob.wander_timer = mob.wander_timer.min(1.0);
                }
            }

            let next_y = Vec3::new(mob.pos.x, mob.pos.y + mob.vel.y * dt, mob.pos.z);
            if !Self::collides(mob.kind, next_y, world) {
                mob.pos.y = next_y.y;
                mob.on_ground = false;
            } else {
                if mob.vel.y < 0.0 && mob.pos.y > next_y.y {
                    mob.pos.y = next_y.y.floor() + 1.0;
                    mob.on_ground = true;
                }
                mob.vel.y = 0.0;
            }

            let horiz = (mob.vel.x * mob.vel.x + mob.vel.z * mob.vel.z).sqrt();
            mob.walk_phase += horiz * dt * 4.0;
            mob.anim_time += dt;
        }
        self.rng_state = seed;

        if self.mobs.is_empty() {
            self.num_indices = 0;
            return;
        }

        let mut vertices = std::mem::take(&mut self.scratch_vertices);
        vertices.clear();
        for mob in &self.mobs {
            let moving = ((mob.vel.x * mob.vel.x + mob.vel.z * mob.vel.z).sqrt()
                / mob.kind.walk_speed())
            .clamp(0.0, 1.0);
            match mob.kind {
                MobKind::Sheep => Self::append_sheep(
                    &mut vertices,
                    mob.pos,
                    mob.yaw,
                    mob.walk_phase,
                    moving,
                    mob.sheared,
                ),
                MobKind::Cow => {
                    Self::append_cow(&mut vertices, mob.pos, mob.yaw, mob.walk_phase, moving)
                }
                MobKind::Chicken => Self::append_chicken(
                    &mut vertices,
                    mob.pos,
                    mob.yaw,
                    mob.walk_phase,
                    moving,
                    mob.anim_time,
                    mob.on_ground,
                ),
            }
        }

        let max_verts = MAX_MOB_QUADS * 4;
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

        // Тело: 8×16×6 пикселей в текстуре (uv 28,8), лежит вдоль Z.
        // UV-раскладка стандартная: верх/низ 8×6, грани 6×16 и 8×16.
        let body_uvs = [
            uv(34.0, 8.0, 8.0, 6.0),   // верх (+Y)
            uv(42.0, 8.0, 8.0, 6.0),   // низ (-Y)
            uv(48.0, 14.0, 8.0, 16.0), // перед (+Z)
            uv(34.0, 14.0, 8.0, 16.0), // зад (-Z)
            uv(42.0, 14.0, 6.0, 16.0), // право (+X)
            uv(28.0, 14.0, 6.0, 16.0), // лево (-X)
        ];
        let body_mat = root * Mat4::from_translation(Vec3::new(0.0, 0.95, 0.0));
        MeshBuilder::push_box(
            vertices,
            body_mat,
            Vec3::new(0.25, 0.1875, 0.5),
            body_uvs,
            skin,
        );
        if !sheared {
            MeshBuilder::push_box(
                vertices,
                body_mat,
                Vec3::new(0.30, 0.24, 0.55),
                body_uvs,
                wool,
            );
        }

        // Голова: у кожи коробка 6×6×8 (uv 0,0), морда смотрит в -Z.
        let head_mat = root * Mat4::from_translation(Vec3::new(0.0, 1.02, -0.62));
        let head_uvs = [
            uv(8.0, 0.0, 6.0, 8.0),  // верх (+Y)
            uv(14.0, 0.0, 6.0, 8.0), // низ (-Y)
            uv(22.0, 8.0, 6.0, 6.0), // затылок (+Z)
            uv(8.0, 8.0, 6.0, 6.0),  // морда (-Z)
            uv(14.0, 8.0, 8.0, 6.0), // левая щека (+X)
            uv(0.0, 8.0, 8.0, 6.0),  // правая щека (-X)
        ];
        MeshBuilder::push_box(
            vertices,
            head_mat,
            Vec3::new(0.1875, 0.1875, 0.25),
            head_uvs,
            skin,
        );
        if !sheared {
            // Шерстяной колпак 6×6×6 чуть сзади, чтобы морда оставалась видна.
            let head_wool_uvs = [
                uv(6.0, 0.0, 6.0, 6.0),
                uv(12.0, 0.0, 6.0, 6.0),
                uv(18.0, 6.0, 6.0, 6.0),
                uv(6.0, 6.0, 6.0, 6.0),
                uv(12.0, 6.0, 6.0, 6.0),
                uv(0.0, 6.0, 6.0, 6.0),
            ];
            let wool_mat = root * Mat4::from_translation(Vec3::new(0.0, 1.02, -0.56));
            MeshBuilder::push_box(vertices, wool_mat, Vec3::splat(0.215), head_wool_uvs, wool);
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

    fn append_cow(vertices: &mut Vec<Vertex>, pos: Vec3, yaw: f32, walk_phase: f32, moving: f32) {
        let root = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw);
        let layer = TextureId::Cow.layer();

        let uv = |x: f32, y: f32, w: f32, h: f32| -> [f32; 4] {
            let e = 0.04;
            [
                (x + e) / 64.0,
                (y + e) / 64.0,
                (x + w - e) / 64.0,
                (y + h - e) / 64.0,
            ]
        };

        // Тело: 12×18×10 пикселей в текстуре (uv 18,4), лежит вдоль Z.
        let body_uvs = [
            uv(28.0, 4.0, 12.0, 10.0),  // верх (+Y)
            uv(40.0, 4.0, 12.0, 10.0),  // низ (-Y)
            uv(50.0, 14.0, 12.0, 18.0), // перед (+Z)
            uv(28.0, 14.0, 12.0, 18.0), // зад (-Z)
            uv(40.0, 14.0, 10.0, 18.0), // право (+X)
            uv(18.0, 14.0, 10.0, 18.0), // лево (-X)
        ];
        let body_mat = root * Mat4::from_translation(Vec3::new(0.0, 1.0, 0.0));
        MeshBuilder::push_box(
            vertices,
            body_mat,
            Vec3::new(0.375, 0.3125, 0.5625),
            body_uvs,
            layer,
        );

        // Голова: 8×8×6 пикселей (uv 0,0), морда смотрит в -Z.
        let head_uvs = [
            uv(6.0, 0.0, 8.0, 6.0),  // верх (+Y)
            uv(14.0, 0.0, 8.0, 6.0), // низ (-Y)
            uv(20.0, 6.0, 8.0, 8.0), // затылок (+Z)
            uv(6.0, 6.0, 8.0, 8.0),  // морда (-Z)
            uv(14.0, 6.0, 6.0, 8.0), // левая щека (+X)
            uv(0.0, 6.0, 6.0, 8.0),  // правая щека (-X)
        ];
        let head_mat = root * Mat4::from_translation(Vec3::new(0.0, 1.05, -0.72));
        MeshBuilder::push_box(
            vertices,
            head_mat,
            Vec3::new(0.25, 0.25, 0.1875),
            head_uvs,
            layer,
        );

        // Четыре ноги: 4×12×4 пикселя (uv 0,16).
        let leg_uvs = [
            uv(4.0, 16.0, 4.0, 4.0),
            uv(8.0, 16.0, 4.0, 4.0),
            uv(12.0, 20.0, 4.0, 12.0),
            uv(4.0, 20.0, 4.0, 12.0),
            uv(8.0, 20.0, 4.0, 12.0),
            uv(0.0, 20.0, 4.0, 12.0),
        ];
        let swing = walk_phase.sin() * 0.5 * moving;
        let legs = [
            (-0.25, -0.38, swing),
            (0.25, -0.38, -swing),
            (-0.25, 0.38, -swing),
            (0.25, 0.38, swing),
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
                layer,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn append_chicken(
        vertices: &mut Vec<Vertex>,
        pos: Vec3,
        yaw: f32,
        walk_phase: f32,
        moving: f32,
        anim_time: f32,
        on_ground: bool,
    ) {
        let root = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw);
        let layer = TextureId::Chicken.layer();

        let uv = |x: f32, y: f32, w: f32, h: f32| -> [f32; 4] {
            let e = 0.04;
            [
                (x + e) / 64.0,
                (y + e) / 32.0,
                (x + w - e) / 64.0,
                (y + h - e) / 32.0,
            ]
        };

        // Тело: 6×8×6 пикселей (uv 0,9).
        let body_uvs = [
            uv(6.0, 9.0, 6.0, 6.0),   // верх (+Y)
            uv(12.0, 9.0, 6.0, 6.0),  // низ (-Y)
            uv(18.0, 15.0, 6.0, 8.0), // перед (+Z)
            uv(6.0, 15.0, 6.0, 8.0),  // зад (-Z)
            uv(12.0, 15.0, 6.0, 8.0), // право (+X)
            uv(0.0, 15.0, 6.0, 8.0),  // лево (-X)
        ];
        let body_mat = root * Mat4::from_translation(Vec3::new(0.0, 0.5, 0.0));
        MeshBuilder::push_box(
            vertices,
            body_mat,
            Vec3::new(0.1875, 0.25, 0.1875),
            body_uvs,
            layer,
        );

        // Голова: 4×6×3 пикселя (uv 0,0), морда смотрит в -Z.
        let head_uvs = [
            uv(3.0, 0.0, 4.0, 3.0),  // верх (+Y)
            uv(7.0, 0.0, 4.0, 3.0),  // низ (-Y)
            uv(10.0, 3.0, 4.0, 6.0), // затылок (+Z)
            uv(3.0, 3.0, 4.0, 6.0),  // морда (-Z)
            uv(7.0, 3.0, 3.0, 6.0),  // левая щека (+X)
            uv(0.0, 3.0, 3.0, 6.0),  // правая щека (-X)
        ];
        let head_mat = root * Mat4::from_translation(Vec3::new(0.0, 0.75, -0.28125));
        MeshBuilder::push_box(
            vertices,
            head_mat,
            Vec3::new(0.125, 0.1875, 0.09375),
            head_uvs,
            layer,
        );

        // Клюв: 4×2×2 пикселя (uv 14,0).
        let beak_uvs = [
            uv(16.0, 0.0, 4.0, 2.0),
            uv(20.0, 0.0, 4.0, 2.0),
            uv(22.0, 2.0, 4.0, 2.0),
            uv(16.0, 2.0, 4.0, 2.0),
            uv(20.0, 2.0, 2.0, 2.0),
            uv(14.0, 2.0, 2.0, 2.0),
        ];
        let beak_mat = root * Mat4::from_translation(Vec3::new(0.0, 0.75, -0.4375));
        MeshBuilder::push_box(
            vertices,
            beak_mat,
            Vec3::new(0.125, 0.0625, 0.0625),
            beak_uvs,
            layer,
        );

        // Сережка под клювом: 2×2×2 пикселя (uv 14,4).
        let wattle_uvs = [
            uv(16.0, 4.0, 2.0, 2.0),
            uv(18.0, 4.0, 2.0, 2.0),
            uv(20.0, 6.0, 2.0, 2.0),
            uv(16.0, 6.0, 2.0, 2.0),
            uv(18.0, 6.0, 2.0, 2.0),
            uv(14.0, 6.0, 2.0, 2.0),
        ];
        let wattle_mat = root * Mat4::from_translation(Vec3::new(0.0, 0.625, -0.375));
        MeshBuilder::push_box(vertices, wattle_mat, Vec3::splat(0.0625), wattle_uvs, layer);

        // Крылья: 1×4×6 пикселей (uv 24,13).
        let wing_uvs = [
            uv(30.0, 13.0, 1.0, 6.0),
            uv(31.0, 13.0, 1.0, 6.0),
            uv(36.0, 19.0, 1.0, 4.0),
            uv(30.0, 19.0, 1.0, 4.0),
            uv(31.0, 19.0, 6.0, 4.0),
            uv(24.0, 19.0, 6.0, 4.0),
        ];
        // Крылья поднимаются: медленно в покое, часто в прыжке и полёте.
        let lift = if on_ground {
            0.14 + 0.34 * (0.5 + 0.5 * (anim_time * 2.5).sin())
        } else {
            0.30 + 0.80 * (0.5 + 0.5 * (anim_time * 18.0).sin())
        };
        for sx in [-1.0_f32, 1.0] {
            let pivot = root * Mat4::from_translation(Vec3::new(sx * 0.1875, 0.6875, 0.0));
            let wing_mat = pivot
                * Mat4::from_rotation_z(sx * lift)
                * Mat4::from_translation(Vec3::new(sx * 0.03125, -0.125, 0.0));
            MeshBuilder::push_box(
                vertices,
                wing_mat,
                Vec3::new(0.03125, 0.125, 0.1875),
                wing_uvs,
                layer,
            );
        }

        // Ноги: 3×5×3 пикселя. В текстуре жёлтый цвет только полоской (uv 32,1).
        let leg_uv = uv(32.0, 1.0, 2.0, 2.0);
        let leg_uvs = [leg_uv; 6];
        let swing = walk_phase.sin() * 0.6 * moving;
        let legs = [(-0.08, 0.0, swing), (0.08, 0.0, -swing)];
        for (lx, lz, angle) in legs {
            let leg_mat = root
                * Mat4::from_translation(Vec3::new(lx, 0.3125, lz))
                * Mat4::from_rotation_x(angle);
            let center = leg_mat * Mat4::from_translation(Vec3::new(0.0, -0.15625, 0.0));
            MeshBuilder::push_box(
                vertices,
                center,
                Vec3::new(0.09375, 0.15625, 0.09375),
                leg_uvs,
                layer,
            );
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

    #[test]
    fn spawn_eggs_map_to_mob_kinds() {
        assert_eq!(
            MobKind::from_spawn_egg(BlockType::SheepSpawnEgg),
            Some(MobKind::Sheep)
        );
        assert_eq!(
            MobKind::from_spawn_egg(BlockType::CowSpawnEgg),
            Some(MobKind::Cow)
        );
        assert_eq!(
            MobKind::from_spawn_egg(BlockType::ChickenSpawnEgg),
            Some(MobKind::Chicken)
        );
        assert_eq!(MobKind::from_spawn_egg(BlockType::Shears), None);
    }
}
