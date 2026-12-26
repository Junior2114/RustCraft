pub(super) use super::super::biome::grass_tint_at;
use super::super::biome::{biome_of, surface_block, Biome, WORLD_NOISE};
use super::{Chunk, CHUNK_HEIGHT, CHUNK_SIZE};
use crate::{
    block::BlockType,
    noise::{TerrainColumn, SEA_LEVEL},
};

/// Параметры водного столбца: верхний блок воды и дно под ним.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct WaterColumn {
    pub surface_y: i32,
    pub bed_y: i32,
}

/// Водный столбец по параметрам колонки.
///
/// Вода детерминированно зависит только от мировых координат, поэтому
/// одинаково видна и при генерации чанка, и при проверке соседей меша, и
/// в физике/рейкасте для ещё не загруженных чанков.
///
/// Моря и реки (рельеф ниже уровня моря) заливаются до `SEA_LEVEL`; озёра
/// выше уровня моря — до своего уровня `lake_level` из `TerrainColumn`.
fn water_column_from_column(col: &TerrainColumn) -> Option<WaterColumn> {
    let bed = col.target_height.floor() as i32;

    if let Some(level) = col.lake_level {
        let surface_y = level.clamp(2, CHUNK_HEIGHT as i32 - 2);
        if bed < surface_y {
            let bed_y = bed.clamp(1, surface_y - 1);
            return Some(WaterColumn { surface_y, bed_y });
        }
    }

    if col.target_height < SEA_LEVEL as f32 {
        let bed_y = bed.clamp(1, SEA_LEVEL - 1);
        return Some(WaterColumn {
            surface_y: SEA_LEVEL,
            bed_y,
        });
    }

    None
}

/// Материал дна водоёма: у берега/в озёрах песок, в глубине океана — камень
/// с редкими песчаными пятнами (как gravel/sand на дне ванильных океанов).
fn underwater_bed_block(wx: i32, wz: i32, water: WaterColumn) -> BlockType {
    if water.surface_y > SEA_LEVEL {
        return BlockType::Sand;
    }
    let depth = SEA_LEVEL - water.bed_y;
    if depth <= 6 {
        return BlockType::Sand;
    }
    let patch = WORLD_NOISE.perlin2d(wx as f32 * 0.05 + 11.0, wz as f32 * 0.05 - 23.0);
    if patch > 0.35 {
        BlockType::Sand
    } else {
        BlockType::Stone
    }
}

impl Chunk {
    pub(super) fn water_column(wx: i32, wz: i32) -> Option<WaterColumn> {
        let col = WORLD_NOISE.column_info(wx, wz);
        water_column_from_column(&col)
    }

    /// Публичный запрос водного столбца для системы частиц/сохранений/тестов.
    /// Возвращает `(surface_y, bed_y)`.
    pub fn water_column_at(wx: i32, wz: i32) -> Option<(i32, i32)> {
        Self::water_column(wx, wz).map(|w| (w.surface_y, w.bed_y))
    }

    /// Настоящая опорная высота рельефа (верх твёрдого блока), без воды.
    pub fn terrain_height(wx: i32, wz: i32) -> i32 {
        let col = WORLD_NOISE.column_info(wx, wz);
        if let Some(water) = water_column_from_column(&col) {
            return water.bed_y;
        }
        let max_y = (CHUNK_HEIGHT as i32 - 2).min((col.target_height as i32) + 18);
        for y in (1..=max_y).rev() {
            if WORLD_NOISE.is_solid_3d(wx, y, wz, col.target_height, col.squash) {
                return y;
            }
        }
        1
    }

    /// Точка спавна на траве на суше рядом с началом координат.
    pub fn spawn_point() -> (i32, i32, i32) {
        for radius in 0..128i32 {
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    if radius > 0 && dx.abs() != radius && dz.abs() != radius {
                        continue;
                    }
                    let col = WORLD_NOISE.column_info(dx, dz);
                    if water_column_from_column(&col).is_some() {
                        continue;
                    }
                    if !matches!(
                        biome_of(&col),
                        Biome::Plains | Biome::Forest | Biome::BirchForest | Biome::Taiga
                    ) {
                        continue;
                    }
                    let top = Self::terrain_height(dx, dz);
                    if (SEA_LEVEL + 2..=95).contains(&top)
                        && Self::generated_block(dx, top, dz) == BlockType::Grass
                    {
                        return (dx, top, dz);
                    }
                }
            }
        }
        (0, Self::terrain_height(0, 0), 0)
    }

    pub fn is_solid_world(wx: i32, wy: i32, wz: i32) -> bool {
        if wy < 0 || wy >= CHUNK_HEIGHT as i32 {
            return false;
        }
        let col = WORLD_NOISE.column_info(wx, wz);
        if let Some(water) = water_column_from_column(&col) {
            // Вода и вырезанное над ней пространство не являются опорой,
            // а дно водоёма всегда остаётся твёрдым.
            if wy > water.bed_y {
                return false;
            }
            if wy == water.bed_y {
                return true;
            }
        }
        WORLD_NOISE.is_solid_3d(wx, wy, wz, col.target_height, col.squash)
    }

    pub fn is_water_world(wx: i32, wy: i32, wz: i32) -> bool {
        if wy < 0 || wy >= CHUNK_HEIGHT as i32 {
            return false;
        }
        let col = WORLD_NOISE.column_info(wx, wz);
        water_column_from_column(&col)
            .is_some_and(|water| wy > water.bed_y && wy <= water.surface_y)
    }

    /// Блок сгенерированного мира для ещё не загруженного чанка.
    pub fn generated_block(wx: i32, wy: i32, wz: i32) -> BlockType {
        if wy < 0 || wy >= CHUNK_HEIGHT as i32 {
            return BlockType::Air;
        }
        let col = WORLD_NOISE.column_info(wx, wz);

        if let Some(water) = water_column_from_column(&col) {
            if wy > water.surface_y {
                return BlockType::Air;
            }
            if wy > water.bed_y {
                return BlockType::Water;
            }
            let bed_material = underwater_bed_block(wx, wz, water);
            if wy == water.bed_y {
                return bed_material;
            }
            if !WORLD_NOISE.is_solid_3d(wx, wy, wz, col.target_height, col.squash) {
                return BlockType::Air;
            }
            return if wy + 2 >= water.bed_y {
                bed_material
            } else {
                BlockType::Stone
            };
        }

        if !WORLD_NOISE.is_solid_3d(wx, wy, wz, col.target_height, col.squash) {
            return BlockType::Air;
        }
        // Глубоко под поверхностью всегда камень: верхние слои (трава, земля,
        // песок) лежат только у самой поверхности.
        let surface_guess = col.target_height as i32;
        if wy + 12 < surface_guess {
            return BlockType::Stone;
        }

        // Ищем верх твёрдого слоя над `wy`, как это делает генератор чанка:
        // если над первой воздушной прослойкой снова есть твёрдый блок, то
        // `wy` — потолок пещеры, а не поверхность.
        let biome = biome_of(&col);
        let max_y = (surface_guess + 18).min(CHUNK_HEIGHT as i32 - 2);
        let mut depth = 0u32;
        let mut saw_air = false;
        for y in (wy + 1)..=max_y {
            let solid = WORLD_NOISE.is_solid_3d(wx, y, wz, col.target_height, col.squash);
            if solid {
                if saw_air {
                    return BlockType::Stone;
                }
                depth += 1;
                if depth > 3 {
                    return BlockType::Stone;
                }
            } else {
                saw_air = true;
            }
        }
        let top_y = wy + depth as i32;
        surface_block(top_y, depth, biome)
    }

    fn tree_hash(wx: i32, wz: i32) -> u32 {
        let mut h = (wx as u32).wrapping_mul(374761393) ^ (wz as u32).wrapping_mul(668265263);
        h = (h ^ (h >> 13)).wrapping_mul(1274126177);
        h ^ (h >> 16)
    }

    /// Детерминированный хеш для размещения яблок в кроне конкретного дерева.
    fn leaf_apple_hash(wx: i32, wz: i32, dx: i32, dy: i32, dz: i32) -> u32 {
        let mut h = (wx as u32).wrapping_mul(374_761_393)
            ^ (wz as u32).wrapping_mul(668_265_263)
            ^ (dx as u32).wrapping_mul(2_246_822_519)
            ^ (dy as u32).wrapping_mul(3_266_489_917)
            ^ (dz as u32).wrapping_mul(668_265_263);
        h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        h ^ (h >> 16)
    }

    fn grass_hash(wx: i32, wz: i32) -> u32 {
        let mut h = (wx as u32).wrapping_mul(2246822519) ^ (wz as u32).wrapping_mul(3266489917);
        h = (h ^ (h >> 15)).wrapping_mul(668265263);
        h = (h ^ (h >> 13)) ^ (h >> 16);
        h
    }

    /// Плотность короткой травы по биому (из 1000).
    fn short_grass_chance(wx: i32, wz: i32) -> u32 {
        let col = WORLD_NOISE.column_info(wx, wz);
        match biome_of(&col) {
            Biome::Forest => 180,
            Biome::BirchForest => 150,
            Biome::Taiga => 110,
            Biome::Plains => 300,
            _ => 0,
        }
    }

    /// Максимальная плотность деревьев по климату (из 1000). Не зависит от
    /// биома/воды, чтобы проверка соседей была дешёвой.
    fn tree_chance(wx: i32, wz: i32) -> u32 {
        if wx.abs() <= 2 && wz.abs() <= 2 {
            return 0;
        }
        let temp = WORLD_NOISE.temperature(wx, wz);
        let humid = WORLD_NOISE.humidity(wx, wz);
        // В жаркой сухой пустыне деревьев нет.
        if temp > 0.05 && humid < 0.02 {
            return 0;
        }
        if humid > 0.05 {
            55 // лес
        } else if humid > -0.04 {
            9 // редкие деревья на равнинах
        } else {
            3
        }
    }

    fn is_tree_candidate(wx: i32, wz: i32) -> bool {
        let roll = Self::tree_hash(wx, wz) % 1000;
        if roll >= 55 {
            return false;
        }
        roll < Self::tree_chance(wx, wz)
    }

    fn has_tree_at(wx: i32, wz: i32) -> bool {
        if !Self::is_tree_candidate(wx, wz) {
            return false;
        }
        // Не даём стволам стоять ближе 3 блоков: из пары близких кандидатов
        // выживает только «младший» по координатам, поэтому плотность леса
        // не падает квадратично.
        for dz in -2..=2 {
            for dx in -2..=2 {
                if dx == 0 && dz == 0 {
                    continue;
                }
                let (nx, nz) = (wx + dx, wz + dz);
                if (nx, nz) > (wx, wz) && Self::is_tree_candidate(nx, nz) {
                    return false;
                }
            }
        }

        let col = WORLD_NOISE.column_info(wx, wz);
        if !matches!(
            biome_of(&col),
            Biome::Forest | Biome::BirchForest | Biome::Taiga | Biome::Plains
        ) {
            return false;
        }
        if water_column_from_column(&col).is_some() {
            return false;
        }
        for dz in -1..=1 {
            for dx in -1..=1 {
                if Self::water_column(wx + dx, wz + dz).is_some() {
                    return false;
                }
            }
        }

        let h = Self::terrain_height(wx, wz);
        (SEA_LEVEL + 3..=95).contains(&h)
    }

    /// Генерирует компактную рудную жилу, заменяя только существующий камень
    fn generate_ore_vein(
        &mut self,
        seed: u32,
        start_x: i32,
        start_y: i32,
        start_z: i32,
        vein_size: usize,
        ore: BlockType,
    ) {
        let mut x = start_x as f32;
        let mut y = start_y as f32;
        let mut z = start_z as f32;
        let mut state = seed;

        let mut next_rand = || -> f32 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            ((state >> 8) & 0xFFFF) as f32 / 65535.0
        };

        for _ in 0..vein_size {
            let bx = x.round() as i32;
            let by = y.round() as i32;
            let bz = z.round() as i32;

            for dy in 0..=1 {
                for dz in 0..=1 {
                    for dx in 0..=1 {
                        let tx = bx + dx;
                        let ty = by + dy;
                        let tz = bz + dz;
                        if (tx as u32) < CHUNK_SIZE as u32
                            && (ty as u32) < CHUNK_HEIGHT as u32
                            && (tz as u32) < CHUNK_SIZE as u32
                            && self.get_block(tx as usize, ty as usize, tz as usize)
                                == BlockType::Stone
                        {
                            self.set_block(tx as usize, ty as usize, tz as usize, ore);
                        }
                    }
                }
            }

            x += (next_rand() - 0.5) * 1.6;
            y += (next_rand() - 0.5) * 1.2;
            z += (next_rand() - 0.5) * 1.6;
        }
    }

    pub fn generate(cx: i32, cz: i32) -> Self {
        let mut chunk = Self {
            blocks: vec![BlockType::Air; CHUNK_SIZE * CHUNK_HEIGHT * CHUNK_SIZE],
            solid_count: 0,
            min_surface_y: CHUNK_HEIGHT,
            max_surface_y: 0,
        };
        let base_wx = cx * CHUNK_SIZE as i32;
        let base_wz = cz * CHUNK_SIZE as i32;

        // 1. Рельеф, вода и верхние слои. Параметры каждой колонки считаем
        // один раз: климат, русло реки, озеро и 3D-плотность согласованы.
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let wx = base_wx + x as i32;
                let wz = base_wz + z as i32;
                let col = WORLD_NOISE.column_info(wx, wz);

                if let Some(water) = water_column_from_column(&col) {
                    // Дно водоёма: у берега/озёр песок, в глубине — камень.
                    let bed_y = water.bed_y.clamp(1, CHUNK_HEIGHT as i32 - 2);
                    let surface_y = water.surface_y.clamp(2, CHUNK_HEIGHT as i32 - 2);
                    let bed_material = underwater_bed_block(wx, wz, water);
                    for y in 0..=bed_y {
                        if y == bed_y {
                            chunk.set_block(x, y as usize, z, bed_material);
                        } else if WORLD_NOISE.is_solid_3d(wx, y, wz, col.target_height, col.squash)
                        {
                            let block = if y + 2 >= bed_y && bed_material == BlockType::Sand {
                                BlockType::Sand
                            } else {
                                BlockType::Stone
                            };
                            chunk.set_block(x, y as usize, z, block);
                        }
                    }
                    for y in (bed_y + 1)..=surface_y {
                        chunk.set_block(x, y as usize, z, BlockType::Water);
                    }
                    continue;
                }

                let biome = biome_of(&col);
                // Выше этой границы шум гарантированно даёт воздух.
                let max_y = (col.target_height as i32 + 18).min(CHUNK_HEIGHT as i32 - 2);
                let mut top_solid_y: Option<i32> = None;
                // Глубина от верхнего твёрдого блока; u32::MAX означает, что
                // между текущим блоком и поверхностью есть воздух (пещера).
                let mut depth = u32::MAX;
                for y in (0..=max_y).rev() {
                    let wy = y;
                    if !WORLD_NOISE.is_solid_3d(wx, wy, wz, col.target_height, col.squash) {
                        depth = u32::MAX;
                        continue;
                    }

                    let block = if top_solid_y.is_none() {
                        top_solid_y = Some(wy);
                        depth = 0;
                        surface_block(wy, 0, biome)
                    } else {
                        depth = depth.saturating_add(1);
                        surface_block(top_solid_y.unwrap_or(wy), depth, biome)
                    };

                    chunk.set_block(x, y as usize, z, block);
                }
            }
        }

        // 2. Рудные жилы в толще камня — распределение по высоте как в
        // ванильном Minecraft: уголь и железо тяготеют к середине, золото и
        // алмазы встречаются только глубоко.
        let chunk_seed =
            ((cx as u32).wrapping_mul(374761393)) ^ ((cz as u32).wrapping_mul(668265263));
        let mut rng = chunk_seed ^ 0x9E3779B9;
        let mut next_u32 = || -> u32 {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            rng
        };
        // Треугольное распределение высоты вокруг середины диапазона.
        let triangular_y = |lo: i32, hi: i32, next: &mut dyn FnMut() -> u32| -> i32 {
            let span = (hi - lo).max(1) as u32;
            let a = next() % span;
            let b = next() % span;
            lo + ((a + b) / 2) as i32
        };

        // Уголь: 10 жил, Y 5..100.
        for _ in 0..10 {
            let sx = (next_u32() % 14) as i32;
            let sy = triangular_y(5, 100, &mut next_u32);
            let sz = (next_u32() % 14) as i32;
            let s = next_u32();
            chunk.generate_ore_vein(s, sx, sy, sz, 5, BlockType::CoalOre);
        }
        // Железо: 8 жил, Y 3..64.
        for _ in 0..8 {
            let sx = (next_u32() % 14) as i32;
            let sy = triangular_y(3, 64, &mut next_u32);
            let sz = (next_u32() % 14) as i32;
            let s = next_u32();
            chunk.generate_ore_vein(s, sx, sy, sz, 4, BlockType::IronOre);
        }
        // Золото: 3 жилы, Y 2..32.
        for _ in 0..3 {
            let sx = (next_u32() % 14) as i32;
            let sy = triangular_y(2, 32, &mut next_u32);
            let sz = (next_u32() % 14) as i32;
            let s = next_u32();
            chunk.generate_ore_vein(s, sx, sy, sz, 3, BlockType::GoldOre);
        }
        // Алмаз: 2 жилы, Y 2..16.
        for _ in 0..2 {
            let sx = (next_u32() % 14) as i32;
            let sy = triangular_y(2, 16, &mut next_u32);
            let sz = (next_u32() % 14) as i32;
            let s = next_u32();
            chunk.generate_ore_vein(s, sx, sy, sz, 2, BlockType::DiamondOre);
        }

        // 3. Генерация деревьев по биомам: в берёзовом лесу растут только
        // берёзы (ствол 5..7 блоков, листья без яблок), в обычном лесу и на
        // равнинах — дубы (густые леса, редкие деревья на равнинах).
        for tz in -2..(CHUNK_SIZE as i32 + 2) {
            for tx in -2..(CHUNK_SIZE as i32 + 2) {
                let wx = base_wx + tx;
                let wz = base_wz + tz;
                if !Self::has_tree_at(wx, wz) {
                    continue;
                }

                let biome = biome_of(&WORLD_NOISE.column_info(wx, wz));
                let hash = Self::tree_hash(wx, wz);
                let is_spruce = biome == Biome::Taiga;
                let is_birch = biome == Biome::BirchForest;
                let (log, leaf, trunk_h) = if is_spruce {
                    (
                        BlockType::SpruceLog,
                        BlockType::SpruceLeaves,
                        6 + (hash % 4) as i32,
                    )
                } else if is_birch {
                    (
                        BlockType::BirchLog,
                        BlockType::BirchLeaves,
                        5 + (hash % 3) as i32,
                    )
                } else {
                    (BlockType::OakLog, BlockType::Leaves, 4 + (hash % 3) as i32)
                };

                let ground_y = Self::terrain_height(wx, wz);
                let top_y = ground_y + trunk_h;

                for dy in 1..=trunk_h {
                    let ly = ground_y + dy;
                    if (tx as u32) < CHUNK_SIZE as u32
                        && (tz as u32) < CHUNK_SIZE as u32
                        && (ly as u32) < CHUNK_HEIGHT as u32
                    {
                        chunk.set_block(tx as usize, ly as usize, tz as usize, log);
                    }
                }

                if is_spruce {
                    // Ель: конусная крона вдоль верхней части ствола.
                    // Чем ниже ярус, тем шире он, но не больше 2 блоков.
                    let ground_leaf_y = ground_y + 3;
                    for ly in (ground_leaf_y.max(ground_y + 1))..=top_y + 1 {
                        if ly < 0 || ly >= CHUNK_HEIGHT as i32 {
                            continue;
                        }
                        let from_top = top_y + 1 - ly;
                        let radius: i32 = match from_top {
                            0 => 0,
                            1 | 2 => 1,
                            _ => 2,
                        };
                        for dz in -radius..=radius {
                            for dx in -radius..=radius {
                                if radius == 2 && dx.abs() == 2 && dz.abs() == 2 {
                                    continue;
                                }
                                let lx = tx + dx;
                                let lz = tz + dz;
                                if (lx as u32) < CHUNK_SIZE as u32
                                    && (lz as u32) < CHUNK_SIZE as u32
                                {
                                    let cur =
                                        chunk.get_block(lx as usize, ly as usize, lz as usize);
                                    if cur == BlockType::Air {
                                        chunk.set_block(
                                            lx as usize,
                                            ly as usize,
                                            lz as usize,
                                            leaf,
                                        );
                                    }
                                }
                            }
                        }
                    }
                    continue;
                }

                for dy in -2..=1 {
                    let ly = top_y + dy;
                    if ly < 0 || ly >= CHUNK_HEIGHT as i32 {
                        continue;
                    }
                    let radius: i32 = if dy >= 0 { 1 } else { 2 };
                    for dz in -radius..=radius {
                        for dx in -radius..=radius {
                            if dx.abs() == radius && dz.abs() == radius && dy >= 0 {
                                continue;
                            }
                            let lx = tx + dx;
                            let lz = tz + dz;
                            if (lx as u32) < CHUNK_SIZE as u32 && (lz as u32) < CHUNK_SIZE as u32 {
                                let cur = chunk.get_block(lx as usize, ly as usize, lz as usize);
                                if cur == BlockType::Air {
                                    // Редкие яблоки в естественных кронах: у дуба и
                                    // берёзы свои визуальные варианты, шанс ~1/36 и
                                    // ~1/40 на лист, без гарантированного яблока
                                    // на каждое дерево.
                                    let h = Self::leaf_apple_hash(wx, wz, dx, dy, dz);
                                    let leaf = if is_birch {
                                        if h % 40 == 0 {
                                            BlockType::birch_apple_leaves_variant(h >> 8)
                                        } else {
                                            leaf
                                        }
                                    } else if h % 36 == 0 {
                                        BlockType::apple_leaves_variant(h >> 8)
                                    } else {
                                        leaf
                                    };
                                    chunk.set_block(lx as usize, ly as usize, lz as usize, leaf);
                                }
                            }
                        }
                    }
                }
            }
        }

        // 4. Короткая трава на траве в подходящих биомах.
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let Some(top_y) = (0..CHUNK_HEIGHT)
                    .rev()
                    .find(|&y| chunk.get_block(x, y, z) != BlockType::Air)
                else {
                    continue;
                };
                if top_y + 1 >= CHUNK_HEIGHT || chunk.get_block(x, top_y, z) != BlockType::Grass {
                    continue;
                }
                let wx = base_wx + x as i32;
                let wz = base_wz + z as i32;
                let chance = Self::short_grass_chance(wx, wz);
                if chance > 0 && Self::grass_hash(wx, wz) % 1000 < chance {
                    chunk.set_block(x, top_y + 1, z, BlockType::ShortGrass);
                }
            }
        }

        chunk
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::chunk::{chunk_coord_xz, local_coord_xz};

    #[test]
    fn generated_chunks_contain_all_ore_types() {
        let mut coal = false;
        let mut iron = false;
        let mut gold = false;
        let mut diamond = false;

        for cx in -2..=2 {
            for cz in -2..=2 {
                let chunk = Chunk::generate(cx, cz);
                for block in &chunk.blocks {
                    match block {
                        BlockType::CoalOre => coal = true,
                        BlockType::IronOre => iron = true,
                        BlockType::GoldOre => gold = true,
                        BlockType::DiamondOre => diamond = true,
                        _ => {}
                    }
                }
            }
        }

        assert!(coal, "coal ore was not generated");
        assert!(iron, "iron ore was not generated");
        assert!(gold, "gold ore was not generated");
        assert!(diamond, "diamond ore was not generated");
    }

    #[test]
    fn short_grass_grows_on_top_of_grass_blocks() {
        // Короткая трава должна появляться только на ячейках, где сверху
        // блок травы, и сам блок травы должен остаться.
        let mut found = false;
        for cx in -2..=2 {
            for cz in -2..=2 {
                let chunk = Chunk::generate(cx, cz);
                for x in 0..CHUNK_SIZE {
                    for z in 0..CHUNK_SIZE {
                        // Верхняя непустая ячейка.
                        let top_y = (0..CHUNK_HEIGHT)
                            .rev()
                            .find(|&y| chunk.get_block(x, y, z) != BlockType::Air);
                        if let Some(top_y) = top_y {
                            if chunk.get_block(x, top_y, z) == BlockType::ShortGrass {
                                found = true;
                                // Блок под ShortGrass в той же ячейке x,z должен быть Grass.
                                assert_eq!(
                                    chunk.get_block(x, top_y - 1, z),
                                    BlockType::Grass,
                                    "ShortGrass at ({x},{top_y},{z}) without Grass below"
                                );
                            }
                        }
                    }
                }
            }
        }
        assert!(found, "natural short grass was not generated");
    }

    #[test]
    fn generated_trees_contain_apple_leaves() {
        use std::collections::HashMap;
        let mut chunks = HashMap::new();
        for cx in -3..=3 {
            for cz in -3..=3 {
                chunks.insert((cx, cz), Chunk::generate(cx, cz));
            }
        }
        let get = |wx: i32, y: i32, wz: i32| -> BlockType {
            let (cx, cz) = chunk_coord_xz(wx, wz);
            let (lx, lz) = local_coord_xz(wx, wz);
            if (y as u32) >= CHUNK_HEIGHT as u32 {
                return BlockType::Air;
            }
            chunks[&(cx, cz)].get_block(lx as usize, y as usize, lz as usize)
        };

        let mut apple_leaves = 0usize;
        for cx in -2..=2 {
            for cz in -2..=2 {
                let chunk = &chunks[&(cx, cz)];
                for y in 0..CHUNK_HEIGHT {
                    for z in 0..CHUNK_SIZE {
                        for x in 0..CHUNK_SIZE {
                            let block = chunk.get_block(x, y, z);
                            if !block.is_apple_leaves() {
                                continue;
                            }
                            apple_leaves += 1;
                            // Яблочная листва должна быть частью кроны рядом со
                            // стволом своего дерева: дубовая — у дуба, берёзовая — у берёзы.
                            let wx = cx * CHUNK_SIZE as i32 + x as i32;
                            let wz = cz * CHUNK_SIZE as i32 + z as i32;
                            let log = if block.is_birch_apple_leaves() {
                                BlockType::BirchLog
                            } else {
                                BlockType::OakLog
                            };
                            let mut found_log = false;
                            'search: for oy in -2..=2i32 {
                                for oz in -2..=2i32 {
                                    for ox in -2..=2i32 {
                                        if get(wx + ox, y as i32 + oy, wz + oz) == log {
                                            found_log = true;
                                            break 'search;
                                        }
                                    }
                                }
                            }
                            assert!(
                                found_log,
                                "яблочная листва на ({wx},{y},{wz}) вне кроны дерева"
                            );
                        }
                    }
                }
            }
        }
        assert!(apple_leaves > 0, "в природных деревьях нет яблочной листвы");

        // Проверяем, что в природе встречаются разные визуальные варианты.
        let mut variants = [false; 6];
        for chunk in chunks.values() {
            for block in &chunk.blocks {
                for (idx, variant) in BlockType::APPLE_LEAVES.iter().enumerate() {
                    if *block == *variant {
                        variants[idx] = true;
                    }
                }
            }
        }
        assert!(
            variants.iter().all(|&v| v),
            "не все варианты яблочной листвы встречаются в природе: {variants:?}"
        );
    }

    #[test]
    fn tree_generation_is_deterministic() {
        let a = Chunk::generate(3, -4);
        let b = Chunk::generate(3, -4);
        assert_eq!(a.blocks, b.blocks);
    }

    #[test]
    fn generated_world_has_water_sand_and_dry_spawn() {
        let mut water = 0usize;
        let mut sand = 0usize;
        let mut water_columns = 0usize;
        for cx in -6..=6 {
            for cz in -6..=6 {
                let chunk = Chunk::generate(cx, cz);
                for z in 0..CHUNK_SIZE {
                    for x in 0..CHUNK_SIZE {
                        let mut has_water = false;
                        for y in 0..CHUNK_HEIGHT {
                            match chunk.get_block(x, y, z) {
                                BlockType::Water => {
                                    water += 1;
                                    has_water = true;
                                }
                                BlockType::Sand => sand += 1,
                                _ => {}
                            }
                        }
                        if has_water {
                            water_columns += 1;
                        }
                    }
                }
            }
        }
        assert!(water > 1000, "в природе не сгенерировалась вода: {water}");
        assert!(sand > 1000, "в природе не сгенерировался песок: {sand}");
        assert!(water_columns > 20);

        // Вода должна опираться на дно: непосредственно под водой не воздух.
        let water_chunk = Chunk::generate(0, 0);
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                for y in 1..CHUNK_HEIGHT {
                    if water_chunk.get_block(x, y, z) == BlockType::Water
                        && water_chunk.get_block(x, y - 1, z) != BlockType::Water
                    {
                        assert_ne!(
                            water_chunk.get_block(x, y - 1, z),
                            BlockType::Air,
                            "вода висит над воздухом в ({x},{y},{z})"
                        );
                    }
                }
            }
        }

        let (sx, sy, sz) = Chunk::spawn_point();
        assert_eq!(
            Chunk::generated_block(sx, sy, sz),
            BlockType::Grass,
            "спавн не на траве: ({sx},{sy},{sz})"
        );
        assert!(
            matches!(
                Chunk::generated_block(sx, sy + 1, sz),
                BlockType::Air | BlockType::ShortGrass
            ),
            "спавн засыпан"
        );
    }

    #[test]
    fn generated_world_contains_sea_river_and_lake_water() {
        let mut sea = 0usize;
        let mut elevated = 0usize;
        let mut deep_elevated = 0usize;
        for wz in (-96..=96).step_by(3) {
            for wx in (-96..=96).step_by(3) {
                let Some((surface, bed)) = Chunk::water_column_at(wx, wz) else {
                    continue;
                };
                if surface <= SEA_LEVEL {
                    sea += 1;
                } else {
                    elevated += 1;
                    if surface - bed >= 4 {
                        deep_elevated += 1;
                    }
                }
            }
        }
        assert!(sea > 50, "не найдено море: {sea}");
        assert!(
            elevated > 20,
            "не найдено рек и озёр выше уровня моря: {elevated}"
        );
        assert!(
            deep_elevated > 0,
            "не найдено глубоких озёр/русел: {deep_elevated}"
        );
    }

    #[test]
    fn birch_biome_generates_birch_trees_with_own_leaves() {
        let mut birch_logs = 0usize;
        let mut birch_leaves = 0usize;
        let mut birch_apples = 0usize;
        let mut checked_trees = 0usize;
        for cz in -8..=8 {
            for cx in -8..=8 {
                let chunk = Chunk::generate(cx, cz);
                for z in 0..CHUNK_SIZE {
                    for x in 0..CHUNK_SIZE {
                        // Верхний блок берёзового ствола в колонке.
                        let Some(mut y) = (1..CHUNK_HEIGHT as i32)
                            .rev()
                            .find(|&y| chunk.get_block(x, y as usize, z) == BlockType::BirchLog)
                        else {
                            continue;
                        };
                        birch_logs += 1;
                        // Убеждаемся, что это ствол берёзы: листва над ним —
                        // именно берёзовая, а не дубовая и не с яблоками.
                        while y > 0 && chunk.get_block(x, y as usize, z) == BlockType::BirchLog {
                            y -= 1;
                        }
                        // Над стволом и в кроне должны быть берёзовые листья.
                        let mut has_birch_leaves = false;
                        for ly in (y as usize + 1)..CHUNK_HEIGHT {
                            let b = chunk.get_block(x, ly, z);
                            if b == BlockType::BirchLeaves || b.is_birch_apple_leaves() {
                                has_birch_leaves = true;
                            }
                            if b == BlockType::Leaves || b.is_oak_apple_leaves() {
                                assert!(!has_birch_leaves, "дубовые листья в кроне берёзы");
                            }
                            if b.is_birch_apple_leaves() {
                                birch_apples += 1;
                            }
                        }
                        assert!(has_birch_leaves, "у берёзы нет берёзовых листьев");
                        birch_leaves += 1;
                        checked_trees += 1;
                    }
                }
            }
        }
        assert!(birch_logs > 20, "не найдено берёз: {birch_logs}");
        assert!(checked_trees > 0);
        assert!(birch_leaves > 0);
        assert!(
            birch_apples > 0,
            "в берёзовом лесу не появилось ни одного яблока"
        );
        // В холодном влажном биоме не должно быть дубовых брёвен.
        let mut cold_has_oak = false;
        for cz in -8..=8 {
            for cx in -8..=8 {
                let chunk = Chunk::generate(cx, cz);
                for z in 0..CHUNK_SIZE {
                    for x in 0..CHUNK_SIZE {
                        let wx = cx * CHUNK_SIZE as i32 + x as i32;
                        let wz = cz * CHUNK_SIZE as i32 + z as i32;
                        let col = WORLD_NOISE.column_info(wx, wz);
                        if biome_of(&col) != Biome::BirchForest {
                            continue;
                        }
                        for y in 1..CHUNK_HEIGHT {
                            if chunk.get_block(x, y, z) == BlockType::OakLog {
                                cold_has_oak = true;
                            }
                        }
                    }
                }
            }
        }
        assert!(!cold_has_oak, "в берёзовом лесу вырос дуб");
    }

    #[test]
    fn taiga_biome_generates_spruce_trees() {
        let mut spruce_logs = 0usize;
        let mut spruce_leaves = 0usize;
        let mut wrong_log_in_taiga = 0usize;
        for cz in -8..=8 {
            for cx in -8..=8 {
                let chunk = Chunk::generate(cx, cz);
                for z in 0..CHUNK_SIZE {
                    for x in 0..CHUNK_SIZE {
                        let wx = cx * CHUNK_SIZE as i32 + x as i32;
                        let wz = cz * CHUNK_SIZE as i32 + z as i32;
                        let biome = biome_of(&WORLD_NOISE.column_info(wx, wz));
                        for y in 1..CHUNK_HEIGHT {
                            match chunk.get_block(x, y, z) {
                                BlockType::SpruceLog => {
                                    spruce_logs += 1;
                                    assert_eq!(
                                        biome,
                                        Biome::Taiga,
                                        "ель выросла вне тайги на ({wx},{y},{wz})"
                                    );
                                }
                                BlockType::SpruceLeaves => spruce_leaves += 1,
                                BlockType::OakLog | BlockType::BirchLog
                                    if biome == Biome::Taiga =>
                                {
                                    wrong_log_in_taiga += 1;
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
        assert!(spruce_logs > 20, "не найдено елей: {spruce_logs}");
        assert!(
            spruce_leaves > spruce_logs * 2,
            "у елей мало листвы: брёвен {spruce_logs}, листвы {spruce_leaves}"
        );
        assert_eq!(wrong_log_in_taiga, 0, "в тайге выросли дубы или берёзы");
    }

    #[test]
    fn birch_grass_tint_changes_smoothly() {
        let mut birch_weights = Vec::new();
        let mut non_birch_weight = 1.0f32;
        for wz in -96..=96 {
            for wx in -96..=96 {
                let col = WORLD_NOISE.column_info(wx, wz);
                let biome = biome_of(&col);
                let t = grass_tint_at(wx as f32, wz as f32);
                let weight = (1.0 - t[0]) / 0.08;
                if biome == Biome::BirchForest {
                    birch_weights.push(weight);
                } else if matches!(biome, Biome::Forest | Biome::Plains) {
                    non_birch_weight = non_birch_weight.min(weight);
                }
            }
        }
        assert!(!birch_weights.is_empty(), "не найдено берёзового биома");
        assert!(
            birch_weights.iter().any(|&w| w > 0.6),
            "в глубине берёзового биома трава должна иметь свой оттенок"
        );
        assert!(
            non_birch_weight < 0.1,
            "вне берёзового биома оттенок должен вернуться к обычному"
        );
        // Соседние клетки не должны резко прыгать по цвету.
        let mut max_step = 0.0f32;
        for wz in -64..=64 {
            for wx in -64..=64 {
                let a = grass_tint_at(wx as f32, wz as f32);
                let b = grass_tint_at(wx as f32 + 1.0, wz as f32);
                let step = (a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs();
                max_step = max_step.max(step);
            }
        }
        assert!(max_step < 0.06, "цвет травы меняется рывком: {max_step}");
    }

    #[test]
    fn water_and_solid_queries_agree() {
        for (wx, wz) in [(0, 0), (17, -23), (-41, 62), (100, 100)] {
            let (surface, bed) = match Chunk::water_column_at(wx, wz) {
                Some(v) => v,
                None => continue,
            };
            assert!(Chunk::is_water_world(wx, surface, wz));
            assert!(Chunk::is_solid_world(wx, bed, wz));
            assert!(!Chunk::is_solid_world(wx, surface, wz));
        }
    }
}
