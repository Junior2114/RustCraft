use crate::{assets::TextureId, cube::Vertex, mesh_builder::MeshBuilder};
use glam::{Mat4, Vec3};

/// Локальная 3D-модель факела как у ванильного `template_torch`:
/// объёмный столбик 2×10×2 пикселя, центр по X/Z в нуле, низ на y = 0.
///
/// Боковые грани берут полосу `torch.png` 7..9 × 6..16, верх — пламя
/// 7..9 × 6..8, низ — торец палки 7..9 × 13..15.
pub fn append_torch_local(vertices: &mut Vec<Vertex>, transform: Mat4) {
    let layer = TextureId::Torch.layer();
    let side_uv = [7.0 / 16.0, 6.0 / 16.0, 9.0 / 16.0, 1.0];
    let top_uv = [7.0 / 16.0, 6.0 / 16.0, 9.0 / 16.0, 8.0 / 16.0];
    let bottom_uv = [7.0 / 16.0, 13.0 / 16.0, 9.0 / 16.0, 15.0 / 16.0];

    let half = Vec3::new(1.0 / 16.0, 5.0 / 16.0, 1.0 / 16.0);
    let faces = [
        (layer, top_uv),
        (layer, bottom_uv),
        (layer, side_uv),
        (layer, side_uv),
        (layer, side_uv),
        (layer, side_uv),
    ];
    let model = transform * Mat4::from_translation(Vec3::new(0.0, half.y, 0.0));
    MeshBuilder::push_box_faces(vertices, model, half, faces);
}

/// Локальная 3D-модель фонаря: коробка 9×13×9 пикселей с текстурой фонаря.
/// Центр по X/Z в нуле, низ на y = 0.
pub fn append_lantern_local(vertices: &mut Vec<Vertex>, transform: Mat4) {
    let layer = TextureId::Lantern.layer();
    let uv = [0.0, 0.0, 1.0, 1.0];
    let half = Vec3::new(4.5 / 16.0, 6.5 / 16.0, 4.5 / 16.0);
    let faces = [(layer, uv); 6];
    let model = transform * Mat4::from_translation(Vec3::new(0.0, half.y, 0.0));
    MeshBuilder::push_box_faces(vertices, model, half, faces);
}
