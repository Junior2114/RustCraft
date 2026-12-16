use crate::lighting::{PointLightSet, MAX_POINT_LIGHTS};
use glam::{Mat4, Vec3};

#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniform {
    pub view_proj: [[f32; 4]; 4],
    pub light_view_proj: [[f32; 4]; 4],
    pub camera_pos: [f32; 4], // xyz: позиция камеры, w: brightness (0.0 .. 1.0)
    pub fog_params: [f32; 4], // x: fog_start, y: fog_end, z: fog_enabled, w: shadows_enabled
    pub sun_dir: [f32; 4],    // xyz: sun_dir, w: daylight (0.0 .. 1.0)
    pub break_state: [f32; 4],
    pub lighting_params: [f32; 4], // x: sky_exposure (0.0 в пещере .. 1.0 под небом)
    pub light_positions: [[f32; 4]; MAX_POINT_LIGHTS], // xyz: позиция, w: радиус
    pub light_colors: [[f32; 4]; MAX_POINT_LIGHTS], // rgb: цвет * яркость
    pub light_params: [f32; 4],    // x: количество источников
}

#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct SkyUniform {
    pub inv_view_proj: [[f32; 4]; 4],
    pub sun_dir_time: [f32; 4], // xyz: sun_dir, w: elapsed_time
    pub cloud_params: [f32; 4], // x: cloud_quality (0, 1, 2)
}

pub struct Camera {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub aspect: f32,
    pub fovy: f32,
    pub znear: f32,
    pub invert_view: bool,
}

impl Camera {
    pub fn new(position: Vec3, yaw_deg: f32, pitch_deg: f32, width: u32, height: u32) -> Self {
        Self {
            position,
            yaw: yaw_deg.to_radians(),
            pitch: pitch_deg.to_radians(),
            aspect: width as f32 / height.max(1) as f32,
            fovy: 75.0_f32.to_radians(),
            znear: 0.1,
            invert_view: false,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.aspect = width as f32 / height.max(1) as f32;
    }

    pub fn forward(&self) -> Vec3 {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.sin_cos();
        Vec3::new(cos_yaw * cos_pitch, sin_pitch, sin_yaw * cos_pitch).normalize()
    }

    pub fn forward_flat(&self) -> Vec3 {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        Vec3::new(cos_yaw, 0.0, sin_yaw).normalize()
    }

    pub fn right(&self) -> Vec3 {
        self.forward_flat().cross(Vec3::Y).normalize()
    }

    pub fn build_view_projection_matrix(&self) -> Mat4 {
        let dir = if self.invert_view {
            -self.forward()
        } else {
            self.forward()
        };
        let view =
            glam::camera::rh::view::look_at_mat4(self.position, self.position + dir, Vec3::Y);
        let proj = glam::camera::rh::proj::directx::perspective_infinite(
            self.fovy,
            self.aspect,
            self.znear,
        );
        proj * view
    }

    pub fn sun_direction_and_daylight(time_of_day: f32) -> (Vec3, f32) {
        // time_of_day в диапазоне 0.0 .. 1.0:
        // 0.25 (06:00) — рассвет, 0.50 (12:00) — полдень, 0.75 (18:00) — закат, 0.0 (00:00) — полночь
        let angle = (time_of_day - 0.25) * std::f32::consts::TAU;
        let sun_dir = Vec3::new(angle.cos() * 0.85, angle.sin(), 0.35).normalize();
        let daylight = ((sun_dir.y + 0.15) / 0.40).clamp(0.0, 1.0);
        (sun_dir, daylight)
    }

    pub fn build_sky_uniform(
        &self,
        elapsed_time: f32,
        time_of_day: f32,
        cloud_quality: u8,
    ) -> SkyUniform {
        let inv_vp = self.build_view_projection_matrix().inverse();
        let (sun_dir, _) = Self::sun_direction_and_daylight(time_of_day);
        SkyUniform {
            inv_view_proj: inv_vp.to_cols_array_2d(),
            sun_dir_time: [sun_dir.x, sun_dir.y, sun_dir.z, elapsed_time],
            cloud_params: [cloud_quality as f32, 0.0, 0.0, 0.0],
        }
    }

    #[allow(clippy::too_many_arguments)] // параметры юниформа камеры; группировка в структуру — отдельный рефакторинг
    pub fn build_uniform(
        &self,
        render_distance: i32,
        fog_enabled: bool,
        shadows_enabled: bool,
        shadow_resolution: u32,
        time_of_day: f32,
        break_state: [f32; 4],
        brightness: f32,
        sky_exposure: f32,
        point_lights: &PointLightSet,
    ) -> CameraUniform {
        let max_dist = (render_distance as f32) * 16.0;
        let fog_end = (max_dist - 8.0).max(24.0);
        let fog_start = (fog_end * 0.65).max(12.0);

        let (sun_dir, daylight) = Self::sun_direction_and_daylight(time_of_day);
        let active_light_dir = if sun_dir.y > -0.1 {
            sun_dir
        } else {
            let mut moon_dir = -sun_dir;
            moon_dir.y = moon_dir.y.max(0.25);
            moon_dir.normalize()
        };

        let light_view_proj = if shadows_enabled {
            let shadow_radius = 64.0f32;
            let res = shadow_resolution.max(512) as f32;
            let texel_size = (shadow_radius * 2.0) / res;

            let center_x = (self.position.x / texel_size).floor() * texel_size;
            let center_z = (self.position.z / texel_size).floor() * texel_size;
            let shadow_target = Vec3::new(center_x, 20.0, center_z);

            let light_pos = shadow_target + active_light_dir * 120.0;
            let light_view =
                glam::camera::rh::view::look_at_mat4(light_pos, shadow_target, Vec3::Y);
            let light_proj = glam::camera::rh::proj::directx::orthographic(
                -shadow_radius,
                shadow_radius,
                -shadow_radius,
                shadow_radius,
                1.0,
                260.0,
            );
            (light_proj * light_view).to_cols_array_2d()
        } else {
            Mat4::IDENTITY.to_cols_array_2d()
        };

        let (light_positions, light_colors, light_count) = point_lights.gpu_data();

        CameraUniform {
            view_proj: self.build_view_projection_matrix().to_cols_array_2d(),
            light_view_proj,
            camera_pos: [
                self.position.x,
                self.position.y,
                self.position.z,
                brightness,
            ],
            fog_params: [
                fog_start,
                fog_end,
                if fog_enabled { 1.0 } else { 0.0 },
                if shadows_enabled { 1.0 } else { 0.0 },
            ],
            sun_dir: [sun_dir.x, sun_dir.y, sun_dir.z, daylight],
            break_state,
            lighting_params: [sky_exposure.clamp(0.0, 1.0), 0.0, 0.0, 0.0],
            light_positions,
            light_colors,
            light_params: [light_count, 0.0, 0.0, 0.0],
        }
    }
}
