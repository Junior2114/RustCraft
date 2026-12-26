use crate::{
    assets::Assets, block::BlockType, cube::Vertex, items::Hotbar, mesh_builder::MeshBuilder,
    world::World,
};
use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt;

/// На Android меньше одновременно живых предметов и вершин в буфере.
const MAX_DROPPED_ITEMS: usize = if cfg!(target_os = "android") {
    128
} else {
    256
};
const MAX_DROPPED_QUADS: usize = MAX_DROPPED_ITEMS * 64;
const ITEM_HALF_EXTENT: f32 = 0.13;

/// Грани куба брошенного предмета: 4 угла в мировом пространстве.
type CubeFace = ([f32; 3], [f32; 3], [f32; 3], [f32; 3]);

struct DroppedItem {
    block: BlockType,
    durability: u16,
    pos: Vec3,
    vel: Vec3,
    age: f32,
    pickup_delay: f32,
}

pub struct DroppedItemSystem {
    items: Vec<DroppedItem>,
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub num_indices: u32,
    /// Переиспользуемый буфер вершин кадра (без аллокаций в `update`).
    scratch_vertices: Vec<Vertex>,
}

impl DroppedItemSystem {
    pub fn new(device: &wgpu::Device) -> Self {
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Dropped Items Vertex Buffer"),
            size: (MAX_DROPPED_QUADS * 4 * std::mem::size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut indices = Vec::with_capacity(MAX_DROPPED_QUADS * 6);
        for quad_idx in 0..MAX_DROPPED_QUADS as u32 {
            let base = quad_idx * 4;
            indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
        }

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Dropped Items Index Buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            items: Vec::with_capacity(64),
            vertex_buffer,
            index_buffer,
            num_indices: 0,
            scratch_vertices: Vec::with_capacity(64 * 48),
        }
    }

    fn collides_aabb(pos: Vec3, half: f32, world: &World) -> bool {
        let eps = 0.001;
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

    pub fn spawn(&mut self, block: BlockType, block_coord: [i32; 3], seed: u32) {
        self.spawn_with_delay(block, block_coord, seed, 0.35);
    }

    /// Спавн выпавшего предмета с настраиваемой задержкой подбора: например,
    /// упавшее с листвы яблоко успевает эффектно вылететь и его видно игроку.
    pub fn spawn_with_delay(
        &mut self,
        block: BlockType,
        block_coord: [i32; 3],
        seed: u32,
        pickup_delay: f32,
    ) {
        if self.items.len() >= MAX_DROPPED_ITEMS {
            self.items.remove(0);
        }

        let h1 = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let h2 = h1.wrapping_mul(1664525).wrapping_add(1013904223);
        let rx = ((h1 & 0xFFFF) as f32 / 65535.0 - 0.5) * 2.4;
        let rz = ((h2 & 0xFFFF) as f32 / 65535.0 - 0.5) * 2.4;

        self.items.push(DroppedItem {
            block,
            durability: block.max_durability().unwrap_or(0),
            pos: Vec3::new(
                block_coord[0] as f32 + 0.5,
                block_coord[1] as f32 + 0.45,
                block_coord[2] as f32 + 0.5,
            ),
            vel: Vec3::new(rx, 3.6, rz),
            age: 0.0,
            pickup_delay,
        });
    }

    pub fn spawn_thrown(&mut self, block: BlockType, durability: u16, origin: Vec3, dir: Vec3) {
        if block == BlockType::Air {
            return;
        }
        if self.items.len() >= MAX_DROPPED_ITEMS {
            self.items.remove(0);
        }

        let throw_dir = dir.normalize_or_zero();
        self.items.push(DroppedItem {
            block,
            durability,
            pos: origin + throw_dir * 0.45,
            vel: throw_dir * 6.2 + Vec3::new(0.0, 2.1, 0.0),
            age: 0.0,
            pickup_delay: 0.85,
        });
    }

    pub fn update(
        &mut self,
        queue: &wgpu::Queue,
        assets: &Assets,
        dt: f32,
        world: &World,
        player_center: Vec3,
        hotbar: &mut Hotbar,
    ) {
        let mut i = 0;
        while i < self.items.len() {
            let item = &mut self.items[i];
            item.age += dt;
            if item.pickup_delay > 0.0 {
                item.pickup_delay = (item.pickup_delay - dt).max(0.0);
            }

            if item.age >= 300.0 {
                self.items.swap_remove(i);
                continue;
            }

            let item_block = world.get_block(
                item.pos.x.floor() as i32,
                item.pos.y.floor() as i32,
                item.pos.z.floor() as i32,
            );
            let in_water = item_block.is_water();
            if in_water {
                // Предметы в воде всплывают, тормозятся и плывут по течению.
                item.vel.y += (0.8 - item.vel.y) * (4.0 * dt).min(1.0);
                let current = world.water_current_at(item.pos);
                if current != Vec3::ZERO {
                    item.vel += current * 4.0 * dt;
                }
                let drag = (1.0 - 4.5 * dt).max(0.0);
                item.vel.x *= drag;
                item.vel.z *= drag;
            } else {
                item.vel.y -= 18.0 * dt;
                item.vel.x *= (1.0 - 3.5 * dt).max(0.0);
                item.vel.z *= (1.0 - 3.5 * dt).max(0.0);
            }

            // Ось X с учётом полуширины хитбокса
            let next_x = Vec3::new(item.pos.x + item.vel.x * dt, item.pos.y, item.pos.z);
            if !Self::collides_aabb(next_x, ITEM_HALF_EXTENT, world) {
                item.pos.x = next_x.x;
            } else {
                if item.vel.x > 0.0 {
                    let wall_x = (next_x.x + ITEM_HALF_EXTENT).floor();
                    item.pos.x = wall_x - ITEM_HALF_EXTENT;
                } else if item.vel.x < 0.0 {
                    let wall_x = (next_x.x - ITEM_HALF_EXTENT).floor() + 1.0;
                    item.pos.x = wall_x + ITEM_HALF_EXTENT;
                }
                item.vel.x = 0.0;
            }

            // Ось Z с учётом полуширины хитбокса
            let next_z = Vec3::new(item.pos.x, item.pos.y, item.pos.z + item.vel.z * dt);
            if !Self::collides_aabb(next_z, ITEM_HALF_EXTENT, world) {
                item.pos.z = next_z.z;
            } else {
                if item.vel.z > 0.0 {
                    let wall_z = (next_z.z + ITEM_HALF_EXTENT).floor();
                    item.pos.z = wall_z - ITEM_HALF_EXTENT;
                } else if item.vel.z < 0.0 {
                    let wall_z = (next_z.z - ITEM_HALF_EXTENT).floor() + 1.0;
                    item.pos.z = wall_z + ITEM_HALF_EXTENT;
                }
                item.vel.z = 0.0;
            }

            // Ось Y (пол и потолок) с учётом полуширины хитбокса
            let next_y = Vec3::new(item.pos.x, item.pos.y + item.vel.y * dt, item.pos.z);
            if !Self::collides_aabb(next_y, ITEM_HALF_EXTENT, world) {
                item.pos.y = next_y.y;
            } else {
                if item.vel.y < 0.0 {
                    let floor_y = (next_y.y - ITEM_HALF_EXTENT).floor() + 1.0;
                    item.pos.y = floor_y + ITEM_HALF_EXTENT;
                    item.vel.x *= 0.7;
                    item.vel.z *= 0.7;
                } else if item.vel.y > 0.0 {
                    let ceil_y = (next_y.y + ITEM_HALF_EXTENT).floor();
                    item.pos.y = ceil_y - ITEM_HALF_EXTENT;
                }
                item.vel.y = 0.0;
            }

            if item.pickup_delay <= 0.0 {
                let to_player = player_center - item.pos;
                let dist = to_player.length();
                if dist < 2.3 && dist > 0.001 {
                    let pull = (1.0 - dist / 2.3) * 14.0 + 3.0;
                    let pull_step = (to_player / dist) * pull * dt;

                    let try_x = Vec3::new(item.pos.x + pull_step.x, item.pos.y, item.pos.z);
                    if !Self::collides_aabb(try_x, ITEM_HALF_EXTENT, world) {
                        item.pos.x = try_x.x;
                    }
                    let try_y = Vec3::new(item.pos.x, item.pos.y + pull_step.y, item.pos.z);
                    if !Self::collides_aabb(try_y, ITEM_HALF_EXTENT, world) {
                        item.pos.y = try_y.y;
                    }
                    let try_z = Vec3::new(item.pos.x, item.pos.y, item.pos.z + pull_step.z);
                    if !Self::collides_aabb(try_z, ITEM_HALF_EXTENT, world) {
                        item.pos.z = try_z.z;
                    }
                }
                if item.pos.distance(player_center) < 1.15
                    && hotbar.add_item_with_durability(item.block, 1, item.durability)
                {
                    self.items.swap_remove(i);
                    continue;
                }
            }

            i += 1;
        }

        if self.items.is_empty() {
            self.num_indices = 0;
            return;
        }

        let mut vertices = std::mem::take(&mut self.scratch_vertices);
        vertices.clear();
        let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

        for item in &self.items {
            let bob = (item.age * 3.2).sin() * 0.06 + 0.06;
            let angle = item.age * 2.1;
            let center = item.pos + Vec3::new(0.0, bob, 0.0);

            // Сундук — ванильная 3D-модель с крышкой и замком.
            if item.block.is_chest() {
                let scale = (ITEM_HALF_EXTENT * 2.0) * 16.0 / 14.0;
                let transform = Mat4::from_translation(center)
                    * Mat4::from_rotation_y(angle)
                    * Mat4::from_scale(Vec3::splat(scale))
                    * Mat4::from_translation(Vec3::new(0.0, -7.0 / 16.0, -0.5 / 16.0));
                crate::chest_model::append_chest_local(&mut vertices, transform, 0.0, None);
                continue;
            }
            // Факел — объёмная модель, как у блока в мире.
            if item.block.is_torch() {
                let scale = (ITEM_HALF_EXTENT * 2.0) * 16.0 / 10.0;
                let transform = Mat4::from_translation(center)
                    * Mat4::from_rotation_y(angle)
                    * Mat4::from_scale(Vec3::splat(scale))
                    * Mat4::from_translation(Vec3::new(0.0, -5.0 / 16.0, 0.0));
                crate::render::small_models::append_torch_local(&mut vertices, transform);
                continue;
            }
            if item.block.is_flat_item() || item.block.is_cross_plant() || item.block.is_ladder() {
                let transform = Mat4::from_translation(center + Vec3::new(0.0, 0.04, 0.0))
                    * Mat4::from_rotation_y(angle);
                let (tex_layer, uv_rect) = item.block.face_texture(2);
                MeshBuilder::push_extruded_item(
                    &mut vertices,
                    transform,
                    tex_layer,
                    uv_rect,
                    assets.icon(item.block.icon_texture()),
                    0.30,
                );
                continue;
            }

            let (sin_a, cos_a) = angle.sin_cos();
            let h = ITEM_HALF_EXTENT;

            let rot = |lx: f32, ly: f32, lz: f32| -> [f32; 3] {
                let rx = lx * cos_a - lz * sin_a;
                let rz = lx * sin_a + lz * cos_a;
                [center.x + rx, center.y + ly, center.z + rz]
            };

            let faces: [CubeFace; 6] = [
                (rot(-h, h, -h), rot(-h, h, h), rot(h, h, h), rot(h, h, -h)),
                (
                    rot(-h, -h, h),
                    rot(-h, -h, -h),
                    rot(h, -h, -h),
                    rot(h, -h, h),
                ),
                (rot(-h, -h, h), rot(h, -h, h), rot(h, h, h), rot(-h, h, h)),
                (
                    rot(h, -h, -h),
                    rot(-h, -h, -h),
                    rot(-h, h, -h),
                    rot(h, h, -h),
                ),
                (rot(h, -h, h), rot(h, -h, -h), rot(h, h, -h), rot(h, h, h)),
                (
                    rot(-h, -h, -h),
                    rot(-h, -h, h),
                    rot(-h, h, h),
                    rot(-h, h, -h),
                ),
            ];

            for (face_idx, (c0, c1, c2, c3)) in faces.iter().enumerate() {
                let (tex_layer, uv_rect) = item.block.face_texture(face_idx);
                let corners = [*c0, *c1, *c2, *c3];
                for k in 0..4 {
                    vertices.push(Vertex {
                        position: corners[k],
                        tex_coords: uvs[k],
                        face_id: face_idx as u32,
                        tex_layer,
                        uv_rect,
                        tint: [1.0, 1.0, 1.0, 1.0],
                    });
                }
            }
        }

        let max_verts = MAX_DROPPED_QUADS * 4;
        if vertices.len() > max_verts {
            vertices.truncate(max_verts);
        }

        self.num_indices = (vertices.len() / 4 * 6) as u32;
        if !vertices.is_empty() {
            queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        }
        self.scratch_vertices = vertices;
    }
}
