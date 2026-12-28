use crate::{
    assets::{Assets, TextureId},
    block::BlockType,
    cube::Vertex,
    mesh_builder::MeshBuilder,
};
use glam::{EulerRot, Mat4, Quat, Vec2, Vec3};
use std::cell::Cell;

const MAX_HAND_VERTICES: usize = 4096;
const MAX_HAND_INDICES: usize = 6144;

/// Параметры анимации руки от первого лица.
pub struct HandUpdateParams {
    pub camera_pos: Vec3,
    pub camera_forward: Vec3,
    pub walk_phase: f32,
    pub limb_swing: f32,
    pub punch_progress: f32,
    /// Игрок сейчас ест (удерживает ПКМ на еде).
    pub eating: bool,
    /// Сколько секунд длится поедание (для покачивания предмета).
    pub eat_elapsed: f32,
    pub hand_sway: Vec2,
    pub held_block: Option<BlockType>,
}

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

    pub fn update(&self, queue: &wgpu::Queue, assets: &Assets, params: HandUpdateParams) {
        let HandUpdateParams {
            camera_pos,
            camera_forward,
            walk_phase,
            limb_swing,
            punch_progress,
            eating,
            eat_elapsed,
            hand_sway,
            held_block,
        } = params;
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

        // Анимация поедания как в Minecraft: предмет плавно уезжает к центру
        // экрана к лицу и ритмично покачивается вверх-вниз с лёгким
        // поворотом (период 8 тиков = 0,4 с).
        let eat_weight = if eating {
            (eat_elapsed / 0.18).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let eat_phase = eat_elapsed * std::f32::consts::TAU / 0.4;
        let eat_chew = if eating { eat_phase.sin() } else { 0.0 };
        let eat_bob = if eating { eat_phase.cos().abs() } else { 0.0 };

        // Общие позы для предмета в руке (включая анимацию поедания) и блока в руке.
        // Предмет приподнят над ладонью и не врезается в предплечье.
        let rest_pos = Vec3::new(
            0.44 + bob_x + hand_sway.x - swing_t * 0.24,
            -0.26 - bob_y + hand_sway.y - swing_t * 0.14,
            -0.72 - swing_t * 0.18,
        );
        let rest_q = Quat::from_euler(
            EulerRot::YXZ,
            -0.38 - swing_t * 0.65,
            0.18 - swing_t * 0.95,
            0.15 + swing_t * 0.35,
        );
        let eat_pos = Vec3::new(0.03 + eat_chew * 0.012, -0.20 - eat_bob * 0.04, -0.50);
        let eat_q = Quat::from_euler(
            EulerRot::YXZ,
            -0.58 + eat_chew * 0.10,
            0.48 + eat_chew * 0.16,
            0.32,
        );
        let item_base = Mat4::from_rotation_translation(
            rest_q.slerp(eat_q, eat_weight),
            rest_pos.lerp(eat_pos, eat_weight),
        );

        let block_base = Mat4::from_translation(Vec3::new(
            0.48 + bob_x + hand_sway.x - swing_t * 0.22,
            -0.32 - bob_y + hand_sway.y - swing_t * 0.14,
            -0.78 - swing_t * 0.16,
        )) * Mat4::from_rotation_y(0.68 - swing_t * 0.55)
            * Mat4::from_rotation_x(0.24 - swing_t * 0.75)
            * Mat4::from_rotation_z(-0.18 + swing_t * 0.25);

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

        // Правая рука видна всегда, даже когда в ней предмет: предмет лежит
        // в ладони, а не висит в воздухе. При поедании рука поднимается к лицу
        // вместе с едой.
        let arm_uvs = [
            uv(48.0, 28.0, 4.0, 4.0),         // 0: Кончик кулака (кожа)
            uv(44.0, 16.0, 4.0, 4.0),         // 1: Основание (рукав)
            uv_flip_v(52.0, 20.0, 4.0, 12.0), // 2: Зад (+Z)
            uv_flip_v(44.0, 20.0, 4.0, 12.0), // 3: Перед (-Z)
            uv_flip_v(48.0, 20.0, 4.0, 12.0), // 4: Внутренняя (+X)
            uv_flip_v(40.0, 20.0, 4.0, 12.0), // 5: Внешняя (-X)
        ];
        // Рука ближе к игроку и правее: предмет в руке не врезается в
        // предплечье и не просвечивает сквозь него.
        let arm_rest_pos = Vec3::new(
            0.62 + bob_x + hand_sway.x - swing_t * 0.28,
            -0.52 - bob_y + hand_sway.y - swing_t * 0.14,
            -0.56 - swing_t * 0.20,
        );
        let arm_rest_q = Quat::from_euler(EulerRot::YXZ, -0.55, -0.78, 0.32);
        let arm_eat_pos = Vec3::new(0.10 + eat_chew * 0.012, -0.30 - eat_bob * 0.04, -0.44);
        let arm_eat_q = Quat::from_euler(EulerRot::YXZ, -0.35, -0.30, 0.22);
        let arm_base = Mat4::from_rotation_translation(
            arm_rest_q.slerp(arm_eat_q, eat_weight),
            arm_rest_pos.lerp(arm_eat_pos, eat_weight),
        );
        MeshBuilder::push_box(
            &mut vertices,
            view_basis * arm_base,
            Vec3::new(0.10, 0.36, 0.10),
            arm_uvs,
            TextureId::Steve.layer(),
        );

        match held_block {
            // Фонарь в руке — объёмная светящаяся модель.
            Some(BlockType::Lantern) => {
                crate::render::small_models::append_lantern_local(
                    &mut vertices,
                    view_basis
                        * item_base
                        * Mat4::from_scale(Vec3::splat(0.62))
                        * Mat4::from_translation(Vec3::new(0.0, -5.0 / 16.0, 0.0)),
                );
            }
            // Сундук в руке — ванильная 3D-модель (корпус, крышка, замок)
            // с UV-развёрткой из атласа normal.png.
            Some(block) if block.is_chest() => {
                let chest_transform = view_basis
                    * block_base
                    * Mat4::from_scale(Vec3::splat(0.38))
                    * Mat4::from_translation(Vec3::new(0.0, -7.0 / 16.0, -0.5 / 16.0));
                crate::chest_model::append_chest_local(&mut vertices, chest_transform, 0.0, None);
            }
            // Факел в руке — объёмная модель 2×10×2 пикселя, как в ванили.
            Some(block) if block.is_torch() => {
                let torch_base = Mat4::from_translation(Vec3::new(
                    0.42 + bob_x + hand_sway.x - swing_t * 0.24,
                    -0.26 - bob_y + hand_sway.y - swing_t * 0.14,
                    -0.70 - swing_t * 0.18,
                )) * Mat4::from_rotation_y(-0.45 - swing_t * 0.65)
                    * Mat4::from_rotation_x(0.30 - swing_t * 0.95)
                    * Mat4::from_rotation_z(0.34 + swing_t * 0.35);
                crate::render::small_models::append_torch_local(
                    &mut vertices,
                    view_basis
                        * torch_base
                        * Mat4::from_scale(Vec3::splat(0.62))
                        * Mat4::from_translation(Vec3::new(0.0, -5.0 / 16.0, 0.0)),
                );
            }
            // Плоские предметы (инструменты, палка, слитки, лестница, трава, яблоки)
            // и двери/люки — 3D-экструзия спрайта по непрозрачным пикселям,
            // толщиной 1 пиксель. Дверь берёт свой спрайт `*_door.png`,
            // люк — текстуру люка.
            Some(block)
                if block.is_flat_item()
                    || block.is_cross_plant()
                    || block.is_ladder()
                    || block.held_item_texture().is_some() =>
            {
                let (tex_layer, uv_rect, icon) = match block.held_item_texture() {
                    Some(tex) => (tex.layer(), [0.001, 0.001, 0.999, 0.999], tex),
                    None => {
                        let (layer, rect) = block.face_texture(2);
                        (layer, rect, block.icon_texture())
                    }
                };
                MeshBuilder::push_extruded_item(
                    &mut vertices,
                    view_basis * item_base,
                    tex_layer,
                    uv_rect,
                    assets.icon(icon),
                    0.44,
                );
            }
            // Обычный блок — куб с отдельной текстурой и UV для каждой грани
            // (трава, бревно, верстак, печь и т.д.).
            Some(block) => {
                let faces: [(u32, [f32; 4]); 6] = std::array::from_fn(|i| block.face_texture(i));
                MeshBuilder::push_box_faces(
                    &mut vertices,
                    view_basis * block_base,
                    Vec3::splat(0.19),
                    faces,
                );
            }
            None => {}
        }

        if vertices.len() > MAX_HAND_VERTICES {
            vertices.truncate(MAX_HAND_VERTICES);
        }

        self.num_indices.set((vertices.len() / 4 * 6) as u32);
        queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
    }
}
