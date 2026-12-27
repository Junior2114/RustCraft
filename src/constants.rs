//! Централизованные константы игры, чтобы магические числа не были
//! разбросаны по модулям.

/// Размер чанка по X/Z (блоков).
pub const CHUNK_SIZE: usize = 16;
/// Высота чанка (блоков).
pub const CHUNK_HEIGHT: usize = 256;
/// Минимальная мировая высота.
pub const CHUNK_MIN_Y: i32 = -64;
/// Максимальная мировая высота (эксклюзивно).
pub const CHUNK_MAX_Y: i32 = 192;
/// Уровень моря.
pub const SEA_LEVEL: i32 = 63;
/// Радиус прорисовки чанков вокруг игрока.
pub const RENDER_DISTANCE: i32 = 8;
/// Дальность досягаемости игрока (блоков).
pub const REACH_DISTANCE: f32 = 5.5;
/// Тиков в секунду (Minecraft-стандарт).
pub const TICKS_PER_SECOND: f32 = 20.0;
/// Максимальный размер стака по умолчанию.
pub const DEFAULT_STACK_SIZE: u8 = 64;
