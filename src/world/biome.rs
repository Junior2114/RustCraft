//! Правила биомов: климат → биом, верхний слой, цвет травы.
//!
//! Модуль не знает о чанках и генерации рельефа. Это позволяет менять
//! биомы (добавлять новые, править оттенки) без правок генератора и мешера.

use super::noise::{TerrainColumn, TerrainNoise, SEA_LEVEL};
use crate::block::BlockType;
use std::{
    cell::RefCell,
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    },
};

/// Семя мира по умолчанию: с ним создавались все старые миры.
pub const DEFAULT_WORLD_SEED: u32 = 1337;

thread_local! {
    /// Таблица шума текущего потока. Пересобирается только при смене семени,
    /// поэтому горячие циклы генерации не платят за блокировку на каждый блок.
    static LOCAL_NOISE: RefCell<(u32, Arc<TerrainNoise>)> =
        RefCell::new((DEFAULT_WORLD_SEED, Arc::new(TerrainNoise::new(DEFAULT_WORLD_SEED))));
}

static WORLD_SEED: AtomicU32 = AtomicU32::new(DEFAULT_WORLD_SEED);

/// Задаёт семя генерации активного мира.
pub fn set_world_seed(seed: u32) {
    WORLD_SEED.store(seed, Ordering::Release);
}

/// Текущее семя генерации.
pub fn world_seed() -> u32 {
    WORLD_SEED.load(Ordering::Acquire)
}

/// Шум активного мира (таблица для его семени).
pub(crate) fn world_noise() -> Arc<TerrainNoise> {
    let seed = world_seed();
    LOCAL_NOISE.with(|cell| {
        let mut cell = cell.borrow_mut();
        if cell.0 != seed {
            cell.0 = seed;
            cell.1 = Arc::new(TerrainNoise::new(seed));
        }
        Arc::clone(&cell.1)
    })
}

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
    /// Саванна с акацией: тёплая, сухая, трава желтоватая.
    Acacia,
    Mountains,
}

/// Русское название биома для отладочного экрана F3.
pub(crate) fn biome_label(biome: Biome) -> &'static str {
    match biome {
        Biome::Ocean => "Океан",
        Biome::Beach => "Пляж",
        Biome::Plains => "Равнины",
        Biome::Forest => "Лес",
        Biome::BirchForest => "Берёзовый лес",
        Biome::Taiga => "Тайга",
        Biome::Desert => "Пустыня",
        Biome::Acacia => "Саванна (акация)",
        Biome::Mountains => "Горы",
    }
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
    } else if col.temperature > 0.02 {
        Biome::Acacia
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
///
/// Возвращает множитель в ЛИНЕЙНОМ пространстве цвета: текстура и
/// поверхность окна у нас sRGB, поэтому шейдер умножает цвет уже после
/// перевода в линейное пространство. Множители задаются в привычном
/// sRGB-виде (как цвет текстуры на экране) и возводятся в степень 2.2 —
/// иначе синий +40% в линейном пространстве даёт всего +8 к 8-битному
/// каналу и смена оттенка почти незаметна.
pub(crate) fn grass_tint_at(wx: f32, wz: f32) -> [f32; 3] {
    let temp = world_noise().temperature_at(wx, wz);
    let humid = world_noise().humidity_at(wx, wz);
    // Влажность: полный вес уже чуть глубже границы влажных биомов
    // (humid > 0.05), поэтому почти вся тайга, а не только её центр,
    // получает свой оттенок.
    let wet_w = smoothstep(-0.01, 0.10, humid);
    // Берёза: желтоватый оттенок только в тёплой части холодной зоны
    // (temp -0.12..-0.02). В тайге он не работает и не гасит синий канал.
    let birch_w = wet_w * smoothstep(-0.14, -0.08, temp) * (1.0 - smoothstep(-0.06, 0.03, temp));
    let birch = [
        1.0 - 0.08 * birch_w,
        1.0 - 0.02 * birch_w,
        1.0 - 0.22 * birch_w,
    ];
    // Тайга (temp < -0.12, humid > 0.05): как трава елового леса в
    // Minecraft (#86B783) — прохладный мягкий зелёный. Зелёный канал
    // заметно выше, красный чуть выше, а синий поднят почти вдвое:
    // трава перестаёт быть желтоватой и уходит в холодный шалфейный
    // зелёный.
    let taiga_w = grass_taiga_weight_at(wx, wz);
    // Акация (саванна): тёплая сухая трава, как в Minecraft (#BFB755) —
    // желтоватая, менее зелёная: красный канал поднят, синий опущен.
    let acacia_w = (1.0 - smoothstep(-0.02, 0.08, humid)) * smoothstep(-0.02, 0.08, temp);
    let srgb = [
        birch[0] * (1.0 + 0.08 * taiga_w) * (1.0 + 0.30 * acacia_w),
        birch[1] * (1.0 + 0.16 * taiga_w) * (1.0 - 0.04 * acacia_w),
        birch[2] * (1.0 + 0.92 * taiga_w) * (1.0 - 0.50 * acacia_w),
    ];
    srgb.map(|c| c.powf(2.2))
}

/// Насколько точка находится в тайге (0..1). Нужен, чтобы отдельно
/// затемнить верхнюю грань блока травы.
pub(crate) fn grass_taiga_weight_at(wx: f32, wz: f32) -> f32 {
    let temp = world_noise().temperature_at(wx, wz);
    let humid = world_noise().humidity_at(wx, wz);
    let wet_w = smoothstep(-0.01, 0.10, humid);
    wet_w * (1.0 - smoothstep(-0.12, -0.03, temp))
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
        Biome::Plains
        | Biome::Forest
        | Biome::BirchForest
        | Biome::Taiga
        | Biome::Acacia
        | Biome::Mountains => {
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
                let col = world_noise().column_info(wx, wz);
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

    /// Проверяет итоговый цвет травы (текстура × биомный множитель, как в
    /// шейдере): в тайге трава должна быть холоднее и зеленее обычной —
    /// больше синего и зелёного, как трава елового леса в Minecraft.
    #[test]
    fn taiga_grass_is_visibly_cooler_green_than_forest() {
        let tile = crate::assets::Assets::load_grass_top_tile();
        // Как в шейдере: sRGB-текстура → линейное пространство → умножение
        // на линейный оттенок → обратно в sRGB для вывода на экран.
        let to_linear = |v: f32| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        let to_srgb = |v: f32| {
            if v <= 0.003_130_8 {
                v * 12.92
            } else {
                1.055 * v.powf(1.0 / 2.4) - 0.055
            }
        };
        let rendered = |wx: f32, wz: f32| -> [f32; 3] {
            let tint = grass_tint_at(wx, wz);
            let mut sum = [0.0f32; 3];
            let mut n = 0.0;
            for p in tile.pixels() {
                if p[3] < 128 {
                    continue;
                }
                for c in 0..3 {
                    let lin = to_linear(p[c] as f32 / 255.0) * tint[c];
                    sum[c] += to_srgb(lin.min(1.0));
                }
                n += 1.0;
            }
            [sum[0] / n, sum[1] / n, sum[2] / n]
        };

        let mut taiga_cells = Vec::new();
        let mut forest_cell = None;
        for wz in (-256..=256).step_by(4) {
            for wx in (-256..=256).step_by(4) {
                let col = world_noise().column_info(wx, wz);
                match biome_of(&col) {
                    Biome::Taiga => {
                        taiga_cells.push((wx, wz, col.humidity));
                    }
                    Biome::Forest if forest_cell.is_none() && col.humidity > 0.1 => {
                        forest_cell = Some((wx, wz));
                    }
                    _ => {}
                }
            }
        }
        assert!(!taiga_cells.is_empty(), "не найдено тайги");
        let forest_color = rendered(
            forest_cell.expect("не найден лес").0 as f32,
            forest_cell.unwrap().1 as f32,
        );
        let forest_bg = forest_color[2] / forest_color[1];
        let forest_gr = forest_color[1] / forest_color[0];

        // Почти вся тайга (включая клетки у границы биома) должна отличаться
        // от обычной травы: холоднее (больше синего к зелёному) и зеленее
        // (доля зелёного к красному не меньше, чем в лесу).
        let mut checked = 0usize;
        for &(wx, wz, humid) in &taiga_cells {
            let c = rendered(wx as f32, wz as f32);
            let bg = c[2] / c[1];
            let gr = c[1] / c[0];
            if humid > 0.06 {
                assert!(
                    bg > forest_bg * 1.10,
                    "трава тайги ({wx},{wz}) не холоднее/зеленее леса: {c:?} против {forest_color:?}"
                );
                assert!(
                    gr > forest_gr,
                    "в тайге ({wx},{wz}) пропал зелёный: {c:?} против леса {forest_color:?}"
                );
                checked += 1;
            }
        }
        assert!(
            checked > 100,
            "проверено слишком мало клеток тайги: {checked}"
        );
    }

    #[test]
    fn taiga_grass_tint_is_greener_and_cooler_than_forest() {
        let mut taiga = ([0.0f32; 3], 0usize);
        let mut forest = ([0.0f32; 3], 0usize);
        for wz in (-256..=256).step_by(4) {
            for wx in (-256..=256).step_by(4) {
                let col = world_noise().column_info(wx, wz);
                let tint = grass_tint_at(wx as f32, wz as f32);
                let bucket = match biome_of(&col) {
                    Biome::Taiga => &mut taiga,
                    Biome::Forest => &mut forest,
                    _ => continue,
                };
                for (sum, value) in bucket.0.iter_mut().zip(tint) {
                    *sum += value;
                }
                bucket.1 += 1;
            }
        }
        assert!(taiga.1 > 0 && forest.1 > 0);
        let avg = |b: ([f32; 3], usize)| {
            [
                b.0[0] / b.1 as f32,
                b.0[1] / b.1 as f32,
                b.0[2] / b.1 as f32,
            ]
        };
        let t = avg(taiga);
        let f = avg(forest);
        let (t_gr, t_bg) = (t[1] / t[0], t[2] / t[1]);
        let (f_gr, f_bg) = (f[1] / f[0], f[2] / f[1]);
        assert!(
            t_gr > f_gr * 1.02,
            "тайга должна быть зеленее леса: {t_gr:.3} vs {f_gr:.3}"
        );
        assert!(
            t_bg > f_bg * 1.20,
            "тайга должна быть холоднее леса (больше синего): {t_bg:.3} vs {f_bg:.3}"
        );
    }

    #[test]
    fn taiga_grass_tint_boosts_blue_keep_green() {
        let mut max_blue = 0.0f32;
        let mut found_taiga = false;
        for wz in (-256..=256).step_by(4) {
            for wx in (-256..=256).step_by(4) {
                let col = world_noise().column_info(wx, wz);
                if biome_of(&col) != Biome::Taiga {
                    continue;
                }
                found_taiga = true;
                let tint = grass_tint_at(wx as f32, wz as f32);
                max_blue = max_blue.max(tint[2]);
                assert!(
                    tint[1] >= tint[0],
                    "в тайге зелёный не ниже красного: {tint:?}"
                );
            }
        }
        assert!(found_taiga);
        assert!(
            max_blue > 1.35,
            "в глубине тайги синий канал должен быть заметно усилен: {max_blue:.3}"
        );
    }
}
