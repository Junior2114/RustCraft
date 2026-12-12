//! Общие типы освещения.
//!
//! Этот модуль не знает ничего о блоках и игровом мире: он только описывает
//! точечные источники света в формате, который удобно отправлять в шейдер.
//! Благодаря этому новые источники (факелы, лава, светящиеся кристаллы) можно
//! добавлять, не меняя структуру uniform-буфера и шейдер.

use glam::Vec3;

/// Максимум точечных источников в одном кадре.
/// Значение должно совпадать с размером массива в `shader.wgsl`.
pub const MAX_POINT_LIGHTS: usize = 8;

/// Точечный источник света с линейным радиусом затухания.
#[derive(Clone, Copy, Debug)]
pub struct PointLight {
    pub position: Vec3,
    pub color: Vec3,
    pub radius: f32,
    pub intensity: f32,
}

impl PointLight {
    /// Выключенный источник. Используется для заполнения пустых слотов.
    pub const OFF: Self = Self {
        position: Vec3::ZERO,
        color: Vec3::ZERO,
        radius: 0.0,
        intensity: 0.0,
    };

    /// Раскладывает свет на две vec4 для GPU:
    /// `position.xyz + radius` и `color.rgb * intensity`.
    #[inline]
    pub fn to_uniform(self) -> ([f32; 4], [f32; 4]) {
        let color = (self.color * self.intensity).to_array();
        (
            [
                self.position.x,
                self.position.y,
                self.position.z,
                self.radius.max(0.001),
            ],
            [color[0], color[1], color[2], 0.0],
        )
    }
}

/// Набор активных источников света, который передаётся в камеру/шейдер.
#[derive(Clone, Copy, Debug)]
pub struct PointLightSet {
    pub lights: [PointLight; MAX_POINT_LIGHTS],
    pub count: u32,
}

impl PointLightSet {
    pub const EMPTY: Self = Self {
        lights: [PointLight::OFF; MAX_POINT_LIGHTS],
        count: 0,
    };

    /// Добавляет источник, пока есть свободные слоты. Лишние источники
    /// отбрасываются, а не ломают кадр.
    #[inline]
    pub fn push(&mut self, light: PointLight) {
        if (self.count as usize) < MAX_POINT_LIGHTS {
            self.lights[self.count as usize] = light;
            self.count += 1;
        }
    }

    /// Готовые данные для `CameraUniform`.
    #[inline]
    pub fn gpu_data(&self) -> ([[f32; 4]; MAX_POINT_LIGHTS], [[f32; 4]; MAX_POINT_LIGHTS], f32) {
        let mut positions = [[0.0; 4]; MAX_POINT_LIGHTS];
        let mut colors = [[0.0; 4]; MAX_POINT_LIGHTS];
        for (i, light) in self
            .lights
            .iter()
            .take(self.count as usize)
            .enumerate()
        {
            let (position, color) = light.to_uniform();
            positions[i] = position;
            colors[i] = color;
        }
        (positions, colors, self.count as f32)
    }
}
