use crate::{assets::TextureId, cube::Vertex, mesh_builder::MeshBuilder, player::Player};
use glam::{Mat4, Vec3};
use std::cell::Cell;

pub struct SteveModel {
    pub vertex_buffer: wgpu::Buffer,
    pub preview_vertex_buffer: wgpu::Buffer, // отдельный буфер для превью инвентаря
    pub index_buffer: wgpu::Buffer,
    pub num_indices: Cell<u32>,
}

impl SteveModel {
    pub fn new(device: &wgpu::Device) -> Self {
        let max_vertices = 16 * 24;
        let max_indices = 16 * 36;

        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Steve Vertex Buffer"),
            size: (max_vertices * std::mem::size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let preview_vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Steve Preview Vertex Buffer"),
            size: (max_vertices * std::mem::size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut indices = Vec::with_capacity(max_indices);
        for box_idx in 0..16u32 {
            for face_idx in 0..6u32 {
                let base = box_idx * 24 + face_idx * 4;
                indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
            }
        }

        let index_buffer = wgpu::util::DeviceExt::create_buffer_init(
            device,
            &wgpu::util::BufferInitDescriptor {
                label: Some("Steve Index Buffer"),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            },
        );

        Self {
            vertex_buffer,
            preview_vertex_buffer,
            index_buffer,
            num_indices: Cell::new(6 * 36),
        }
    }

    #[allow(clippy::too_many_arguments)] // вся поза модели за один вызов
    fn build_rig_vertices(
        base_pos: Vec3,
        body_yaw: f32,
        head_rel_yaw: f32,
        head_pitch: f32,
        is_sneaking: bool,
        limb_angle: f32,
        punch_t: f32,
        // Вес позы поедания 0..1 (правая рука поднята к лицу).
        eat_anim: f32,
        // Надета ли железная броня: [шлем, нагрудник, поножи, ботинки].
        armor: [bool; 4],
        // Фонарь в правой руке.
        holding_lantern: bool,
    ) -> Vec<Vertex> {
        let mut vertices = Vec::with_capacity(6 * 24);
        let tex_layer = TextureId::Steve.layer();

        // Инсет 0.15 пикселя убирает захват соседних пикселей на швах развёртки
        let uv = |x: f32, y: f32, w: f32, h: f32| -> [f32; 4] {
            let e = 0.15;
            [
                (x + e) / 64.0,
                (y + e) / 64.0,
                (x + w - e) / 64.0,
                (y + h - e) / 64.0,
            ]
        };

        // В модели Стива взор направлен вдоль -Z (face 3 = лицо, face 2 = затылок)
        let head_uvs = [
            uv(8.0, 0.0, 8.0, 8.0),  // 0: Верх (+Y)
            uv(16.0, 0.0, 8.0, 8.0), // 1: Низ (-Y)
            uv(24.0, 8.0, 8.0, 8.0), // 2: Затылок (+Z)
            uv(8.0, 8.0, 8.0, 8.0),  // 3: Лицо (-Z)
            uv(16.0, 8.0, 8.0, 8.0), // 4: Левая щека (+X)
            uv(0.0, 8.0, 8.0, 8.0),  // 5: Правая щека (-X)
        ];

        let body_uvs = [
            uv(20.0, 16.0, 8.0, 4.0),  // 0: Верх (плечи)
            uv(28.0, 16.0, 8.0, 4.0),  // 1: Низ (пояс)
            uv(32.0, 20.0, 8.0, 12.0), // 2: Спина (+Z)
            uv(20.0, 20.0, 8.0, 12.0), // 3: Грудь (-Z)
            uv(28.0, 20.0, 4.0, 12.0), // 4: Левый бок (+X)
            uv(16.0, 20.0, 4.0, 12.0), // 5: Правый бок (-X)
        ];

        let right_arm_uvs = [
            uv(44.0, 16.0, 4.0, 4.0),  // 0: Верх (плечо)
            uv(48.0, 16.0, 4.0, 4.0),  // 1: Низ (ладонь)
            uv(52.0, 20.0, 4.0, 12.0), // 2: Зад (+Z)
            uv(44.0, 20.0, 4.0, 12.0), // 3: Перед (-Z)
            uv(48.0, 20.0, 4.0, 12.0), // 4: Внутренняя сторона (+X)
            uv(40.0, 20.0, 4.0, 12.0), // 5: Внешняя сторона (-X)
        ];

        let left_arm_uvs = [
            uv(36.0, 48.0, 4.0, 4.0),  // 0: Верх
            uv(40.0, 48.0, 4.0, 4.0),  // 1: Низ
            uv(44.0, 52.0, 4.0, 12.0), // 2: Зад (+Z)
            uv(36.0, 52.0, 4.0, 12.0), // 3: Перед (-Z)
            uv(40.0, 52.0, 4.0, 12.0), // 4: Внешняя сторона (+X)
            uv(32.0, 52.0, 4.0, 12.0), // 5: Внутренняя сторона (-X)
        ];

        let right_leg_uvs = [
            uv(4.0, 16.0, 4.0, 4.0),   // 0: Верх
            uv(8.0, 16.0, 4.0, 4.0),   // 1: Низ (подошва)
            uv(12.0, 20.0, 4.0, 12.0), // 2: Зад (+Z)
            uv(4.0, 20.0, 4.0, 12.0),  // 3: Перед (-Z)
            uv(8.0, 20.0, 4.0, 12.0),  // 4: Внутренняя сторона (+X)
            uv(0.0, 20.0, 4.0, 12.0),  // 5: Внешняя сторона (-X)
        ];

        let left_leg_uvs = [
            uv(20.0, 48.0, 4.0, 4.0),  // 0: Верх
            uv(24.0, 48.0, 4.0, 4.0),  // 1: Низ (подошва)
            uv(28.0, 52.0, 4.0, 12.0), // 2: Зад (+Z)
            uv(20.0, 52.0, 4.0, 12.0), // 3: Перед (-Z)
            uv(24.0, 52.0, 4.0, 12.0), // 4: Внешняя сторона (+X)
            uv(16.0, 52.0, 4.0, 12.0), // 5: Внутренняя сторона (-X)
        ];

        // Слои брони (64×32) содержат только правые конечности: для левых
        // берём те же UV, но меняем местами внешнюю и внутреннюю стороны.
        let armor_left_arm_uvs = [
            right_arm_uvs[0],
            right_arm_uvs[1],
            right_arm_uvs[2],
            right_arm_uvs[3],
            uv(40.0, 20.0, 4.0, 12.0), // внешняя сторона (+X)
            uv(48.0, 20.0, 4.0, 12.0), // внутренняя сторона (-X)
        ];
        let armor_left_leg_uvs = [
            right_leg_uvs[0],
            right_leg_uvs[1],
            right_leg_uvs[2],
            right_leg_uvs[3],
            uv(0.0, 20.0, 4.0, 12.0), // внешняя сторона (+X)
            uv(8.0, 20.0, 4.0, 12.0), // внутренняя сторона (-X)
        ];
        let sneak_offset_y = if is_sneaking { -0.14 } else { 0.0 };
        let body_tilt = if is_sneaking { 0.35 } else { 0.0 };

        let root = Mat4::from_translation(base_pos + Vec3::new(0.0, sneak_offset_y, 0.0))
            * Mat4::from_rotation_y(body_yaw);

        let torso_pivot = root
            * Mat4::from_translation(Vec3::new(0.0, 1.40, 0.0))
            * Mat4::from_rotation_x(body_tilt);
        let torso_mat = torso_pivot * Mat4::from_translation(Vec3::new(0.0, -0.35, 0.0));
        MeshBuilder::push_box(
            &mut vertices,
            torso_mat,
            Vec3::new(0.23, 0.35, 0.115),
            body_uvs,
            tex_layer,
        );

        let head_mat = root
            * Mat4::from_translation(Vec3::new(0.0, 1.40, 0.0))
            * Mat4::from_rotation_y(head_rel_yaw)
            * Mat4::from_rotation_x(head_pitch)
            * Mat4::from_translation(Vec3::new(0.0, 0.23, 0.0));
        MeshBuilder::push_box(
            &mut vertices,
            head_mat,
            Vec3::new(0.23, 0.23, 0.23),
            head_uvs,
            tex_layer,
        );

        let right_arm_angle = -limb_angle - punch_t * 1.45 - eat_anim * 1.75;
        let left_arm_angle = limb_angle;

        let right_arm_mat = torso_pivot
            * Mat4::from_translation(Vec3::new(-0.345, -0.05, 0.0))
            * Mat4::from_rotation_x(right_arm_angle)
            * Mat4::from_rotation_z(eat_anim * 0.6)
            * Mat4::from_rotation_y(-punch_t * 0.35)
            * Mat4::from_translation(Vec3::new(0.0, -0.30, 0.0));
        MeshBuilder::push_box(
            &mut vertices,
            right_arm_mat,
            Vec3::new(0.115, 0.35, 0.115),
            right_arm_uvs,
            tex_layer,
        );

        // Фонарь в правой руке (третье лицо и превью инвентаря).
        if holding_lantern {
            let lantern_layer = TextureId::Lantern.layer();
            let uv = [0.0, 0.0, 1.0, 1.0];
            let faces = [(lantern_layer, uv); 6];
            let lantern_mat = right_arm_mat * Mat4::from_translation(Vec3::new(0.0, -0.62, -0.13));
            MeshBuilder::push_box_faces(
                &mut vertices,
                lantern_mat,
                Vec3::new(0.055, 0.085, 0.055),
                faces,
            );
        }

        let left_arm_mat = torso_pivot
            * Mat4::from_translation(Vec3::new(0.345, -0.05, 0.0))
            * Mat4::from_rotation_x(left_arm_angle)
            * Mat4::from_translation(Vec3::new(0.0, -0.30, 0.0));
        MeshBuilder::push_box(
            &mut vertices,
            left_arm_mat,
            Vec3::new(0.115, 0.35, 0.115),
            left_arm_uvs,
            tex_layer,
        );

        let right_leg_mat = root
            * Mat4::from_translation(Vec3::new(-0.115, 0.70, 0.0))
            * Mat4::from_rotation_x(limb_angle)
            * Mat4::from_translation(Vec3::new(0.0, -0.35, 0.0));
        MeshBuilder::push_box(
            &mut vertices,
            right_leg_mat,
            Vec3::new(0.115, 0.35, 0.115),
            right_leg_uvs,
            tex_layer,
        );

        let left_leg_mat = root
            * Mat4::from_translation(Vec3::new(0.115, 0.70, 0.0))
            * Mat4::from_rotation_x(-limb_angle)
            * Mat4::from_translation(Vec3::new(0.0, -0.35, 0.0));
        MeshBuilder::push_box(
            &mut vertices,
            left_leg_mat,
            Vec3::new(0.115, 0.35, 0.115),
            left_leg_uvs,
            tex_layer,
        );

        // Броня: те же боксы, чуть раздутые поверх тела и конечностей.
        // Текстуры слоёв 64×32 полупрозрачные: пустые пиксели отсекаются в
        // шейдере (`discard`), поэтому один бокс показывает только нужную
        // часть брони (наплечники, пояс, ботинки). Разная величина раздутия
        // у поножей и ботинок исключает мерцание на перекрытии.
        let layer1 = TextureId::IronArmorLayer1.layer();
        let layer2 = TextureId::IronArmorLayer2.layer();
        let inflate = 0.018;
        if armor[0] {
            let h = 0.23 + inflate;
            MeshBuilder::push_box(
                &mut vertices,
                head_mat,
                Vec3::new(h, h, h),
                head_uvs,
                layer1,
            );
        }
        if armor[1] {
            let torso_inflate = inflate;
            MeshBuilder::push_box(
                &mut vertices,
                torso_mat,
                Vec3::new(
                    0.23 + torso_inflate,
                    0.35 + torso_inflate,
                    0.115 + torso_inflate,
                ),
                body_uvs,
                layer1,
            );
            let arm_inflate = inflate;
            let arm_half = Vec3::new(0.115 + arm_inflate, 0.35 + arm_inflate, 0.115 + arm_inflate);
            MeshBuilder::push_box(
                &mut vertices,
                right_arm_mat,
                arm_half,
                right_arm_uvs,
                layer1,
            );
            MeshBuilder::push_box(
                &mut vertices,
                left_arm_mat,
                arm_half,
                armor_left_arm_uvs,
                layer1,
            );
        }
        if armor[2] {
            let torso_inflate = inflate;
            MeshBuilder::push_box(
                &mut vertices,
                torso_mat,
                Vec3::new(
                    0.23 + torso_inflate,
                    0.35 + torso_inflate,
                    0.115 + torso_inflate,
                ),
                body_uvs,
                layer2,
            );
            let leg_inflate = inflate - 0.001;
            let leg_half = Vec3::new(0.115 + leg_inflate, 0.35 + leg_inflate, 0.115 + leg_inflate);
            MeshBuilder::push_box(
                &mut vertices,
                right_leg_mat,
                leg_half,
                right_leg_uvs,
                layer2,
            );
            MeshBuilder::push_box(
                &mut vertices,
                left_leg_mat,
                leg_half,
                armor_left_leg_uvs,
                layer2,
            );
        }
        if armor[3] {
            let leg_inflate = inflate + 0.001;
            let leg_half = Vec3::new(0.115 + leg_inflate, 0.35 + leg_inflate, 0.115 + leg_inflate);
            MeshBuilder::push_box(
                &mut vertices,
                right_leg_mat,
                leg_half,
                right_leg_uvs,
                layer1,
            );
            MeshBuilder::push_box(
                &mut vertices,
                left_leg_mat,
                leg_half,
                armor_left_leg_uvs,
                layer1,
            );
        }

        vertices
    }

    pub fn update(
        &self,
        queue: &wgpu::Queue,
        player: &Player,
        armor: [bool; 4],
        eat_anim: f32,
        holding_lantern: bool,
    ) {
        // Игрок смотрит вдоль (cos(yaw), sin(yaw)), а модель Стива смотрит вдоль -Z,
        // поэтому поворачиваем тело так, чтобы взгляд совпадал с направлением камеры
        let body_yaw = std::f32::consts::FRAC_PI_2 - player.body_yaw;
        let head_yaw = std::f32::consts::FRAC_PI_2 - player.camera.yaw;
        let mut head_rel_yaw = head_yaw - body_yaw;
        while head_rel_yaw > std::f32::consts::PI {
            head_rel_yaw -= std::f32::consts::TAU;
        }
        while head_rel_yaw < -std::f32::consts::PI {
            head_rel_yaw += std::f32::consts::TAU;
        }
        head_rel_yaw = head_rel_yaw.clamp(-0.85, 0.85);

        let head_pitch = -player.camera.pitch.clamp(-1.2, 1.2);
        let limb_angle = player.walk_phase.sin() * 0.75 * player.limb_swing;
        let punch_t = (player.punch_timer * std::f32::consts::PI).sin();

        let vertices = Self::build_rig_vertices(
            player.position,
            body_yaw,
            head_rel_yaw,
            head_pitch,
            player.is_sneaking,
            limb_angle,
            punch_t,
            eat_anim,
            armor,
            holding_lantern,
        );

        self.num_indices.set((vertices.len() / 24 * 36) as u32);
        queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
    }

    pub fn update_inventory_preview(
        &self,
        queue: &wgpu::Queue,
        look_x: f32,
        look_y: f32,
        armor: [bool; 4],
        holding_lantern: bool,
    ) {
        let head_yaw = look_x.clamp(-1.0, 1.0) * 0.75;
        let body_yaw = look_x.clamp(-1.0, 1.0) * 0.28;
        // look_y растёт вниз по экрану, а положительный наклон головы
        // поднимает взгляд вверх — поэтому знак обратный.
        let head_pitch = -look_y.clamp(-1.0, 1.0) * 0.55;

        let vertices = Self::build_rig_vertices(
            Vec3::ZERO,
            body_yaw,
            head_yaw - body_yaw,
            head_pitch,
            false,
            0.0,
            0.0,
            0.0,
            armor,
            holding_lantern,
        );

        self.num_indices.set((vertices.len() / 24 * 36) as u32);
        queue.write_buffer(
            &self.preview_vertex_buffer,
            0,
            bytemuck::cast_slice(&vertices),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(armor: [bool; 4]) -> Vec<Vertex> {
        SteveModel::build_rig_vertices(
            Vec3::ZERO,
            0.0,
            0.0,
            0.0,
            false,
            0.0,
            0.0,
            0.0,
            armor,
            false,
        )
    }

    #[test]
    fn lantern_adds_a_hand_box_and_fits_the_buffer() {
        let with_lantern = SteveModel::build_rig_vertices(
            Vec3::ZERO,
            0.0,
            0.0,
            0.0,
            false,
            0.0,
            0.0,
            0.0,
            [false; 4],
            true,
        );
        assert_eq!(with_lantern.len(), 7 * 24);
        let layer = TextureId::Lantern.layer();
        assert!(with_lantern.iter().any(|v| v.tex_layer == layer));
        // Полная броня + фонарь должны влезать в буфер (16 боксов).
        let full = SteveModel::build_rig_vertices(
            Vec3::ZERO,
            0.0,
            0.0,
            0.0,
            false,
            0.0,
            0.0,
            0.0,
            [true; 4],
            true,
        );
        assert_eq!(full.len(), 16 * 24);
    }

    #[test]
    fn armor_adds_boxes_to_the_player_model() {
        let bare = build([false; 4]);
        assert_eq!(bare.len(), 6 * 24);
        assert_eq!(build([true, false, false, false]).len(), 7 * 24, "шлем");
        assert_eq!(
            build([false, true, false, false]).len(),
            9 * 24,
            "нагрудник: торс и два наплечника"
        );
        assert_eq!(
            build([false, false, true, false]).len(),
            9 * 24,
            "поножи: пояс и две ноги"
        );
        assert_eq!(
            build([false, false, false, true]).len(),
            8 * 24,
            "ботинки: две ноги"
        );
        let full = build([true, true, true, true]);
        assert_eq!(full.len(), 15 * 24);
        assert!(full.len() <= 16 * 24, "модель должна влезать в буфер");

        // Броня рисуется слоями текстур брони и только верхней половиной
        // развёртки 64×32 (нижняя половина холста пустая).
        let layer1 = TextureId::IronArmorLayer1.layer();
        let layer2 = TextureId::IronArmorLayer2.layer();
        let armor_vertices = &full[6 * 24..];
        assert!(armor_vertices.iter().any(|v| v.tex_layer == layer1));
        assert!(armor_vertices.iter().any(|v| v.tex_layer == layer2));
        for v in armor_vertices {
            assert!(v.tex_layer == layer1 || v.tex_layer == layer2);
            assert!(
                v.uv_rect[1] >= 0.0 && v.uv_rect[3] <= 0.5,
                "UV брони вне верхней половины: {:?}",
                v.uv_rect
            );
        }
        // Броня надета поверх тела: её вершины шире вершин голой модели.
        let body_pos: Vec<[f32; 3]> = bare.iter().map(|v| v.position).collect();
        assert!(armor_vertices
            .iter()
            .any(|v| !body_pos.contains(&v.position)));
    }
}
