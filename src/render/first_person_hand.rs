use crate::{
    assets::{Assets, TextureId},
    block::BlockType,
    cube::Vertex,
    mesh_builder::MeshBuilder,
};
use glam::{Mat4, Vec2, Vec3};
use std::cell::Cell;

const MAX_HAND_VERTICES: usize = 4096;
const MAX_HAND_INDICES: usize = 6144;

pub struct FirstPersonHand {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub num_indices: Cell<u32>,
}

impl FirstPersonHand {
    pub fn new(device: &wgpu::Device) -> Self {
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("First Person Hand Vertex Buffer"),
            size: (MAX_HAND_VERTICES * std::mem::size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut indices = Vec::with_capacity(MAX_HAND_INDICES);
        for quad_idx in 0..(MAX_HAND_VERTICES / 4) as u32 {
            let base = quad_idx * 4;
            indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
        }

        let index_buffer = wgpu::util::DeviceExt::create_buffer_init(
            device,
            &wgpu::util::BufferInitDescriptor {
                label: Some("First Person Hand Index Buffer"),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            },
        );

        Self {
            vertex_buffer,
            index_buffer,
            num_indices: Cell::new(36),
        }
    }

    #[allow(clippy::too_many_arguments)] // параметры анимации руки от первого лица
    pub fn update(
        &self,
        queue: &wgpu::Queue,
        assets: &Assets,
        camera_pos: Vec3,
        camera_forward: Vec3,
        walk_phase: f32,
        limb_swing: f32,
        punch_progress: f32,
        hand_sway: Vec2,
        held_block: Option<BlockType>,
    ) {
        let mut vertices = Vec::with_capacity(256);

        let fwd = camera_forward.normalize_or_zero();
        let right = fwd.cross(Vec3::Y).normalize_or_zero();
        let cam_up = right.cross(fwd).normalize_or_zero();

        let view_basis = Mat4::from_cols(
            right.extend(0.0),
            cam_up.extend(0.0),
            (-fwd).extend(0.0),
            camera_pos.extend(1.0),
        );

        let bob_x = (walk_phase * 0.5).cos() * 0.025 * limb_swing;
        let bob_y = (walk_phase).sin().abs() * 0.025 * limb_swing;
        let swing_t = (punch_progress * std::f32::consts::PI).sin();

        match held_block {
            Some(block) if block.is_torch() || block.is_flat_item() || block.is_cross_plant() => {
                let item_base = Mat4::from_translation(Vec3::new(
                    0.44 + bob_x + hand_sway.x - swing_t * 0.24,
                    -0.34 - bob_y + hand_sway.y - swing_t * 0.14,
                    -0.72 - swing_t * 0.18,
                )) * Mat4::from_rotation_y(-0.38 - swing_t * 0.65)
                    * Mat4::from_rotation_x(0.18 - swing_t * 0.95)
                    * Mat4::from_rotation_z(0.15 + swing_t * 0.35);

                let (tex_layer, uv_rect) = block.face_texture(2);
                MeshBuilder::push_extruded_item(
                    &mut vertices,
                    view_basis * item_base,
                    tex_layer,
                    uv_rect,
                    assets.icon(block.icon_texture()),
                    0.44,
                );
            }
            Some(block) => {
                let block_base = Mat4::from_translation(Vec3::new(
                    0.48 + bob_x + hand_sway.x - swing_t * 0.22,
                    -0.42 - bob_y + hand_sway.y - swing_t * 0.14,
                    -0.78 - swing_t * 0.16,
                )) * Mat4::from_rotation_y(0.68 - swing_t * 0.55)
                    * Mat4::from_rotation_x(0.24 - swing_t * 0.75)
                    * Mat4::from_rotation_z(-0.18 + swing_t * 0.25);

                let block_uvs = [
                    block.face_texture(0).1,
                    block.face_texture(1).1,
                    block.face_texture(2).1,
                    block.face_texture(3).1,
                    block.face_texture(4).1,
                    block.face_texture(5).1,
                ];
                let tex_layer = block.face_texture(2).0;
                MeshBuilder::push_box(
                    &mut vertices,
                    view_basis * block_base,
                    Vec3::splat(0.19),
                    block_uvs,
                    tex_layer,
                );
            }
            None => {
                let uv = |x: f32, y: f32, w: f32, h: f32| -> [f32; 4] {
                    let e = 0.15;
                    [
                        (x + e) / 64.0,
                        (y + e) / 64.0,
                        (x + w - e) / 64.0,
                        (y + h - e) / 64.0,
                    ]
                };
                // Переворачиваем V, чтобы кожа была на кончике (+Y), а рукав у края экрана (-Y)
                let uv_flip_v = |x: f32, y: f32, w: f32, h: f32| -> [f32; 4] {
                    let e = 0.15;
                    [
                        (x + e) / 64.0,
                        (y + h - e) / 64.0,
                        (x + w - e) / 64.0,
                        (y + e) / 64.0,
                    ]
                };

                let arm_uvs = [
                    uv(48.0, 28.0, 4.0, 4.0),         // 0: Кончик кулака (кожа)
                    uv(44.0, 16.0, 4.0, 4.0),         // 1: Основание (рукав)
                    uv_flip_v(52.0, 20.0, 4.0, 12.0), // 2: Зад (+Z)
                    uv_flip_v(44.0, 20.0, 4.0, 12.0), // 3: Перед (-Z)
                    uv_flip_v(48.0, 20.0, 4.0, 12.0), // 4: Внутренняя (+X)
                    uv_flip_v(40.0, 20.0, 4.0, 12.0), // 5: Внешняя (-X)
                ];

                let hand_base = Mat4::from_translation(Vec3::new(
                    0.52 + bob_x + hand_sway.x - swing_t * 0.28,
                    -0.44 - bob_y + hand_sway.y - swing_t * 0.14,
                    -0.66 - swing_t * 0.22,
                )) * Mat4::from_rotation_y(-0.55 - swing_t * 0.65)
                    * Mat4::from_rotation_x(-0.78 - swing_t * 0.75)
                    * Mat4::from_rotation_z(0.32 + swing_t * 0.35);

                MeshBuilder::push_box(
                    &mut vertices,
                    view_basis * hand_base,
                    Vec3::new(0.10, 0.36, 0.10),
                    arm_uvs,
                    TextureId::Steve.layer(),
                );
            }
        }

        if vertices.len() > MAX_HAND_VERTICES {
            vertices.truncate(MAX_HAND_VERTICES);
        }

        self.num_indices.set((vertices.len() / 4 * 6) as u32);
        queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
    }
}
