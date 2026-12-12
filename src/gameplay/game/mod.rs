mod environment;
pub mod interaction;
mod loop_update;

use crate::{
    assets::Assets,
    chunk::Chunk,
    dropped_items::DroppedItemSystem,
    first_person_hand::FirstPersonHand,
    furnace::FurnaceState,
    items::Hotbar,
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
    pub particles: ParticleSystem,
    pub hotbar: Hotbar,
    pub furnaces: HashMap<[i32; 3], FurnaceState>,
    pub game_mode: GameMode,
    pub gamemode_menu_open: bool,
    pub settings: GameSettings,
    pub elapsed_time: f32,
    pub time_of_day: f32,
    pub sky_exposure: f32,
    pub(super) is_mining: bool,
    pub(super) mining_block: Option<[i32; 3]>,
    pub(super) mining_progress: f32,
    pub(super) grass_tick_timer: f32,
    pub(super) grass_tick_counter: u32,
    pub(super) dig_particle_timer: f32,
}

impl GameState {
    pub fn new(device: &wgpu::Device, assets: Arc<Assets>, width: u32, height: u32) -> Self {
        let settings = save::load_settings();
        let mut hotbar = Hotbar::default();

        let (modified_blocks, furnaces, player_pos, yaw, pitch, time_of_day, game_mode) =
            if let Some(saved) = save::load_world() {
                hotbar.selected = saved.selected_slot;
                hotbar.slots = saved.slots;
                hotbar.armor_slots = saved.armor_slots;
                (
                    saved.modified_blocks,
                    saved.furnaces,
                    saved.player_pos,
                    saved.yaw,
                    saved.pitch,
                    saved.time_of_day,
                    saved.game_mode,
                )
            } else {
                let spawn_y = (Chunk::terrain_height(0, 0) + 1) as f32;
                (
                    HashMap::new(),
                    HashMap::new(),
                    Vec3::new(0.5, spawn_y, 0.5),
                    -45.0_f32.to_radians(),
                    -20.0_f32.to_radians(),
                    0.32,
                    GameMode::Survival,
                )
            };

        let mut world = World::new(modified_blocks);
        world.update(device, player_pos, settings.render_distance);

        let mut player = Player::new(player_pos, width, height);
        player.camera.yaw = yaw;
        player.camera.pitch = pitch;
        player.camera.fovy = settings.fov.to_radians();
        player.body_yaw = yaw;
        if game_mode == GameMode::Spectator {
            player.is_flying = true;
        }

        let steve_model = SteveModel::new(device);
        let hand_model = FirstPersonHand::new(device);
        let dropped_items = DroppedItemSystem::new(device);
        let particles = ParticleSystem::new(device);

        Self {
            assets,
            world,
            player,
            steve_model,
            hand_model,
            dropped_items,
            particles,
            hotbar,
            furnaces,
            game_mode,
            gamemode_menu_open: false,
            settings,
            elapsed_time: 0.0,
            time_of_day,
            sky_exposure: 1.0,
            is_mining: false,
            mining_block: None,
            mining_progress: 0.0,
            grass_tick_timer: 0.0,
            grass_tick_counter: 0,
            dig_particle_timer: 0.0,
        }
    }

    pub fn save_all(&self) {
        save::save_world(
            self.player.position,
            self.player.camera.yaw,
            self.player.camera.pitch,
            self.time_of_day,
            self.game_mode,
            &self.hotbar,
            &self.world.modified_blocks,
            &self.furnaces,
        );
        save::save_settings(&self.settings);
    }
}