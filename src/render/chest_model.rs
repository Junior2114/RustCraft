use crate::{assets::TextureId, block::BlockType, cube::Vertex, mesh_builder::MeshBuilder};
use glam::{Mat4, Vec3};

/// Один сундук: корпус, крышка и 3D-замок — по 6 квадов каждый.
pub const QUADS_PER_CHEST: usize = 18;
pub const VERTICES_PER_CHEST: usize = QUADS_PER_CHEST * 4;
pub const INDICES_PER_CHEST: usize = QUADS_PER_CHEST * 6;

const ATLAS: f32 = 64.0;
const EPS: f32 = 0.01;

/// Прямоугольник атласа `normal.png` в UV-координатах.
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

/// Добавляет объёмную модель сундука (14×14×14 пикселей) в мировых координатах.
///
/// `open` — степень открытия крышки от 0 до 1. Замок прикреплён к крышке,
/// поэтому при открытии он поворачивается вместе с ней и вылезает вперёд.
pub fn append_chest(vertices: &mut Vec<Vertex>, pos: [i32; 3], block: BlockType, open: f32) {
    let layer = TextureId::ChestNormal.layer();
    let model = Mat4::from_translation(Vec3::new(
        pos[0] as f32 + 0.5,
        pos[1] as f32,
        pos[2] as f32 + 0.5,
    )) * Mat4::from_rotation_y(chest_yaw(block));

    // Корпус: 14×10×14 пикселей, стоит на земле.
    let body_uvs = [
        rect(14.0, 19.0, 28.0, 33.0),      // верх (внутренняя сторона)
        rect(14.0, 19.0, 28.0, 33.0),      // низ
        side_rect(42.0, 56.0, 33.0, 43.0), // перед (+Z)
        side_rect(0.0, 14.0, 33.0, 43.0),  // зад (-Z)
        side_rect(14.0, 28.0, 33.0, 43.0), // право (+X)
        side_rect(28.0, 42.0, 33.0, 43.0), // лево (-X)
    ];
    MeshBuilder::push_box(
        vertices,
        model * Mat4::from_translation(Vec3::new(0.0, 5.0 / 16.0, 0.0)),
        Vec3::new(7.0 / 16.0, 5.0 / 16.0, 7.0 / 16.0),
        body_uvs,
        layer,
    );

    // Крышка: 14×4×14 пикселей, вращается вокруг заднего верхнего ребра.
    let lid_uvs = [
        rect(28.0, 0.0, 42.0, 14.0),       // внешний верх
        rect(14.0, 0.0, 28.0, 14.0),       // внутренняя сторона
        side_rect(42.0, 56.0, 14.0, 19.0), // перед (+Z)
        side_rect(0.0, 14.0, 14.0, 19.0),  // зад (-Z)
        side_rect(14.0, 28.0, 14.0, 19.0), // право (+X)
        side_rect(28.0, 42.0, 14.0, 19.0), // лево (-X)
    ];
    let pivot = Vec3::new(0.0, 10.0 / 16.0, -7.0 / 16.0);
    let angle = -open.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
    let lid_rotation = Mat4::from_translation(pivot)
        * Mat4::from_rotation_x(angle)
        * Mat4::from_translation(-pivot);
    MeshBuilder::push_box(
        vertices,
        model * lid_rotation * Mat4::from_translation(Vec3::new(0.0, 12.0 / 16.0, 0.0)),
        Vec3::new(7.0 / 16.0, 2.0 / 16.0, 7.0 / 16.0),
        lid_uvs,
        layer,
    );

    // Замок: 2×4×1 пикселя, выступает на 1 пиксель из передней грани.
    let latch_uvs = [
        rect(1.0, 0.0, 3.0, 1.0), // верх
        rect(3.0, 0.0, 5.0, 1.0), // низ
        rect(1.0, 1.0, 3.0, 5.0), // перед (+Z)
        rect(4.0, 1.0, 6.0, 5.0), // зад (-Z)
        rect(0.0, 1.0, 1.0, 5.0), // право (+X)
        rect(3.0, 1.0, 4.0, 5.0), // лево (-X)
    ];
    MeshBuilder::push_box(
        vertices,
        model * lid_rotation * Mat4::from_translation(Vec3::new(0.0, 10.0 / 16.0, 7.5 / 16.0)),
        Vec3::new(1.0 / 16.0, 2.0 / 16.0, 0.5 / 16.0),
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
        append_chest(&mut closed, [0, 0, 0], BlockType::Chest, 0.0);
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
        append_chest(&mut open, [0, 0, 0], BlockType::Chest, 1.0);
        let (min_open, max_open) = bounds(&open);
        assert!(max_open.y > 1.0);
        // Крышка уходит назад: дальний край корпуса за задней гранью блока.
        assert!((min_open.z - (0.5 - 11.0 / 16.0)).abs() < 1e-3);
    }

    #[test]
    fn chest_variants_rotate_the_front_face() {
        let mut north = Vec::new();
        append_chest(&mut north, [0, 0, 0], BlockType::ChestNorth, 0.0);
        let (min, _) = bounds(&north);
        assert!((min.z - (0.5 - 8.0 / 16.0)).abs() < 1e-4);

        let mut east = Vec::new();
        append_chest(&mut east, [0, 0, 0], BlockType::ChestEast, 0.0);
        let (_, max) = bounds(&east);
        assert!((max.x - (0.5 + 8.0 / 16.0)).abs() < 1e-4);
    }
}
