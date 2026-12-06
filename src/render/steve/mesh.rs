use super::SteveModel;
use crate::cube::Vertex;
use glam::{Mat4, Vec3};

impl SteveModel {
    /// Переводит пиксельный прямоугольник [x, y, w, h] на сетке скина 64x32 в [u0, v0, u1, v1]
    #[inline]
    pub(super) fn skin_uv(x: f32, y: f32, w: f32, h: f32) -> [f32; 4] {
        const EPS_U: f32 = 0.001;
        const EPS_V: f32 = 0.002;
        [
            x / 64.0 + EPS_U,
            y / 32.0 + EPS_V,
            (x + w) / 64.0 - EPS_U,
            (y + h) / 32.0 - EPS_V,
        ]
    }

    pub fn push_extruded_item(
        vertices: &mut Vec<Vertex>,
        transform: Mat4,
        tex_layer: u32,
        uv_rect: [f32; 4],
        img: &image::RgbaImage,
        size: f32,
    ) {
        let half = size * 0.5;
        let depth = size / 16.0;
        let hz = depth * 0.5;

        let mut push_quad = |corners: [Vec3; 4], uvs: [[f32; 2]; 4], face_id: u32| {
            for k in 0..4 {
                let wp = transform.transform_point3(corners[k]);
                vertices.push(Vertex {
                    position: wp.to_array(),
                    tex_coords: uvs[k],
                    face_id,
                    tex_layer,
                    uv_rect,
                });
            }
        };

        // 1. Передняя (+Z) и задняя (-Z) грани целиком
        push_quad(
            [
                Vec3::new(-half, -half, hz),
                Vec3::new(half, -half, hz),
                Vec3::new(half, half, hz),
                Vec3::new(-half, half, hz),
            ],
            [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
            2,
        );
        push_quad(
            [
                Vec3::new(half, -half, -hz),
                Vec3::new(-half, -half, -hz),
                Vec3::new(-half, half, -hz),
                Vec3::new(half, half, -hz),
            ],
            [[1.0, 1.0], [0.0, 1.0], [0.0, 0.0], [1.0, 0.0]],
            3,
        );

        // 2. Выдавливаем боковые торцы по сетке 16x16 пикселей
        let is_opaque = |px: i32, py: i32| -> bool {
            if px < 0 || px >= 16 || py < 0 || py >= 16 {
                return false;
            }
            img.get_pixel((px * 2) as u32, (py * 2) as u32)[3] > 128
        };

        let step = size / 16.0;
        for py in 0..16i32 {
            for px in 0..16i32 {
                if !is_opaque(px, py) {
                    continue;
                }

                let x0 = -half + px as f32 * step;
                let x1 = x0 + step;
                let y1 = half - py as f32 * step;
                let y0 = y1 - step;

                let uc = (px as f32 + 0.5) / 16.0;
                let vc = (py as f32 + 0.5) / 16.0;
                let pix_uv = [[uc, vc]; 4];

                if !is_opaque(px, py - 1) {
                    push_quad(
                        [
                            Vec3::new(x0, y1, -hz),
                            Vec3::new(x0, y1, hz),
                            Vec3::new(x1, y1, hz),
                            Vec3::new(x1, y1, -hz),
                        ],
                        pix_uv,
                        0,
                    );
                }
                if !is_opaque(px, py + 1) {
                    push_quad(
                        [
                            Vec3::new(x0, y0, hz),
                            Vec3::new(x0, y0, -hz),
                            Vec3::new(x1, y0, -hz),
                            Vec3::new(x1, y0, hz),
                        ],
                        pix_uv,
                        1,
                    );
                }
                if !is_opaque(px + 1, py) {
                    push_quad(
                        [
                            Vec3::new(x1, y0, hz),
                            Vec3::new(x1, y0, -hz),
                            Vec3::new(x1, y1, -hz),
                            Vec3::new(x1, y1, hz),
                        ],
                        pix_uv,
                        4,
                    );
                }
                if !is_opaque(px - 1, py) {
                    push_quad(
                        [
                            Vec3::new(x0, y0, -hz),
                            Vec3::new(x0, y0, hz),
                            Vec3::new(x0, y1, hz),
                            Vec3::new(x0, y1, -hz),
                        ],
                        pix_uv,
                        5,
                    );
                }
            }
        }
    }
    pub(super) fn push_box(
        vertices: &mut Vec<Vertex>,
        transform: Mat4,
        size: Vec3,
        pivot_off: Vec3,
        face_rects_in: [[f32; 4]; 6],
        mirror_x: bool,
    ) {
        Self::push_layered_box(
            vertices,
            transform,
            size,
            pivot_off,
            6,
            face_rects_in,
            mirror_x,
        );
    }

    pub(super) fn push_layered_box(
        vertices: &mut Vec<Vertex>,
        transform: Mat4,
        size: Vec3,
        pivot_off: Vec3,
        tex_layer: u32,
        face_rects_in: [[f32; 4]; 6],
        mirror_x: bool,
    ) {
        let mut face_rects = face_rects_in;
        if mirror_x {
            face_rects.swap(4, 5);
        }

        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;

        let faces: [([Vec3; 4], u32); 6] = [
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

        let uvs = if mirror_x {
            [[1.0, 1.0], [0.0, 1.0], [0.0, 0.0], [1.0, 0.0]]
        } else {
            [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]
        };

        for (face_idx, (corners, face_id)) in faces.iter().enumerate() {
            let uv_rect = face_rects[face_idx];
            if uv_rect[2] <= 0.0 {
                continue;
            }
            for i in 0..4 {
                let world_pos = transform.transform_point3(corners[i] + pivot_off);
                vertices.push(Vertex {
                    position: world_pos.to_array(),
                    tex_coords: uvs[i],
                    face_id: *face_id,
                    tex_layer,
                    uv_rect,
                });
            }
        }
    }
}