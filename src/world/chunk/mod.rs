mod generate;
mod mesher;

use crate::{block::BlockType, cube::Vertex};

pub const CHUNK_SIZE: usize = 16;
pub const CHUNK_HEIGHT: usize = 128;
pub const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_HEIGHT * CHUNK_SIZE;

/// Мировые координаты XZ → координаты чанка, в котором они лежат.
///
/// Деление евклидово: `-1` попадает в чанк `-1`, а не `0`. Это единственное
/// место с формулой разбиения на чанк — раньше она дублировалась в десятках
/// вызовов, и расхождение любого из них давало невидимую ошибку меша.
#[inline]
pub fn chunk_coord_xz(wx: i32, wz: i32) -> (i32, i32) {
    let size = CHUNK_SIZE as i32;
    (wx.div_euclid(size), wz.div_euclid(size))
}

/// Мировые координаты XZ → локальные координаты внутри чанка (`0..CHUNK_SIZE`).
#[inline]
pub fn local_coord_xz(wx: i32, wz: i32) -> (i32, i32) {
    let size = CHUNK_SIZE as i32;
    (wx.rem_euclid(size), wz.rem_euclid(size))
}

/// Отступ плоскости лестницы от стены (половина пикселя).
pub(crate) const LADDER_WALL_OFFSET: f32 = 0.5 / 16.0;
/// Горизонтальные границы крестовины короткой травы внутри блока.
pub(crate) const CROSS_PLANT_MIN: f32 = 0.05;
pub(crate) const CROSS_PLANT_MAX: f32 = 0.95;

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
