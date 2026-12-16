use super::World;
use crate::{
    block::BlockType,
    chunk::{CHUNK_HEIGHT, CHUNK_SIZE},
};

impl World {
    pub fn tick_grass_growth(&mut self, device: &wgpu::Device, seed_tick: u32, elapsed_dt: f32) {
        if self.chunks.is_empty() {
            return;
        }

        // 1. Обновляем таймеры травы, накрытой блоками сверху (превращается в землю за ~60 сек)
        let mut to_dirt = Vec::new();
        self.decaying_grass.retain(|&[wx, wy, wz], timer| {
            *timer += elapsed_dt;
            if *timer >= 60.0 {
                to_dirt.push((wx, wy, wz));
                false
            } else {
                true
            }
        });

        for (wx, wy, wz) in to_dirt {
            if self.get_block(wx, wy, wz) == BlockType::Grass && self.is_solid(wx, wy + 1, wz) {
                self.apply_single_block(device, wx, wy, wz, BlockType::Dirt);
            }
        }

        // 2. Постепенное зарастание открытой земли травой
        let chunk_keys: Vec<(i32, i32)> = self.chunks.keys().copied().collect();
        let mut to_grow = Vec::new();

        for i in 0..12u32 {
            let hash = seed_tick
                .wrapping_mul(1664525)
                .wrapping_add(i.wrapping_mul(1013904223));
            let (cx, cz) = chunk_keys[(hash as usize) % chunk_keys.len()];
            let lx = ((hash >> 8) & 15) as usize;
            let lz = ((hash >> 12) & 15) as usize;
            let ly = ((hash >> 16) % (CHUNK_HEIGHT as u32 - 1)) as usize;

            if let Some(loaded) = self.chunks.get(&(cx, cz)) {
                if loaded.chunk.get_block(lx, ly, lz) == BlockType::Dirt
                    && loaded.chunk.get_block(lx, ly + 1, lz) == BlockType::Air
                {
                    let wx = cx * CHUNK_SIZE as i32 + lx as i32;
                    let wz = cz * CHUNK_SIZE as i32 + lz as i32;
                    to_grow.push((wx, ly as i32, wz));
                }
            }
        }

        for (wx, wy, wz) in to_grow {
            self.apply_single_block(device, wx, wy, wz, BlockType::Grass);
        }
    }
}
