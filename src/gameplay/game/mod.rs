pub mod commands;
mod containers;
mod environment;
pub mod interaction;
mod loop_update;

use crate::{
    assets::Assets,
    audio::AudioEngine,
    block::BlockType,
    chat::{ChatKind, ChatState},
    chest::ChestState,
    chunk::Chunk,
    dropped_items::DroppedItemSystem,
    first_person_hand::FirstPersonHand,
    furnace::FurnaceState,
    items::Hotbar,
    mobs::MobSystem,
    particles::ParticleSystem,
    player::{GameMode, Player},
    save::{self, GameSettings},
    steve::SteveModel,
    world::World,
};
use glam::Vec3;
use std::{collections::HashMap, sync::Arc};

pub struct GameState {
    pub assets: Arc<Assets>,
    pub world: World,
    pub player: Player,
    pub steve_model: SteveModel,
    pub hand_model: FirstPersonHand,
    pub dropped_items: DroppedItemSystem,
    pub mobs: MobSystem,
    pub particles: ParticleSystem,
    pub hotbar: Hotbar,
    pub furnaces: HashMap<[i32; 3], FurnaceState>,
    pub chests: HashMap<[i32; 3], ChestState>,
    /// Сундук, интерфейс которого сейчас открыт (для анимации крышки).
    pub open_chest: Option<[i32; 3]>,
    /// Сундук, крышка которого сейчас анимируется. Остаётся заданным и после
    /// закрытия интерфейса, пока крышка плавно опускается.
    pub chest_anim_coord: Option<[i32; 3]>,
    /// Плавно изменяется от 0 (закрыт) до 1 (крышка поднята).
    pub chest_open_amount: f32,
    pub game_mode: GameMode,
    pub gamemode_menu_open: bool,
    /// Режим «лесоруб» (клавиша ~): при взгляде на дерево или руду они
    /// выделяются белой рамкой, а одно срубленное бревно валит всё дерево
    /// вместе с листвой и яблоками.
    pub feller_mode: bool,
    pub settings: GameSettings,
    pub elapsed_time: f32,
    pub time_of_day: f32,
    /// Семя генерации этого мира (показывается командой /seed и в F3).
    pub seed: u32,
    pub sky_exposure: f32,
    pub(super) is_mining: bool,
    pub(super) mining_block: Option<[i32; 3]>,
    pub(super) mining_progress: f32,
    /// Накопленное игровое время для фиксированного шага симуляции (20 тиков/с).
    pub(super) tick_accumulator: f32,
    /// Номер последнего сыгранного игрового тика (для расписания воды и травы).
    pub(super) tick_counter: u32,
    pub(super) dig_particle_timer: f32,
    /// Таймер эмиссии искр от факелов и случайное состояние для неё.
    pub(super) torch_glow_timer: f32,
    pub(super) torch_glow_seed: u32,
    /// Звуковой движок (синтез кодом, см. `audio`). Живёт здесь, чтобы
    /// устройство вывода не закрывалось раньше игры.
    pub audio: AudioEngine,
    /// Командная строка (клавиша T) и история сообщений.
    pub chat: ChatState,
    /// Какой предмет игрок сейчас ест (для звука, крошек и завершения).
    pub eating_block: Option<BlockType>,
    pub(super) eat_sound_timer: f32,
    pub(super) eat_crumb_timer: f32,
    /// Шаг игрока: последняя фаза ходьбы, при которой был звук.
    pub(super) last_step_phase: f32,
}

impl GameState {
    pub fn new(
        device: &wgpu::Device,
        assets: Arc<Assets>,
        width: u32,
        height: u32,
        audio_disabled: bool,
    ) -> Self {
        // Тип генерации и семя активного мира (обычный/плоский, шум рельефа).
        crate::chunk::set_world_type(save::active_world_type());
        let seed = save::active_world_seed();
        crate::world::set_world_seed(seed);
        let settings = save::load_settings();
        let mut hotbar = Hotbar::default();

        let (
            modified_blocks,
            modified_states,
            furnaces,
            chests,
            player_pos,
            yaw,
            pitch,
            time_of_day,
            game_mode,
            health,
            hunger,
        ) = if let Some(saved) = save::load_world() {
            hotbar.selected = saved.selected_slot;
            hotbar.slots = saved.slots;
            hotbar.armor_slots = saved.armor_slots;
            hotbar.lantern_slot = saved.lantern_slot;
            (
                saved.modified_blocks,
                saved.modified_states,
                saved.furnaces,
                saved.chests,
                saved.player_pos,
                saved.yaw,
                saved.pitch,
                saved.time_of_day,
                saved.game_mode,
                saved.health,
                saved.hunger,
            )
        } else {
            let (spawn_x, spawn_y, spawn_z) = Chunk::spawn_point();
            // Новый мир из меню стартует в выбранном при создании режиме.
            let start_mode = save::active_world_mode().unwrap_or(GameMode::Survival);
            (
                HashMap::new(),
                HashMap::new(),
                HashMap::new(),
                HashMap::new(),
                Vec3::new(
                    spawn_x as f32 + 0.5,
                    spawn_y as f32 + 1.0,
                    spawn_z as f32 + 0.5,
                ),
                -45.0_f32.to_radians(),
                -20.0_f32.to_radians(),
                0.32,
                start_mode,
                crate::player::DEFAULT_MAX_HEALTH,
                crate::player::DEFAULT_MAX_HUNGER,
            )
        };

        let mut world = World::new_with_states(modified_blocks, modified_states);
        world.update(device, player_pos, settings.render_distance);

        let mut player = Player::new(player_pos, width, height);
        // Ноль HP сохраняется: игрок, вышедший с экрана смерти, вернётся
        // на экран смерти, а не с одним сердцем.
        player.health = health.min(player.max_health);
        player.hunger = hunger.min(player.max_hunger);
        player.camera.yaw = yaw;
        player.camera.pitch = pitch;
        player.camera.fovy = settings.fov.to_radians();
        player.body_yaw = yaw;
        if game_mode == GameMode::Spectator {
            player.is_flying = true;
        }

        let audio = if audio_disabled {
            AudioEngine::new_disabled()
        } else {
            AudioEngine::new(settings.volume)
        };

        let steve_model = SteveModel::new(device);
        let hand_model = FirstPersonHand::new(device);
        let dropped_items = DroppedItemSystem::new(device);
        let mut mobs = MobSystem::new(device);
        mobs.spawn_initial(&world, player_pos);
        let particles = ParticleSystem::new(device);

        Self {
            assets,
            world,
            player,
            steve_model,
            hand_model,
            dropped_items,
            mobs,
            particles,
            hotbar,
            furnaces,
            chests,
            open_chest: None,
            chest_anim_coord: None,
            chest_open_amount: 0.0,
            game_mode,
            gamemode_menu_open: false,
            feller_mode: false,
            settings,
            elapsed_time: 0.0,
            time_of_day,
            seed,
            sky_exposure: 1.0,
            is_mining: false,
            mining_block: None,
            mining_progress: 0.0,
            tick_accumulator: 0.0,
            tick_counter: 0,
            dig_particle_timer: 0.0,
            torch_glow_timer: 0.0,
            torch_glow_seed: 0x1234_5678,
            audio,
            chat: ChatState::default(),
            eating_block: None,
            eat_sound_timer: 0.0,
            eat_crumb_timer: 0.0,
            last_step_phase: 0.0,
        }
    }

    fn world_save_data(&self) -> save::WorldSaveData<'_> {
        save::WorldSaveData {
            player_pos: self.player.position,
            yaw: self.player.camera.yaw,
            pitch: self.player.camera.pitch,
            time_of_day: self.time_of_day,
            game_mode: self.game_mode,
            hotbar: &self.hotbar,
            health: self.player.health,
            hunger: self.player.hunger,
            modified_blocks: &self.world.modified_blocks,
            modified_states: &self.world.modified_states,
            furnaces: &self.furnaces,
            chests: &self.chests,
        }
    }

    /// Надёжное синхронное сохранение: используется при паузе, выходе и
    /// сворачивании приложения, когда мир обязан быть уже на диске.
    pub fn save_all(&self) {
        save::save_world(&self.world_save_data());
        save::save_settings(&self.settings);
    }

    /// Автосохранение в фоне, чтобы запись не подвешивала кадр.
    pub fn save_all_async(&self) {
        save::save_world_async(&self.world_save_data());
        save::save_settings(&self.settings);
    }

    /// Синхронизирует анимируемый сундук с открытым интерфейсом.
    /// При закрытии `chest_anim_coord` не сбрасывается сразу — крышка
    /// доигрывает анимацию в `update`, а затем координата очищается.
    pub fn set_open_chest(&mut self, coord: Option<[i32; 3]>) {
        if let Some(coord) = coord {
            if self.chest_anim_coord != Some(coord) {
                self.chest_open_amount = 0.0;
                self.chest_anim_coord = Some(coord);
            }
        }
        self.open_chest = coord;
    }

    /// Отправляет строку из поля чата (Enter): выполняет команду, если
    /// строка начинается с `/`, иначе показывает обычное сообщение.
    pub fn submit_chat(&mut self) {
        let line = self.chat.take_input_line();
        if line.is_empty() {
            return;
        }
        self.chat.remember(&line);
        if !line.starts_with('/') {
            self.chat
                .push_message(format!("Вы: {line}"), ChatKind::Player);
            return;
        }
        let (text, kind) = commands::execute(self, &line);
        self.chat.push_message(text, kind);
    }

    /// Переключает режим срубки и подсветки деревьев/руды (клавиша ~).
    pub fn toggle_feller_mode(&mut self) {
        self.feller_mode = !self.feller_mode;
        self.hotbar.show_drop_notice(if self.feller_mode {
            "Срубка деревьев: вкл"
        } else {
            "Срубка деревьев: выкл"
        });
    }

    /// Используется сенсорным управлением: продолжать ли добычу после
    /// разрушения текущего блока, пока палец удерживается.
    #[inline]
    pub fn is_mining(&self) -> bool {
        self.is_mining
    }
}
