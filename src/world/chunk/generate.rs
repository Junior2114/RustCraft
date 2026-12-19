use super::{Chunk, CHUNK_HEIGHT, CHUNK_SIZE};
use crate::{block::BlockType, noise::TerrainNoise};

const WORLD_NOISE: TerrainNoise = TerrainNoise::new(1337);

/// Уровень моря: низменности ниже него превращаются в озёра и прибрежные воды.
const SEA_LEVEL: i32 = 48;
/// Радиус, на котором колонка считается берегом (песок вместо травы).
const SHORE_MARGIN: i32 = 2;

/// Параметры водного столбца: верхний блок воды и дно под ним.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct WaterColumn {
    pub surface_y: i32,
    pub bed_y: i32,
}

impl Chunk {
    /// Параметры водного столбца по уже посчитанной базовой высоте рельефа.
    ///
    /// Вода детерминированно зависит только от мировых координат, поэтому
    /// одинаково видна и при генерации чанка, и при проверке соседей меша, и
    /// в физике/рейкасте для ещё не загруженных чанков.
    fn water_column_from_height(wx: i32, wz: i32, target_h: f32) -> Option<WaterColumn> {
        let h = target_h.round() as i32;
        let fx = wx as f32;
        let fz = wz as f32;
        let mut best: Option<WaterColumn> = None;

        let mut consider = |surface_y: i32, depth: i32| {
            let surface_y = surface_y.clamp(2, CHUNK_HEIGHT as i32 - 2);
            let depth = depth.clamp(1, 12);
            let bed_y = (surface_y - depth).max(1);
            if surface_y <= bed_y {
                return;
            }
            let candidate = WaterColumn { surface_y, bed_y };
            best = Some(match best {
                Some(cur) if cur.surface_y >= candidate.surface_y => cur,
                _ => candidate,
            });
        };

        // 1. Моря и низменные озёра: всё, что ниже уровня моря, залито водой.
        if h < SEA_LEVEL {
            let depth = (3 + (SEA_LEVEL - h) / 6).clamp(3, 8);
            consider(SEA_LEVEL, depth);
        }

        // 2. Реки: узкая извилистая полоса вокруг нулевой линии шума.
        // Домен слегка искривлён вторым шумом, чтобы русло не было прямым.
        let warp_x = WORLD_NOISE.perlin2d(fx * 0.021 + 91.0, fz * 0.021 - 37.0) * 18.0;
        let warp_z = WORLD_NOISE.perlin2d(fx * 0.021 - 53.0, fz * 0.021 + 67.0) * 18.0;
        let river = WORLD_NOISE
            .perlin2d(
                (fx + warp_x) * 0.0048 + 211.0,
                (fz + warp_z) * 0.0048 - 97.0,
            )
            .abs();
        let river_half_width =
            0.040 + WORLD_NOISE.perlin2d(fx * 0.012 + 19.0, fz * 0.012 + 83.0) * 0.012;
        if river < river_half_width && h > SEA_LEVEL {
            let raw_level =
                53.0 + WORLD_NOISE.perlin2d(fx * 0.0035 + 31.0, fz * 0.0035 + 57.0) * 20.0;
            let surface_y = (raw_level.round() as i32).clamp(SEA_LEVEL, h - 1);
            let depth = if river < river_half_width * 0.35 {
                3
            } else {
                2
            };
            consider(surface_y, depth);
        }

        // 3. Озёра в котловинах: пятна шума, где вода лежит на пару блоков
        // ниже окружающего рельефа. Чем ближе к центру пятна, тем глубже.
        let lake = WORLD_NOISE.perlin2d(fx * 0.0085 + 123.4, fz * 0.0085 - 77.7);
        if lake > 0.30 && h > SEA_LEVEL + 1 {
            let surface_y = h - 2;
            let depth = if lake > 0.46 {
                4
            } else if lake > 0.38 {
                3
            } else {
                1
            };
            consider(surface_y, depth);
        }

        best
    }

    pub(super) fn water_column(wx: i32, wz: i32) -> Option<WaterColumn> {
        let (target_h, _) = WORLD_NOISE.column_terrain_params(wx, wz);
        Self::water_column_from_height(wx, wz, target_h)
    }

    /// Публичный запрос водного столбца для системы частиц/сохранений/тестов.
    /// Возвращает `(surface_y, bed_y)`.
    pub fn water_column_at(wx: i32, wz: i32) -> Option<(i32, i32)> {
        Self::water_column(wx, wz).map(|w| (w.surface_y, w.bed_y))
    }

    /// Настоящая опорная высота рельефа (верх твёрдого блока), без воды.
    pub fn terrain_height(wx: i32, wz: i32) -> i32 {
        let (target_h, squash) = WORLD_NOISE.column_terrain_params(wx, wz);
        if let Some(water) = Self::water_column_from_height(wx, wz, target_h) {
            return water.bed_y;
        }
        let max_y = (CHUNK_HEIGHT as i32 - 2).min((target_h as i32) + 18);
        for y in (1..=max_y).rev() {
            if WORLD_NOISE.is_solid_3d(wx, y, wz, target_h, squash) {
                return y;
            }
        }
        1
    }

    /// Точка спавна на суше рядом с началом координат.
    pub fn spawn_point() -> (i32, i32, i32) {
        for radius in 0..48i32 {
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    if radius > 0 && dx.abs() != radius && dz.abs() != radius {
                        continue;
                    }
                    if Self::water_column(dx, dz).is_some() {
                        continue;
                    }
                    let top = Self::terrain_height(dx, dz);
                    if top > 4 && !Self::is_sand_surface(dx, dz) {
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
        let (target_h, squash) = WORLD_NOISE.column_terrain_params(wx, wz);
        if let Some(water) = Self::water_column_from_height(wx, wz, target_h) {
            // Вода и вырезанное над ней пространство не являются опорой,
            // а дно водоёма всегда остаётся твёрдым.
            if wy > water.bed_y {
                return false;
            }
            if wy == water.bed_y {
                return true;
            }
        }
        WORLD_NOISE.is_solid_3d(wx, wy, wz, target_h, squash)
    }

    pub fn is_water_world(wx: i32, wy: i32, wz: i32) -> bool {
        if wy < 0 || wy >= CHUNK_HEIGHT as i32 {
            return false;
        }
        let (target_h, _) = WORLD_NOISE.column_terrain_params(wx, wz);
        Self::water_column_from_height(wx, wz, target_h)
            .is_some_and(|water| wy > water.bed_y && wy <= water.surface_y)
    }

    /// Блок сгенерированного мира для ещё не загруженного чанка.
    pub fn generated_block(wx: i32, wy: i32, wz: i32) -> BlockType {
        if wy < 0 || wy >= CHUNK_HEIGHT as i32 {
            return BlockType::Air;
        }
        let (target_h, squash) = WORLD_NOISE.column_terrain_params(wx, wz);
        if let Some(water) = Self::water_column_from_height(wx, wz, target_h) {
            if wy > water.surface_y {
                return BlockType::Air;
            }
            if wy > water.bed_y {
                return BlockType::Water;
            }
            if wy == water.bed_y {
                return BlockType::Sand;
            }
            if !WORLD_NOISE.is_solid_3d(wx, wy, wz, target_h, squash) {
                return BlockType::Air;
            }
            return if wy + 2 >= water.bed_y {
                BlockType::Sand
            } else {
                BlockType::Stone
            };
        }
        if !WORLD_NOISE.is_solid_3d(wx, wy, wz, target_h, squash) {
            return BlockType::Air;
        }
        let above_solid = WORLD_NOISE.is_solid_3d(wx, wy + 1, wz, target_h, squash);
        if above_solid {
            BlockType::Stone
        } else if Self::is_sand_surface(wx, wz) {
            BlockType::Sand
        } else if (34..=68).contains(&wy) {
            BlockType::Grass
        } else {
            BlockType::Dirt
        }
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

    /// Песчаные биомы/пляжи: пятна на поверхности, где верхние слои
    /// состоят из песка вместо травы и земли.
    fn is_sand_surface(wx: i32, wz: i32) -> bool {
        let n = WORLD_NOISE.perlin2d(wx as f32 * 0.022 + 73.0, wz as f32 * 0.022 - 41.0);
        n > 0.28
    }

    /// Материал блока на глубине `depth` от настоящей поверхности колонки.
    ///
    /// `depth == 0` — самый верхний твёрдый блок, `depth == 1..=3` — слой
    /// земли/песка под ним. Всё, что отделено от поверхности пещерой или
    /// навесом (`depth == u32::MAX`), остаётся камнем: трава и земля больше
    /// не появляются на потолках и стенах пещер.
    fn surface_block(wx: i32, wz: i32, top_y: i32, depth: u32, near_water: bool) -> BlockType {
        if depth > 3 || !(31..=68).contains(&top_y) {
            return BlockType::Stone;
        }
        if near_water || Self::is_sand_surface(wx, wz) {
            return BlockType::Sand;
        }
        if depth == 0 && top_y >= 34 {
            BlockType::Grass
        } else {
            BlockType::Dirt
        }
    }

    fn grass_hash(wx: i32, wz: i32) -> u32 {
        let mut h = (wx as u32).wrapping_mul(2246822519) ^ (wz as u32).wrapping_mul(3266489917);
        h = (h ^ (h >> 15)).wrapping_mul(668265263);
        h = (h ^ (h >> 13)) ^ (h >> 16);
        h
    }

    /// Плотность короткой травы: луга гуще, открытые каменистые участки реже.
    fn short_grass_chance(wx: i32, wz: i32) -> u32 {
        let meadow = WORLD_NOISE.perlin2d(wx as f32 * 0.045 + 13.7, wz as f32 * 0.045 - 4.1);
        if meadow > 0.18 {
            480
        } else if meadow < -0.22 {
            60
        } else {
            210
        }
    }

    fn is_tree_candidate(wx: i32, wz: i32) -> bool {
        if wx.abs() <= 2 && wz.abs() <= 2 {
            return false;
        }
        let forest = WORLD_NOISE.perlin2d(wx as f32 * 0.018 + 5.5, wz as f32 * 0.018 - 8.3);
        let threshold = if forest > 0.08 { 14 } else { 3 };
        (Self::tree_hash(wx, wz) % 1000) < threshold
    }

    fn has_tree_at(wx: i32, wz: i32) -> bool {
        if !Self::is_tree_candidate(wx, wz) {
            return false;
        }

        // Не даём стволам вырастать ближе 3 блоков друг от друга
        for dz in -2..=2 {
            for dx in -2..=2 {
                if dx == 0 && dz == 0 {
                    continue;
                }
                if Self::is_tree_candidate(wx + dx, wz + dz) {
                    return false;
                }
            }
        }

        if Self::is_sand_surface(wx, wz) || Self::water_column(wx, wz).is_some() {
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
        (36..=66).contains(&h)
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

        // Предвычисляем рельеф и воду для чанка с запасом по краям: это даёт
        // песчаные пляжи на границах чанков без дополнительных запросов шума.
        let margin = SHORE_MARGIN as usize;
        let grid_w = CHUNK_SIZE + margin * 2;
        let mut grid_params = vec![(0.0f32, 0.0f32); grid_w * grid_w];
        let mut grid_water = vec![None; grid_w * grid_w];
        for gz in 0..grid_w {
            for gx in 0..grid_w {
                let wx = base_wx + gx as i32 - SHORE_MARGIN;
                let wz = base_wz + gz as i32 - SHORE_MARGIN;
                let (target_h, squash) = WORLD_NOISE.column_terrain_params(wx, wz);
                grid_params[gz * grid_w + gx] = (target_h, squash);
                grid_water[gz * grid_w + gx] = Self::water_column_from_height(wx, wz, target_h);
            }
        }
        let grid_index = |x: usize, z: usize| (z + margin) * grid_w + (x + margin);
        let near_water = |x: usize, z: usize| -> bool {
            let gx = x + margin;
            let gz = z + margin;
            for dz in 0..=margin * 2 {
                for dx in 0..=margin * 2 {
                    if grid_water[(gz + dz - margin) * grid_w + (gx + dx - margin)].is_some() {
                        return true;
                    }
                }
            }
            false
        };

        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let wx = base_wx + x as i32;
                let wz = base_wz + z as i32;
                let idx = grid_index(x, z);
                let (target_h, squash) = grid_params[idx];

                if let Some(water) = grid_water[idx] {
                    // Дно водоёма: верхний слой песка, ниже — песок/камень
                    // и обычные пещеры под ним. Всё выше дна до поверхности
                    // воды заполняется водой, а склоны выше воды срезаются.
                    let bed_y = water.bed_y.min(CHUNK_HEIGHT as i32 - 2).max(1);
                    for y in 0..=bed_y {
                        if y == bed_y {
                            chunk.set_block(x, y as usize, z, BlockType::Sand);
                        } else if WORLD_NOISE.is_solid_3d(wx, y, wz, target_h, squash) {
                            let block = if y + 2 >= bed_y {
                                BlockType::Sand
                            } else {
                                BlockType::Stone
                            };
                            chunk.set_block(x, y as usize, z, block);
                        }
                    }
                    let surface_y = water.surface_y.min(CHUNK_HEIGHT as i32 - 1);
                    for y in (bed_y + 1)..=surface_y {
                        chunk.set_block(x, y as usize, z, BlockType::Water);
                    }
                    continue;
                }

                // Выше этой границы шум гарантированно даёт воздух (та же
                // оценка используется в `terrain_height`), поэтому не крутим
                // десятки пустых слоёв с шумом на каждый столбец чанка.
                let max_y = (target_h as i32 + 18).min(CHUNK_HEIGHT as i32 - 2);
                let mut top_solid_y: Option<i32> = None;
                // Глубина от верхнего твёрдого блока; u32::MAX означает, что
                // между текущим блоком и поверхностью есть воздух (пещера).
                let mut depth = u32::MAX;
                let shore = near_water(x, z);
                for y in (0..=max_y).rev() {
                    let wy = y;
                    if !WORLD_NOISE.is_solid_3d(wx, wy, wz, target_h, squash) {
                        depth = u32::MAX;
                        continue;
                    }

                    let block = if top_solid_y.is_none() {
                        top_solid_y = Some(wy);
                        depth = 0;
                        Self::surface_block(wx, wz, wy, 0, shore)
                    } else {
                        depth = depth.saturating_add(1);
                        let top_y = top_solid_y.unwrap_or(wy);
                        Self::surface_block(wx, wz, top_y, depth, shore)
                    };

                    chunk.set_block(x, y as usize, z, block);
                }
            }
        }

        // 2. Генерация рудных жил в толще камня (уголь и железо)
        let chunk_seed =
            ((cx as u32).wrapping_mul(374761393)) ^ ((cz as u32).wrapping_mul(668265263));
        let mut rng = chunk_seed ^ 0x9E3779B9;
        let mut next_u32 = || -> u32 {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            rng
        };

        // Руды заметно реже, чем раньше: жил меньше и они компактнее.
        // Угольная руда: 5 жил на чанк, высота Y = 5..78.
        for _ in 0..5 {
            let sx = (next_u32() % 14) as i32;
            let sy = 5 + (next_u32() % 74) as i32;
            let sz = (next_u32() % 14) as i32;
            let s = next_u32();
            chunk.generate_ore_vein(s, sx, sy, sz, 4, BlockType::CoalOre);
        }

        // Железная руда: 3 жилы на чанк, высота Y = 4..56.
        for _ in 0..3 {
            let sx = (next_u32() % 14) as i32;
            let sy = 4 + (next_u32() % 52) as i32;
            let sz = (next_u32() % 14) as i32;
            let s = next_u32();
            chunk.generate_ore_vein(s, sx, sy, sz, 3, BlockType::IronOre);
        }

        // Золотая руда: 2 жилы на чанк, высота Y = 3..33.
        for _ in 0..2 {
            let sx = (next_u32() % 14) as i32;
            let sy = 3 + (next_u32() % 30) as i32;
            let sz = (next_u32() % 14) as i32;
            let s = next_u32();
            chunk.generate_ore_vein(s, sx, sy, sz, 3, BlockType::GoldOre);
        }

        // Алмазная руда: 2 маленькие жилы на чанк, высота Y = 2..17.
        for _ in 0..2 {
            let sx = (next_u32() % 14) as i32;
            let sy = 2 + (next_u32() % 15) as i32;
            let sz = (next_u32() % 14) as i32;
            let s = next_u32();
            chunk.generate_ore_vein(s, sx, sy, sz, 2, BlockType::DiamondOre);
        }

        // 3. Генерация дубов
        for tz in -2..(CHUNK_SIZE as i32 + 2) {
            for tx in -2..(CHUNK_SIZE as i32 + 2) {
                let wx = base_wx + tx;
                let wz = base_wz + tz;
                if !Self::has_tree_at(wx, wz) {
                    continue;
                }

                let ground_y = Self::terrain_height(wx, wz);
                let trunk_h = 4 + (Self::tree_hash(wx, wz) % 3) as i32;
                let top_y = ground_y + trunk_h;

                for dy in 1..=trunk_h {
                    let ly = ground_y + dy;
                    if (tx as u32) < CHUNK_SIZE as u32
                        && (tz as u32) < CHUNK_SIZE as u32
                        && (ly as u32) < CHUNK_HEIGHT as u32
                    {
                        chunk.set_block(tx as usize, ly as usize, tz as usize, BlockType::OakLog);
                    }
                }

                let mut apples_in_chunk = 0u32;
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
                                    // В естественных кронах с небольшим шансом
                                    // появляются блоки листвы с яблоками разных
                                    // визуальных вариантов.
                                    let h = Self::leaf_apple_hash(wx, wz, dx, dy, dz);
                                    let leaf = if h % 9 == 0 {
                                        apples_in_chunk += 1;
                                        BlockType::apple_leaves_variant(h >> 8)
                                    } else {
                                        BlockType::Leaves
                                    };
                                    chunk.set_block(lx as usize, ly as usize, lz as usize, leaf);
                                }
                            }
                        }
                    }
                }

                // Гарантируем хотя бы одно яблоко на каждое дерево, центр
                // которого находится в этом чанке.
                if apples_in_chunk == 0
                    && (tx as u32) < CHUNK_SIZE as u32
                    && (tz as u32) < CHUNK_SIZE as u32
                    && top_y + 1 >= 0
                    && top_y + 1 < CHUNK_HEIGHT as i32
                {
                    let center_y = (top_y + 1) as usize;
                    if chunk.get_block(tx as usize, center_y, tz as usize) == BlockType::Leaves {
                        let variant = BlockType::apple_leaves_variant(Self::tree_hash(wx, wz) >> 4);
                        chunk.set_block(tx as usize, center_y, tz as usize, variant);
                    }
                }
            }
        }

        // 4. Короткая трава: только на тех же поверхностях, где трава,
        // где её плотность (из шума мира) выбирает генератор.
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
                // Блок травы остаётся, короткая трава растёт на него
                // (в ячейку над поверхностью).
                let wx = base_wx + x as i32;
                let wz = base_wz + z as i32;
                if Self::grass_hash(wx, wz) % 1000 < Self::short_grass_chance(wx, wz) {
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
            let cx = wx.div_euclid(CHUNK_SIZE as i32);
            let cz = wz.div_euclid(CHUNK_SIZE as i32);
            let lx = wx.rem_euclid(CHUNK_SIZE as i32) as usize;
            let lz = wz.rem_euclid(CHUNK_SIZE as i32) as usize;
            if (y as u32) >= CHUNK_HEIGHT as u32 {
                return BlockType::Air;
            }
            chunks[&(cx, cz)].get_block(lx, y as usize, lz)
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
                            // Яблочная листва должна быть частью кроны рядом со стволом.
                            let wx = cx * CHUNK_SIZE as i32 + x as i32;
                            let wz = cz * CHUNK_SIZE as i32 + z as i32;
                            let mut found_log = false;
                            'search: for oy in -2..=2i32 {
                                for oz in -2..=2i32 {
                                    for ox in -2..=2i32 {
                                        if get(wx + ox, y as i32 + oy, wz + oz) == BlockType::OakLog
                                        {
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
