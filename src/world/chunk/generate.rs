use super::{Chunk, CHUNK_HEIGHT, CHUNK_SIZE};
use crate::{block::BlockType, noise::TerrainNoise};

const WORLD_NOISE: TerrainNoise = TerrainNoise::new(1337);

impl Chunk {
    pub fn terrain_height(wx: i32, wz: i32) -> i32 {
        let (target_h, squash) = WORLD_NOISE.column_terrain_params(wx, wz);
        let max_y = (CHUNK_HEIGHT as i32 - 2).min((target_h as i32) + 18);
        for y in (1..=max_y).rev() {
            if WORLD_NOISE.is_solid_3d(wx, y, wz, target_h, squash) {
                return y;
            }
        }
        1
    }

    pub fn is_solid_world(wx: i32, wy: i32, wz: i32) -> bool {
        if wy < 0 || wy >= CHUNK_HEIGHT as i32 {
            return false;
        }
        let (target_h, squash) = WORLD_NOISE.column_terrain_params(wx, wz);
        WORLD_NOISE.is_solid_3d(wx, wy, wz, target_h, squash)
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
        h ^ (h >> 13)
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

        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let wx = base_wx + x as i32;
                let wz = base_wz + z as i32;
                let (target_h, squash) = WORLD_NOISE.column_terrain_params(wx, wz);

                // Выше этой границы шум гарантированно даёт воздух (та же
                // оценка используется в `terrain_height`), поэтому не крутим
                // десятки пустых слоёв с шумом на каждый столбец чанка.
                let max_y = (target_h as i32 + 18).min(CHUNK_HEIGHT as i32 - 2);
                let mut air_above = 10u32;
                for y in (0..=max_y).rev() {
                    let wy = y;
                    if !WORLD_NOISE.is_solid_3d(wx, wy, wz, target_h, squash) {
                        air_above += 1;
                        continue;
                    }

                    let block = if air_above > 0 && (34..=68).contains(&wy) {
                        BlockType::Grass
                    } else if air_above > 0 && air_above <= 3 && (31..=68).contains(&wy) {
                        BlockType::Dirt
                    } else {
                        BlockType::Stone
                    };

                    chunk.set_block(x, y as usize, z, block);
                    air_above = 0;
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

        // Угольная руда: 16 жил на чанк, высота Y = 5..78 (встречается и в скалах/пещерах, и в глубине)
        for _ in 0..16 {
            let sx = (next_u32() % 14) as i32;
            let sy = 5 + (next_u32() % 74) as i32;
            let sz = (next_u32() % 14) as i32;
            let s = next_u32();
            chunk.generate_ore_vein(s, sx, sy, sz, 6, BlockType::CoalOre);
        }

        // Железная руда: 12 жил на чанк, высота Y = 4..56
        for _ in 0..12 {
            let sx = (next_u32() % 14) as i32;
            let sy = 4 + (next_u32() % 52) as i32;
            let sz = (next_u32() % 14) as i32;
            let s = next_u32();
            chunk.generate_ore_vein(s, sx, sy, sz, 4, BlockType::IronOre);
        }

        // Золотая руда: 8 жил на чанк, высота Y = 3..33 (глубоко под землёй)
        for _ in 0..8 {
            let sx = (next_u32() % 14) as i32;
            let sy = 3 + (next_u32() % 30) as i32;
            let sz = (next_u32() % 14) as i32;
            let s = next_u32();
            chunk.generate_ore_vein(s, sx, sy, sz, 5, BlockType::GoldOre);
        }

        // Алмазная руда: 5 жил на чанк, высота Y = 2..17 (самые глубокие слои)
        for _ in 0..5 {
            let sx = (next_u32() % 14) as i32;
            let sy = 2 + (next_u32() % 15) as i32;
            let sz = (next_u32() % 14) as i32;
            let s = next_u32();
            chunk.generate_ore_vein(s, sx, sy, sz, 4, BlockType::DiamondOre);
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
}
