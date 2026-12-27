use crate::{assets::TextureId, block::BlockType, cube::Vertex, world::World};
use glam::Vec3;
use wgpu::util::DeviceExt;

/// На Android меньше частиц: вдвое меньше вершин пишется в буфер и
/// обрабатывается на CPU/GPU каждый кадр.
const MAX_PARTICLES: usize = if cfg!(target_os = "android") {
    256
} else {
    512
};

struct BlockParticle {
    pos: Vec3,
    vel: Vec3,
    size: f32,
    age: f32,
    lifetime: f32,
    tex_layer: u32,
    uv_rect: [f32; 4],
    /// Искра/уголёк: не подчиняется гравитации и не сталкивается с блоками.
    glow: bool,
}

pub struct ParticleSystem {
    particles: Vec<BlockParticle>,
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub num_indices: u32,
    /// Переиспользуемый буфер вершин кадра (без аллокаций в `update`).
    scratch_vertices: Vec<Vertex>,
}

impl ParticleSystem {
    pub fn new(device: &wgpu::Device) -> Self {
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Particles Vertex Buffer"),
            size: (MAX_PARTICLES * 24 * std::mem::size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut indices = Vec::with_capacity(MAX_PARTICLES * 36);
        for p_idx in 0..MAX_PARTICLES as u32 {
            for face_idx in 0..6u32 {
                let base = p_idx * 24 + face_idx * 4;
                indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
            }
        }

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Particles Index Buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            particles: Vec::with_capacity(MAX_PARTICLES),
            vertex_buffer,
            index_buffer,
            num_indices: 0,
            scratch_vertices: Vec::with_capacity(MAX_PARTICLES * 24),
        }
    }

    fn collides_aabb(pos: Vec3, half: f32, world: &World) -> bool {
        let eps = 0.0005;
        let min_x = (pos.x - half + eps).floor() as i32;
        let max_x = (pos.x + half - eps).floor() as i32;
        let min_y = (pos.y - half + eps).floor() as i32;
        let max_y = (pos.y + half - eps).floor() as i32;
        let min_z = (pos.z - half + eps).floor() as i32;
        let max_z = (pos.z + half - eps).floor() as i32;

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

    #[inline]
    fn next_rand(state: &mut u32) -> f32 {
        *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        ((*state >> 8) & 0xFFFF) as f32 / 65535.0
    }

    /// Вырезает случайный микро-фрагмент (2x2 пикселя) из реальной текстуры блока
    fn sample_particle_uv(block: BlockType, state: &mut u32) -> (u32, [f32; 4]) {
        let face_idx = (Self::next_rand(state) * 6.0) as usize;
        let (layer, base_rect) = block.face_texture(face_idx.min(5));

        let span_u = base_rect[2] - base_rect[0];
        let span_v = base_rect[3] - base_rect[1];
        let patch_w = span_u * 0.16;
        let patch_h = span_v * 0.16;

        let u0 = base_rect[0] + Self::next_rand(state) * (span_u - patch_w);
        let v0 = base_rect[1] + Self::next_rand(state) * (span_v - patch_h);
        (layer, [u0, v0, u0 + patch_w, v0 + patch_h])
    }

    /// Спавн облака осколков при полном разрушении блока
    pub fn spawn_break(&mut self, block: BlockType, block_coord: [i32; 3], seed: u32) {
        if block == BlockType::Air {
            return;
        }
        let mut rng = seed
            ^ (block_coord[0] as u32).wrapping_mul(73856093)
            ^ (block_coord[1] as u32).wrapping_mul(19349663)
            ^ (block_coord[2] as u32).wrapping_mul(83492791);

        let base = Vec3::new(
            block_coord[0] as f32,
            block_coord[1] as f32,
            block_coord[2] as f32,
        );

        for _ in 0..24 {
            if self.particles.len() >= MAX_PARTICLES {
                self.particles.swap_remove(0);
            }
            let ox = 0.12 + Self::next_rand(&mut rng) * 0.76;
            let oy = 0.12 + Self::next_rand(&mut rng) * 0.76;
            let oz = 0.12 + Self::next_rand(&mut rng) * 0.76;

            let vx = (ox - 0.5) * 4.2 + (Self::next_rand(&mut rng) - 0.5) * 1.6;
            let vy = 1.6 + Self::next_rand(&mut rng) * 2.8;
            let vz = (oz - 0.5) * 4.2 + (Self::next_rand(&mut rng) - 0.5) * 1.6;

            let (tex_layer, uv_rect) = Self::sample_particle_uv(block, &mut rng);

            self.particles.push(BlockParticle {
                pos: base + Vec3::new(ox, oy, oz),
                vel: Vec3::new(vx, vy, vz),
                size: 0.055 + Self::next_rand(&mut rng) * 0.045,
                age: 0.0,
                lifetime: 0.45 + Self::next_rand(&mut rng) * 0.35,
                tex_layer,
                uv_rect,
                glow: false,
            });
        }
    }

    /// Мелкие крошки во время ударов по блоку при копании
    pub fn spawn_dig_chip(
        &mut self,
        block: BlockType,
        block_coord: [i32; 3],
        normal: [i32; 3],
        seed: u32,
    ) {
        if block == BlockType::Air {
            return;
        }
        let mut rng = seed.wrapping_mul(2654435761);
        let center = Vec3::new(
            block_coord[0] as f32 + 0.5 + normal[0] as f32 * 0.52,
            block_coord[1] as f32 + 0.5 + normal[1] as f32 * 0.52,
            block_coord[2] as f32 + 0.5 + normal[2] as f32 * 0.52,
        );

        for _ in 0..2 {
            if self.particles.len() >= MAX_PARTICLES {
                self.particles.swap_remove(0);
            }
            let spread = Vec3::new(
                (Self::next_rand(&mut rng) - 0.5) * 0.55,
                (Self::next_rand(&mut rng) - 0.5) * 0.55,
                (Self::next_rand(&mut rng) - 0.5) * 0.55,
            );
            let vel = Vec3::new(
                normal[0] as f32 * 1.8 + (Self::next_rand(&mut rng) - 0.5) * 2.2,
                1.4 + Self::next_rand(&mut rng) * 1.6,
                normal[2] as f32 * 1.8 + (Self::next_rand(&mut rng) - 0.5) * 2.2,
            );
            let (tex_layer, uv_rect) = Self::sample_particle_uv(block, &mut rng);

            self.particles.push(BlockParticle {
                pos: center + spread,
                vel,
                size: 0.04 + Self::next_rand(&mut rng) * 0.03,
                age: 0.0,
                lifetime: 0.30 + Self::next_rand(&mut rng) * 0.25,
                tex_layer,
                uv_rect,
                glow: false,
            });
        }
    }

    /// Искра, поднимающаяся над факелом. Не сталкивается с миром и не падает —
    /// это светящийся уголёк, а не осколок блока.
    pub fn spawn_torch_glow(&mut self, block_coord: [i32; 3], seed: u32) {
        if self.particles.len() >= MAX_PARTICLES {
            self.particles.swap_remove(0);
        }
        let mut rng = seed | 1;
        let ox = (Self::next_rand(&mut rng) - 0.5) * 0.16;
        let oz = (Self::next_rand(&mut rng) - 0.5) * 0.16;
        // Пламя факела — верхние 2/16 блока (спрайт занимает 10/16).
        let oy = 0.53 + Self::next_rand(&mut rng) * 0.10;

        self.particles.push(BlockParticle {
            pos: Vec3::new(
                block_coord[0] as f32 + 0.5 + ox,
                block_coord[1] as f32 + oy,
                block_coord[2] as f32 + 0.5 + oz,
            ),
            vel: Vec3::new(
                (Self::next_rand(&mut rng) - 0.5) * 0.16,
                0.22 + Self::next_rand(&mut rng) * 0.30,
                (Self::next_rand(&mut rng) - 0.5) * 0.16,
            ),
            size: 0.022 + Self::next_rand(&mut rng) * 0.026,
            age: 0.0,
            lifetime: 0.65 + Self::next_rand(&mut rng) * 0.75,
            tex_layer: TextureId::TorchFlame.layer(),
            uv_rect: [0.16, 0.16, 0.84, 0.84],
            glow: true,
        });
    }

    /// Крошки еды у рта во время поедания (как в Minecraft): 5 мелких
    /// частиц из текстуры еды летят немного вперёд и вниз.
    pub fn spawn_eat_crumbs(&mut self, block: BlockType, pos: Vec3, forward: Vec3, seed: u32) {
        if block == BlockType::Air {
            return;
        }
        let mut rng = seed | 1;
        let dir = forward.normalize_or_zero();
        for _ in 0..5 {
            if self.particles.len() >= MAX_PARTICLES {
                self.particles.swap_remove(0);
            }
            let (tex_layer, uv_rect) = Self::sample_particle_uv(block, &mut rng);
            let vel = Vec3::new(
                dir.x * 1.1 + (Self::next_rand(&mut rng) - 0.5) * 0.6,
                0.35 + Self::next_rand(&mut rng) * 0.7,
                dir.z * 1.1 + (Self::next_rand(&mut rng) - 0.5) * 0.6,
            );
            let off = Vec3::new(
                (Self::next_rand(&mut rng) - 0.5) * 0.12,
                (Self::next_rand(&mut rng) - 0.5) * 0.10,
                (Self::next_rand(&mut rng) - 0.5) * 0.12,
            );
            self.particles.push(BlockParticle {
                pos: pos + off,
                vel,
                size: 0.028 + Self::next_rand(&mut rng) * 0.022,
                age: 0.0,
                lifetime: 0.30 + Self::next_rand(&mut rng) * 0.25,
                tex_layer,
                uv_rect,
                glow: false,
            });
        }
    }

    /// Убирает все частицы (например, когда частицы выключены в настройках).
    pub fn clear(&mut self) {
        self.particles.clear();
        self.num_indices = 0;
    }

    pub fn update(&mut self, queue: &wgpu::Queue, dt: f32, world: &World) {
        if self.particles.is_empty() {
            self.num_indices = 0;
            return;
        }

        let mut i = 0;
        while i < self.particles.len() {
            let p = &mut self.particles[i];
            p.age += dt;
            if p.age >= p.lifetime {
                self.particles.swap_remove(i);
                continue;
            }

            let half = p.size * 0.5;
            if p.glow {
                // Уголёк плавно поднимается вверх и слегка покачивается.
                p.vel.y += 0.05 * dt;
                p.vel.x *= (1.0 - 1.2 * dt).max(0.0);
                p.vel.z *= (1.0 - 1.2 * dt).max(0.0);
                p.pos += p.vel * dt;
                i += 1;
                continue;
            }
            p.vel.y -= 16.0 * dt;
            p.vel.x *= (1.0 - 2.5 * dt).max(0.0);
            p.vel.z *= (1.0 - 2.5 * dt).max(0.0);

            // Ось X с учётом размера частицы
            let next_x = Vec3::new(p.pos.x + p.vel.x * dt, p.pos.y, p.pos.z);
            if !Self::collides_aabb(next_x, half, world) {
                p.pos.x = next_x.x;
            } else {
                p.vel.x = -p.vel.x * 0.3;
            }

            // Ось Z с учётом размера частицы
            let next_z = Vec3::new(p.pos.x, p.pos.y, p.pos.z + p.vel.z * dt);
            if !Self::collides_aabb(next_z, half, world) {
                p.pos.z = next_z.z;
            } else {
                p.vel.z = -p.vel.z * 0.3;
            }

            // Ось Y с учётом размера частицы
            let next_y = Vec3::new(p.pos.x, p.pos.y + p.vel.y * dt, p.pos.z);
            if !Self::collides_aabb(next_y, half, world) {
                p.pos.y = next_y.y;
            } else {
                if p.vel.y < 0.0 {
                    let floor_y = (next_y.y - half).floor() + 1.0;
                    p.pos.y = floor_y + half;
                    p.vel.y = -p.vel.y * 0.25;
                    p.vel.x *= 0.6;
                    p.vel.z *= 0.6;
                } else {
                    p.vel.y = 0.0;
                }
            }

            i += 1;
        }

        let mut vertices = std::mem::take(&mut self.scratch_vertices);
        vertices.clear();
        let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

        for p in &self.particles {
            let life_ratio = 1.0 - (p.age / p.lifetime).powi(2);
            let h = (p.size * 0.5 * life_ratio).max(0.005);
            let c = p.pos;

            let faces: [([Vec3; 4], u32); 6] = [
                (
                    [
                        c + Vec3::new(-h, h, -h),
                        c + Vec3::new(-h, h, h),
                        c + Vec3::new(h, h, h),
                        c + Vec3::new(h, h, -h),
                    ],
                    0,
                ),
                (
                    [
                        c + Vec3::new(-h, -h, h),
                        c + Vec3::new(-h, -h, -h),
                        c + Vec3::new(h, -h, -h),
                        c + Vec3::new(h, -h, h),
                    ],
                    1,
                ),
                (
                    [
                        c + Vec3::new(-h, -h, h),
                        c + Vec3::new(h, -h, h),
                        c + Vec3::new(h, h, h),
                        c + Vec3::new(-h, h, h),
                    ],
                    2,
                ),
                (
                    [
                        c + Vec3::new(h, -h, -h),
                        c + Vec3::new(-h, -h, -h),
                        c + Vec3::new(-h, h, -h),
                        c + Vec3::new(h, h, -h),
                    ],
                    3,
                ),
                (
                    [
                        c + Vec3::new(h, -h, h),
                        c + Vec3::new(h, -h, -h),
                        c + Vec3::new(h, h, -h),
                        c + Vec3::new(h, h, h),
                    ],
                    4,
                ),
                (
                    [
                        c + Vec3::new(-h, -h, -h),
                        c + Vec3::new(-h, -h, h),
                        c + Vec3::new(-h, h, h),
                        c + Vec3::new(-h, h, -h),
                    ],
                    5,
                ),
            ];

            for (corners, face_id) in &faces {
                for k in 0..4 {
                    vertices.push(Vertex {
                        position: corners[k].to_array(),
                        tex_coords: uvs[k],
                        face_id: *face_id,
                        tex_layer: p.tex_layer,
                        uv_rect: p.uv_rect,
                        tint: [1.0, 1.0, 1.0, 1.0],
                    });
                }
            }
        }

        self.num_indices = (self.particles.len() * 36) as u32;
        if !vertices.is_empty() {
            queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        }
        self.scratch_vertices = vertices;
    }
}
