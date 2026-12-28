mod generate;
mod mesher;

use crate::{block::BlockType, cube::Vertex};
use std::sync::atomic::{AtomicU8, Ordering};

pub const CHUNK_SIZE: usize = 16;
/// Нижняя граница мира по Y (включительно).
pub const CHUNK_MIN_Y: i32 = -64;
/// Верхняя граница мира по Y (не включительно).
pub const CHUNK_MAX_Y: i32 = 128;
/// Высота колонки чанка: блоки от -64 до 127.
pub const CHUNK_HEIGHT: usize = (CHUNK_MAX_Y - CHUNK_MIN_Y) as usize;
pub const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_HEIGHT * CHUNK_SIZE;
/// Самая низкая высота перед бедроком: -60. Ниже лежит бедрок.
pub const MIN_SURFACE_Y: i32 = -60;
/// Верхний слой бедрока: -61 (и ниже до дна мира — тоже бедрок).
pub const BEDROCK_TOP_Y: i32 = -61;
/// Верхний слой плоского мира (блоки травы).
pub const FLAT_GRASS_Y: i32 = 28;
/// Слои земли плоского мира.
pub const FLAT_DIRT_MIN_Y: i32 = 24;
/// Нижний слой камня плоского мира (вплотную над бедроком).
pub const FLAT_STONE_MIN_Y: i32 = MIN_SURFACE_Y;

/// Попадает ли мировая высота в пределы мира.
#[inline]
pub const fn y_in_range(wy: i32) -> bool {
    wy >= CHUNK_MIN_Y && wy < CHUNK_MAX_Y
}

/// Мировая высота → индекс в массиве блоков чанка (0..CHUNK_HEIGHT).
#[inline]
pub(crate) const fn y_index(wy: i32) -> usize {
    (wy - CHUNK_MIN_Y) as usize
}

/// Мировой Y по индексу в массиве блоков чанка.
#[inline]
pub(crate) const fn y_from_index(sy: usize) -> i32 {
    sy as i32 + CHUNK_MIN_Y
}

/// Тип генерации мира: обычный или плоский.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum WorldType {
    #[default]
    Natural,
    Flat,
}

impl WorldType {
    /// Ключ для файла меты мира.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Natural => "natural",
            Self::Flat => "flat",
        }
    }

    pub fn from_key(s: &str) -> Option<Self> {
        match s.trim() {
            "natural" => Some(Self::Natural),
            "flat" => Some(Self::Flat),
            _ => None,
        }
    }

    /// Название типа мира для меню.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Natural => "Обычный",
            Self::Flat => "Плоский",
        }
    }
}

static WORLD_TYPE: AtomicU8 = AtomicU8::new(0);

/// Тип активного мира. Используется генератором для новых чанков.
pub fn set_world_type(kind: WorldType) {
    WORLD_TYPE.store(
        match kind {
            WorldType::Natural => 0,
            WorldType::Flat => 1,
        },
        Ordering::Relaxed,
    );
}

pub fn world_type() -> WorldType {
    if WORLD_TYPE.load(Ordering::Relaxed) == 1 {
        WorldType::Flat
    } else {
        WorldType::Natural
    }
}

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
    /// Дополнительное состояние клетки (ориентация дверей и люков).
    /// Индекс тот же, что и у `blocks`; `0` — состояние по умолчанию.
    pub(super) states: Vec<u8>,
    /// Минимальная высота занятого блока (индекс в массиве блоков).
    pub(super) min_surface_y: usize,
    /// Верхняя граница занятых блоков: индекс + 1 в массиве блоков.
    pub(super) max_surface_y: usize,
    pub solid_count: u32,
}

impl Chunk {
    /// Индекс блока в массиве по локальным X/Z и индексу высоты `sy`.
    #[inline(always)]
    pub(super) const fn index(x: usize, sy: usize, z: usize) -> usize {
        (sy << 8) | (z << 4) | x
    }

    /// Твёрдый ли блок для коллизии. `y` — мировая высота.
    #[inline(always)]
    pub fn is_solid_local(&self, x: i32, y: i32, z: i32) -> bool {
        if (x as u32) >= CHUNK_SIZE as u32 || !y_in_range(y) || (z as u32) >= CHUNK_SIZE as u32 {
            return false;
        }
        self.blocks[Self::index(x as usize, y_index(y), z as usize)].is_collision_solid()
    }

    /// Непрозрачный ли блок (скрывает соседние грани). `y` — мировая высота.
    #[inline(always)]
    pub fn is_opaque_local(&self, x: i32, y: i32, z: i32) -> bool {
        if (x as u32) >= CHUNK_SIZE as u32 || !y_in_range(y) || (z as u32) >= CHUNK_SIZE as u32 {
            return false;
        }
        self.blocks[Self::index(x as usize, y_index(y), z as usize)].is_opaque()
    }

    /// Блок по локальным X/Z и мировой высоте `y`.
    #[inline(always)]
    pub fn get_block(&self, x: usize, y: i32, z: usize) -> BlockType {
        if x >= CHUNK_SIZE || z >= CHUNK_SIZE || !y_in_range(y) {
            return BlockType::Air;
        }
        self.blocks[Self::index(x, y_index(y), z)]
    }

    /// Дополнительное состояние блока (ориентация двери/люка).
    #[inline(always)]
    pub fn get_state(&self, x: usize, y: i32, z: usize) -> u8 {
        if x >= CHUNK_SIZE || z >= CHUNK_SIZE || !y_in_range(y) {
            return 0;
        }
        self.states[Self::index(x, y_index(y), z)]
    }

    /// Меняет дополнительное состояние клетки. Возвращает `true`, если оно
    /// действительно изменилось.
    pub fn set_state(&mut self, x: usize, y: i32, z: usize, state: u8) -> bool {
        if x >= CHUNK_SIZE || z >= CHUNK_SIZE || !y_in_range(y) {
            return false;
        }
        let idx = Self::index(x, y_index(y), z);
        if self.states[idx] == state {
            return false;
        }
        self.states[idx] = state;
        true
    }

    /// Оставляет состояние клетки для двери/люка, иначе сбрасывает его.
    #[inline]
    fn state_after_block_change(old: BlockType, new: BlockType, state: u8) -> u8 {
        let keep = (old.is_door() && new.is_door()) || (old.is_trapdoor() && new.is_trapdoor());
        if keep {
            state
        } else {
            0
        }
    }

    /// Ставит блок по локальным X/Z и мировой высоте `y`.
    /// Состояние двери/люка сохраняется при смене варианта того же блока
    /// (например, при открытии) и сбрасывается для остальных блоков.
    pub fn set_block(&mut self, x: usize, y: i32, z: usize, block: BlockType) -> bool {
        if x >= CHUNK_SIZE || z >= CHUNK_SIZE || !y_in_range(y) {
            return false;
        }
        let sy = y_index(y);
        let idx = Self::index(x, sy, z);
        let old = self.blocks[idx];
        if old == block {
            return false;
        }

        self.blocks[idx] = block;
        self.states[idx] = Self::state_after_block_change(old, block, self.states[idx]);

        if old == BlockType::Air && block != BlockType::Air {
            self.solid_count += 1;
            if sy + 1 > self.max_surface_y {
                self.max_surface_y = sy + 1;
            }
        } else if old != BlockType::Air && block == BlockType::Air {
            self.solid_count = self.solid_count.saturating_sub(1);
            if sy < self.min_surface_y {
                self.min_surface_y = sy;
            }
        }

        true
    }
}
