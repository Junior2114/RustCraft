//! Геометрия моделей мобов (овца, корова, курица).
//!
//! Отдельный модуль от логики: здесь только вершинные данные и UV.

use crate::{assets::TextureId, cube::Vertex, mesh_builder::MeshBuilder};
use glam::{Mat4, Vec3};

pub(super) fn append_sheep(
    vertices: &mut Vec<Vertex>,
    pos: Vec3,
    yaw: f32,
    walk_phase: f32,
    moving: f32,
    sheared: bool,
    death_roll: f32,
) {
    // При смерти модель заваливается на бок вокруг оси Z (как в Minecraft)
    // и чуть приподнимается, чтобы не уйти в землю.
    let root = Mat4::from_translation(pos + Vec3::new(0.0, death_roll.sin() * 0.30, 0.0))
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_rotation_z(death_roll);
    let skin = TextureId::Sheep.layer();
    let wool = TextureId::SheepWool.layer();

    let uv = |x: f32, y: f32, w: f32, h: f32| -> [f32; 4] {
        let e = 0.04;
        [
            (x + e) / 64.0,
            (y + e) / 32.0,
            (x + w - e) / 64.0,
            (y + h - e) / 32.0,
        ]
    };

    // Тело: 8×16×6 пикселей в текстуре (uv 28,8), лежит вдоль Z.
    // UV-раскладка стандартная: верх/низ 8×6, грани 6×16 и 8×16.
    let body_uvs = [
        uv(34.0, 8.0, 8.0, 6.0),   // верх (+Y)
        uv(42.0, 8.0, 8.0, 6.0),   // низ (-Y)
        uv(48.0, 14.0, 8.0, 16.0), // перед (+Z)
        uv(34.0, 14.0, 8.0, 16.0), // зад (-Z)
        uv(42.0, 14.0, 6.0, 16.0), // право (+X)
        uv(28.0, 14.0, 6.0, 16.0), // лево (-X)
    ];
    let body_mat = root * Mat4::from_translation(Vec3::new(0.0, 0.95, 0.0));
    MeshBuilder::push_box(
        vertices,
        body_mat,
        Vec3::new(0.25, 0.1875, 0.5),
        body_uvs,
        skin,
    );
    if !sheared {
        MeshBuilder::push_box(
            vertices,
            body_mat,
            Vec3::new(0.30, 0.24, 0.55),
            body_uvs,
            wool,
        );
    }

    // Голова: у кожи коробка 6×6×8 (uv 0,0), морда смотрит в -Z.
    let head_mat = root * Mat4::from_translation(Vec3::new(0.0, 1.02, -0.62));
    let head_uvs = [
        uv(8.0, 0.0, 6.0, 8.0),  // верх (+Y)
        uv(14.0, 0.0, 6.0, 8.0), // низ (-Y)
        uv(22.0, 8.0, 6.0, 6.0), // затылок (+Z)
        uv(8.0, 8.0, 6.0, 6.0),  // морда (-Z)
        uv(14.0, 8.0, 8.0, 6.0), // левая щека (+X)
        uv(0.0, 8.0, 8.0, 6.0),  // правая щека (-X)
    ];
    MeshBuilder::push_box(
        vertices,
        head_mat,
        Vec3::new(0.1875, 0.1875, 0.25),
        head_uvs,
        skin,
    );
    if !sheared {
        // Шерстяной колпак 6×6×6 чуть сзади, чтобы морда оставалась видна.
        let head_wool_uvs = [
            uv(6.0, 0.0, 6.0, 6.0),
            uv(12.0, 0.0, 6.0, 6.0),
            uv(18.0, 6.0, 6.0, 6.0),
            uv(6.0, 6.0, 6.0, 6.0),
            uv(12.0, 6.0, 6.0, 6.0),
            uv(0.0, 6.0, 6.0, 6.0),
        ];
        let wool_mat = root * Mat4::from_translation(Vec3::new(0.0, 1.02, -0.56));
        MeshBuilder::push_box(vertices, wool_mat, Vec3::splat(0.215), head_wool_uvs, wool);
    }

    // Четыре ноги: 4×12×4 пикселя, качаются при ходьбе.
    let leg_uvs = [
        uv(4.0, 16.0, 4.0, 4.0),
        uv(8.0, 16.0, 4.0, 4.0),
        uv(12.0, 20.0, 4.0, 12.0),
        uv(4.0, 20.0, 4.0, 12.0),
        uv(8.0, 20.0, 4.0, 12.0),
        uv(0.0, 20.0, 4.0, 12.0),
    ];
    let leg_wool_uvs = [
        uv(4.0, 16.0, 4.0, 4.0),
        uv(8.0, 16.0, 4.0, 4.0),
        uv(12.0, 20.0, 4.0, 6.0),
        uv(4.0, 20.0, 4.0, 6.0),
        uv(8.0, 20.0, 4.0, 6.0),
        uv(0.0, 20.0, 4.0, 6.0),
    ];
    let swing = walk_phase.sin() * 0.55 * moving;
    let legs = [
        (-0.19, -0.32, swing),
        (0.19, -0.32, -swing),
        (-0.19, 0.32, -swing),
        (0.19, 0.32, swing),
    ];
    for (lx, lz, angle) in legs {
        let leg_mat =
            root * Mat4::from_translation(Vec3::new(lx, 0.75, lz)) * Mat4::from_rotation_x(angle);
        let center = leg_mat * Mat4::from_translation(Vec3::new(0.0, -0.375, 0.0));
        MeshBuilder::push_box(
            vertices,
            center,
            Vec3::new(0.125, 0.375, 0.125),
            leg_uvs,
            skin,
        );
        if !sheared {
            let wool_mat = leg_mat * Mat4::from_translation(Vec3::new(0.0, -0.1875, 0.0));
            MeshBuilder::push_box(
                vertices,
                wool_mat,
                Vec3::new(0.16, 0.1875, 0.16),
                leg_wool_uvs,
                wool,
            );
        }
    }
}

pub(super) fn append_cow(
    vertices: &mut Vec<Vertex>,
    pos: Vec3,
    yaw: f32,
    walk_phase: f32,
    moving: f32,
    death_roll: f32,
) {
    let root = Mat4::from_translation(pos + Vec3::new(0.0, death_roll.sin() * 0.38, 0.0))
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_rotation_z(death_roll);
    let layer = TextureId::Cow.layer();

    let uv = |x: f32, y: f32, w: f32, h: f32| -> [f32; 4] {
        let e = 0.04;
        [
            (x + e) / 64.0,
            (y + e) / 64.0,
            (x + w - e) / 64.0,
            (y + h - e) / 64.0,
        ]
    };

    // Тело: 12×18×10 пикселей в текстуре (uv 18,4), лежит вдоль Z.
    let body_uvs = [
        uv(28.0, 4.0, 12.0, 10.0),  // верх (+Y)
        uv(40.0, 4.0, 12.0, 10.0),  // низ (-Y)
        uv(50.0, 14.0, 12.0, 18.0), // перед (+Z)
        uv(28.0, 14.0, 12.0, 18.0), // зад (-Z)
        uv(40.0, 14.0, 10.0, 18.0), // право (+X)
        uv(18.0, 14.0, 10.0, 18.0), // лево (-X)
    ];
    let body_mat = root * Mat4::from_translation(Vec3::new(0.0, 1.0, 0.0));
    MeshBuilder::push_box(
        vertices,
        body_mat,
        Vec3::new(0.375, 0.3125, 0.5625),
        body_uvs,
        layer,
    );

    // Голова: 8×8×6 пикселей (uv 0,0), морда смотрит в -Z.
    let head_uvs = [
        uv(6.0, 0.0, 8.0, 6.0),  // верх (+Y)
        uv(14.0, 0.0, 8.0, 6.0), // низ (-Y)
        uv(20.0, 6.0, 8.0, 8.0), // затылок (+Z)
        uv(6.0, 6.0, 8.0, 8.0),  // морда (-Z)
        uv(14.0, 6.0, 6.0, 8.0), // левая щека (+X)
        uv(0.0, 6.0, 6.0, 8.0),  // правая щека (-X)
    ];
    let head_mat = root * Mat4::from_translation(Vec3::new(0.0, 1.05, -0.72));
    MeshBuilder::push_box(
        vertices,
        head_mat,
        Vec3::new(0.25, 0.25, 0.1875),
        head_uvs,
        layer,
    );

    // Четыре ноги: 4×12×4 пикселя (uv 0,16).
    let leg_uvs = [
        uv(4.0, 16.0, 4.0, 4.0),
        uv(8.0, 16.0, 4.0, 4.0),
        uv(12.0, 20.0, 4.0, 12.0),
        uv(4.0, 20.0, 4.0, 12.0),
        uv(8.0, 20.0, 4.0, 12.0),
        uv(0.0, 20.0, 4.0, 12.0),
    ];
    let swing = walk_phase.sin() * 0.5 * moving;
    let legs = [
        (-0.25, -0.38, swing),
        (0.25, -0.38, -swing),
        (-0.25, 0.38, -swing),
        (0.25, 0.38, swing),
    ];
    for (lx, lz, angle) in legs {
        let leg_mat =
            root * Mat4::from_translation(Vec3::new(lx, 0.75, lz)) * Mat4::from_rotation_x(angle);
        let center = leg_mat * Mat4::from_translation(Vec3::new(0.0, -0.375, 0.0));
        MeshBuilder::push_box(
            vertices,
            center,
            Vec3::new(0.125, 0.375, 0.125),
            leg_uvs,
            layer,
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn append_chicken(
    vertices: &mut Vec<Vertex>,
    pos: Vec3,
    yaw: f32,
    walk_phase: f32,
    moving: f32,
    anim_time: f32,
    on_ground: bool,
    death_roll: f32,
) {
    let root = Mat4::from_translation(pos + Vec3::new(0.0, death_roll.sin() * 0.20, 0.0))
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_rotation_z(death_roll);
    let layer = TextureId::Chicken.layer();

    let uv = |x: f32, y: f32, w: f32, h: f32| -> [f32; 4] {
        let e = 0.04;
        [
            (x + e) / 64.0,
            (y + e) / 32.0,
            (x + w - e) / 64.0,
            (y + h - e) / 32.0,
        ]
    };

    // Тело: 6×8×6 пикселей (uv 0,9).
    let body_uvs = [
        uv(6.0, 9.0, 6.0, 6.0),   // верх (+Y)
        uv(12.0, 9.0, 6.0, 6.0),  // низ (-Y)
        uv(18.0, 15.0, 6.0, 8.0), // перед (+Z)
        uv(6.0, 15.0, 6.0, 8.0),  // зад (-Z)
        uv(12.0, 15.0, 6.0, 8.0), // право (+X)
        uv(0.0, 15.0, 6.0, 8.0),  // лево (-X)
    ];
    let body_mat = root * Mat4::from_translation(Vec3::new(0.0, 0.5, 0.0));
    MeshBuilder::push_box(
        vertices,
        body_mat,
        Vec3::new(0.1875, 0.25, 0.1875),
        body_uvs,
        layer,
    );

    // Голова: 4×6×3 пикселя (uv 0,0), морда смотрит в -Z.
    let head_uvs = [
        uv(3.0, 0.0, 4.0, 3.0),  // верх (+Y)
        uv(7.0, 0.0, 4.0, 3.0),  // низ (-Y)
        uv(10.0, 3.0, 4.0, 6.0), // затылок (+Z)
        uv(3.0, 3.0, 4.0, 6.0),  // морда (-Z)
        uv(7.0, 3.0, 3.0, 6.0),  // левая щека (+X)
        uv(0.0, 3.0, 3.0, 6.0),  // правая щека (-X)
    ];
    let head_mat = root * Mat4::from_translation(Vec3::new(0.0, 0.75, -0.28125));
    MeshBuilder::push_box(
        vertices,
        head_mat,
        Vec3::new(0.125, 0.1875, 0.09375),
        head_uvs,
        layer,
    );

    // Клюв: 4×2×2 пикселя (uv 14,0).
    let beak_uvs = [
        uv(16.0, 0.0, 4.0, 2.0),
        uv(20.0, 0.0, 4.0, 2.0),
        uv(22.0, 2.0, 4.0, 2.0),
        uv(16.0, 2.0, 4.0, 2.0),
        uv(20.0, 2.0, 2.0, 2.0),
        uv(14.0, 2.0, 2.0, 2.0),
    ];
    let beak_mat = root * Mat4::from_translation(Vec3::new(0.0, 0.75, -0.4375));
    MeshBuilder::push_box(
        vertices,
        beak_mat,
        Vec3::new(0.125, 0.0625, 0.0625),
        beak_uvs,
        layer,
    );

    // Сережка под клювом: 2×2×2 пикселя (uv 14,4).
    let wattle_uvs = [
        uv(16.0, 4.0, 2.0, 2.0),
        uv(18.0, 4.0, 2.0, 2.0),
        uv(20.0, 6.0, 2.0, 2.0),
        uv(16.0, 6.0, 2.0, 2.0),
        uv(18.0, 6.0, 2.0, 2.0),
        uv(14.0, 6.0, 2.0, 2.0),
    ];
    let wattle_mat = root * Mat4::from_translation(Vec3::new(0.0, 0.625, -0.375));
    MeshBuilder::push_box(vertices, wattle_mat, Vec3::splat(0.0625), wattle_uvs, layer);

    // Крылья: 1×4×6 пикселей (uv 24,13).
    let wing_uvs = [
        uv(30.0, 13.0, 1.0, 6.0),
        uv(31.0, 13.0, 1.0, 6.0),
        uv(36.0, 19.0, 1.0, 4.0),
        uv(30.0, 19.0, 1.0, 4.0),
        uv(31.0, 19.0, 6.0, 4.0),
        uv(24.0, 19.0, 6.0, 4.0),
    ];
    // Крылья поднимаются: медленно в покое, часто в прыжке и полёте.
    let lift = if on_ground {
        0.14 + 0.34 * (0.5 + 0.5 * (anim_time * 2.5).sin())
    } else {
        0.30 + 0.80 * (0.5 + 0.5 * (anim_time * 18.0).sin())
    };
    for sx in [-1.0_f32, 1.0] {
        let pivot = root * Mat4::from_translation(Vec3::new(sx * 0.1875, 0.6875, 0.0));
        let wing_mat = pivot
            * Mat4::from_rotation_z(sx * lift)
            * Mat4::from_translation(Vec3::new(sx * 0.03125, -0.125, 0.0));
        MeshBuilder::push_box(
            vertices,
            wing_mat,
            Vec3::new(0.03125, 0.125, 0.1875),
            wing_uvs,
            layer,
        );
    }

    // Ноги: 3×5×3 пикселя. В текстуре жёлтый цвет только полоской (uv 32,1).
    let leg_uv = uv(32.0, 1.0, 2.0, 2.0);
    let leg_uvs = [leg_uv; 6];
    let swing = walk_phase.sin() * 0.6 * moving;
    let legs = [(-0.08, 0.0, swing), (0.08, 0.0, -swing)];
    for (lx, lz, angle) in legs {
        let leg_mat =
            root * Mat4::from_translation(Vec3::new(lx, 0.3125, lz)) * Mat4::from_rotation_x(angle);
        let center = leg_mat * Mat4::from_translation(Vec3::new(0.0, -0.15625, 0.0));
        MeshBuilder::push_box(
            vertices,
            center,
            Vec3::new(0.09375, 0.15625, 0.09375),
            leg_uvs,
            layer,
        );
    }
}
