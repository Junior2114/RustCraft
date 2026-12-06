use super::SteveModel;
use crate::{block::BlockType, cube::Vertex};
use glam::{Mat4, Vec2, Vec3};

impl SteveModel {
    pub fn update_first_person_hand(
        &self,
        queue: &wgpu::Queue,
        assets: &crate::assets::Assets,
        camera_pos: Vec3,
        camera_forward: Vec3,
        walk_phase: f32,
        limb_swing: f32,
        punch_progress: f32,
        hand_sway: Vec2,
        held_block: Option<BlockType>,
    ) {
        let mut vertices = Vec::with_capacity(512);

        let view = glam::camera::rh::view::look_at_mat4(
            camera_pos,
            camera_pos + camera_forward,
            Vec3::Y,
        );
        let inv_view = view.inverse();

        let bob_x = walk_phase.cos() * limb_swing * 0.035;
        let bob_y = (walk_phase * 2.0).sin().abs() * limb_swing * 0.035;

        let swing_t = (punch_progress * std::f32::consts::PI).sin();
        let punch_move = Vec3::new(-swing_t * 0.22, swing_t * 0.14, -swing_t * 0.18);
        let punch_rot_x = -swing_t * 1.15;
        let punch_rot_y = swing_t * 0.45;
        let punch_rot_z = swing_t * 0.35;

        if let Some(block) = held_block {
            if block.is_flat_item() {
                let item_offset = Vec3::new(
                    0.48 + bob_x + hand_sway.x,
                    -0.36 - bob_y + hand_sway.y,
                    -0.72,
                ) + punch_move;

                let item_transform = inv_view
                    * Mat4::from_translation(item_offset)
                    * Mat4::from_rotation_y(-0.25 + punch_rot_y + hand_sway.x * 1.5)
                    * Mat4::from_rotation_x(-0.15 + punch_rot_x - hand_sway.y * 1.5)
                    * Mat4::from_rotation_z(-0.15 + punch_rot_z);

                let (tex_layer, uv_rect) = block.face_texture(2);
                Self::push_extruded_item(
                    &mut vertices,
                    item_transform,
                    tex_layer,
                    uv_rect,
                    assets.icon(block.icon_texture()),
                    0.44,
                );
            } else {
                let (hx, hy, hz) = (0.17, 0.17, 0.17);
                let rot_y = 0.75 + punch_rot_y + hand_sway.x * 1.5;
                let rot_x = 0.22 + punch_rot_x - hand_sway.y * 1.5;
                let rot_z = -0.12 + punch_rot_z;

                let block_offset = Vec3::new(
                    0.48 + bob_x + hand_sway.x,
                    -0.44 - bob_y + hand_sway.y,
                    -0.76,
                ) + punch_move;

                let block_transform = inv_view
                    * Mat4::from_translation(block_offset)
                    * Mat4::from_rotation_y(rot_y)
                    * Mat4::from_rotation_x(rot_x)
                    * Mat4::from_rotation_z(rot_z);

                let faces: [([Vec3; 4], usize); 6] = [
                    (
                        [
                            Vec3::new(-hx, hy, -hz),
                            Vec3::new(-hx, hy, hz),
                            Vec3::new(hx, hy, hz),
                            Vec3::new(hx, hy, -hz),
                        ],
                        0,
                    ),
                    (
                        [
                            Vec3::new(-hx, -hy, hz),
                            Vec3::new(-hx, -hy, -hz),
                            Vec3::new(hx, -hy, -hz),
                            Vec3::new(hx, -hy, hz),
                        ],
                        1,
                    ),
                    (
                        [
                            Vec3::new(-hx, -hy, hz),
                            Vec3::new(hx, -hy, hz),
                            Vec3::new(hx, hy, hz),
                            Vec3::new(-hx, hy, hz),
                        ],
                        2,
                    ),
                    (
                        [
                            Vec3::new(hx, -hy, -hz),
                            Vec3::new(-hx, -hy, -hz),
                            Vec3::new(-hx, hy, -hz),
                            Vec3::new(hx, hy, -hz),
                        ],
                        3,
                    ),
                    (
                        [
                            Vec3::new(hx, -hy, hz),
                            Vec3::new(hx, -hy, -hz),
                            Vec3::new(hx, hy, -hz),
                            Vec3::new(hx, hy, hz),
                        ],
                        4,
                    ),
                    (
                        [
                            Vec3::new(-hx, -hy, -hz),
                            Vec3::new(-hx, -hy, hz),
                            Vec3::new(-hx, hy, hz),
                            Vec3::new(-hx, hy, -hz),
                        ],
                        5,
                    ),
                ];

                let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

                for (corners, face_idx) in &faces {
                    let (tex_layer, uv_rect) = block.face_texture(*face_idx);
                    for k in 0..4 {
                        let wp = block_transform.transform_point3(corners[k]);
                        vertices.push(Vertex {
                            position: wp.to_array(),
                            tex_coords: uvs[k],
                            face_id: *face_idx as u32,
                            tex_layer,
                            uv_rect,
                        });
                    }
                }
            }
        } else {
            let base_offset = Vec3::new(
                0.54 + bob_x + hand_sway.x,
                -0.52 - bob_y + hand_sway.y,
                -0.78,
            ) + punch_move;

            let hand_transform = inv_view
                * Mat4::from_translation(base_offset)
                * Mat4::from_rotation_y(-0.45 + punch_rot_y + hand_sway.x * 1.5)
                * Mat4::from_rotation_x(-1.05 + punch_rot_x - hand_sway.y * 1.5)
                * Mat4::from_rotation_z(std::f32::consts::PI + 0.35 + punch_rot_z);

            let arm_rects = [
                Self::skin_uv(8.5, 9.8, 7.0, 2.0),
                Self::skin_uv(8.5, 17.0, 7.0, 2.0),
                Self::skin_uv(8.5, 9.8, 7.0, 9.4),
                Self::skin_uv(32.5, 9.8, 7.0, 9.4),
                Self::skin_uv(1.0, 9.8, 6.5, 9.4),
                Self::skin_uv(8.5, 9.8, 7.0, 9.4),
            ];

            Self::push_box(
                &mut vertices,
                hand_transform,
                Vec3::new(0.28, 0.86, 0.28),
                Vec3::ZERO,
                arm_rects,
                false,
            );
        }

        self.hand_num_indices.set((vertices.len() / 4 * 6) as u32);
        queue.write_buffer(&self.hand_vertex_buffer, 0, bytemuck::cast_slice(&vertices));
    }
}