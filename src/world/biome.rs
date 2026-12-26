//! Правила биомов: климат → биом, верхний слой, цвет травы.
//!
//! Модуль не знает о чанках и генерации рельефа. Это позволяет менять
//! биомы (добавлять новые, править оттенки) без правок генератора и мешера.

use super::noise::{TerrainColumn, TerrainNoise, SEA_LEVEL};
use crate::block::BlockType;

/// Общий шум мира. Экземпляр `const`, поэтому один на весь процесс.
pub(crate) const WORLD_NOISE: TerrainNoise = TerrainNoise::new(1337);

/// Биом колонки. Доступные блоки (трава, земля, песок, камень, деревья)
/// различают биомы рельефом, верхним слоем и плотностью растительности.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Biome {
    Ocean,
    Beach,
    Plains,
    Forest,
    BirchForest,
    /// Холодная влажная тайга: ели и приглушённая трава.
    Taiga,
    Desert,
    Mountains,
}

/// Определяет биом по климату и высоте, как ванильные climate-параметры.
pub(crate) fn biome_of(col: &TerrainColumn) -> Biome {
    let h = col.target_height;
    if h < SEA_LEVEL as f32 {
        return Biome::Ocean;
    }
    if h > 96.0 {
        return Biome::Mountains;
    }
    // Узкая полоса у уровня моря — песчаные пляжи.
    if h <= SEA_LEVEL as f32 + 3.0 {
        return Biome::Beach;
    }
    // Жарко и сухо — пустыня.
    if col.temperature > 0.05 && col.humidity < 0.02 {
        return Biome::Desert;
    }
    // Влажно: холоднее — тайга (ели), прохладно — берёзовый лес,
    // тепло — обычный лес.
    if col.humidity > 0.05 {
        if col.temperature < -0.12 {
            Biome::Taiga
        } else if col.temperature < -0.02 {
            Biome::BirchForest
        } else {
            Biome::Forest
        }
    } else {
        Biome::Plains
    }
}

/// Плавный переход 0..1: используется для смешивания цвета травы.
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Цветовой множитель травы в точке мира: в берёзовом лесу трава чуть
/// желтее и темнее, в тайге — холоднее (меньше красного), а на границе
/// биомов цвет меняется плавно (без резкой границы по клеткам).
pub(super) fn grass_tint_at(wx: f32, wz: f32) -> [f32; 3] {
    let temp = WORLD_NOISE.temperature_at(wx, wz);
    let humid = WORLD_NOISE.humidity_at(wx, wz);
    let humid_w = smoothstep(0.02, 0.105, humid);
    let cold_w = 1.0 - smoothstep(-0.07, 0.025, temp);
    // Берёза: чуть меньше красного и синего, чуть больше жёлтого.
    let birch = [
        1.0 - 0.08 * cold_w * humid_w,
        1.0 - 0.02 * cold_w * humid_w,
        1.0 - 0.22 * cold_w * humid_w,
    ];
    // Тайга: холодный зелёный с лёгкой примесью синего. Переход широкий,
    // чтобы на границе биомов цвет менялся плавно.
    let taiga_w = (1.0 - smoothstep(-0.42, 0.06, temp)) * humid_w;
    [
        birch[0] * (1.0 - 0.04 * taiga_w),
        birch[1] * (1.0 - 0.01 * taiga_w),
        birch[2] * (1.0 + 0.012 * taiga_w),
    ]
}

/// Материал верхнего слоя суши на глубине `depth` от настоящей поверхности.
///
/// `depth == 0` — самый верхний твёрдый блок, `1..=3` — подстилающие слои.
/// `depth > 3` (или `u32::MAX` для потолков пещер) — камень: трава и песок
/// не появляются на стенах и потолках пещер.
pub(super) fn surface_block(top_y: i32, depth: u32, biome: Biome) -> BlockType {
    if depth > 3 {
        return BlockType::Stone;
    }
    match biome {
        Biome::Desert | Biome::Beach => BlockType::Sand,
        // Голые каменные вершины выше границы леса.
        Biome::Mountains if top_y >= 100 => BlockType::Stone,
        Biome::Ocean => BlockType::Stone,
        Biome::Plains | Biome::Forest | Biome::BirchForest | Biome::Taiga | Biome::Mountains => {
            if depth == 0 {
                BlockType::Grass
            } else {
                BlockType::Dirt
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_land_biomes_exist_near_spawn() {
        let mut counts = std::collections::HashMap::new();
        for wz in (-256..=256).step_by(4) {
            for wx in (-256..=256).step_by(4) {
                let col = WORLD_NOISE.column_info(wx, wz);
                *counts
                    .entry(format!("{:?}", biome_of(&col)))
                    .or_insert(0usize) += 1;
            }
        }
        assert!(counts.get("Plains").copied().unwrap_or(0) > 0, "{counts:?}");
        assert!(counts.get("Forest").copied().unwrap_or(0) > 0, "{counts:?}");
        assert!(
            counts.get("BirchForest").copied().unwrap_or(0) > 0,
            "{counts:?}"
        );
        assert!(counts.get("Taiga").copied().unwrap_or(0) > 0, "{counts:?}");
    }
}
