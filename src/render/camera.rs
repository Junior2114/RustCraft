use crate::{
    assets::{EmissiveMode, TextureId},
    lighting::{PointLightSet, MAX_POINT_LIGHTS},
};
use glam::{Mat4, Vec3};
use std::sync::OnceLock;

/// Максимум самосветящихся слоёв, передаваемых в шейдер. Должен совпадать
/// с размером массива `emissive_layers` в `shader.wgsl`.
pub const MAX_EMISSIVE_LAYERS: usize = 4;

#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniform {
    pub view_proj: [[f32; 4]; 4],
    pub light_view_proj: [[f32; 4]; 4],
    pub camera_pos: [f32; 4], // xyz: позиция камеры, w: brightness (0.0 .. 1.0)
    pub fog_params: [f32; 4], // x: fog_start, y: fog_end, z: fog_enabled, w: shadows_enabled
    pub sun_dir: [f32; 4],    // xyz: sun_dir, w: daylight (0.0 .. 1.0)
    pub break_state: [f32; 4],
    pub lighting_params: [f32; 4], // x: sky_exposure, y: количество emissive-слоёв
    pub light_positions: [[f32; 4]; MAX_POINT_LIGHTS], // xyz: позиция, w: радиус
    pub light_colors: [[f32; 4]; MAX_POINT_LIGHTS], // rgb: цвет * яркость
    pub light_params: [f32; 4],    // x: количество источников
    // x: слой, y: сила свечения, z: режим (0 — Constant, 1 — Flame), w: резерв
    pub emissive_layers: [[f32; 4]; MAX_EMISSIVE_LAYERS],
}

/// Таблица самосвечения собирается один раз из метаданных `TextureId`:
/// добавление нового светящегося слоя не требует правок шейдера.
pub(crate) fn emissive_uniform_data() -> &'static ([[f32; 4]; MAX_EMISSIVE_LAYERS], f32) {
    static DATA: OnceLock<([[f32; 4]; MAX_EMISSIVE_LAYERS], f32)> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut layers = [[0.0; 4]; MAX_EMISSIVE_LAYERS];
        let mut count = 0usize;
        for id in TextureId::ALL {
            let Some((strength, mode)) = id.emissive() else {
                continue;
            };
            if count < MAX_EMISSIVE_LAYERS {
                layers[count] = [
                    id.layer() as f32,
                    strength,
                    match mode {
                        EmissiveMode::Constant => 0.0,
                        EmissiveMode::Flame => 1.0,
                    },
                    0.0,
                ];
                count += 1;
            }
        }
        (layers, count as f32)
    })
}

#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct SkyUniform {
    pub inv_view_proj: [[f32; 4]; 4],
    pub sun_dir_time: [f32; 4], // xyz: sun_dir, w: elapsed_time
    pub cloud_params: [f32; 4], // x: cloud_quality (0, 1, 2)
}

/// Параметры кадра для `Camera::build_uniform`: сгруппированы в структуру,
/// чтобы добавление настройки не раздувало сигнатуру.
pub struct CameraUniformParams<'a> {
    pub render_distance: i32,
    pub fog_enabled: bool,
    pub shadows_enabled: bool,
    pub shadow_resolution: u32,
    pub time_of_day: f32,
    pub break_state: [f32; 4],
    pub brightness: f32,
    pub sky_exposure: f32,
    /// Секунды с запуска: используется для анимации воды.
    pub elapsed_time: f32,
    pub point_lights: &'a PointLightSet,
}

pub struct Camera {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub aspect: f32,
    pub fovy: f32,
    pub znear: f32,
    pub invert_view: bool,
    /// Крен камеры при получении урона (радианы), как hurtcam в Minecraft.
    pub hurt_roll: f32,
    /// Короткая дрожь камеры по тангажу и рысканию при уроне.
    pub hurt_pitch: f32,
    pub hurt_yaw: f32,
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
            hurt_roll: 0.0,
            hurt_pitch: 0.0,
            hurt_yaw: 0.0,
        }
    }

    pub fn clear_hurt_shake(&mut self) {
        self.hurt_roll = 0.0;
        self.hurt_pitch = 0.0;
        self.hurt_yaw = 0.0;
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
        let mut view =
            glam::camera::rh::view::look_at_mat4(self.position, self.position + dir, Vec3::Y);
        if self.hurt_roll != 0.0 || self.hurt_pitch != 0.0 || self.hurt_yaw != 0.0 {
            // Тряска применяется в пространстве камеры: крен вокруг оси
            // взгляда и лёгкие довороты, не меняя направление движения игрока.
            let roll = Mat4::from_rotation_z(self.hurt_roll);
            let pitch = Mat4::from_rotation_x(self.hurt_pitch);
            let yaw = Mat4::from_rotation_y(self.hurt_yaw);
            view = yaw * pitch * roll * view;
        }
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

    /// Матрица теневого прохода вокруг игрока.
    ///
    /// На Android ортопроекция уже (48 блоков вместо 64), поэтому теневой
    /// растр занимает меньше чанков и не тратит бумагу на дальние углы.
    pub fn build_light_view_proj(&self, time_of_day: f32, shadow_resolution: u32) -> Mat4 {
        let (sun_dir, _) = Self::sun_direction_and_daylight(time_of_day);
        let active_light_dir = if sun_dir.y > -0.1 {
            sun_dir
        } else {
            let mut moon_dir = -sun_dir;
            moon_dir.y = moon_dir.y.max(0.25);
            moon_dir.normalize()
        };
        let shadow_radius = if cfg!(target_os = "android") {
            48.0_f32
        } else {
            64.0_f32
        };
        let res = shadow_resolution.max(512) as f32;
        let texel_size = (shadow_radius * 2.0) / res;

        let center_x = (self.position.x / texel_size).floor() * texel_size;
        let center_z = (self.position.z / texel_size).floor() * texel_size;
        let shadow_target = Vec3::new(center_x, 20.0, center_z);

        let light_pos = shadow_target + active_light_dir * 120.0;
        let light_view = glam::camera::rh::view::look_at_mat4(light_pos, shadow_target, Vec3::Y);
        let light_proj = glam::camera::rh::proj::directx::orthographic(
            -shadow_radius,
            shadow_radius,
            -shadow_radius,
            shadow_radius,
            1.0,
            260.0,
        );
        light_proj * light_view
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

    pub fn build_uniform(&self, params: CameraUniformParams<'_>) -> CameraUniform {
        let CameraUniformParams {
            render_distance,
            fog_enabled,
            shadows_enabled,
            shadow_resolution,
            time_of_day,
            break_state,
            brightness,
            sky_exposure,
            elapsed_time,
            point_lights,
        } = params;
        let max_dist = (render_distance as f32) * 16.0;
        let fog_end = (max_dist - 8.0).max(24.0);
        let fog_start = (fog_end * 0.65).max(12.0);

        let (sun_dir, daylight) = Self::sun_direction_and_daylight(time_of_day);

        let light_view_proj = if shadows_enabled {
            self.build_light_view_proj(time_of_day, shadow_resolution)
                .to_cols_array_2d()
        } else {
            Mat4::IDENTITY.to_cols_array_2d()
        };

        let (light_positions, light_colors, light_count) = point_lights.gpu_data();
        let (emissive_layers, emissive_count) = *emissive_uniform_data();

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
            lighting_params: [
                sky_exposure.clamp(0.0, 1.0),
                emissive_count,
                elapsed_time,
                0.0,
            ],
            light_positions,
            light_colors,
            light_params: [light_count, 0.0, 0.0, 0.0],
            emissive_layers,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_uniform_matches_wgsl_alignment() {
        assert_eq!(std::mem::size_of::<CameraUniform>() % 16, 0);
        let (layers, count) = *emissive_uniform_data();
        assert_eq!(count as usize, 4);
        assert_eq!(layers[0][0] as u32, TextureId::FurnaceFrontOn.layer());
        assert_eq!(layers[1][0] as u32, TextureId::Torch.layer());
        assert_eq!(layers[1][2], 1.0);
        assert_eq!(layers[2][0] as u32, TextureId::TorchFlame.layer());
        assert_eq!(layers[3][0] as u32, TextureId::Lantern.layer());
        assert_eq!(layers[3][2], 1.0);
    }
}
