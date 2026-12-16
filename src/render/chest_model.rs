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

/// Прямоугольник атласа `normal*.png` в UV-координатах.
fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> [f32; 4] {
    [
        (x0 + EPS) / ATLAS,
        (y0 + EPS) / ATLAS,
        (x1 - EPS) / ATLAS,
        (y1 - EPS) / ATLAS,
    ]
}

/// Боковые полосы сундука в атласе идут сверху вниз, а в модели — наоборот:
/// тень от замка должна оказаться у верхнего края корпуса (под крышкой).
fn side_rect(x0: f32, x1: f32, y_top: f32, y_bottom: f32) -> [f32; 4] {
    [
        (x0 + EPS) / ATLAS,
        (y_bottom - EPS) / ATLAS,
        (x1 - EPS) / ATLAS,
        (y_top + EPS) / ATLAS,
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

/// UV-развёртка корпуса и крышки половинки большого сундука.
///
/// Коробка половинки — 15×10×14 (корпус) и 15×4×14 (крышка) пикселей.
/// Регионы взяты из ванильной развёртки `ModelPartBuilder` с `uv(0,19)`/`uv(0,0)`;
/// порядок граней совпадает с `MeshBuilder::push_box`: +Y, -Y, +Z, -Z, +X, -X.
fn large_chest_uvs() -> ([[f32; 4]; 6], [[f32; 4]; 6]) {
    // Коробка половинки: 15×10×14 (корпус), uv(0,19).
    // Разделение полос боковых граней: -Z: 0..15, +X: 15..29,
    // -X: 29..43, +Z: 43..58; верх/низ: 15..29 (как у одиночного сундука).
    let body = [
        rect(15.0, 19.0, 29.0, 33.0),      // +Y
        rect(15.0, 19.0, 29.0, 33.0),      // -Y
        side_rect(43.0, 58.0, 33.0, 43.0), // +Z (перед, тень замка у шва)
        side_rect(0.0, 15.0, 33.0, 43.0),  // -Z
        side_rect(15.0, 29.0, 33.0, 43.0), // +X
        side_rect(29.0, 43.0, 33.0, 43.0), // -X
    ];
    // Крышка: 15×4×14, uv(0,0); её верх состоит из двух частей.
    let lid = [
        rect(15.0, 0.0, 29.0, 14.0),       // +Y (первая часть)
        rect(29.0, 0.0, 43.0, 14.0),       // +Y (вторая часть)
        side_rect(43.0, 58.0, 14.0, 19.0), // +Z
        side_rect(0.0, 15.0, 14.0, 19.0),  // -Z
        side_rect(15.0, 29.0, 14.0, 19.0), // +X
        side_rect(29.0, 43.0, 14.0, 19.0), // -X
    ];
    (body, lid)
}

/// UV-развёртка половинки замка (1×4×1 пиксель), ванильная `uv(0,0)`.
fn half_latch_uvs() -> [[f32; 4]; 6] {
    [
        rect(1.0, 0.0, 2.0, 1.0), // +Y
        rect(2.0, 0.0, 3.0, 1.0), // -Y
        rect(1.0, 1.0, 2.0, 5.0), // +Z
        rect(3.0, 1.0, 4.0, 5.0), // -Z
        rect(0.0, 1.0, 1.0, 5.0), // +X
        rect(2.0, 1.0, 3.0, 5.0), // -X
    ]
}

/// Добавляет объёмный бокс с двусторонней отрисовкой: каждый квад
/// (`push_box` даёт по 4 вершины на грань) продублирован копией из
/// вершин в порядке [v1, v0, v3, v2] — это противоположный угол,
/// поэтому пайплайн, отсекающий задние грани, всё равно отрисует
/// и внутреннюю сторону граней (необходимо, когда крышка открыта).
fn push_box_double(
    vertices: &mut Vec<Vertex>,
    transform: Mat4,
    half: Vec3,
    face_uvs: [[f32; 4]; 6],
    tex_layer: u32,
) {
    let before = vertices.len();
    MeshBuilder::push_box(vertices, transform, half, face_uvs, tex_layer);
    let added = vertices.len() - before;
    for i in (0..added).step_by(4) {
        for &k in &[1usize, 0, 3, 2] {
            let v = vertices[before + i + k];
            vertices.push(Vertex {
                position: v.position,
                tex_coords: v.tex_coords,
                face_id: v.face_id,
                tex_layer: v.tex_layer,
                uv_rect: v.uv_rect,
            });
        }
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

    // Геометрия половинки: 15 пикселей в ширину, внутренний край — на границе
    // блока. Для `Left` (восточная половина) шов находится на -X, для `Right` —
    // на +X. Замок прижат к шву.
    let (layer, body_uvs, lid_uvs, latch_uvs, body_center_x, body_half_w, latch_center_x) =
        match half {
            None => {
                let body_uvs = [
                    rect(14.0, 19.0, 28.0, 33.0),      // верх (внутренняя сторона)
                    rect(14.0, 19.0, 28.0, 33.0),      // низ
                    side_rect(42.0, 56.0, 33.0, 43.0), // перед (+Z)
                    side_rect(0.0, 14.0, 33.0, 43.0),  // зад (-Z)
                    side_rect(14.0, 28.0, 33.0, 43.0), // право (+X)
                    side_rect(28.0, 42.0, 33.0, 43.0), // лево (-X)
                ];
                let lid_uvs = [
                    rect(28.0, 0.0, 42.0, 14.0),       // внешний верх
                    rect(14.0, 0.0, 28.0, 14.0),       // внутренняя сторона
                    side_rect(42.0, 56.0, 14.0, 19.0), // перед (+Z)
                    side_rect(0.0, 14.0, 14.0, 19.0),  // зад (-Z)
                    side_rect(14.0, 28.0, 14.0, 19.0), // право (+X)
                    side_rect(28.0, 42.0, 14.0, 19.0), // лево (-X)
                ];
                let latch_uvs = [
                    rect(1.0, 0.0, 3.0, 1.0), // верх
                    rect(3.0, 0.0, 5.0, 1.0), // низ
                    rect(1.0, 1.0, 3.0, 5.0), // перед (+Z)
                    rect(4.0, 1.0, 6.0, 5.0), // зад (-Z)
                    rect(0.0, 1.0, 1.0, 5.0), // право (+X)
                    rect(3.0, 1.0, 4.0, 5.0), // лево (-X)
                ];
                (
                    TextureId::ChestNormal.layer(),
                    body_uvs,
                    lid_uvs,
                    latch_uvs,
                    0.0,
                    7.0 / 16.0,
                    0.0,
                )
            }
            Some(ChestHalf::Left) => {
                let (body_uvs, lid_uvs) = large_chest_uvs();
                (
                    TextureId::ChestLeft.layer(),
                    body_uvs,
                    lid_uvs,
                    half_latch_uvs(),
                    -0.5 / 16.0,
                    7.5 / 16.0,
                    -7.5 / 16.0,
                )
            }
            Some(ChestHalf::Right) => {
                let (body_uvs, lid_uvs) = large_chest_uvs();
                (
                    TextureId::ChestRight.layer(),
                    body_uvs,
                    lid_uvs,
                    half_latch_uvs(),
                    0.5 / 16.0,
                    7.5 / 16.0,
                    7.5 / 16.0,
                )
            }
        };

    // Корпус: 14 (или 15) ×10×14 пикселей, стоит на земле.
    push_box_double(
        vertices,
        model * Mat4::from_translation(Vec3::new(body_center_x, 5.0 / 16.0, 0.0)),
        Vec3::new(body_half_w, 5.0 / 16.0, 7.0 / 16.0),
        body_uvs,
        layer,
    );

    // Крышка: 14/15×4×14 пикселей, вращается вокруг заднего верхнего ребра.
    let pivot = Vec3::new(body_center_x, 10.0 / 16.0, -7.0 / 16.0);
    let angle = -open.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
    let lid_rotation = Mat4::from_translation(pivot)
        * Mat4::from_rotation_x(angle)
        * Mat4::from_translation(-pivot);
    push_box_double(
        vertices,
        model * lid_rotation * Mat4::from_translation(Vec3::new(body_center_x, 12.0 / 16.0, 0.0)),
        Vec3::new(body_half_w, 2.0 / 16.0, 7.0 / 16.0),
        lid_uvs,
        layer,
    );

    // Замок: 2×4×1 пикселя у обычного сундука, 1×4×1 у половинки.
    let latch_half_w = if half.is_some() {
        0.5 / 16.0
    } else {
        1.0 / 16.0
    };
    push_box_double(
        vertices,
        model
            * lid_rotation
            * Mat4::from_translation(Vec3::new(latch_center_x, 10.0 / 16.0, 7.5 / 16.0)),
        Vec3::new(latch_half_w, 2.0 / 16.0, 0.5 / 16.0),
        latch_uvs,
        layer,
    );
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
        assert!(max_open.y > 1.0);
        // Крышка уходит назад: дальний край корпуса за задней гранью блока.
        assert!((min_open.z - (0.5 - 11.0 / 16.0)).abs() < 1e-3);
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

        // Замок — последние 6 квадов; у двух половинок он сходится на шве
        // в один общий замок шириной 2 пикселя.
        let latch = |v: &[Vertex]| bounds(&v[VERTICES_PER_CHEST - 48..]);
        let (west_latch_min, _) = latch(&west);
        let (_, east_latch_max) = latch(&east);
        assert!((west_latch_min.x - (1.0 - 1.0 / 16.0)).abs() < 1e-4);
        assert!((east_latch_max.x - (1.0 + 1.0 / 16.0)).abs() < 1e-4);
    }

    #[test]
    fn large_chest_uvs_match_vanilla_box_unwrap() {
        // Коробка половинки: 15×10×14 (корпус), uv(0,19).
        let (body, lid) = large_chest_uvs();
        assert_eq!(body[0], rect(15.0, 19.0, 29.0, 33.0));
        assert_eq!(body[1], rect(15.0, 19.0, 29.0, 33.0));
        assert_eq!(body[2], side_rect(43.0, 58.0, 33.0, 43.0));
        assert_eq!(body[3], side_rect(0.0, 15.0, 33.0, 43.0));
        assert_eq!(body[4], side_rect(15.0, 29.0, 33.0, 43.0));
        assert_eq!(body[5], side_rect(29.0, 43.0, 33.0, 43.0));
        // Крышка: 15×4×14, uv(0,0); её верх состоит из двух частей.
        assert_eq!(lid[0], rect(15.0, 0.0, 29.0, 14.0));
        assert_eq!(lid[1], rect(29.0, 0.0, 43.0, 14.0));
        assert_eq!(lid[2], side_rect(43.0, 58.0, 14.0, 19.0));
        assert_eq!(lid[3], side_rect(0.0, 15.0, 14.0, 19.0));
        assert_eq!(lid[4], side_rect(15.0, 29.0, 14.0, 19.0));
        assert_eq!(lid[5], side_rect(29.0, 43.0, 14.0, 19.0));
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
