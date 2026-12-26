use crate::{assets::TextureId, block::BlockType, cube::Vertex, mesh_builder::MeshBuilder};
use glam::{Mat4, Vec3};

/// Один сундук: корпус, крышка и 3D-замок — по 6 квадов каждый.
/// Каждый квад продублирован копией с обратным порядком вершин,
/// чтобы изнутри сундука (при открытой крышке) были видны стены.
pub const QUADS_PER_CHEST: usize = 36;
pub const VERTICES_PER_CHEST: usize = QUADS_PER_CHEST * 4;
pub const INDICES_PER_CHEST: usize = QUADS_PER_CHEST * 6;

const ATLAS: f32 = 64.0;
const EPS: f32 = 0.01;

/// Половина большого сундука. В ванильном Minecraft `left` — это половина,
/// которая находится восточнее при взгляде с юга (её шов на западной стороне).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ChestHalf {
    Left,
    Right,
}

/// Прямоугольник атласа `normal*.png` в UV-координатах (без инверсий).
fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> [f32; 4] {
    [
        (x0 + EPS) / ATLAS,
        (y0 + EPS) / ATLAS,
        (x1 - EPS) / ATLAS,
        (y1 - EPS) / ATLAS,
    ]
}

/// UV-углы граней в порядке вершин `MeshBuilder::push_box`, точно как в
/// ванильном `ModelPart.Cube`/`ModelBox`:
/// боковые грани развёрнуты на 180°, верх и низ — по правилам развёртки коробки.
const TOP_UVS: [[f32; 2]; 4] = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
const BOTTOM_UVS: [[f32; 2]; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
const SIDE_UVS: [[f32; 2]; 4] = [[1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0]];

/// Атласные регионы граней коробки `w×h×d` с `texOffs(u, v)`.
/// Порядок граней: +Y, -Y, +Z, -Z, +X, -X.
fn box_face_rects(u: f32, v: f32, w: f32, h: f32, d: f32) -> [[f32; 4]; 6] {
    [
        rect(u + d + w, v, u + d + w + w, v + d), // +Y
        rect(u + d, v, u + d + w, v + d),         // -Y
        rect(u + d + w + d, v + d, u + d + w + d + w, v + d + h), // +Z
        rect(u + d, v + d, u + d + w, v + d + h), // -Z
        rect(u + d + w, v + d, u + d + w + d, v + d + h), // +X
        rect(u, v + d, u + d, v + d + h),         // -X
    ]
}

fn chest_yaw(block: BlockType) -> f32 {
    match block {
        BlockType::Chest => 0.0,
        BlockType::ChestNorth => std::f32::consts::PI,
        BlockType::ChestEast => std::f32::consts::FRAC_PI_2,
        BlockType::ChestWest => -std::f32::consts::FRAC_PI_2,
        _ => 0.0,
    }
}

/// Один текстурированный квад локальной модели сундука (18 квадов:
/// корпус, крышка и замок). Координаты — в долях блока: центр по X/Z в нуле,
/// низ на y = 0, перед (+Z) с замком.
#[derive(Copy, Clone, Debug)]
pub struct ChestQuad {
    pub corners: [Vec3; 4],
    pub face_id: u32,
    pub uv_rect: [f32; 4],
    /// UV-координаты четырёх углов внутри `uv_rect` (0 = левый/верхний край).
    pub tex_coords: [[f32; 2]; 4],
}

/// Строит локальную геометрию сундука (без боковых стенок-дублей).
/// Возвращает слой атласа и квады; используется рендером в мире, в руке,
/// у выпавших предметов и для изометрической иконки инвентаря.
/// Возвращает фиксированный массив (18 квадов: корпус 6 + крышка 6 + замок 6),
/// чтобы не аллоцировать Vec на каждый сундук каждый кадр.
pub fn local_quads(open: f32, half: Option<ChestHalf>) -> (u32, [ChestQuad; 18]) {
    // Все размеры и позиции — в ванильных пикселях модели (1/16 блока),
    // уже относительно центра блока по X/Z и земли по Y.
    let (layer, body_min, body_dims, lid_min, lid_dims, latch_min, latch_dims) = match half {
        None => (
            TextureId::ChestNormal.layer(),
            Vec3::new(-7.0, 0.0, -7.0),
            Vec3::new(14.0, 10.0, 14.0),
            Vec3::new(-7.0, 9.0, -7.0),
            Vec3::new(14.0, 5.0, 14.0),
            Vec3::new(-1.0, 7.0, 7.0),
            Vec3::new(2.0, 4.0, 1.0),
        ),
        Some(ChestHalf::Left) => (
            TextureId::ChestLeft.layer(),
            Vec3::new(-8.0, 0.0, -7.0),
            Vec3::new(15.0, 10.0, 14.0),
            Vec3::new(-8.0, 9.0, -7.0),
            Vec3::new(15.0, 5.0, 14.0),
            Vec3::new(-8.0, 7.0, 7.0),
            Vec3::new(1.0, 4.0, 1.0),
        ),
        Some(ChestHalf::Right) => (
            TextureId::ChestRight.layer(),
            Vec3::new(-7.0, 0.0, -7.0),
            Vec3::new(15.0, 10.0, 14.0),
            Vec3::new(-7.0, 9.0, -7.0),
            Vec3::new(15.0, 5.0, 14.0),
            Vec3::new(7.0, 7.0, 7.0),
            Vec3::new(1.0, 4.0, 1.0),
        ),
    };

    let empty_quad = ChestQuad {
        corners: [Vec3::ZERO; 4],
        face_id: 0,
        uv_rect: [0.0; 4],
        tex_coords: [[0.0; 2]; 4],
    };
    let mut quads = [empty_quad; 18];
    let mut n = 0;

    let push_vanilla_box =
        |quads: &mut [ChestQuad], n: &mut usize, min: Vec3, dims: Vec3, u: f32, v: f32| {
            let max = min + dims;
            let (x0, y0, z0) = (min.x, min.y, min.z);
            let (x1, y1, z1) = (max.x, max.y, max.z);
            let corners_px: [[Vec3; 4]; 6] = [
                // +Y
                [
                    Vec3::new(x0, y1, z0),
                    Vec3::new(x0, y1, z1),
                    Vec3::new(x1, y1, z1),
                    Vec3::new(x1, y1, z0),
                ],
                // -Y
                [
                    Vec3::new(x0, y0, z1),
                    Vec3::new(x0, y0, z0),
                    Vec3::new(x1, y0, z0),
                    Vec3::new(x1, y0, z1),
                ],
                // +Z
                [
                    Vec3::new(x0, y0, z1),
                    Vec3::new(x1, y0, z1),
                    Vec3::new(x1, y1, z1),
                    Vec3::new(x0, y1, z1),
                ],
                // -Z
                [
                    Vec3::new(x1, y0, z0),
                    Vec3::new(x0, y0, z0),
                    Vec3::new(x0, y1, z0),
                    Vec3::new(x1, y1, z0),
                ],
                // +X
                [
                    Vec3::new(x1, y0, z1),
                    Vec3::new(x1, y0, z0),
                    Vec3::new(x1, y1, z0),
                    Vec3::new(x1, y1, z1),
                ],
                // -X
                [
                    Vec3::new(x0, y0, z0),
                    Vec3::new(x0, y0, z1),
                    Vec3::new(x0, y1, z1),
                    Vec3::new(x0, y1, z0),
                ],
            ];
            let rects = box_face_rects(u, v, dims.x, dims.y, dims.z);
            let uvs = [TOP_UVS, BOTTOM_UVS, SIDE_UVS, SIDE_UVS, SIDE_UVS, SIDE_UVS];
            for face in 0..6 {
                let corners = std::array::from_fn(|i| corners_px[face][i] / 16.0);
                quads[*n] = ChestQuad {
                    corners,
                    face_id: face as u32,
                    uv_rect: rects[face],
                    tex_coords: uvs[face],
                };
                *n += 1;
            }
        };

    // В ванильной модели основание лежит на земле (y 0..10), крышка 9..14
    // и на 1 пиксель перекрывает корпус, замок — 7..11 и выступает вперёд.
    push_vanilla_box(&mut quads, &mut n, body_min, body_dims, 0.0, 19.0);

    // Крышка и замок вращаются вокруг ванильной точки PartPose.offset(0, 9, 1),
    // то есть заднего верхнего ребра: локально (-8, 9, -7) пикселей.
    let pivot = Vec3::new(-8.0 / 16.0, 9.0 / 16.0, -7.0 / 16.0);
    let angle = -open.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
    let lid_rotation = Mat4::from_translation(pivot)
        * Mat4::from_rotation_x(angle)
        * Mat4::from_translation(-pivot);

    let mut lid_quads = [empty_quad; 12];
    let mut lid_n = 0;
    push_vanilla_box(&mut lid_quads, &mut lid_n, lid_min, lid_dims, 0.0, 0.0);
    push_vanilla_box(&mut lid_quads, &mut lid_n, latch_min, latch_dims, 0.0, 0.0);
    for quad in lid_quads.iter().take(lid_n) {
        let mut quad = *quad;
        quad.corners = quad
            .corners
            .map(|corner| lid_rotation.transform_point3(corner));
        quads[n] = quad;
        n += 1;
    }

    debug_assert_eq!(n, 18, "ожидалось ровно 18 квадов сундука");
    (layer, quads)
}

/// Добавляет локальную модель сундука с двусторонней отрисовкой:
/// каждая грань продублирована обратным порядком вершин, чтобы внутренние
/// стенки были видны при открытой крышке (основной пайплайн отсекает задние
/// грани).
pub fn append_chest_local(
    vertices: &mut Vec<Vertex>,
    transform: Mat4,
    open: f32,
    half: Option<ChestHalf>,
) {
    let (layer, quads) = local_quads(open, half);
    for quad in quads {
        let corners: [[f32; 3]; 4] =
            std::array::from_fn(|i| transform.transform_point3(quad.corners[i]).to_array());
        MeshBuilder::push_quad_raw(
            vertices,
            corners,
            quad.tex_coords,
            quad.face_id,
            layer,
            quad.uv_rect,
        );
        let [u0, u1, u2, u3] = quad.tex_coords;
        MeshBuilder::push_quad_raw(
            vertices,
            [corners[1], corners[0], corners[3], corners[2]],
            [u1, u0, u3, u2],
            quad.face_id,
            layer,
            quad.uv_rect,
        );
    }
}

/// Добавляет объёмную модель сундука в мировых координатах.
///
/// `half = None` — обычный сундук 14×14×14. `Some(Left)`/`Some(Right)` —
/// половина большого сундука шириной 15 пикселей: внутренний край доходит
/// до границы блока, поэтому две соседние половинки образуют один сундук
/// 30 пикселей шириной с общим замком по центру.
///
/// `open` — степень открытия крышки от 0 до 1. Замок прикреплён к крышке,
/// поэтому при открытии он поворачивается вместе с ней и вылезает вперёд.
pub fn append_chest(
    vertices: &mut Vec<Vertex>,
    pos: [i32; 3],
    block: BlockType,
    open: f32,
    half: Option<ChestHalf>,
) {
    let yaw = chest_yaw(block);
    let model = Mat4::from_translation(Vec3::new(
        pos[0] as f32 + 0.5,
        pos[1] as f32,
        pos[2] as f32 + 0.5,
    )) * Mat4::from_rotation_y(yaw);
    append_chest_local(vertices, model, open, half);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(vertices: &[Vertex]) -> (Vec3, Vec3) {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for vertex in vertices {
            let pos = Vec3::from_array(vertex.position);
            min = min.min(pos);
            max = max.max(pos);
        }
        (min, max)
    }

    #[test]
    fn chest_is_smaller_than_a_block_with_protruding_latch() {
        let mut closed = Vec::new();
        append_chest(&mut closed, [0, 0, 0], BlockType::Chest, 0.0, None);
        assert_eq!(closed.len(), VERTICES_PER_CHEST);

        let (min, max) = bounds(&closed);
        assert!((max.x - min.x - 14.0 / 16.0).abs() < 1e-4);
        // 14 пикселей корпуса плюс 1 пиксель выступающего замка.
        assert!((max.z - min.z - 15.0 / 16.0).abs() < 1e-4);
        assert!((max.y - 14.0 / 16.0).abs() < 1e-4);
        assert!(min.y.abs() < 1e-4);
        // Замок выступает за переднюю грань корпуса.
        assert!(max.z > 7.5 / 16.0);
    }

    #[test]
    fn opening_raises_the_lid_and_moves_it_backwards() {
        let mut open = Vec::new();
        append_chest(&mut open, [0, 0, 0], BlockType::Chest, 1.0, None);
        let (min_open, max_open) = bounds(&open);
        // Крышка 14×5 пикселей поворачивается на 90° вокруг заднего ребра
        // на высоте 9 пикселей: её передний край уходит назад на 12 пикселей.
        assert!(max_open.y > 1.0);
        assert!((min_open.z - (0.5 - 12.0 / 16.0)).abs() < 1e-3);
    }

    #[test]
    fn chest_variants_rotate_the_front_face() {
        let mut north = Vec::new();
        append_chest(&mut north, [0, 0, 0], BlockType::ChestNorth, 0.0, None);
        let (min, _) = bounds(&north);
        assert!((min.z - (0.5 - 8.0 / 16.0)).abs() < 1e-4);

        let mut east = Vec::new();
        append_chest(&mut east, [0, 0, 0], BlockType::ChestEast, 0.0, None);
        let (_, max) = bounds(&east);
        assert!((max.x - (0.5 + 8.0 / 16.0)).abs() < 1e-4);
    }

    #[test]
    fn two_halves_form_a_wide_chest_with_a_centered_latch() {
        // Западный блок — правая половина, восточный — левая.
        let mut west = Vec::new();
        append_chest(
            &mut west,
            [0, 0, 0],
            BlockType::Chest,
            0.0,
            Some(ChestHalf::Right),
        );
        let mut east = Vec::new();
        append_chest(
            &mut east,
            [1, 0, 0],
            BlockType::Chest,
            0.0,
            Some(ChestHalf::Left),
        );

        let (west_min, west_max) = bounds(&west);
        let (east_min, east_max) = bounds(&east);
        assert!((west_min.x - 1.0 / 16.0).abs() < 1e-4);
        assert!((west_max.x - 1.0).abs() < 1e-4);
        assert!((east_min.x - 1.0).abs() < 1e-4);
        assert!((east_max.x - (2.0 - 1.0 / 16.0)).abs() < 1e-4);

        // Замок — последние 6 квадов (48 вершин после дублирования);
        // у двух половинок он сходится на шве в один общий замок шириной 2 пикселя.
        let latch = |v: &[Vertex]| bounds(&v[VERTICES_PER_CHEST - 48..]);
        let (west_latch_min, _) = latch(&west);
        let (_, east_latch_max) = latch(&east);
        assert!((west_latch_min.x - (1.0 - 1.0 / 16.0)).abs() < 1e-4);
        assert!((east_latch_max.x - (1.0 + 1.0 / 16.0)).abs() < 1e-4);
    }

    #[test]
    fn half_chests_match_vanilla_box_unwrap_regions() {
        // Коробка половинки: 15×10×14 (корпус) uv(0,19) и 15×5×14 (крышка) uv(0,0).
        let body = box_face_rects(0.0, 19.0, 15.0, 10.0, 14.0);
        assert_eq!(body[0], rect(29.0, 19.0, 44.0, 33.0)); // +Y
        assert_eq!(body[1], rect(14.0, 19.0, 29.0, 33.0)); // -Y
        assert_eq!(body[2], rect(43.0, 33.0, 58.0, 43.0)); // +Z
        assert_eq!(body[3], rect(14.0, 33.0, 29.0, 43.0)); // -Z
        assert_eq!(body[4], rect(29.0, 33.0, 43.0, 43.0)); // +X
        assert_eq!(body[5], rect(0.0, 33.0, 14.0, 43.0)); // -X

        let lid = box_face_rects(0.0, 0.0, 15.0, 5.0, 14.0);
        assert_eq!(lid[0], rect(29.0, 0.0, 44.0, 14.0)); // +Y
        assert_eq!(lid[1], rect(14.0, 0.0, 29.0, 14.0)); // -Y
        assert_eq!(lid[2], rect(43.0, 14.0, 58.0, 19.0)); // +Z
        assert_eq!(lid[3], rect(14.0, 14.0, 29.0, 19.0)); // -Z
        assert_eq!(lid[4], rect(29.0, 14.0, 43.0, 19.0)); // +X
        assert_eq!(lid[5], rect(0.0, 14.0, 14.0, 19.0)); // -X
    }

    #[test]
    fn single_chest_matches_vanilla_box_unwrap_regions() {
        let body = box_face_rects(0.0, 19.0, 14.0, 10.0, 14.0);
        assert_eq!(body[0], rect(28.0, 19.0, 42.0, 33.0)); // +Y
        assert_eq!(body[1], rect(14.0, 19.0, 28.0, 33.0)); // -Y
        assert_eq!(body[2], rect(42.0, 33.0, 56.0, 43.0)); // +Z
        assert_eq!(body[3], rect(14.0, 33.0, 28.0, 43.0)); // -Z
        assert_eq!(body[4], rect(28.0, 33.0, 42.0, 43.0)); // +X
        assert_eq!(body[5], rect(0.0, 33.0, 14.0, 43.0)); // -X
    }

    #[test]
    fn large_chest_halves_use_their_own_atlas() {
        let mut left = Vec::new();
        append_chest(
            &mut left,
            [0, 0, 0],
            BlockType::Chest,
            0.0,
            Some(ChestHalf::Left),
        );
        assert!(left
            .iter()
            .all(|v| v.tex_layer == TextureId::ChestLeft.layer()));

        let mut right = Vec::new();
        append_chest(
            &mut right,
            [0, 0, 0],
            BlockType::Chest,
            0.0,
            Some(ChestHalf::Right),
        );
        assert!(right
            .iter()
            .all(|v| v.tex_layer == TextureId::ChestRight.layer()));
    }
}
