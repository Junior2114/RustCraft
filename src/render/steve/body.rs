use super::SteveModel;
use glam::{Mat4, Vec3};

impl SteveModel {
    pub fn update(
        &self,
        queue: &wgpu::Queue,
        feet_pos: Vec3,
        body_yaw: f32,
        head_yaw: f32,
        head_pitch: f32,
        walk_phase: f32,
        limb_swing: f32,
        punch_progress: f32,
        is_sneaking: bool,
    ) {
        let mut vertices = Vec::with_capacity(13 * 24);

        let model_yaw = std::f32::consts::FRAC_PI_2 - body_yaw;
        let sneak_drop = if is_sneaking { 0.12 } else { 0.0 };
        let body_pitch = if is_sneaking { 0.35 } else { 0.0 };

        let root = Mat4::from_translation(feet_pos + Vec3::new(0.0, -sneak_drop, 0.0))
            * Mat4::from_rotation_y(model_yaw);

        let px = 0.0625f32;
        let leg_h = 12.0 * px;
        let torso_h = 12.0 * px;
        let head_s = 8.0 * px;
        let arm_w = 4.0 * px;
        let arm_h = 12.0 * px;

        let swing = walk_phase.sin() * limb_swing;
        let punch_angle = if punch_progress > 0.0 {
            -(punch_progress * std::f32::consts::PI).sin() * 1.45
        } else {
            0.0
        };

        // 1. ТОРС
        let torso_rects = [
            Self::skin_uv(20.0, 9.5, 8.0, 2.0),
            Self::skin_uv(24.0, 14.0, 8.0, 2.0),
            Self::skin_uv(16.0, 9.5, 16.0, 10.5),
            Self::skin_uv(16.0, 9.5, 16.0, 10.5),
            Self::skin_uv(16.0, 9.5, 4.0, 10.5),
            Self::skin_uv(28.0, 9.5, 4.0, 10.5),
        ];

        let torso_pivot = root
            * Mat4::from_translation(Vec3::new(0.0, leg_h, 0.0))
            * Mat4::from_rotation_x(body_pitch);
        Self::push_box(
            &mut vertices,
            torso_pivot,
            Vec3::new(8.0 * px, torso_h, 4.0 * px),
            Vec3::new(0.0, torso_h * 0.5, 0.0),
            torso_rects,
            false,
        );

        // 2. ГОЛОВА
        let head_rects = [
            Self::skin_uv(17.0, 0.2, 14.0, 1.5),
            Self::skin_uv(22.0, 6.8, 6.0, 1.4),
            Self::skin_uv(16.3, 1.6, 15.4, 7.1),
            Self::skin_uv(35.5, 0.2, 10.5, 4.6),
            Self::skin_uv(2.5, 0.2, 10.5, 4.6),
            Self::skin_uv(35.5, 0.2, 10.5, 4.6),
        ];

        let rel_head_yaw = (std::f32::consts::FRAC_PI_2 - head_yaw) - model_yaw;
        let head_pivot = torso_pivot
            * Mat4::from_translation(Vec3::new(0.0, torso_h, 0.0))
            * Mat4::from_rotation_x(-body_pitch)
            * Mat4::from_rotation_y(rel_head_yaw)
            * Mat4::from_rotation_x(-head_pitch);
        Self::push_box(
            &mut vertices,
            head_pivot,
            Vec3::new(head_s, head_s, head_s),
            Vec3::new(0.0, head_s * 0.5, 0.0),
            head_rects,
            false,
        );

        // 3 и 4. РУКИ
        let arm_rects = [
            Self::skin_uv(8.5, 9.8, 7.0, 2.0),
            Self::skin_uv(8.5, 17.0, 7.0, 2.0),
            Self::skin_uv(8.5, 9.8, 7.0, 9.4),
            Self::skin_uv(32.5, 9.8, 7.0, 9.4),
            Self::skin_uv(1.0, 9.8, 6.5, 9.4),
            Self::skin_uv(8.5, 9.8, 7.0, 9.4),
        ];

        let right_arm_pivot = torso_pivot
            * Mat4::from_translation(Vec3::new(-(4.0 * px + arm_w * 0.5), torso_h - 2.0 * px, 0.0))
            * Mat4::from_rotation_x(-swing * 0.95 + punch_angle);
        Self::push_box(
            &mut vertices,
            right_arm_pivot,
            Vec3::new(arm_w, arm_h, 4.0 * px),
            Vec3::new(0.0, -arm_h * 0.5 + 2.0 * px, 0.0),
            arm_rects,
            false,
        );

        let left_arm_pivot = torso_pivot
            * Mat4::from_translation(Vec3::new(4.0 * px + arm_w * 0.5, torso_h - 2.0 * px, 0.0))
            * Mat4::from_rotation_x(swing * 0.95);
        Self::push_box(
            &mut vertices,
            left_arm_pivot,
            Vec3::new(arm_w, arm_h, 4.0 * px),
            Vec3::new(0.0, -arm_h * 0.5 + 2.0 * px, 0.0),
            arm_rects,
            true,
        );

        // 5 и 6. НОГИ
        let leg_rects = [
            Self::skin_uv(16.0, 21.5, 8.0, 2.0),
            Self::skin_uv(16.0, 30.2, 8.0, 1.8),
            Self::skin_uv(16.0, 21.5, 8.0, 10.5),
            Self::skin_uv(40.0, 21.5, 8.0, 10.5),
            Self::skin_uv(8.0, 21.5, 8.0, 10.5),
            Self::skin_uv(24.0, 21.5, 8.0, 10.5),
        ];

        let right_leg_pivot = root
            * Mat4::from_translation(Vec3::new(-2.0 * px, leg_h, 0.0))
            * Mat4::from_rotation_x(swing);
        Self::push_box(
            &mut vertices,
            right_leg_pivot,
            Vec3::new(4.0 * px, leg_h, 4.0 * px),
            Vec3::new(0.0, -leg_h * 0.5, 0.0),
            leg_rects,
            false,
        );

        let left_leg_pivot = root
            * Mat4::from_translation(Vec3::new(2.0 * px, leg_h, 0.0))
            * Mat4::from_rotation_x(-swing);
        Self::push_box(
            &mut vertices,
            left_leg_pivot,
            Vec3::new(4.0 * px, leg_h, 4.0 * px),
            Vec3::new(0.0, -leg_h * 0.5, 0.0),
            leg_rects,
            true,
        );

        self.num_indices.set((vertices.len() / 4 * 6) as u32);
        queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
    }

    pub fn update_inventory_preview(
        &self,
        queue: &wgpu::Queue,
        look_x: f32,
        look_y: f32,
    ) {
        let mut vertices = Vec::with_capacity(13 * 24);

        let body_yaw = std::f32::consts::PI - 0.35 + look_x * 0.35;
        let root = Mat4::from_rotation_y(body_yaw);

        let px = 0.0625f32;
        let leg_h = 12.0 * px;
        let torso_h = 12.0 * px;
        let head_s = 8.0 * px;
        let arm_w = 4.0 * px;
        let arm_h = 12.0 * px;

        let torso_rects = [
            Self::skin_uv(20.0, 9.5, 8.0, 2.0),
            Self::skin_uv(24.0, 14.0, 8.0, 2.0),
            Self::skin_uv(16.0, 9.5, 16.0, 10.5),
            Self::skin_uv(16.0, 9.5, 16.0, 10.5),
            Self::skin_uv(16.0, 9.5, 4.0, 10.5),
            Self::skin_uv(28.0, 9.5, 4.0, 10.5),
        ];
        let torso_pivot = root * Mat4::from_translation(Vec3::new(0.0, leg_h, 0.0));
        Self::push_box(
            &mut vertices,
            torso_pivot,
            Vec3::new(8.0 * px, torso_h, 4.0 * px),
            Vec3::new(0.0, torso_h * 0.5, 0.0),
            torso_rects,
            false,
        );

        let head_rects = [
            Self::skin_uv(17.0, 0.2, 14.0, 1.5),
            Self::skin_uv(22.0, 6.8, 6.0, 1.4),
            Self::skin_uv(16.3, 1.6, 15.4, 7.1),
            Self::skin_uv(35.5, 0.2, 10.5, 4.6),
            Self::skin_uv(2.5, 0.2, 10.5, 4.6),
            Self::skin_uv(35.5, 0.2, 10.5, 4.6),
        ];
        let head_pivot = torso_pivot
            * Mat4::from_translation(Vec3::new(0.0, torso_h, 0.0))
            * Mat4::from_rotation_y(look_x * 0.65)
            * Mat4::from_rotation_x(look_y * 0.55);
        Self::push_box(
            &mut vertices,
            head_pivot,
            Vec3::new(head_s, head_s, head_s),
            Vec3::new(0.0, head_s * 0.5, 0.0),
            head_rects,
            false,
        );

        let arm_rects = [
            Self::skin_uv(8.5, 9.8, 7.0, 2.0),
            Self::skin_uv(8.5, 17.0, 7.0, 2.0),
            Self::skin_uv(8.5, 9.8, 7.0, 9.4),
            Self::skin_uv(32.5, 9.8, 7.0, 9.4),
            Self::skin_uv(1.0, 9.8, 6.5, 9.4),
            Self::skin_uv(8.5, 9.8, 7.0, 9.4),
        ];

        let right_arm_pivot = torso_pivot
            * Mat4::from_translation(Vec3::new(-(4.0 * px + arm_w * 0.5), torso_h - 2.0 * px, 0.0))
            * Mat4::from_rotation_x(0.06);
        Self::push_box(
            &mut vertices,
            right_arm_pivot,
            Vec3::new(arm_w, arm_h, 4.0 * px),
            Vec3::new(0.0, -arm_h * 0.5 + 2.0 * px, 0.0),
            arm_rects,
            false,
        );

        let left_arm_pivot = torso_pivot
            * Mat4::from_translation(Vec3::new(4.0 * px + arm_w * 0.5, torso_h - 2.0 * px, 0.0))
            * Mat4::from_rotation_x(-0.06);
        Self::push_box(
            &mut vertices,
            left_arm_pivot,
            Vec3::new(arm_w, arm_h, 4.0 * px),
            Vec3::new(0.0, -arm_h * 0.5 + 2.0 * px, 0.0),
            arm_rects,
            true,
        );

        let leg_rects = [
            Self::skin_uv(16.0, 21.5, 8.0, 2.0),
            Self::skin_uv(16.0, 30.2, 8.0, 1.8),
            Self::skin_uv(16.0, 21.5, 8.0, 10.5),
            Self::skin_uv(40.0, 21.5, 8.0, 10.5),
            Self::skin_uv(8.0, 21.5, 8.0, 10.5),
            Self::skin_uv(24.0, 21.5, 8.0, 10.5),
        ];

        let right_leg_pivot = root * Mat4::from_translation(Vec3::new(-2.0 * px, leg_h, 0.0));
        Self::push_box(
            &mut vertices,
            right_leg_pivot,
            Vec3::new(4.0 * px, leg_h, 4.0 * px),
            Vec3::new(0.0, -leg_h * 0.5, 0.0),
            leg_rects,
            false,
        );

        let left_leg_pivot = root * Mat4::from_translation(Vec3::new(2.0 * px, leg_h, 0.0));
        Self::push_box(
            &mut vertices,
            left_leg_pivot,
            Vec3::new(4.0 * px, leg_h, 4.0 * px),
            Vec3::new(0.0, -leg_h * 0.5, 0.0),
            leg_rects,
            true,
        );

        self.num_indices.set((vertices.len() / 4 * 6) as u32);
        queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
    }
}