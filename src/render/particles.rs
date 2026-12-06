use crate::{block::BlockType, cube::Vertex, world::World};
use glam::Vec3;
use wgpu::util::DeviceExt;

const MAX_PARTICLES: usize = 512;

struct BlockParticle {
    pos: Vec3,
    vel: Vec3,
    size: f32,
    age: f32,
    lifetime: f32,
    tex_layer: u32,
    uv_rect: [f32; 4],
}

pub struct ParticleSystem {
    particles: Vec<BlockParticle>,
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub num_indices: u32,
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
        }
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
            });
        }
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

            p.vel.y -= 16.0 * dt;
            p.vel.x *= (1.0 - 2.5 * dt).max(0.0);
            p.vel.z *= (1.0 - 2.5 * dt).max(0.0);

            let next_pos = p.pos + p.vel * dt;
            let foot_y = (next_pos.y - p.size * 0.5).floor() as i32;
            if p.vel.y < 0.0
                && world.is_solid(next_pos.x.floor() as i32, foot_y, next_pos.z.floor() as i32)
            {
                p.pos.y = (foot_y + 1) as f32 + p.size * 0.5;
                p.vel.y = -p.vel.y * 0.25;
                p.vel.x *= 0.6;
                p.vel.z *= 0.6;
            } else {
                p.pos = next_pos;
            }

            i += 1;
        }

        let mut vertices = Vec::with_capacity(self.particles.len() * 24);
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
                    });
                }
            }
        }

        self.num_indices = (self.particles.len() * 36) as u32;
        if !vertices.is_empty() {
            queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        }
    }
}