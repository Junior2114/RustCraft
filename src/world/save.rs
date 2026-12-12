use crate::{
    block::BlockType,
    furnace::FurnaceState,
    items::{Hotbar, ItemStack},
    player::GameMode,
};
use glam::Vec3;
use std::{
    collections::HashMap,
    fs,
    io::{Read, Write},
    path::PathBuf,
    sync::OnceLock,
};

static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn init_storage_dir(dir: PathBuf) {
    let _ = fs::create_dir_all(&dir);
    let _ = DATA_DIR.set(dir);
}

fn save_path() -> PathBuf {
    DATA_DIR
        .get()
        .map(|d| d.join("world.dat"))
        .unwrap_or_else(|| PathBuf::from("world.dat"))
}

fn settings_path() -> PathBuf {
    DATA_DIR
        .get()
        .map(|d| d.join("settings.dat"))
        .unwrap_or_else(|| PathBuf::from("settings.dat"))
}

const MAGIC_WORLD_V1: &[u8; 8] = b"RCRAFT01";
const MAGIC_WORLD_V2: &[u8; 8] = b"RCRAFT02";
const MAGIC_WORLD_V3: &[u8; 8] = b"RCRAFT03";
const MAGIC_WORLD: &[u8; 8] = b"RCRAFT04";

const MAGIC_SETTINGS_V1: &[u8; 8] = b"RCSETT01";
const MAGIC_SETTINGS: &[u8; 8] = b"RCSETT02";

#[derive(Clone, Debug, PartialEq)]
pub struct GameSettings {
    pub fov: f32,
    pub render_distance: i32,
    pub max_fps: u32,
    pub fog_enabled: bool,
    pub shadows_enabled: bool,
    pub shadow_resolution: u32, // 1024, 2048, 4096
    pub vsync: bool,
    pub cloud_quality: u8,      // 0 = Выкл, 1 = Быстро, 2 = Красиво
    pub mouse_sensitivity: f32,
    pub view_bobbing: bool,
    pub brightness: f32,
}

impl Default for GameSettings {
    fn default() -> Self {
        let is_android = cfg!(target_os = "android");
        Self {
            fov: 75.0,
            render_distance: if is_android { 5 } else { 8 },
            max_fps: if is_android { 60 } else { 240 },
            fog_enabled: true,
            shadows_enabled: true,
            shadow_resolution: if is_android { 1024 } else { 2048 },
            vsync: true,
            cloud_quality: if is_android { 1 } else { 2 },
            mouse_sensitivity: 1.0,
            view_bobbing: true,
            brightness: 0.5,
        }
    }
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
    pub modified_blocks: HashMap<[i32; 3], BlockType>,
    pub furnaces: HashMap<[i32; 3], FurnaceState>,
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

fn read_slot_v2(data: &[u8], offset: &mut usize) -> Option<ItemStack> {
    if *offset + 4 > data.len() {
        return None;
    }
    let block_id = data[*offset];
    let count = data[*offset + 1];
    let durability = u16::from_le_bytes(data[*offset + 2..*offset + 4].try_into().ok()?);
    *offset += 4;

    let block = BlockType::from_u8(block_id)?;
    if block == BlockType::Air || count == 0 {
        return None;
    }

    let final_dur = if let Some(max_dur) = block.max_durability() {
        if durability > 0 && durability <= max_dur {
            durability
        } else {
            max_dur
        }
    } else {
        0
    };

    Some(ItemStack {
        block,
        count,
        durability: final_dur,
    })
}
pub fn save_world(
    player_pos: Vec3,
    yaw: f32,
    pitch: f32,
    time_of_day: f32,
    game_mode: GameMode,
    hotbar: &Hotbar,
    modified_blocks: &HashMap<[i32; 3], BlockType>,
    furnaces: &HashMap<[i32; 3], FurnaceState>,
) {
    let mut buf = Vec::with_capacity(280 + modified_blocks.len() * 13 + furnaces.len() * 36);
    buf.extend_from_slice(MAGIC_WORLD);

    buf.extend_from_slice(&player_pos.x.to_le_bytes());
    buf.extend_from_slice(&player_pos.y.to_le_bytes());
    buf.extend_from_slice(&player_pos.z.to_le_bytes());
    buf.extend_from_slice(&yaw.to_le_bytes());
    buf.extend_from_slice(&pitch.to_le_bytes());
    buf.extend_from_slice(&time_of_day.to_le_bytes());

    let mode_byte = match game_mode {
        GameMode::Survival => 0u8,
        GameMode::Creative => 1u8,
        GameMode::Spectator => 2u8,
    };
    buf.push(mode_byte);
    buf.push(hotbar.selected as u8);

    for slot in &hotbar.slots {
        write_slot(&mut buf, slot);
    }

    for slot in &hotbar.armor_slots {
        write_slot(&mut buf, slot);
    }

    let count = modified_blocks.len() as u32;
    buf.extend_from_slice(&count.to_le_bytes());
    for (&[x, y, z], &block) in modified_blocks {
        buf.extend_from_slice(&x.to_le_bytes());
        buf.extend_from_slice(&y.to_le_bytes());
        buf.extend_from_slice(&z.to_le_bytes());
        buf.push(block as u8);
    }

    let furnace_count = furnaces.len() as u32;
    buf.extend_from_slice(&furnace_count.to_le_bytes());
    for (&[x, y, z], f) in furnaces {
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

    let target = save_path();
    let tmp_file = target.with_extension("dat.tmp");
    if let Ok(mut file) = fs::File::create(&tmp_file) {
        if file.write_all(&buf).is_ok() {
            let _ = fs::rename(&tmp_file, &target);
        }
    }
}

pub fn load_world() -> Option<SavedWorld> {
    let mut file = fs::File::open(save_path()).ok()?;
    let mut data = Vec::new();
    file.read_to_end(&mut data).ok()?;

    if data.len() < 110 {
        return None;
    }

    let magic = &data[0..8];
    let is_v4 = magic == MAGIC_WORLD;
    let is_v3 = magic == MAGIC_WORLD_V3;
    let is_v2 = magic == MAGIC_WORLD_V2;
    let is_v1 = magic == MAGIC_WORLD_V1;
    if !is_v1 && !is_v2 && !is_v3 && !is_v4 {
        return None;
    }

    let px = f32::from_le_bytes(data[8..12].try_into().ok()?);
    let py = f32::from_le_bytes(data[12..16].try_into().ok()?);
    let pz = f32::from_le_bytes(data[16..20].try_into().ok()?);
    let yaw = f32::from_le_bytes(data[20..24].try_into().ok()?);
    let pitch = f32::from_le_bytes(data[24..28].try_into().ok()?);
    let time_of_day = f32::from_le_bytes(data[28..32].try_into().ok()?);

    let game_mode = match data[32] {
        1 => GameMode::Creative,
        2 => GameMode::Spectator,
        _ => GameMode::Survival,
    };
    let selected_slot = (data[33] as usize).min(8);

    let mut slots = [None; 36];
    let mut armor_slots = [None; 4];
    let mut offset = 34;

    if is_v4 || is_v3 {
        if data.len() < 34 + (36 + 4) * 4 + 4 {
            return None;
        }
        for slot in &mut slots {
            *slot = read_slot_v2(&data, &mut offset);
        }
        for slot in &mut armor_slots {
            *slot = read_slot_v2(&data, &mut offset);
        }
    } else if is_v2 {
        if data.len() < 34 + 36 * 4 + 4 {
            return None;
        }
        for slot in &mut slots {
            *slot = read_slot_v2(&data, &mut offset);
        }
    } else {
        for slot in &mut slots {
            let block_id = data[offset];
            let count = data[offset + 1];
            offset += 2;
            if let Some(block) = BlockType::from_u8(block_id) {
                if block != BlockType::Air && count > 0 {
                    *slot = Some(ItemStack::new(block, count));
                }
            }
        }
    }
    if data.len() < offset + 4 {
        return None;
    }
    let block_count = u32::from_le_bytes(data[offset..offset + 4].try_into().ok()?) as usize;
    offset += 4;

    let mut modified_blocks = HashMap::with_capacity(block_count);
    for _ in 0..block_count {
        if data.len() < offset + 13 {
            break;
        }
        let x = i32::from_le_bytes(data[offset..offset + 4].try_into().ok()?);
        let y = i32::from_le_bytes(data[offset + 4..offset + 8].try_into().ok()?);
        let z = i32::from_le_bytes(data[offset + 8..offset + 12].try_into().ok()?);
        let block_id = data[offset + 12];
        offset += 13;

        if let Some(block) = BlockType::from_u8(block_id) {
            modified_blocks.insert([x, y, z], block);
        }
    }

    let mut furnaces = HashMap::new();
    if is_v4 && data.len() >= offset + 4 {
        let furnace_count = u32::from_le_bytes(data[offset..offset + 4].try_into().ok()?) as usize;
        offset += 4;
        for _ in 0..furnace_count {
            if data.len() < offset + 36 {
                break;
            }
            let x = i32::from_le_bytes(data[offset..offset + 4].try_into().ok()?);
            let y = i32::from_le_bytes(data[offset + 4..offset + 8].try_into().ok()?);
            let z = i32::from_le_bytes(data[offset + 8..offset + 12].try_into().ok()?);
            offset += 12;

            let input = read_slot_v2(&data, &mut offset);
            let fuel = read_slot_v2(&data, &mut offset);
            let output = read_slot_v2(&data, &mut offset);

            let burn_time = f32::from_le_bytes(data[offset..offset + 4].try_into().ok()?);
            let max_burn_time = f32::from_le_bytes(data[offset + 4..offset + 8].try_into().ok()?);
            let cook_time = f32::from_le_bytes(data[offset + 8..offset + 12].try_into().ok()?);
            offset += 12;

            furnaces.insert(
                [x, y, z],
                FurnaceState {
                    input,
                    fuel,
                    output,
                    burn_time: if burn_time.is_finite() { burn_time.max(0.0) } else { 0.0 },
                    max_burn_time: if max_burn_time.is_finite() { max_burn_time.max(0.0) } else { 0.0 },
                    cook_time: if cook_time.is_finite() { cook_time.max(0.0) } else { 0.0 },
                },
            );
        }
    }

    for (&coord, block) in modified_blocks.iter_mut() {
        if block.is_furnace_lit() {
            let burning = furnaces.get(&coord).map(|f| f.is_burning()).unwrap_or(false);
            if !burning {
                *block = block.with_furnace_lit(false);
            }
        }
    }

    Some(SavedWorld {
        player_pos: Vec3::new(px, py, pz),
        yaw,
        pitch,
        time_of_day,
        game_mode,
        selected_slot,
        slots,
        armor_slots,
        modified_blocks,
        furnaces,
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

    let target = settings_path();
    let tmp_file = target.with_extension("dat.tmp");
    if fs::write(&tmp_file, &buf).is_ok() {
        let _ = fs::rename(&tmp_file, &target);
    }
}

pub fn load_settings() -> GameSettings {
    let mut file = match fs::File::open(settings_path()) {
        Ok(f) => f,
        Err(_) => return GameSettings::default(),
    };
    let mut data = Vec::new();
    if file.read_to_end(&mut data).is_err() || data.len() < 22 {
        return GameSettings::default();
    }

    let magic = &data[0..8];
    if magic != MAGIC_SETTINGS && magic != MAGIC_SETTINGS_V1 {
        return GameSettings::default();
    }

    let raw_fov = f32::from_le_bytes(data[8..12].try_into().unwrap());
    let fov = if raw_fov.is_finite() {
        raw_fov.clamp(50.0, 110.0)
    } else {
        75.0
    };
    let render_distance = i32::from_le_bytes(data[12..16].try_into().unwrap()).clamp(2, 24);
    let max_fps = u32::from_le_bytes(data[16..20].try_into().unwrap()).clamp(30, 240);
    let fog_enabled = data[20] != 0;
    let shadows_enabled = data[21] != 0;

    let (mouse_sensitivity, view_bobbing, brightness) = if data.len() >= 31 {
        let raw_sens = f32::from_le_bytes(data[22..26].try_into().unwrap());
        let sens = if raw_sens.is_finite() {
            raw_sens.clamp(0.2, 2.0)
        } else {
            1.0
        };
        let bob = data[26] != 0;
        let raw_bright = f32::from_le_bytes(data[27..31].try_into().unwrap());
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
        let raw_res = u32::from_le_bytes(data[31..35].try_into().unwrap());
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
    }
}