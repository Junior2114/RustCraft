use crate::cube::Vertex;
use glam::{Mat4, Vec3};

pub struct MeshBuilder;

impl MeshBuilder {
    pub fn push_box(
        vertices: &mut Vec<Vertex>,
        transform: Mat4,
        half: Vec3,
        face_uvs: [[f32; 4]; 6],
        tex_layer: u32,
    ) {
        let faces = [
            (tex_layer, face_uvs[0]),
            (tex_layer, face_uvs[1]),
            (tex_layer, face_uvs[2]),
            (tex_layer, face_uvs[3]),
            (tex_layer, face_uvs[4]),
            (tex_layer, face_uvs[5]),
        ];
        Self::push_box_faces(vertices, transform, half, faces);
    }

    /// Объёмный бокс, у каждой грани которого свой слой текстуры и UV-прямоугольник.
    /// Порядок граней: 0 — верх (+Y), 1 — низ (-Y), 2 — перед (+Z), 3 — зад (-Z),
    /// 4 — право (+X), 5 — лево (-X).
    pub fn push_box_faces(
        vertices: &mut Vec<Vertex>,
        transform: Mat4,
        half: Vec3,
        faces_uv: [(u32, [f32; 4]); 6],
    ) {
        let (hx, hy, hz) = (half.x, half.y, half.z);
        let local_faces: [([Vec3; 4], u32); 6] = [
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

        let corner_uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

        for (idx, (corners, face_id)) in local_faces.iter().enumerate() {
            let (tex_layer, uv_rect) = faces_uv[idx];
            for k in 0..4 {
                let world_pos = transform.transform_point3(corners[k]);
                vertices.push(Vertex {
                    position: world_pos.to_array(),
                    tex_coords: corner_uvs[k],
                    face_id: *face_id,
                    tex_layer,
                    uv_rect,
                    tint: [1.0, 1.0, 1.0, 1.0],
                });
            }
        }
    }

    /// Квад в локальном пространстве transform (без трансформации вершин,
    /// позиции уже в нужной системе координат вызывающего кода).
    pub fn push_quad_raw(
        vertices: &mut Vec<Vertex>,
        corners: [[f32; 3]; 4],
        tex_coords: [[f32; 2]; 4],
        face_id: u32,
        tex_layer: u32,
        uv_rect: [f32; 4],
    ) {
        for k in 0..4 {
            vertices.push(Vertex {
                position: corners[k],
                tex_coords: tex_coords[k],
                face_id,
                tex_layer,
                uv_rect,
                tint: [1.0, 1.0, 1.0, 1.0],
            });
        }
    }

    /// Строит объёмную 3D-модель плоского предмета по контуру непрозрачных пикселей 16x16
    pub fn push_extruded_item(
        vertices: &mut Vec<Vertex>,
        transform: Mat4,
        tex_layer: u32,
        uv_rect: [f32; 4],
        img: &image::RgbaImage,
        scale: f32,
    ) {
        let (w, h) = img.dimensions();
        let is_opaque = |px: i32, py: i32| -> bool {
            if !(0..16).contains(&px) || !(0..16).contains(&py) || w == 0 || h == 0 {
                return false;
            }
            let sx = ((px as u32 * w) / 16).min(w - 1);
            let sy = ((py as u32 * h) / 16).min(h - 1);
            img.get_pixel(sx, sy)[3] > 128
        };

        let px_size = scale / 16.0;
        let hz = (scale * 0.0625) * 0.5;
        let u0 = uv_rect[0];
        let v0 = uv_rect[1];
        let du = uv_rect[2] - u0;
        let dv = uv_rect[3] - v0;

        for py in 0..16i32 {
            for px in 0..16i32 {
                if !is_opaque(px, py) {
                    continue;
                }

                let x0 = (px as f32 - 8.0) * px_size;
                let x1 = x0 + px_size;
                let y1 = (8.0 - py as f32) * px_size;
                let y0 = y1 - px_size;

                let pu0 = u0 + (px as f32 / 16.0) * du;
                let pu1 = u0 + ((px + 1) as f32 / 16.0) * du;
                let pv0 = v0 + (py as f32 / 16.0) * dv;
                let pv1 = v0 + ((py + 1) as f32 / 16.0) * dv;
                let pixel_uv = [pu0, pv0, pu1, pv1];

                let mut emit = |corners: [Vec3; 4], face_id: u32| {
                    let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
                    for k in 0..4 {
                        vertices.push(Vertex {
                            position: transform.transform_point3(corners[k]).to_array(),
                            tex_coords: uvs[k],
                            face_id,
                            tex_layer,
                            uv_rect: pixel_uv,
                            tint: [1.0, 1.0, 1.0, 1.0],
                        });
                    }
                };

                // Передняя и задняя грани (+Z и -Z)
                emit(
                    [
                        Vec3::new(x0, y0, hz),
                        Vec3::new(x1, y0, hz),
                        Vec3::new(x1, y1, hz),
                        Vec3::new(x0, y1, hz),
                    ],
                    2,
                );
                emit(
                    [
                        Vec3::new(x1, y0, -hz),
                        Vec3::new(x0, y0, -hz),
                        Vec3::new(x0, y1, -hz),
                        Vec3::new(x1, y1, -hz),
                    ],
                    3,
                );

                // Торцы по контуру пикселя
                if !is_opaque(px, py - 1) {
                    emit(
                        [
                            Vec3::new(x0, y1, -hz),
                            Vec3::new(x0, y1, hz),
                            Vec3::new(x1, y1, hz),
                            Vec3::new(x1, y1, -hz),
                        ],
                        0,
                    );
                }
                if !is_opaque(px, py + 1) {
                    emit(
                        [
                            Vec3::new(x0, y0, hz),
                            Vec3::new(x0, y0, -hz),
                            Vec3::new(x1, y0, -hz),
                            Vec3::new(x1, y0, hz),
                        ],
                        1,
                    );
                }
                if !is_opaque(px + 1, py) {
                    emit(
                        [
                            Vec3::new(x1, y0, hz),
                            Vec3::new(x1, y0, -hz),
                            Vec3::new(x1, y1, -hz),
                            Vec3::new(x1, y1, hz),
                        ],
                        4,
                    );
                }
                if !is_opaque(px - 1, py) {
                    emit(
                        [
                            Vec3::new(x0, y0, -hz),
                            Vec3::new(x0, y0, hz),
                            Vec3::new(x0, y1, hz),
                            Vec3::new(x0, y1, -hz),
                        ],
                        5,
                    );
                }
            }
        }
    }
}
