use crate::{
    block::BlockType,
    chest::ChestState,
    chunk::{y_in_range, WorldType},
    furnace::FurnaceState,
    items::{Hotbar, ItemStack},
    player::{GameMode, DEFAULT_MAX_HEALTH, DEFAULT_MAX_HUNGER},
};
use glam::Vec3;
use std::{
    collections::HashMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{mpsc, Mutex, OnceLock},
    time::{SystemTime, UNIX_EPOCH},
};

#[cfg(test)]
use crate::chunk::CHUNK_HEIGHT;

static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

/// id активного мира. `None` — основной мир в корне папки данных
/// (старый `world.dat`); `Some(id)` — мир из `worlds/<id>/`.
static ACTIVE_WORLD: Mutex<Option<String>> = Mutex::new(None);

/// Имя файла с названием и режимом мира внутри `worlds/<id>/`.
const WORLD_META_FILE: &str = "world.meta";

pub fn init_storage_dir(dir: PathBuf) {
    let _ = fs::create_dir_all(&dir);
    let _ = DATA_DIR.set(dir);
}

fn base_dir() -> PathBuf {
    DATA_DIR
        .get()
        .cloned()
        .unwrap_or_else(|| PathBuf::from("."))
}

fn worlds_dir_in(base: &Path) -> PathBuf {
    base.join("worlds")
}

fn active_world_id() -> Option<String> {
    ACTIVE_WORLD
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

/// Делает мир с данным id активным ("" — основной мир в корне данных).
/// После смены все чтения и записи сохранения идут в папку этого мира.
pub fn set_active_world(id: &str) {
    *ACTIVE_WORLD.lock().unwrap_or_else(|e| e.into_inner()) = if id.is_empty() {
        None
    } else {
        Some(id.to_owned())
    };
}

pub fn active_world() -> String {
    active_world_id().unwrap_or_default()
}

fn world_dir_in(base: &Path, id: Option<&str>) -> PathBuf {
    match id {
        Some(id) if !id.is_empty() => worlds_dir_in(base).join(id),
        _ => base.to_path_buf(),
    }
}

fn save_path() -> PathBuf {
    world_dir_in(&base_dir(), active_world_id().as_deref()).join("world.dat")
}

fn settings_path() -> PathBuf {
    base_dir().join("settings.dat")
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn file_mtime(path: &Path) -> u64 {
    fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn mode_key(mode: GameMode) -> &'static str {
    match mode {
        GameMode::Survival => "survival",
        GameMode::Creative => "creative",
        GameMode::Spectator => "spectator",
    }
}

fn parse_mode_key(s: &str) -> GameMode {
    match s.trim() {
        "creative" => GameMode::Creative,
        "spectator" => GameMode::Spectator,
        _ => GameMode::Survival,
    }
}

/// Информация о мире для списка миров в главном меню.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldInfo {
    /// id мира; пустая строка — основной мир в корне папки данных.
    pub id: String,
    pub name: String,
    pub mode: GameMode,
    /// Тип генерации: обычный или плоский.
    pub kind: WorldType,
    /// Семя генерации мира (для плоского мира на рельеф не влияет).
    pub seed: u32,
    /// Время последней игры (секунды с эпохи, 0 — неизвестно).
    pub last_played: u64,
}

struct WorldMeta {
    name: String,
    mode: GameMode,
    kind: WorldType,
    seed: u32,
    last: u64,
}

fn read_world_meta(dir: &Path) -> Option<WorldMeta> {
    let text = fs::read_to_string(dir.join(WORLD_META_FILE)).ok()?;
    let mut meta = WorldMeta {
        name: String::new(),
        mode: GameMode::Survival,
        kind: WorldType::Natural,
        seed: crate::world::biome::DEFAULT_WORLD_SEED,
        last: 0,
    };
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("name=") {
            meta.name = v.trim().to_owned();
        } else if let Some(v) = line.strip_prefix("mode=") {
            meta.mode = parse_mode_key(v);
        } else if let Some(v) = line.strip_prefix("kind=") {
            meta.kind = WorldType::from_key(v).unwrap_or(WorldType::Natural);
        } else if let Some(v) = line.strip_prefix("seed=") {
            meta.seed = v
                .trim()
                .parse()
                .unwrap_or(crate::world::biome::DEFAULT_WORLD_SEED);
        } else if let Some(v) = line.strip_prefix("last=") {
            meta.last = v.trim().parse().unwrap_or(0);
        }
    }
    Some(meta)
}

fn write_world_meta(dir: &Path, name: &str, mode: GameMode, kind: WorldType, seed: u32) {
    let _ = fs::create_dir_all(dir);
    let _ = fs::write(
        dir.join(WORLD_META_FILE),
        format!(
            "name={name}\nmode={}\nkind={}\nseed={seed}\nlast={}\n",
            mode_key(mode),
            kind.key(),
            unix_now()
        ),
    );
}

/// Режим мира, который ещё ни разу не сохранялся (только создан в меню).
pub fn active_world_mode() -> Option<GameMode> {
    let id = active_world_id()?;
    read_world_meta(&worlds_dir_in(&base_dir()).join(id)).map(|m| m.mode)
}

/// Тип активного мира. Основной старый мир всегда обычный.
pub fn active_world_type() -> WorldType {
    let Some(id) = active_world_id() else {
        return WorldType::Natural;
    };
    read_world_meta(&worlds_dir_in(&base_dir()).join(id))
        .map(|m| m.kind)
        .unwrap_or(WorldType::Natural)
}

/// Семя активного мира. Основной старый мир сгенерирован с семенем 1337.
pub fn active_world_seed() -> u32 {
    let Some(id) = active_world_id() else {
        return crate::world::biome::DEFAULT_WORLD_SEED;
    };
    read_world_meta(&worlds_dir_in(&base_dir()).join(id))
        .map(|m| m.seed)
        .unwrap_or(crate::world::biome::DEFAULT_WORLD_SEED)
}

/// Обновляет мету активного мира (режим и время последней игры). Для
/// основного мира в корне мета не ведётся: его режим читается из сохранения.
fn touch_active_world_meta(mode: GameMode) {
    let Some(id) = active_world_id() else {
        return;
    };
    let dir = worlds_dir_in(&base_dir()).join(&id);
    let meta = read_world_meta(&dir);
    let name = meta
        .as_ref()
        .map(|m| m.name.clone())
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| id.clone());
    let kind = meta.as_ref().map(|m| m.kind).unwrap_or(WorldType::Natural);
    let seed = meta
        .as_ref()
        .map(|m| m.seed)
        .unwrap_or(crate::world::biome::DEFAULT_WORLD_SEED);
    write_world_meta(&dir, &name, mode, kind, seed);
}

fn world_file_mode(path: &Path) -> Option<GameMode> {
    let data = read_save_file(path)?;
    parse_world(&data).map(|w| w.game_mode)
}

fn sanitize_world_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c == '\n' || c == '\r' || c == '\t' {
                ' '
            } else {
                c
            }
        })
        .take(32)
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "Новый мир".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn list_worlds_in(base: &Path) -> Vec<WorldInfo> {
    let mut out = Vec::new();
    // Основной мир: старый world.dat в корне папки данных.
    let root_world = base.join("world.dat");
    if root_world.exists() {
        let mode = world_file_mode(&root_world).unwrap_or(GameMode::Survival);
        out.push(WorldInfo {
            id: String::new(),
            name: "Основной мир".to_owned(),
            mode,
            kind: WorldType::Natural,
            seed: crate::world::biome::DEFAULT_WORLD_SEED,
            last_played: file_mtime(&root_world),
        });
    }
    if let Ok(entries) = fs::read_dir(worlds_dir_in(base)) {
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() {
                continue;
            }
            let Some(id) = dir.file_name().and_then(|n| n.to_str()).map(str::to_owned) else {
                continue;
            };
            let world_file = dir.join("world.dat");
            let meta = read_world_meta(&dir);
            if !world_file.exists() && meta.is_none() {
                continue;
            }
            let name = meta
                .as_ref()
                .map(|m| m.name.clone())
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| id.clone());
            let mode = meta
                .as_ref()
                .map(|m| m.mode)
                .or_else(|| world_file_mode(&world_file))
                .unwrap_or(GameMode::Survival);
            let kind = meta.as_ref().map(|m| m.kind).unwrap_or(WorldType::Natural);
            let seed = meta
                .as_ref()
                .map(|m| m.seed)
                .unwrap_or(crate::world::biome::DEFAULT_WORLD_SEED);
            let last = meta
                .as_ref()
                .map(|m| m.last)
                .unwrap_or(0)
                .max(file_mtime(&world_file))
                .max(file_mtime(&dir));
            out.push(WorldInfo {
                id,
                name,
                mode,
                kind,
                seed,
                last_played: last,
            });
        }
    }
    out.sort_by_key(|w| std::cmp::Reverse(w.last_played));
    out
}

/// Случайное семя для нового мира: время в наносекундах, перемешанное
/// с названием и счётчиком, чтобы два мира, созданные в одну секунду,
/// получили разные семена.
fn random_seed(name: &str) -> u32 {
    static COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mut h = (nanos as u32) ^ ((nanos >> 32) as u32).rotate_left(13);
    for b in name.bytes() {
        h = h.wrapping_mul(16_777_619) ^ b as u32;
    }
    h ^= COUNTER
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        .wrapping_mul(0x9E37_79B1);
    // Ноль — допустимое семя, поэтому не заменяем его на 1.
    let mut x = h.wrapping_add(0x9E37_79B9);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x
}

fn create_world_in(
    base: &Path,
    name: &str,
    mode: GameMode,
    kind: WorldType,
    seed: Option<u32>,
) -> WorldInfo {
    let worlds = worlds_dir_in(base);
    let _ = fs::create_dir_all(&worlds);
    let mut n = 1u32;
    let id = loop {
        let candidate = format!("w{n}");
        if !worlds.join(&candidate).exists() {
            break candidate;
        }
        n += 1;
    };
    let name = sanitize_world_name(name);
    let seed = seed.unwrap_or_else(|| random_seed(&name));
    write_world_meta(&worlds.join(&id), &name, mode, kind, seed);
    WorldInfo {
        id,
        name,
        mode,
        kind,
        seed,
        last_played: unix_now(),
    }
}

fn delete_world_in(base: &Path, id: &str) -> bool {
    if id.is_empty() {
        let mut ok = false;
        for file in ["world.dat", "world.dat.bak"] {
            let path = base.join(file);
            if path.exists() {
                ok |= fs::remove_file(path).is_ok();
            }
        }
        return ok;
    }
    if id.contains('/') || id.contains('\\') || id.contains("..") {
        return false;
    }
    fs::remove_dir_all(worlds_dir_in(base).join(id)).is_ok()
}

/// Список всех миров: основной мир и миры из `worlds/`.
pub fn list_worlds() -> Vec<WorldInfo> {
    list_worlds_in(&base_dir())
}

/// Создаёт папку нового мира с названием, режимом и типом генерации. Мир
/// появится в списке сразу, даже до первого сохранения.
pub fn create_world(name: &str, mode: GameMode, kind: WorldType, seed: Option<u32>) -> WorldInfo {
    create_world_in(&base_dir(), name, mode, kind, seed)
}

/// Название мира по id (для экрана загрузки).
pub fn world_name(id: &str) -> String {
    list_worlds()
        .into_iter()
        .find(|w| w.id == id)
        .map(|w| w.name)
        .unwrap_or_else(|| id.to_owned())
}

/// Удаляет мир навсегда (мир из `worlds/` — всю папку, основной — файлы
/// сохранения в корне папки данных).
pub fn delete_world(id: &str) -> bool {
    delete_world_in(&base_dir(), id)
}

const MAGIC_WORLD_V1: &[u8; 8] = b"RCRAFT01";
const MAGIC_WORLD_V2: &[u8; 8] = b"RCRAFT02";
const MAGIC_WORLD_V3: &[u8; 8] = b"RCRAFT03";
const MAGIC_WORLD_V4: &[u8; 8] = b"RCRAFT04";
const MAGIC_WORLD_V5: &[u8; 8] = b"RCRAFT05";
const MAGIC_WORLD_V6: &[u8; 8] = b"RCRAFT06";
/// RCRAFT07: к формату RCRAFT06 добавлен слот фонаря.
const MAGIC_WORLD_V7: &[u8; 8] = b"RCRAFT07";
/// Текущая версия: к формату RCRAFT07 добавлены состояния дверей/люков.
const MAGIC_WORLD: &[u8; 8] = b"RCRAFT08";

const MAGIC_SETTINGS_V1: &[u8; 8] = b"RCSETT01";
const MAGIC_SETTINGS: &[u8; 8] = b"RCSETT02";

/// Верхний предел размера файлов сохранения. Защищает от чтения
/// многогигабайтных/подменённых файлов в память и от OOM при загрузке.
const MAX_WORLD_SAVE_BYTES: usize = 16 * 1024 * 1024;
const MAX_SETTINGS_BYTES: usize = 4 * 1024;
/// Максимальная координата игрока в сохранении (как мировой барьер MC).
/// Ограничивает точность f32 и исключает переполнения при расчёте чанков.
const MAX_WORLD_COORD: f32 = 30_000_000.0;
/// Верхняя граница таймеров печи из файла (сек). Нормальные значения
/// намного меньше (максимум топлива — 80 с), защищает от «вечной» печи.
const MAX_SAVED_TIMER_SECS: f32 = 600.0;
const MAX_SECTION_INITIAL_CAPACITY: usize = 4096;

/// Минимальный размер записи в таблицах сохранения — используется для
/// проверки счётчиков до выделения памяти под `HashMap`.
const MODIFIED_BLOCK_BYTES: usize = 13;
const FURNACE_ENTRY_BYTES: usize = 12 + 3 * 4 + 12;
const CHEST_ENTRY_BYTES: usize = 12 + 27 * 4;

#[derive(Clone, Debug, PartialEq)]
pub struct GameSettings {
    pub fov: f32,
    pub render_distance: i32,
    pub max_fps: u32,
    pub fog_enabled: bool,
    pub shadows_enabled: bool,
    pub shadow_resolution: u32, // 1024, 2048, 4096
    pub vsync: bool,
    pub cloud_quality: u8, // 0 = Выкл, 1 = Быстро, 2 = Красиво
    pub mouse_sensitivity: f32,
    pub view_bobbing: bool,
    pub brightness: f32,
    /// Громкость звуков 0..1 (синтезируются кодом, см. `audio`).
    pub volume: f32,
    /// Идёт ли смена дня и ночи.
    pub day_night_cycle: bool,
    /// Инверсия обзора по вертикали (как в настройках Minecraft).
    pub invert_mouse_y: bool,
    /// Показ частиц разрушения блоков, искр и т. п.
    pub particles_enabled: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        let is_android = cfg!(target_os = "android");
        Self {
            fov: 75.0,
            // 4 чанка (64 блока) — баланс дальности и FPS на мобильном GPU.
            render_distance: if is_android { 4 } else { 8 },
            max_fps: if is_android { 60 } else { 240 },
            fog_enabled: true,
            // Тени — самая дорогая часть кадра на мобильных GPU.
            shadows_enabled: !is_android,
            shadow_resolution: if is_android { 1024 } else { 2048 },
            vsync: true,
            cloud_quality: if is_android { 1 } else { 2 },
            mouse_sensitivity: 1.0,
            view_bobbing: true,
            brightness: 0.5,
            volume: 0.8,
            day_night_cycle: true,
            invert_mouse_y: false,
            particles_enabled: true,
        }
    }
}

/// Запись в `world.dat` при сохранении. Заменяет длинный список аргументов
/// `save_world`, чтобы добавление нового поля не меняло сигнатуры вызовов.
pub struct WorldSaveData<'a> {
    pub player_pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub time_of_day: f32,
    pub game_mode: GameMode,
    pub hotbar: &'a Hotbar,
    pub health: u8,
    pub hunger: u8,
    pub modified_blocks: &'a HashMap<[i32; 3], BlockType>,
    /// Дополнительное состояние дверей/люков (только ненулевые значения).
    pub modified_states: &'a HashMap<[i32; 3], u8>,
    pub furnaces: &'a HashMap<[i32; 3], FurnaceState>,
    pub chests: &'a HashMap<[i32; 3], ChestState>,
}

pub struct SavedWorld {
    pub player_pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub time_of_day: f32,
    pub game_mode: GameMode,
    pub selected_slot: usize,
    pub slots: [Option<ItemStack>; 36],
    pub armor_slots: [Option<ItemStack>; 4],
    pub lantern_slot: Option<ItemStack>,
    pub health: u8,
    pub hunger: u8,
    pub modified_blocks: HashMap<[i32; 3], BlockType>,
    pub modified_states: HashMap<[i32; 3], u8>,
    pub furnaces: HashMap<[i32; 3], FurnaceState>,
    pub chests: HashMap<[i32; 3], ChestState>,
}

fn write_slot(buf: &mut Vec<u8>, slot: &Option<ItemStack>) {
    match slot {
        Some(stack) => {
            buf.push(stack.block as u8);
            buf.push(stack.count);
            buf.extend_from_slice(&stack.durability.to_le_bytes());
        }
        None => {
            buf.extend_from_slice(&[0, 0, 0, 0]);
        }
    }
}

/// Последовательный читатель бинарного формата. Все чтения проверяют границы
/// и возвращают `None` при обрезанном файле — паник на повреждённых данных нет.
struct Reader<'a> {
    data: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8], offset: usize) -> Self {
        Self { data, offset }
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.offset)
    }

    fn read_bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        let end = self.offset.checked_add(N)?;
        let bytes: [u8; N] = self.data.get(self.offset..end)?.try_into().ok()?;
        self.offset = end;
        Some(bytes)
    }

    fn read_u8(&mut self) -> Option<u8> {
        Some(self.read_bytes::<1>()?[0])
    }

    fn read_u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.read_bytes::<2>()?))
    }

    fn read_u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.read_bytes::<4>()?))
    }

    fn read_i32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.read_bytes::<4>()?))
    }

    fn read_f32(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.read_bytes::<4>()?))
    }

    /// Читает слот. Возвращает `None` только при обрезанном файле;
    /// пустой/неизвестный слот — это `Some(None)`.
    fn read_slot_v2(&mut self) -> Option<Option<ItemStack>> {
        let block_id = self.read_u8()?;
        let count = self.read_u8()?;
        let durability = self.read_u16()?;

        let Some(block) = BlockType::from_u8(block_id).map(BlockType::canonical_item) else {
            return Some(None);
        };
        if block == BlockType::Air || count == 0 {
            return Some(None);
        }

        let count = count.min(block.max_stack_size());
        let final_dur = if let Some(max_dur) = block.max_durability() {
            if durability > 0 && durability <= max_dur {
                durability
            } else {
                max_dur
            }
        } else {
            0
        };

        Some(Some(ItemStack {
            block,
            count,
            durability: final_dur,
        }))
    }
}

/// Собирает бинарное содержимое мира (без записи на диск).
fn encode_world(data: &WorldSaveData<'_>) -> Vec<u8> {
    let mut buf = Vec::with_capacity(
        280 + data.modified_blocks.len() * MODIFIED_BLOCK_BYTES
            + data.modified_states.len() * MODIFIED_BLOCK_BYTES
            + data.furnaces.len() * FURNACE_ENTRY_BYTES
            + data.chests.len() * CHEST_ENTRY_BYTES,
    );
    buf.extend_from_slice(MAGIC_WORLD);

    buf.extend_from_slice(&data.player_pos.x.to_le_bytes());
    buf.extend_from_slice(&data.player_pos.y.to_le_bytes());
    buf.extend_from_slice(&data.player_pos.z.to_le_bytes());
    buf.extend_from_slice(&data.yaw.to_le_bytes());
    buf.extend_from_slice(&data.pitch.to_le_bytes());
    buf.extend_from_slice(&data.time_of_day.to_le_bytes());

    let mode_byte = match data.game_mode {
        GameMode::Survival => 0u8,
        GameMode::Creative => 1u8,
        GameMode::Spectator => 2u8,
    };
    buf.push(mode_byte);
    buf.push(data.hotbar.selected as u8);

    for slot in &data.hotbar.slots {
        write_slot(&mut buf, slot);
    }
    for slot in &data.hotbar.armor_slots {
        write_slot(&mut buf, slot);
    }
    write_slot(&mut buf, &data.hotbar.lantern_slot);

    let count = data.modified_blocks.len() as u32;
    buf.extend_from_slice(&count.to_le_bytes());
    for (&[x, y, z], &block) in data.modified_blocks {
        buf.extend_from_slice(&x.to_le_bytes());
        buf.extend_from_slice(&y.to_le_bytes());
        buf.extend_from_slice(&z.to_le_bytes());
        buf.push(block as u8);
    }

    let furnace_count = data.furnaces.len() as u32;
    buf.extend_from_slice(&furnace_count.to_le_bytes());
    for (&[x, y, z], f) in data.furnaces {
        buf.extend_from_slice(&x.to_le_bytes());
        buf.extend_from_slice(&y.to_le_bytes());
        buf.extend_from_slice(&z.to_le_bytes());
        write_slot(&mut buf, &f.input);
        write_slot(&mut buf, &f.fuel);
        write_slot(&mut buf, &f.output);
        buf.extend_from_slice(&f.burn_time.to_le_bytes());
        buf.extend_from_slice(&f.max_burn_time.to_le_bytes());
        buf.extend_from_slice(&f.cook_time.to_le_bytes());
    }

    let chest_count = data.chests.len() as u32;
    buf.extend_from_slice(&chest_count.to_le_bytes());
    for (&[x, y, z], chest) in data.chests {
        buf.extend_from_slice(&x.to_le_bytes());
        buf.extend_from_slice(&y.to_le_bytes());
        buf.extend_from_slice(&z.to_le_bytes());
        for slot in &chest.slots {
            write_slot(&mut buf, slot);
        }
    }

    // RCRAFT06: здоровье и сытость в хвосте. Старые читатели RCRAFT05
    // просто игнорируют этот хвост, а новые при отсутствии берут дефолт.
    buf.push(data.health.min(DEFAULT_MAX_HEALTH));
    buf.push(data.hunger.min(DEFAULT_MAX_HUNGER));

    // RCRAFT08: состояния дверей и люков (координаты + байт состояния).
    let state_count = data.modified_states.len() as u32;
    buf.extend_from_slice(&state_count.to_le_bytes());
    for (&[x, y, z], &state) in data.modified_states {
        buf.extend_from_slice(&x.to_le_bytes());
        buf.extend_from_slice(&y.to_le_bytes());
        buf.extend_from_slice(&z.to_le_bytes());
        buf.push(state);
    }
    buf
}

/// Запись мира на диск без блокировки основного потока. Задания попадают
/// в один фоновый поток, поэтому порядок сохранений сохраняется: последнее
/// поставленное в очередь состояние всегда оказывается в файле последним.
enum SaveJob {
    Write {
        bytes: Vec<u8>,
        target: PathBuf,
        backup: PathBuf,
        /// Для синхронных сохранений: основной поток ждёт окончания записи.
        done: Option<mpsc::SyncSender<()>>,
    },
}

fn save_worker() -> Option<&'static mpsc::Sender<SaveJob>> {
    static SENDER: OnceLock<Option<mpsc::Sender<SaveJob>>> = OnceLock::new();
    SENDER
        .get_or_init(|| {
            let (tx, rx) = mpsc::channel::<SaveJob>();
            std::thread::Builder::new()
                .name("rustcraft-save".into())
                .spawn(move || {
                    for SaveJob::Write {
                        bytes,
                        target,
                        backup,
                        done,
                    } in rx
                    {
                        write_world_file(&bytes, &target, &backup);
                        if let Some(done) = done {
                            let _ = done.send(());
                        }
                    }
                })
                .ok()
                .map(|_| tx)
        })
        .as_ref()
}

fn write_world_file(buf: &[u8], target: &Path, backup: &Path) {
    let tmp_file = target.with_extension("dat.tmp");
    let Ok(mut file) = fs::File::create(&tmp_file) else {
        return;
    };
    if file.write_all(buf).is_err() {
        let _ = fs::remove_file(&tmp_file);
        return;
    }
    // Сохраняем временный файл на диск до атомарной замены, чтобы после
    // внезапного выключения не подхватить пустой/частичный world.dat.
    let _ = file.sync_all();
    drop(file);

    // Резервная копия предыдущего состояния перед заменой.
    if target.exists() {
        let _ = fs::copy(target, backup);
    }
    if replace_file(&tmp_file, target).is_err() {
        let _ = fs::remove_file(&tmp_file);
    }
}

/// Синхронно сохраняет мир: перед началом записи дожидается завершения уже
/// поставленных в очередь автосохранений, поэтому новое состояние не будет
/// перезаписано более старым.
pub fn save_world(data: &WorldSaveData<'_>) {
    touch_active_world_meta(data.game_mode);
    if let Some(tx) = save_worker() {
        let (done_tx, done_rx) = mpsc::sync_channel(1);
        let job = SaveJob::Write {
            bytes: encode_world(data),
            target: save_path(),
            backup: backup_path(),
            done: Some(done_tx),
        };
        match tx.send(job) {
            Ok(()) => {
                let _ = done_rx.recv();
                return;
            }
            Err(err) => {
                // Поток записи завершился — пишем синхронно без повторной
                // сериализации и без потери данных.
                let SaveJob::Write {
                    bytes,
                    target,
                    backup,
                    ..
                } = err.0;
                write_world_file(&bytes, &target, &backup);
                return;
            }
        }
    }
    write_world_file(&encode_world(data), &save_path(), &backup_path());
}

/// Неблокирующее сохранение для периодического автосейва: сериализация
/// занимает микросекунды, а запись и резервная копия уходят в фоновый поток.
pub fn save_world_async(data: &WorldSaveData<'_>) {
    touch_active_world_meta(data.game_mode);
    if let Some(tx) = save_worker() {
        let job = SaveJob::Write {
            bytes: encode_world(data),
            target: save_path(),
            backup: backup_path(),
            done: None,
        };
        match tx.send(job) {
            Ok(()) => return,
            Err(err) => {
                let SaveJob::Write {
                    bytes,
                    target,
                    backup,
                    ..
                } = err.0;
                write_world_file(&bytes, &target, &backup);
                return;
            }
        }
    }
    write_world_file(&encode_world(data), &save_path(), &backup_path());
}

/// Переносит временный файл на место цели. На Unix `rename` атомарен и
/// заменяет существующий файл; на Windows `rename` не перезаписывает цель.
fn replace_file(tmp: &Path, target: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        // Не удаляем старый файл заранее: сначала уводим его в .old, чтобы при
        // сбое между шагами можно было вернуть прежнее состояние.
        if target.exists() {
            let old = target.with_extension("dat.old");
            let _ = fs::remove_file(&old);
            fs::rename(target, &old)?;
            return match fs::rename(tmp, target) {
                Ok(()) => {
                    let _ = fs::remove_file(&old);
                    Ok(())
                }
                Err(err) => {
                    let _ = fs::rename(&old, target);
                    Err(err)
                }
            };
        }
    }
    fs::rename(tmp, target)
}

/// Путь к резервной копии мира (`world.dat.bak`).
fn backup_path() -> PathBuf {
    world_dir_in(&base_dir(), active_world_id().as_deref()).join("world.dat.bak")
}

pub fn load_world() -> Option<SavedWorld> {
    // Резервную копию читаем только если основной файл отсутствует или битый:
    // это экономит диск и память при обычном запуске.
    if let Some(data) = read_save_file(&save_path()) {
        if let Some(world) = load_world_from(Some(data), None) {
            return Some(world);
        }
    }
    load_world_from(None, read_save_file(&backup_path()))
}

/// Пробует основной файл, и только если его не удалось разобрать —
/// резервную копию. Битый `world.dat` не должен скрывать целый `.bak`.
fn load_world_from(primary: Option<Vec<u8>>, backup: Option<Vec<u8>>) -> Option<SavedWorld> {
    primary
        .and_then(|data| parse_world(&data))
        .or_else(|| backup.and_then(|data| parse_world(&data)))
}

fn read_save_file(path: &Path) -> Option<Vec<u8>> {
    read_limited(path, MAX_WORLD_SAVE_BYTES)
}

/// Читает файл целиком, но не больше `limit` байт. Размер проверяется и по
/// метаданным, и по фактически прочитанным байтам (защита от гонки/спецфайлов).
fn read_limited(path: &Path, limit: usize) -> Option<Vec<u8>> {
    let mut file = fs::File::open(path).ok()?;
    let declared = file.metadata().ok()?.len();
    if declared > limit as u64 {
        return None;
    }
    let mut data = Vec::with_capacity(declared as usize);
    Read::by_ref(&mut file)
        .take(limit as u64 + 1)
        .read_to_end(&mut data)
        .ok()?;
    if data.len() > limit {
        return None;
    }
    Some(data)
}

fn parse_world(data: &[u8]) -> Option<SavedWorld> {
    if data.len() < 8 {
        return None;
    }

    let magic = &data[0..8];
    let is_v8 = magic == MAGIC_WORLD;
    let is_v7 = magic == MAGIC_WORLD_V7;
    let is_v6 = magic == MAGIC_WORLD_V6;
    let is_v5 = magic == MAGIC_WORLD_V5;
    let is_v4 = magic == MAGIC_WORLD_V4;
    let is_v3 = magic == MAGIC_WORLD_V3;
    let is_v2 = magic == MAGIC_WORLD_V2;
    let is_v1 = magic == MAGIC_WORLD_V1;
    if !is_v1 && !is_v2 && !is_v3 && !is_v4 && !is_v5 && !is_v6 && !is_v7 && !is_v8 {
        return None;
    }

    let mut r = Reader::new(data, 8);
    let player_pos = Vec3::new(r.read_f32()?, r.read_f32()?, r.read_f32()?);
    let yaw = r.read_f32()?;
    let pitch = r.read_f32()?;
    let time_of_day = r.read_f32()?;
    if !player_pos.is_finite() || !yaw.is_finite() || !pitch.is_finite() || !time_of_day.is_finite()
    {
        return None;
    }
    let time_of_day = time_of_day.rem_euclid(1.0);
    // Нормализуем координаты и углы: битый/враждебный файл не должен
    // приводить к огромным координатам, потере точности f32 и NaN-камере.
    let player_pos = Vec3::new(
        player_pos.x.clamp(-MAX_WORLD_COORD, MAX_WORLD_COORD),
        player_pos.y.clamp(-MAX_WORLD_COORD, MAX_WORLD_COORD),
        player_pos.z.clamp(-MAX_WORLD_COORD, MAX_WORLD_COORD),
    );
    let yaw = yaw.rem_euclid(std::f32::consts::TAU);
    let max_pitch = 89.0_f32.to_radians();
    let pitch = pitch.clamp(-max_pitch, max_pitch);

    let game_mode = match r.read_u8()? {
        1 => GameMode::Creative,
        2 => GameMode::Spectator,
        _ => GameMode::Survival,
    };
    let selected_slot = (r.read_u8()? as usize).min(8);

    let mut slots = [None; 36];
    let mut armor_slots = [None; 4];
    let mut lantern_slot = None;

    if is_v8 || is_v7 || is_v6 || is_v5 || is_v4 || is_v3 {
        for slot in &mut slots {
            *slot = r.read_slot_v2()?;
        }
        for slot in &mut armor_slots {
            *slot = r.read_slot_v2()?;
        }
        if is_v8 || is_v7 {
            lantern_slot = r.read_slot_v2()?;
        }
    } else if is_v2 {
        for slot in &mut slots {
            *slot = r.read_slot_v2()?;
        }
    } else {
        for slot in &mut slots {
            let block_id = r.read_u8()?;
            let count = r.read_u8()?;
            if let Some(block) = BlockType::from_u8(block_id).map(BlockType::canonical_item) {
                if block != BlockType::Air && count > 0 {
                    *slot = Some(ItemStack::new(block, count.min(block.max_stack_size())));
                }
            }
        }
    }

    let block_count = r.read_u32()? as usize;
    if block_count > r.remaining() / MODIFIED_BLOCK_BYTES {
        return None;
    }
    // Не резервируем память под весь счётчик: файл может состоять из
    // дубликатов одного ключа и раздувать HashMap.
    let mut modified_blocks = HashMap::with_capacity(block_count.min(MAX_SECTION_INITIAL_CAPACITY));
    for _ in 0..block_count {
        let x = r.read_i32()?;
        let y = r.read_i32()?;
        let z = r.read_i32()?;
        let block_id = r.read_u8()?;
        if !y_in_range(y) {
            continue;
        }
        if let Some(block) = BlockType::from_u8(block_id) {
            modified_blocks.insert([x, y, z], block);
        }
    }
    // Текущая вода (уровни 1..7 и падающий столб) в сохранение не пишется:
    // как в Minecraft, она выводится заново из источников при загрузке чанка.
    // Старые сохранения успели накопить десятки тысяч таких клеток, и при
    // загрузке мира они заливали очередь тика жидкости — поставленный игроком
    // источник ждал своей очереди десятки секунд.
    modified_blocks.retain(|_, &mut block| !(block.is_water() && block != BlockType::Water));

    let mut furnaces = HashMap::new();
    if is_v8 || is_v7 || is_v6 || is_v5 || is_v4 {
        let furnace_count = r.read_u32()? as usize;
        if furnace_count > r.remaining() / FURNACE_ENTRY_BYTES {
            return None;
        }
        furnaces.reserve(furnace_count.min(MAX_SECTION_INITIAL_CAPACITY));
        for _ in 0..furnace_count {
            let x = r.read_i32()?;
            let y = r.read_i32()?;
            let z = r.read_i32()?;
            let input = r.read_slot_v2()?;
            let fuel = r.read_slot_v2()?;
            let output = r.read_slot_v2()?;
            let raw_burn_time = read_non_negative_f32(&mut r)?;
            let raw_max_burn_time = read_non_negative_f32(&mut r)?;
            let cook_time = read_non_negative_f32(&mut r)?.min(MAX_SAVED_TIMER_SECS);
            let max_burn_time = raw_max_burn_time.min(MAX_SAVED_TIMER_SECS);
            let burn_time = raw_burn_time.min(MAX_SAVED_TIMER_SECS).min(max_burn_time);
            if !y_in_range(y) {
                continue;
            }
            furnaces.insert(
                [x, y, z],
                FurnaceState {
                    input,
                    fuel,
                    output,
                    burn_time,
                    max_burn_time,
                    cook_time,
                },
            );
        }
    }

    let mut chests = HashMap::new();
    if is_v8 || is_v7 || is_v6 || is_v5 {
        let chest_count = r.read_u32()? as usize;
        if chest_count > r.remaining() / CHEST_ENTRY_BYTES {
            return None;
        }
        chests.reserve(chest_count.min(MAX_SECTION_INITIAL_CAPACITY));
        for _ in 0..chest_count {
            let x = r.read_i32()?;
            let y = r.read_i32()?;
            let z = r.read_i32()?;
            let mut chest = ChestState::default();
            for slot in &mut chest.slots {
                *slot = r.read_slot_v2()?;
            }
            if !y_in_range(y) {
                continue;
            }
            chests.insert([x, y, z], chest);
        }
    }

    let (health, hunger) = if is_v8 || is_v7 || is_v6 {
        (
            r.read_u8()?.min(DEFAULT_MAX_HEALTH),
            r.read_u8()?.min(DEFAULT_MAX_HUNGER),
        )
    } else {
        (DEFAULT_MAX_HEALTH, DEFAULT_MAX_HUNGER)
    };

    let mut modified_states = HashMap::new();
    if is_v8 {
        let state_count = r.read_u32()? as usize;
        if state_count > r.remaining() / MODIFIED_BLOCK_BYTES {
            return None;
        }
        modified_states.reserve(state_count.min(MAX_SECTION_INITIAL_CAPACITY));
        for _ in 0..state_count {
            let x = r.read_i32()?;
            let y = r.read_i32()?;
            let z = r.read_i32()?;
            let state = r.read_u8()?;
            if state == 0 || !y_in_range(y) {
                continue;
            }
            let valid = modified_blocks
                .get(&[x, y, z])
                .is_some_and(|b| b.is_door() || b.is_trapdoor());
            if valid {
                modified_states.insert([x, y, z], state);
            }
        }
    }

    for (&coord, block) in modified_blocks.iter_mut() {
        if block.is_furnace_lit() {
            let burning = furnaces
                .get(&coord)
                .map(|f| f.is_burning())
                .unwrap_or(false);
            if !burning {
                *block = block.with_furnace_lit(false);
            }
        }
    }

    Some(SavedWorld {
        player_pos,
        yaw,
        pitch,
        time_of_day,
        game_mode,
        selected_slot,
        slots,
        armor_slots,
        lantern_slot,
        health,
        hunger,
        modified_blocks,
        modified_states,
        furnaces,
        chests,
    })
}

fn read_non_negative_f32(r: &mut Reader<'_>) -> Option<f32> {
    let value = r.read_f32()?;
    Some(if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    })
}

pub fn save_settings(settings: &GameSettings) {
    let mut buf = Vec::with_capacity(48);
    buf.extend_from_slice(MAGIC_SETTINGS);
    buf.extend_from_slice(&settings.fov.to_le_bytes());
    buf.extend_from_slice(&settings.render_distance.to_le_bytes());
    buf.extend_from_slice(&settings.max_fps.to_le_bytes());
    buf.push(u8::from(settings.fog_enabled));
    buf.push(u8::from(settings.shadows_enabled));
    buf.extend_from_slice(&settings.mouse_sensitivity.to_le_bytes());
    buf.push(u8::from(settings.view_bobbing));
    buf.extend_from_slice(&settings.brightness.to_le_bytes());
    buf.extend_from_slice(&settings.shadow_resolution.to_le_bytes());
    buf.push(u8::from(settings.vsync));
    buf.push(settings.cloud_quality);
    // Хвост формата RCSETT02: читается только если файл длиннее 41 байта.
    buf.extend_from_slice(&settings.volume.clamp(0.0, 1.0).to_le_bytes());
    // Необязательный хвост RCSETT02: новые переключатели.
    buf.push(u8::from(settings.day_night_cycle));
    buf.push(u8::from(settings.invert_mouse_y));
    buf.push(u8::from(settings.particles_enabled));

    let target = settings_path();
    let tmp_file = target.with_extension("dat.tmp");
    if fs::write(&tmp_file, &buf).is_ok() && replace_file(&tmp_file, &target).is_err() {
        let _ = fs::remove_file(&tmp_file);
    }
}

pub fn load_settings() -> GameSettings {
    let Some(data) = read_limited(&settings_path(), MAX_SETTINGS_BYTES) else {
        return GameSettings::default();
    };
    parse_settings(&data)
}

/// Разбор содержимого `settings.dat` (выделено для тестов): короткие и старые
/// файлы пробрасываются к дефолтам по полям, громкость без хвоста — 0.8.
fn parse_settings(data: &[u8]) -> GameSettings {
    if data.len() < 22 {
        return GameSettings::default();
    }

    let magic = &data[0..8];
    if magic != MAGIC_SETTINGS && magic != MAGIC_SETTINGS_V1 {
        return GameSettings::default();
    }

    let raw_fov = f32::from_le_bytes(data[8..12].try_into().unwrap_or([0; 4]));
    let fov = if raw_fov.is_finite() {
        raw_fov.clamp(50.0, 110.0)
    } else {
        75.0
    };
    let render_distance =
        i32::from_le_bytes(data[12..16].try_into().unwrap_or([0; 4])).clamp(2, 24);
    let max_fps = u32::from_le_bytes(data[16..20].try_into().unwrap_or([0; 4])).clamp(30, 240);
    let fog_enabled = data[20] != 0;
    let shadows_enabled = data[21] != 0;

    let (mouse_sensitivity, view_bobbing, brightness) = if data.len() >= 31 {
        let raw_sens = f32::from_le_bytes(data[22..26].try_into().unwrap_or([0; 4]));
        let sens = if raw_sens.is_finite() {
            raw_sens.clamp(0.2, 2.0)
        } else {
            1.0
        };
        let bob = data[26] != 0;
        let raw_bright = f32::from_le_bytes(data[27..31].try_into().unwrap_or([0; 4]));
        let bright = if raw_bright.is_finite() {
            raw_bright.clamp(0.0, 1.0)
        } else {
            0.5
        };
        (sens, bob, bright)
    } else {
        (1.0, true, 0.5)
    };

    let (shadow_resolution, vsync, cloud_quality) = if magic == MAGIC_SETTINGS && data.len() >= 37 {
        let raw_res = u32::from_le_bytes(data[31..35].try_into().unwrap_or([0; 4]));
        let res = match raw_res {
            1024 | 2048 | 4096 => raw_res,
            _ => 2048,
        };
        let vsync = data[35] != 0;
        let clouds = data[36].min(2);
        (res, vsync, clouds)
    } else {
        (2048, true, 2)
    };

    // Громкость: в старых RCSETT02-файлах поля нет — дефолт 0.8.
    let volume = if data.len() >= 41 {
        let raw = f32::from_le_bytes(data[37..41].try_into().unwrap_or([0; 4]));
        if raw.is_finite() {
            raw.clamp(0.0, 1.0)
        } else {
            0.8
        }
    } else {
        0.8
    };

    // Новые переключатели: в старых файлах их нет — берём дефолты.
    let (day_night_cycle, invert_mouse_y, particles_enabled) = if data.len() >= 44 {
        (data[41] != 0, data[42] != 0, data[43] != 0)
    } else {
        (true, false, true)
    };

    GameSettings {
        fov,
        render_distance,
        max_fps,
        fog_enabled,
        shadows_enabled,
        shadow_resolution,
        vsync,
        cloud_quality,
        mouse_sensitivity,
        view_bobbing,
        brightness,
        volume,
        day_night_cycle,
        invert_mouse_y,
        particles_enabled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_world_data<'a>(
        hotbar: &'a Hotbar,
        modified_blocks: &'a HashMap<[i32; 3], BlockType>,
        modified_states: &'a HashMap<[i32; 3], u8>,
        furnaces: &'a HashMap<[i32; 3], FurnaceState>,
        chests: &'a HashMap<[i32; 3], ChestState>,
    ) -> WorldSaveData<'a> {
        WorldSaveData {
            player_pos: Vec3::new(4.5, 70.0, 6.5),
            yaw: 0.25,
            pitch: -0.1,
            time_of_day: 0.5,
            game_mode: GameMode::Survival,
            hotbar,
            health: 13,
            hunger: 7,
            modified_blocks,
            modified_states,
            furnaces,
            chests,
        }
    }

    #[test]
    fn chest_storage_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "rustcraft_save_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        init_storage_dir(dir.clone());

        let mut chests = HashMap::new();
        let mut chest = ChestState::default();
        chest.slots[0] = Some(ItemStack::new(BlockType::Diamond, 12));
        chest.slots[26] = Some(ItemStack::new(BlockType::DiamondPickaxe, 1));
        chests.insert([4, 5, 6], chest);
        let hotbar = Hotbar::default();
        let modified = HashMap::new();
        let furnaces = HashMap::new();
        save_world(&empty_world_data(
            &hotbar,
            &modified,
            &HashMap::new(),
            &furnaces,
            &chests,
        ));

        let loaded = load_world().expect("сохранённый мир должен читаться");
        let loaded_chest = loaded.chests.get(&[4, 5, 6]).expect("сундук потерян");
        let first = loaded_chest.slots[0].expect("первый слот пуст");
        assert_eq!(first.block, BlockType::Diamond);
        assert_eq!(first.count, 12);
        let last = loaded_chest.slots[26].expect("последний слот пуст");
        assert_eq!(last.block, BlockType::DiamondPickaxe);
        assert_eq!(
            last.durability,
            BlockType::DiamondPickaxe.max_durability().unwrap()
        );
        assert_eq!(loaded.health, 13);
        assert_eq!(loaded.hunger, 7);

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn v5_save_without_vitals_loads_with_default_health_and_hunger() {
        let mut hotbar = Hotbar::default();
        hotbar.slots[0] = Some(ItemStack::new(BlockType::Apple, 3));
        let modified = HashMap::from([([1, 2, 3], BlockType::Torch)]);
        let furnaces = HashMap::new();
        let chests = HashMap::new();
        let no_states = HashMap::new();
        let mut data = empty_world_data(&hotbar, &modified, &no_states, &furnaces, &chests);
        data.health = 4;
        data.hunger = 1;
        let mut bytes = encode_world(&data);
        // Убираем 4-байтовый слот фонаря (формат V7), получая раскладку V6/V5.
        let lantern_at = 34 + 36 * 4 + 4 * 4;
        bytes.drain(lantern_at..lantern_at + 4);
        bytes[0..8].copy_from_slice(MAGIC_WORLD_V5);
        bytes.truncate(bytes.len() - 2);

        let loaded = parse_world(&bytes).expect("RCRAFT05 должен читаться");
        assert_eq!(loaded.health, DEFAULT_MAX_HEALTH);
        assert_eq!(loaded.hunger, DEFAULT_MAX_HUNGER);
        assert_eq!(
            loaded.modified_blocks.get(&[1, 2, 3]),
            Some(&BlockType::Torch)
        );
        assert_eq!(
            loaded.slots[0].map(|s| (s.block, s.count)),
            Some((BlockType::Apple, 3))
        );
    }

    #[test]
    fn door_and_trapdoor_states_roundtrip() {
        let hotbar = Hotbar::default();
        let mut modified = HashMap::new();
        modified.insert([1, 64, 2], BlockType::OakDoorBottomOpen);
        modified.insert([3, 64, 4], BlockType::BirchTrapdoor);
        modified.insert([5, 64, 6], BlockType::Stone);
        let mut states = HashMap::new();
        states.insert(
            [1, 64, 2],
            crate::block::door_state(crate::block::HorizontalFacing::West, true),
        );
        states.insert(
            [3, 64, 4],
            crate::block::trapdoor_state(crate::block::HorizontalFacing::South, true),
        );
        // Состояние у блока, не являющегося дверью/люком, не сохраняется.
        states.insert([5, 64, 6], 7);
        let furnaces = HashMap::new();
        let chests = HashMap::new();
        let data = empty_world_data(&hotbar, &modified, &states, &furnaces, &chests);
        let loaded = parse_world(&encode_world(&data)).expect("сохранение должно читаться");
        assert_eq!(loaded.modified_states.get(&[1, 64, 2]), Some(&7));
        assert_eq!(loaded.modified_states.get(&[3, 64, 4]), Some(&6));
        assert_eq!(loaded.modified_states.get(&[5, 64, 6]), None);
    }

    #[test]
    fn corrupted_or_truncated_world_is_rejected() {
        let hotbar = Hotbar::default();
        let modified = HashMap::new();
        let furnaces = HashMap::new();
        let chests = HashMap::new();
        let mut bytes = encode_world(&empty_world_data(
            &hotbar,
            &modified,
            &HashMap::new(),
            &furnaces,
            &chests,
        ));
        assert!(parse_world(&bytes).is_some());

        let truncated = bytes[..bytes.len() - 3].to_vec();
        assert!(
            parse_world(&truncated).is_none(),
            "обрыв хвоста должен отклоняться"
        );

        // Огромный счётчик блоков не должен приводить к выделению памяти.
        let count_offset = 34 + 36 * 4 + 4 * 4 + 4;
        bytes[count_offset..count_offset + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(parse_world(&bytes).is_none());

        // NaN в позиции игрока — битый файл.
        let mut nan_pos = encode_world(&empty_world_data(
            &hotbar,
            &modified,
            &HashMap::new(),
            &furnaces,
            &chests,
        ));
        nan_pos[8..12].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(parse_world(&nan_pos).is_none());
    }

    #[test]
    fn settings_volume_roundtrip_and_legacy_default() {
        // Современный RCSETT02 (37 байт без громкости): дефолт 0.8.
        let mut legacy: Vec<u8> = Vec::new();
        legacy.extend_from_slice(MAGIC_SETTINGS);
        legacy.extend_from_slice(&90.0_f32.to_le_bytes()); // fov
        legacy.extend_from_slice(&6_i32.to_le_bytes()); // render_distance
        legacy.extend_from_slice(&120_u32.to_le_bytes()); // max_fps
        legacy.push(1); // fog
        legacy.push(0); // shadows
        legacy.extend_from_slice(&1.25_f32.to_le_bytes()); // sensitivity
        legacy.push(0); // view_bobbing
        legacy.extend_from_slice(&0.75_f32.to_le_bytes()); // brightness
        legacy.extend_from_slice(&4096_u32.to_le_bytes()); // shadow_resolution
        legacy.push(0); // vsync
        legacy.push(1); // cloud_quality
        assert_eq!(legacy.len(), 37);
        let parsed = parse_settings(&legacy);
        assert_eq!(parsed.volume, 0.8);
        assert_eq!(parsed.fov, 90.0);
        assert_eq!(parsed.shadow_resolution, 4096);

        // С хвостом громкости: значение читается как есть.
        let mut with_volume = legacy.clone();
        with_volume.extend_from_slice(&0.25_f32.to_le_bytes());
        assert_eq!(with_volume.len(), 41);
        assert_eq!(parse_settings(&with_volume).volume, 0.25);

        // Некорректные значения (NaN / вне диапазона) клампятся к разумным.
        let mut bad = legacy.clone();
        bad.extend_from_slice(&f32::NAN.to_le_bytes());
        assert_eq!(parse_settings(&bad).volume, 0.8);
        let mut over = legacy;
        over.extend_from_slice(&2.5_f32.to_le_bytes());
        assert_eq!(parse_settings(&over).volume, 1.0);
    }

    #[test]
    fn settings_reject_garbage() {
        assert_eq!(parse_settings(&[]), GameSettings::default());
        assert_eq!(parse_settings(b"short"), GameSettings::default());
        assert_eq!(
            parse_settings(&[9u8; 64]),
            GameSettings::default(),
            "неизвестный magic -> дефолт"
        );
    }

    fn legacy_world(magic: &[u8; 8], v2_slots: bool, armor: bool) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(magic);
        bytes.extend_from_slice(&4.5_f32.to_le_bytes());
        bytes.extend_from_slice(&70.0_f32.to_le_bytes());
        bytes.extend_from_slice(&6.5_f32.to_le_bytes());
        bytes.extend_from_slice(&0.25_f32.to_le_bytes());
        bytes.extend_from_slice(&(-0.1_f32).to_le_bytes());
        bytes.extend_from_slice(&0.5_f32.to_le_bytes());
        bytes.push(0); // Survival
        bytes.push(2); // выбранный слот
        for idx in 0..36 {
            if idx == 0 {
                bytes.push(BlockType::Apple as u8);
                bytes.push(3);
                if v2_slots {
                    bytes.extend_from_slice(&0_u16.to_le_bytes());
                }
            } else if v2_slots {
                bytes.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                bytes.extend_from_slice(&[0, 0]);
            }
        }
        if armor {
            for _ in 0..4 {
                bytes.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
        bytes.extend_from_slice(&1_u32.to_le_bytes()); // modified_blocks
        bytes.extend_from_slice(&1_i32.to_le_bytes());
        bytes.extend_from_slice(&64_i32.to_le_bytes());
        bytes.extend_from_slice(&(-3_i32).to_le_bytes());
        bytes.push(BlockType::Torch as u8);
        bytes
    }

    #[test]
    fn legacy_world_versions_load_their_slot_layout() {
        let v1 = parse_world(&legacy_world(MAGIC_WORLD_V1, false, false)).expect("V1");
        assert_eq!(v1.slots[0].map(|s| s.block), Some(BlockType::Apple));
        assert_eq!(v1.slots[0].map(|s| s.count), Some(3));
        assert_eq!(
            v1.modified_blocks.get(&[1, 64, -3]),
            Some(&BlockType::Torch)
        );

        let v2 = parse_world(&legacy_world(MAGIC_WORLD_V2, true, false)).expect("V2");
        assert_eq!(
            v2.slots[0].map(|s| (s.block, s.count)),
            Some((BlockType::Apple, 3))
        );
        assert!(v2.armor_slots.iter().all(Option::is_none));

        for magic in [MAGIC_WORLD_V3, MAGIC_WORLD_V4] {
            let mut bytes = legacy_world(magic, true, true);
            if magic == MAGIC_WORLD_V4 {
                bytes.extend_from_slice(&0_u32.to_le_bytes()); // furnaces
            }
            let loaded = parse_world(&bytes).unwrap_or_else(|| panic!("{magic:?}"));
            assert_eq!(
                loaded.slots[0].map(|s| (s.block, s.count)),
                Some((BlockType::Apple, 3))
            );
            assert_eq!(loaded.health, DEFAULT_MAX_HEALTH);
            assert_eq!(loaded.hunger, DEFAULT_MAX_HUNGER);
            assert!(loaded.furnaces.is_empty());
        }
    }

    #[test]
    fn world_vitals_are_clamped_and_old_slots_are_sanitized() {
        let hotbar = Hotbar::default();
        let modified = HashMap::new();
        let furnaces = HashMap::new();
        let chests = HashMap::new();
        let no_states = HashMap::new();
        let mut data = empty_world_data(&hotbar, &modified, &no_states, &furnaces, &chests);
        data.health = 250;
        data.hunger = 250;
        let mut bytes = encode_world(&data);
        let parsed = parse_world(&bytes).expect("clamped vitals");
        assert_eq!(parsed.health, DEFAULT_MAX_HEALTH);
        assert_eq!(parsed.hunger, DEFAULT_MAX_HUNGER);

        // В слотах — мусорный ID и нулевое количество: слоты очищаются.
        let slot_offset = 34;
        bytes[slot_offset] = 255;
        bytes[slot_offset + 1] = 9;
        let parsed = parse_world(&bytes).expect("bad slot id");
        assert!(parsed.slots[0].is_none());

        // Отрицательные/NaN углы и время — битый файл.
        let mut bad_yaw = encode_world(&empty_world_data(
            &hotbar,
            &modified,
            &HashMap::new(),
            &furnaces,
            &chests,
        ));
        bad_yaw[20..24].copy_from_slice(&f32::INFINITY.to_le_bytes());
        assert!(parse_world(&bad_yaw).is_none());
        let mut bad_time = encode_world(&empty_world_data(
            &hotbar,
            &modified,
            &HashMap::new(),
            &furnaces,
            &chests,
        ));
        bad_time[28..32].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(parse_world(&bad_time).is_none());
    }

    #[test]
    fn truncated_slot_and_runaway_section_counts_are_rejected() {
        let mut hotbar = Hotbar::default();
        hotbar.slots[0] = Some(ItemStack::new(BlockType::DiamondPickaxe, 1));
        let modified = HashMap::new();
        let furnaces = HashMap::new();
        let chests = HashMap::new();
        let bytes = encode_world(&empty_world_data(
            &hotbar,
            &modified,
            &HashMap::new(),
            &furnaces,
            &chests,
        ));

        // Обрезаем посреди слота инструмента (не хватает байта прочности).
        for cut in 1..=4 {
            let truncated = bytes[..34 + 4 - cut].to_vec();
            assert!(parse_world(&truncated).is_none());
        }

        // Счётчики начинаются после заголовка, 40 слотов и пустого списка блоков.
        let furnace_count_offset = 34 + 36 * 4 + 4 * 4 + 4 + 4;

        // Огромный счётчик печей не должен резервировать память.
        let mut huge_furnaces = bytes.clone();
        huge_furnaces[furnace_count_offset..furnace_count_offset + 4]
            .copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(parse_world(&huge_furnaces).is_none());

        // Огромный счётчик сундуков также отклоняется до выделения памяти.
        let mut huge_chests = bytes;
        let chest_count_offset = furnace_count_offset + 4;
        huge_chests[chest_count_offset..chest_count_offset + 4]
            .copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(parse_world(&huge_chests).is_none());
    }

    #[test]
    fn corrupted_primary_world_falls_back_to_backup() {
        let hotbar = Hotbar::default();
        let modified = HashMap::new();
        let furnaces = HashMap::new();
        let chests = HashMap::new();
        let valid = encode_world(&empty_world_data(
            &hotbar,
            &modified,
            &HashMap::new(),
            &furnaces,
            &chests,
        ));
        let mut corrupt = valid.clone();
        corrupt[0] = b'X';
        let loaded = load_world_from(Some(corrupt.clone()), Some(valid.clone()))
            .expect("битый основной файл не должен скрывать резервную копию");
        assert_eq!(loaded.health, 13);
        assert!(load_world_from(Some(corrupt), None).is_none());
        assert!(load_world_from(None, Some(valid)).is_some());
    }

    #[test]
    fn oversized_files_are_not_loaded() {
        let path = std::env::temp_dir().join(format!(
            "rustcraft_limit_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        fs::write(&path, vec![0u8; 64]).unwrap();
        assert!(read_limited(&path, 64).is_some());
        assert!(read_limited(&path, 63).is_none());
        assert!(read_limited(&path, 1024).is_some());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn hostile_coords_and_furnace_timers_are_clamped() {
        let hotbar = Hotbar::default();
        let modified = HashMap::from([
            ([1, 2, 3], BlockType::Torch),
            ([7, CHUNK_HEIGHT as i32 + 5, 7], BlockType::Stone),
        ]);
        let mut furnaces = HashMap::new();
        furnaces.insert(
            [4, 5, 6],
            FurnaceState {
                input: None,
                fuel: None,
                output: None,
                burn_time: f32::MAX,
                max_burn_time: f32::MAX,
                cook_time: f32::MAX,
            },
        );
        furnaces.insert([10, CHUNK_HEIGHT as i32 + 1, 10], FurnaceState::default());
        let mut chests = HashMap::new();
        chests.insert([9, CHUNK_HEIGHT as i32 + 2, 9], ChestState::default());
        let no_states = HashMap::new();
        let mut data = empty_world_data(&hotbar, &modified, &no_states, &furnaces, &chests);
        data.player_pos = Vec3::new(f32::MAX, -f32::MAX, 123_456_789.0);

        let bytes = encode_world(&data);
        let loaded = parse_world(&bytes).expect("сохранение должно читаться");
        assert!(loaded.player_pos.x <= MAX_WORLD_COORD);
        assert!(loaded.player_pos.y >= -MAX_WORLD_COORD);
        assert!(loaded.player_pos.z <= MAX_WORLD_COORD);
        assert!(!(loaded.yaw < 0.0 || loaded.yaw >= std::f32::consts::TAU));
        assert!(loaded.pitch.abs() <= 89.0_f32.to_radians() + 1e-4);

        let furnace = loaded.furnaces.get(&[4, 5, 6]).expect("печь потеряна");
        assert!(furnace.burn_time <= MAX_SAVED_TIMER_SECS);
        assert!(furnace.max_burn_time <= MAX_SAVED_TIMER_SECS);
        assert!(furnace.cook_time <= MAX_SAVED_TIMER_SECS);
        assert!(furnace.burn_time <= furnace.max_burn_time);
        assert!(!loaded
            .furnaces
            .contains_key(&[10, CHUNK_HEIGHT as i32 + 1, 10]));
        assert!(!loaded.chests.contains_key(&[9, CHUNK_HEIGHT as i32 + 2, 9]));
        assert_eq!(
            loaded.modified_blocks.get(&[1, 2, 3]),
            Some(&BlockType::Torch)
        );
        assert!(!loaded
            .modified_blocks
            .contains_key(&[7, CHUNK_HEIGHT as i32 + 5, 7]));
    }
}

#[cfg(test)]
mod world_list_tests {
    use super::*;

    fn temp_base(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rustcraft_worlds_{tag}_{}_{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn created_worlds_are_listed_named_and_deletable() {
        let base = temp_base("list");
        // Основного мира нет — список пуст.
        assert!(list_worlds_in(&base).is_empty());

        let w1 = create_world_in(
            &base,
            "  Мой мир  ",
            GameMode::Creative,
            WorldType::Flat,
            Some(4242),
        );
        let w2 = create_world_in(&base, "", GameMode::Survival, WorldType::Natural, None);
        assert_ne!(w1.id, w2.id);
        assert_eq!(w1.name, "Мой мир");
        assert_eq!(w1.mode, GameMode::Creative);
        assert_eq!(w1.kind, WorldType::Flat);
        assert_eq!(w1.seed, 4242);
        assert_eq!(w2.kind, WorldType::Natural);
        assert_eq!(w2.name, "Новый мир");
        assert_eq!(w2.mode, GameMode::Survival);

        let list = list_worlds_in(&base);
        assert_eq!(list.len(), 2);
        assert!(list.iter().any(|w| w.id == w1.id && w.name == "Мой мир"));
        assert!(list
            .iter()
            .any(|w| w.id == w2.id && w.mode == GameMode::Survival));

        // Мета переживает повторное чтение (режим и имя).
        let meta = read_world_meta(&worlds_dir_in(&base).join(&w1.id)).expect("мета есть");
        assert_eq!(meta.name, "Мой мир");
        assert_eq!(meta.mode, GameMode::Creative);
        assert_eq!(meta.kind, WorldType::Flat);
        assert_eq!(meta.seed, 4242);
        assert!(meta.last > 0);
        // Тип мира и семя видны в списке.
        assert!(list
            .iter()
            .any(|w| w.id == w1.id && w.kind == WorldType::Flat && w.seed == 4242));

        assert!(delete_world_in(&base, &w1.id));
        let list = list_worlds_in(&base);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, w2.id);

        // Защита от выхода из папки worlds.
        assert!(!delete_world_in(&base, "../.."));
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn legacy_root_world_is_listed_first() {
        let base = temp_base("legacy");
        let hotbar = Hotbar::default();
        let modified = HashMap::new();
        let furnaces = HashMap::new();
        let chests = HashMap::new();
        let data = WorldSaveData {
            player_pos: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            time_of_day: 0.3,
            game_mode: GameMode::Spectator,
            hotbar: &hotbar,
            health: 20,
            hunger: 20,
            modified_blocks: &modified,
            modified_states: &HashMap::new(),
            furnaces: &furnaces,
            chests: &chests,
        };
        write_world_file(
            &encode_world(&data),
            &base.join("world.dat"),
            &base.join("world.dat.bak"),
        );

        let list = list_worlds_in(&base);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "");
        assert_eq!(list[0].name, "Основной мир");
        assert_eq!(list[0].mode, GameMode::Spectator);

        assert!(delete_world_in(&base, ""));
        assert!(list_worlds_in(&base).is_empty());
        let _ = fs::remove_dir_all(base);
    }
}
