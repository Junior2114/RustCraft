mod generate;
mod mesher;

use crate::{block::BlockType, cube::Vertex};

pub const CHUNK_SIZE: usize = 16;
pub const CHUNK_HEIGHT: usize = 128;
pub const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_HEIGHT * CHUNK_SIZE;

/// Результат построения геометрии чанка: непрозрачная часть и отдельный
/// прозрачный меш воды (рисуется вторым проходом с alpha-blending).
#[derive(Default)]
pub struct ChunkMeshes {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub water_vertices: Vec<Vertex>,
    pub water_indices: Vec<u32>,
}

#[derive(Clone)]
pub struct Chunk {
    pub(super) blocks: Vec<BlockType>,
    pub(super) min_surface_y: usize,
    pub(super) max_surface_y: usize,
    pub solid_count: u32,
}

impl Chunk {
    #[inline(always)]
    pub(super) const fn index(x: usize, y: usize, z: usize) -> usize {
        (y << 8) | (z << 4) | x
    }

    #[inline(always)]
    pub fn is_solid_local(&self, x: i32, y: i32, z: i32) -> bool {
        if (x as u32) >= CHUNK_SIZE as u32
            || (y as u32) >= CHUNK_HEIGHT as u32
            || (z as u32) >= CHUNK_SIZE as u32
        {
            return false;
        }
        self.blocks[Self::index(x as usize, y as usize, z as usize)].is_collision_solid()
    }

    #[inline(always)]
    pub fn is_opaque_local(&self, x: i32, y: i32, z: i32) -> bool {
        if (x as u32) >= CHUNK_SIZE as u32
            || (y as u32) >= CHUNK_HEIGHT as u32
            || (z as u32) >= CHUNK_SIZE as u32
        {
            return false;
        }
        self.blocks[Self::index(x as usize, y as usize, z as usize)].is_opaque()
    }

    #[inline(always)]
    pub fn get_block(&self, x: usize, y: usize, z: usize) -> BlockType {
        if x >= CHUNK_SIZE || y >= CHUNK_HEIGHT || z >= CHUNK_SIZE {
            return BlockType::Air;
        }
        self.blocks[Self::index(x, y, z)]
    }

    pub fn set_block(&mut self, x: usize, y: usize, z: usize, block: BlockType) -> bool {
        if x >= CHUNK_SIZE || y >= CHUNK_HEIGHT || z >= CHUNK_SIZE {
            return false;
        }
        let idx = Self::index(x, y, z);
        let old = self.blocks[idx];
        if old == block {
            return false;
        }

        self.blocks[idx] = block;

        if old == BlockType::Air && block != BlockType::Air {
            self.solid_count += 1;
            if y + 1 > self.max_surface_y {
                self.max_surface_y = y + 1;
            }
        } else if old != BlockType::Air && block == BlockType::Air {
            self.solid_count = self.solid_count.saturating_sub(1);
            if y < self.min_surface_y {
                self.min_surface_y = y;
            }
        }

        true
    }
}
