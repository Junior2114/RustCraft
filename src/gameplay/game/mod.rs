mod environment;
mod interaction;
mod loop_update;

use crate::{
    block::BlockType,
    chunk::Chunk,
    dropped_items::DroppedItemSystem,
    items::Hotbar,
    particles::ParticleSystem,
    player::{GameMode, Player},
    save::{load_settings, load_world, save_world, GameSettings},
    steve::SteveModel,
    world::World,
};
use glam::Vec3;

pub struct GameState {
    pub world: World,
    pub player: Player,
    pub hotbar: Hotbar,
    pub steve_model: SteveModel,
    pub particles: ParticleSystem,
    pub dropped_items: DroppedItemSystem,
    pub settings: GameSettings,
    pub game_mode: GameMode,
    pub gamemode_menu_open: bool,
    pub is_mining: bool,
    pub mining_block: Option<[i32; 3]>,
    pub mining_progress: f32,
    pub elapsed_time: f32,
    pub time_of_day: f32,
    pub assets: std::sync::Arc<crate::assets::Assets>,
    pub(super) dig_particle_timer: f32,
    pub(super) grass_tick_timer: f32,
    pub(super) grass_tick_counter: u32,
}

impl GameState {
    pub fn new(
        device: &wgpu::Device,
        assets: std::sync::Arc<crate::assets::Assets>,
        width: u32,
        height: u32,
    ) -> Self {
        let settings = load_settings();
        let saved = load_world();

        let (
            spawn_pos,
            yaw,
            pitch,
            time_of_day,
            game_mode,
            selected_slot,
            slots,
            armor_slots,
            modified_blocks,
        ) = if let Some(data) = saved {
            (
                data.player_pos,
                data.yaw,
                data.pitch,
                data.time_of_day,
                data.game_mode,
                data.selected_slot,
                data.slots,
                data.armor_slots,
                data.modified_blocks,
            )
        } else {
            let spawn_x = 0.5;
            let spawn_z = 0.5;
            let ground_y = Chunk::terrain_height(0, 0) as f32 + 1.0;
            (
                Vec3::new(spawn_x, ground_y, spawn_z),
                -45.0_f32.to_radians(),
                -20.0_f32.to_radians(),
                0.28,
                GameMode::Survival,
                0,
                [None; 36],
                [None; 4],
                std::collections::HashMap::new(),
            )
        };

        let mut world = World::new(modified_blocks);
        world.update(device, spawn_pos, settings.render_distance);

        let mut player = Player::new(spawn_pos, width, height);
        player.camera.yaw = yaw;
        player.camera.pitch = pitch;
        player.camera.fovy = settings.fov.to_radians();
        player.body_yaw = yaw;

        let mut hotbar = Hotbar {
            slots,
            armor_slots,
            selected: selected_slot,
            ..Default::default()
        };
        if !hotbar.slots.iter().any(|s| s.is_some())
            && !hotbar.armor_slots.iter().any(|s| s.is_some())
        {
            hotbar.add_item(BlockType::OakPlanks, 16);
        }

        let steve_model = SteveModel::new(device);
        let particles = ParticleSystem::new(device);
        let dropped_items = DroppedItemSystem::new(device);

        Self {
            world,
            player,
            hotbar,
            steve_model,
            particles,
            dropped_items,
            settings,
            game_mode,
            gamemode_menu_open: false,
            is_mining: false,
            mining_block: None,
            mining_progress: 0.0,
            elapsed_time: 0.0,
            time_of_day,
            assets,
            dig_particle_timer: 0.0,
            grass_tick_timer: 0.0,
            grass_tick_counter: 1,
        }
    }

    pub fn save_all(&self) {
        save_world(
            self.player.position,
            self.player.camera.yaw,
            self.player.camera.pitch,
            self.time_of_day,
            self.game_mode,
            &self.hotbar,
            &self.world.modified_blocks,
        );
    }
}