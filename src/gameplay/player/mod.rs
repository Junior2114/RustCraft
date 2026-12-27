mod input;
mod physics;

use crate::{block::FoodInfo, camera::Camera};
use glam::{Vec2, Vec3};
use std::time::Instant;

pub(super) const PLAYER_HALF_WIDTH: f32 = 0.3;
pub(super) const PLAYER_HEIGHT: f32 = 1.8;
pub(super) const EYE_HEIGHT_NORMAL: f32 = 1.62;
pub(super) const EYE_HEIGHT_SNEAK: f32 = 1.27;

pub(super) const WALK_SPEED: f32 = 4.317;
pub(super) const SPRINT_SPEED: f32 = 5.612;
pub(super) const SNEAK_SPEED: f32 = 1.31;

/// Гравитация в блоках/с², как в Minecraft (0.08 блока за тик² × 400).
pub(super) const GRAVITY: f32 = 32.0;
/// Начальная скорость прыжка: с гравитацией 32 даёт ванильную высоту
/// прыжка около 1.25 блока (sqrt(2 * 32 * 1.25) ≈ 8.94).
pub(super) const JUMP_SPEED: f32 = 8.95;

pub const DEFAULT_MAX_HEALTH: u8 = 20;
pub const DEFAULT_MAX_HUNGER: u8 = 20;

/// Интервал, за который голод уменьшается на одно очко. Полной шкалы
/// хватает примерно на 15 минут спокойной игры.
const HUNGER_DRAIN_SECONDS: f32 = 45.0;
const STARVATION_DAMAGE_SECONDS: f32 = 4.0;
const REGEN_SECONDS: f32 = 4.0;
const REGEN_MIN_HUNGER: u8 = 18;
const EAT_ANIMATION_SECONDS: f32 = 0.65;
/// Сколько секунд нужно удерживать ПКМ, чтобы съесть предмет (32 тика,
/// как в Minecraft).
pub const EAT_USE_SECONDS: f32 = 1.6;
const HURT_INVULNERABILITY_SECONDS: f32 = 0.5;
/// Минимальное падение, при котором слышен звук приземления.
pub const FALL_SOUND_MIN_DISTANCE: f32 = 1.5;
/// Падение выше этого значения играет «тяжёлый» звук (`fallbig`).
pub const FALL_BIG_SOUND_DISTANCE: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraPerspective {
    FirstPerson,
    ThirdPersonBack,
    ThirdPersonFront,
}

impl CameraPerspective {
    pub fn next(self) -> Self {
        match self {
            Self::FirstPerson => Self::ThirdPersonBack,
            Self::ThirdPersonBack => Self::ThirdPersonFront,
            Self::ThirdPersonFront => Self::FirstPerson,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameMode {
    Survival,
    Creative,
    Spectator,
}

pub struct Player {
    pub position: Vec3, // Координаты ступней
    pub velocity: Vec3,
    pub on_ground: bool,
    pub is_sprinting: bool,
    pub is_sneaking: bool,
    pub is_flying: bool,
    pub spectator_speed: f32,
    pub health: u8,
    pub max_health: u8,
    pub hunger: u8,
    pub max_hunger: u8,
    pub hurt_timer: f32,
    pub regen_timer: f32,
    pub hunger_timer: f32,
    pub starvation_timer: f32,
    /// Остаток анимации поедания; рука в кадре использует это значение.
    pub eat_timer: f32,
    /// Игрок сейчас ест (удерживает ПКМ на еде).
    pub eating: bool,
    /// Сколько секунд длится текущее поедание.
    pub eat_elapsed: f32,
    /// Прогресс поедания 0..1.
    pub eat_progress: f32,
    pub camera: Camera,
    pub perspective: CameraPerspective,
    pub body_yaw: f32,
    pub walk_phase: f32,
    pub limb_swing: f32,
    pub punch_timer: f32,
    pub hand_away: Vec2,
    pub touch_move: [f32; 2],
    pub touch_jump: bool,
    pub touch_sprint: bool,
    /// Игрок находится в воде (плавание/замедление/гашение падения).
    pub in_water: bool,
    /// Голова игрока под водой.
    pub head_in_water: bool,
    pub(super) fall_distance: f32,
    /// Дистанция приземления в текущем кадре (сбрасывается в `take_fall_impact`).
    pub(super) fall_impact: Option<f32>,
    /// Направление крена hurt-камеры (чередуется между ударами).
    pub(super) hurt_roll_dir: f32,
    pub(super) current_eye_height: f32,
    pub(super) forward_pressed: bool,
    pub(super) backward_pressed: bool,
    pub(super) left_pressed: bool,
    pub(super) right_pressed: bool,
    pub(super) jump_pressed: bool,
    pub(super) sprint_key_pressed: bool,
    pub(super) last_w_press: Option<Instant>,
    pub(super) last_space_press: Option<Instant>,
    /// Текущие очки брони (сумма по всем надетым элементам). Обновляется из
    /// инвентаря перед каждым тиком, чтобы урон учитывал защиту.
    pub(super) armor_points: u8,
}
impl Player {
    pub fn new(feet_position: Vec3, width: u32, height: u32) -> Self {
        let eye_pos = feet_position + Vec3::new(0.0, EYE_HEIGHT_NORMAL, 0.0);
        let camera = Camera::new(eye_pos, -45.0, -20.0, width, height);
        Self {
            position: feet_position,
            velocity: Vec3::ZERO,
            on_ground: false,
            is_sprinting: false,
            is_sneaking: false,
            is_flying: false,
            spectator_speed: 1.0,
            health: DEFAULT_MAX_HEALTH,
            max_health: DEFAULT_MAX_HEALTH,
            hunger: DEFAULT_MAX_HUNGER,
            max_hunger: DEFAULT_MAX_HUNGER,
            hurt_timer: 0.0,
            regen_timer: 0.0,
            hunger_timer: 0.0,
            starvation_timer: 0.0,
            eat_timer: 0.0,
            eating: false,
            eat_elapsed: 0.0,
            eat_progress: 0.0,
            camera,
            perspective: CameraPerspective::FirstPerson,
            body_yaw: -45.0_f32.to_radians(),
            walk_phase: 0.0,
            limb_swing: 0.0,
            punch_timer: 0.0,
            fall_distance: 0.0,
            fall_impact: None,
            hurt_roll_dir: 1.0,
            current_eye_height: EYE_HEIGHT_NORMAL,
            forward_pressed: false,
            backward_pressed: false,
            left_pressed: false,
            right_pressed: false,
            jump_pressed: false,
            sprint_key_pressed: false,
            last_w_press: None,
            last_space_press: None,
            hand_away: Vec2::ZERO,
            touch_move: [0.0, 0.0],
            touch_jump: false,
            touch_sprint: false,
            in_water: false,
            head_in_water: false,
            armor_points: 0,
        }
    }

    pub fn toggle_perspective(&mut self) {
        self.perspective = self.perspective.next();
    }

    pub fn trigger_punch(&mut self) {
        self.punch_timer = 1.0;
    }

    pub fn eye_position(&self) -> Vec3 {
        self.position + Vec3::new(0.0, self.current_eye_height, 0.0)
    }

    #[inline]
    pub fn is_dead(&self, game_mode: GameMode) -> bool {
        game_mode == GameMode::Survival && self.health == 0
    }

    /// Урон, который проходит через броню (в Minecraft это падение
    /// и голод).
    pub fn damage_ignoring_armor(&mut self, amount: u8, game_mode: GameMode) -> bool {
        // Падение и голод не делят окно неуязвимости с обычными ударами.
        self.apply_damage(amount, game_mode, false, true)
    }

    /// Наносит урон в режиме Выживания с учётом окна неуязвимости (0.5 сек)
    /// и брони. Возвращает `true`, если урон был фактически нанесён.
    pub fn damage(&mut self, amount: u8, game_mode: GameMode) -> bool {
        self.apply_damage(amount, game_mode, true, false)
    }

    fn apply_damage(
        &mut self,
        amount: u8,
        game_mode: GameMode,
        use_armor: bool,
        bypass_cooldown: bool,
    ) -> bool {
        if game_mode != GameMode::Survival
            || amount == 0
            || self.health == 0
            || (!bypass_cooldown && self.hurt_timer > 0.0)
        {
            return false;
        }
        // Формула Minecraft: каждое очко брони снижает урон на 4%
        // (20 очков — это максимум 80%), но урон не меньше 1.
        let actual = if use_armor {
            let points = self.armor_points.min(20) as f32;
            let reduced = ((amount as f32) * (1.0 - points / 25.0)).round();
            (reduced as u8).max(1)
        } else {
            amount
        };
        self.health = self.health.saturating_sub(actual);
        self.hurt_timer = HURT_INVULNERABILITY_SECONDS;
        // Крен камеры чередуется влево/вправо, как при разных ударах.
        self.hurt_roll_dir = if self.hurt_roll_dir >= 0.0 { -1.0 } else { 1.0 };
        self.regen_timer = 0.0;
        true
    }

    /// Забирает дистанцию приземления, если игрок коснулся земли в этом кадре.
    pub fn take_fall_impact(&mut self) -> Option<f32> {
        self.fall_impact.take()
    }

    /// Обновляет hurtcam: быстрый крен и короткую дрожь, затухающие за 0.5 с.
    pub(super) fn update_hurt_camera(&mut self, game_mode: GameMode) {
        if game_mode != GameMode::Survival || self.hurt_timer <= 0.0 {
            self.camera.clear_hurt_shake();
            return;
        }
        let remaining = (self.hurt_timer / HURT_INVULNERABILITY_SECONDS).clamp(0.0, 1.0);
        // Резкий вход (remaining^4 у потолка) и плавное затухание к нулю:
        // визуально повторяет hurtcam из Minecraft.
        let tilt = (remaining.powi(4) * std::f32::consts::PI).sin();
        let shiver = tilt * (remaining * std::f32::consts::TAU * 2.5).sin();
        self.camera.hurt_roll = tilt * 14.0_f32.to_radians() * self.hurt_roll_dir;
        self.camera.hurt_pitch = shiver * 1.2_f32.to_radians();
        self.camera.hurt_yaw =
            tilt * (remaining * std::f32::consts::TAU * 1.8).cos() * 1.0_f32.to_radians();
    }

    pub fn heal(&mut self, amount: u8) {
        if self.health > 0 {
            self.health = (self.health + amount).min(self.max_health);
        }
    }

    /// Можно ли сейчас съесть предмет с указанной питательностью.
    #[inline]
    pub fn can_eat(&self, food: FoodInfo) -> bool {
        self.health > 0
            && (self.hunger < self.max_hunger || self.health < self.max_health)
            && food.hunger > 0
    }

    /// Съедает предмет: восстанавливает сытость и здоровье, запускает
    /// анимацию руки. Возвращает `false`, если есть было нечего.
    pub fn eat(&mut self, food: FoodInfo) -> bool {
        if !self.can_eat(food) {
            return false;
        }
        self.hunger = (self.hunger + food.hunger).min(self.max_hunger);
        self.heal(food.heal);
        self.eat_timer = EAT_ANIMATION_SECONDS;
        self.regen_timer = 0.0;
        true
    }

    /// Начать есть предмет (ПКМ по еде). Еда применится только после
    /// `EAT_USE_SECONDS` удержания. Возвращает `false`, если есть нечего.
    pub fn start_eating(&mut self, food: FoodInfo) -> bool {
        if !self.can_eat(food) {
            return false;
        }
        if !self.eating {
            self.eating = true;
            self.eat_elapsed = 0.0;
            self.eat_progress = 0.0;
        }
        true
    }

    /// Прервать поедание (отпущена ПКМ, сменился предмет и т.п.).
    pub fn stop_eating(&mut self) {
        self.eating = false;
        self.eat_elapsed = 0.0;
        self.eat_progress = 0.0;
    }

    /// Продвинуть поедание на `dt`. Возвращает `true`, когда предмет съеден
    /// (прогресс дошёл до 1). Само восстановление голода делает вызывающий.
    pub fn advance_eating(&mut self, dt: f32) -> bool {
        if !self.eating {
            return false;
        }
        self.eat_elapsed += dt.max(0.0);
        self.eat_progress = (self.eat_elapsed / EAT_USE_SECONDS).min(1.0);
        self.eat_progress >= 1.0
    }

    /// Вес позы поедания для модели (0..1): рука и предмет плавно
    /// поднимаются к лицу за 0,18 с.
    pub fn eat_pose_weight(&self) -> f32 {
        if self.eating {
            (self.eat_elapsed / 0.18).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub fn respawn(&mut self, spawn_pos: Vec3) {
        self.position = spawn_pos;
        self.velocity = Vec3::ZERO;
        self.on_ground = false;
        self.health = self.max_health;
        self.hunger = self.max_hunger;
        self.hurt_timer = 0.0;
        self.regen_timer = 0.0;
        self.hunger_timer = 0.0;
        self.starvation_timer = 0.0;
        self.eat_timer = 0.0;
        self.eating = false;
        self.eat_elapsed = 0.0;
        self.eat_progress = 0.0;
        self.fall_distance = 0.0;
        self.fall_impact = None;
        self.hurt_roll_dir = 1.0;
        self.camera.clear_hurt_shake();
        self.is_flying = false;
        self.is_sprinting = false;
        self.is_sneaking = false;
        self.armor_points = 0;
        self.clear_inputs();
    }

    /// Безопасное перемещение /tp: останавливает движение и сбрасывает
    /// накопленное падение, чтобы после телепорта не пришёл урон.
    pub fn teleport(&mut self, feet_position: Vec3) {
        self.position = feet_position;
        self.velocity = Vec3::ZERO;
        self.on_ground = false;
        self.fall_distance = 0.0;
        self.fall_impact = None;
        self.in_water = false;
        self.head_in_water = false;
    }

    pub fn intersects_block(&self, bx: i32, by: i32, bz: i32) -> bool {
        let p_min_x = self.position.x - PLAYER_HALF_WIDTH;
        let p_max_x = self.position.x + PLAYER_HALF_WIDTH;
        let p_min_y = self.position.y;
        let p_max_y = self.position.y + PLAYER_HEIGHT;
        let p_min_z = self.position.z - PLAYER_HALF_WIDTH;
        let p_max_z = self.position.z + PLAYER_HALF_WIDTH;

        p_min_x < (bx as f32 + 1.0)
            && p_max_x > bx as f32
            && p_min_y < (by as f32 + 1.0)
            && p_max_y > by as f32
            && p_min_z < (bz as f32 + 1.0)
            && p_max_z > bz as f32
    }

    pub fn clear_inputs(&mut self) {
        self.forward_pressed = false;
        self.backward_pressed = false;
        self.left_pressed = false;
        self.right_pressed = false;
        self.jump_pressed = false;
        self.sprint_key_pressed = false;
        self.is_sprinting = false;
        self.is_sneaking = false;
        self.touch_move = [0.0, 0.0];
        self.touch_jump = false;
        self.touch_sprint = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{block::BlockType, world::World};
    use std::collections::HashMap;

    #[test]
    fn damage_respects_mode_invulnerability_and_death() {
        let mut player = Player::new(Vec3::ZERO, 800, 600);

        assert!(!player.damage(5, GameMode::Creative));
        assert_eq!(player.health, DEFAULT_MAX_HEALTH);

        assert!(player.damage(4, GameMode::Survival));
        assert_eq!(player.health, 16);
        assert_eq!(player.hurt_timer, 0.5);
        assert!(!player.damage(4, GameMode::Survival), "окно неуязвимости");

        player.hurt_timer = 0.0;
        assert!(player.damage(99, GameMode::Survival));
        assert_eq!(player.health, 0);
        assert!(player.is_dead(GameMode::Survival));
        assert!(!player.is_dead(GameMode::Creative));
        assert!(!player.damage(1, GameMode::Survival));
        player.heal(5);
        assert_eq!(player.health, 0, "мёртвого нельзя вылечить");
    }

    #[test]
    fn fall_and_starvation_ignore_hurt_invulnerability() {
        let mut player = Player::new(Vec3::ZERO, 800, 600);
        assert!(player.damage(2, GameMode::Survival));
        assert!(
            !player.damage(2, GameMode::Survival),
            "обычный удар блокируется окном неуязвимости"
        );
        assert!(
            player.damage_ignoring_armor(3, GameMode::Survival),
            "падение и голод проходят сквозь окно неуязвимости"
        );
        assert_eq!(player.health, DEFAULT_MAX_HEALTH - 5);
    }

    #[test]
    fn armor_reduces_damage_and_fall_damage_ignores_armor() {
        use crate::furnace::FurnaceState;

        // Полный железный комплект: 2 + 6 + 5 + 2 = 15 очков брони.
        assert_eq!(
            BlockType::IronHelmet.armor_points()
                + BlockType::IronChestplate.armor_points()
                + BlockType::IronLeggings.armor_points()
                + BlockType::IronBoots.armor_points(),
            15
        );
        // Урон 10 при 15 брони: 10 * (1 - 15/25) = 4.
        let mut player = Player::new(Vec3::ZERO, 800, 600);
        player.armor_points = 15;
        assert!(player.damage(10, GameMode::Survival));
        assert_eq!(player.health, 16);
        // Урон от падения броня не уменьшает.
        player.hurt_timer = 0.0;
        assert!(player.damage_ignoring_armor(6, GameMode::Survival));
        assert_eq!(player.health, 10);
        // Брёвна плавятся в древесный уголь, а не в каменный.
        assert_eq!(
            FurnaceState::smelting_result(BlockType::OakLog),
            Some(BlockType::Charcoal)
        );
        assert_eq!(FurnaceState::fuel_duration(BlockType::Charcoal), Some(80.0));
    }

    #[test]
    fn eating_restores_hunger_and_health_with_limits() {
        let apple = BlockType::Apple.food_info().expect("яблоко — еда");
        let golden = BlockType::GoldenApple
            .food_info()
            .expect("золотое яблоко — еда");
        let mut player = Player::new(Vec3::ZERO, 800, 600);
        assert!(!player.eat(apple), "полный игрок не должен есть");
        assert_eq!(player.hunger, DEFAULT_MAX_HUNGER);
        assert_eq!(player.health, DEFAULT_MAX_HEALTH);

        player.hunger = 10;
        player.health = 10;
        assert!(player.eat(apple));
        assert_eq!(player.hunger, 14);
        assert_eq!(player.health, 12);
        assert!(player.eat_timer > 0.0, "запускается анимация поедания");

        player.hunger = 19;
        player.health = 19;
        assert!(player.eat(golden));
        assert_eq!(player.hunger, DEFAULT_MAX_HUNGER);
        assert_eq!(player.health, DEFAULT_MAX_HEALTH);
    }

    #[test]
    fn update_drains_hunger_regenerates_and_starves() {
        let world = World::new(HashMap::new());
        let mut player = Player::new(Vec3::new(0.5, 80.0, 0.5), 800, 600);
        player.on_ground = true;
        player.hunger = 1;
        player.hunger_timer = HUNGER_DRAIN_SECONDS - 0.01;
        player.update(0.02, &world, 75.0, false, GameMode::Survival);
        assert_eq!(player.hunger, 0);
        assert_eq!(player.health, DEFAULT_MAX_HEALTH);

        player.starvation_timer = STARVATION_DAMAGE_SECONDS - 0.01;
        player.hunger_timer = 0.0;
        player.update(0.02, &world, 75.0, false, GameMode::Survival);
        assert_eq!(player.health, DEFAULT_MAX_HEALTH - 1);

        player.health = 10;
        player.hunger = 20;
        player.hurt_timer = 0.0;
        player.regen_timer = REGEN_SECONDS - 0.01;
        player.update(0.02, &world, 75.0, false, GameMode::Survival);
        assert_eq!(player.health, 11);
    }

    #[test]
    fn falling_causes_damage_and_respawn_resets_vitals() {
        let world = World::new(HashMap::from([([0, 120, 0], BlockType::Stone)]));
        let mut player = Player::new(Vec3::new(0.5, 127.0, 0.5), 800, 600);
        player.velocity.y = -4.0;
        for _ in 0..120 {
            player.update(0.05, &world, 75.0, false, GameMode::Survival);
            if player.on_ground {
                break;
            }
        }
        assert!(player.on_ground, "игрок должен приземлиться");
        assert!(
            player.health < DEFAULT_MAX_HEALTH,
            "падение с высоты должно наносить урон, здоровье {}",
            player.health
        );
        let fall = player
            .take_fall_impact()
            .expect("приземление должно вернуть дистанцию падения");
        assert!(fall > 3.0, "дистанция падения {fall}");
        player.update(0.05, &world, 75.0, false, GameMode::Survival);
        assert!(
            player.camera.hurt_roll.abs() > 0.1,
            "после урона камера должна накреняться: {}",
            player.camera.hurt_roll
        );
        assert!(
            player.camera.hurt_pitch.abs() > 0.0 || player.camera.hurt_yaw.abs() > 0.0,
            "камера должна коротко дрожать"
        );
        for _ in 0..20 {
            player.update(0.05, &world, 75.0, false, GameMode::Survival);
        }
        assert_eq!(player.camera.hurt_roll, 0.0);
        assert_eq!(player.camera.hurt_pitch, 0.0);

        player.respawn(Vec3::new(1.5, 20.0, 2.5));
        assert_eq!(player.position, Vec3::new(1.5, 20.0, 2.5));
        assert_eq!(player.health, DEFAULT_MAX_HEALTH);
        assert_eq!(player.hunger, DEFAULT_MAX_HUNGER);
        assert_eq!(player.velocity, Vec3::ZERO);
        assert_eq!(player.eat_timer, 0.0);
        assert_eq!(player.camera.hurt_roll, 0.0);
    }

    #[test]
    fn water_slows_falling_prevents_damage_and_lets_player_swim_up() {
        let mut blocks = HashMap::new();
        for x in -1..=1 {
            for z in -1..=1 {
                blocks.insert([x, 70, z], BlockType::Stone);
                for y in 71..=73 {
                    blocks.insert([x, y, z], BlockType::Water);
                }
            }
        }
        let world = World::new(blocks);
        // Падаем в воду с высоты: вода гасит падение и не наносит урона.
        let mut player = Player::new(Vec3::new(0.5, 74.5, 0.5), 800, 600);
        player.velocity.y = -10.0;
        let mut entered_water = false;
        for _ in 0..60 {
            player.update(1.0 / 60.0, &world, 75.0, false, GameMode::Survival);
            if player.in_water {
                entered_water = true;
                break;
            }
        }
        assert!(entered_water, "игрок должен войти в воду");
        for _ in 0..40 {
            player.update(1.0 / 60.0, &world, 75.0, false, GameMode::Survival);
        }
        assert_eq!(
            player.health, DEFAULT_MAX_HEALTH,
            "падение в воду не должно наносить урон"
        );

        // Удержание прыжка в воде поднимает игрока вверх.
        let before = player.position.y;
        player.touch_jump = true;
        for _ in 0..30 {
            player.update(1.0 / 60.0, &world, 75.0, false, GameMode::Survival);
        }
        player.touch_jump = false;
        assert!(
            player.position.y > before + 0.2,
            "игрок должен всплывать: было {before}, стало {}",
            player.position.y
        );
    }

    #[test]
    fn flowing_water_current_pushes_player_downstream() {
        let mut blocks = HashMap::new();
        for x in -3..=10 {
            for z in -2..=2 {
                blocks.insert([x, 70, z], BlockType::Stone);
            }
        }
        for x in -3..=10 {
            for y in 71..=73 {
                for z in [-1, 1] {
                    blocks.insert([x, y, z], BlockType::Stone);
                }
            }
        }
        // Сгенерированный ландшафт выше уровня моря: очищаем канал над водой,
        // иначе игрок упирается головой в грунт из незагруженного чанка.
        for x in -3..=10 {
            for y in 71..=73 {
                blocks.insert([x, y, 0], BlockType::Air);
            }
        }
        blocks.insert([-1, 71, 0], BlockType::Stone);
        blocks.insert([0, 71, 0], BlockType::Water);
        for level in 1..=7u8 {
            blocks.insert([level as i32, 71, 0], BlockType::water_with_level(level));
        }
        let world = World::new(blocks);
        let mut player = Player::new(Vec3::new(0.5, 71.0, 0.5), 800, 600);
        let start_x = player.position.x;
        for _ in 0..60 {
            player.update(1.0 / 60.0, &world, 75.0, false, GameMode::Survival);
        }
        assert!(player.in_water, "игрок должен находиться в воде");
        assert!(
            player.position.x > start_x + 0.15,
            "течение должно сносить игрока на восток: было {start_x}, стало {}",
            player.position.x
        );
    }

    #[test]
    fn hurt_camera_rolls_quickly_and_returns_to_level() {
        let world = World::new(HashMap::new());
        let mut player = Player::new(Vec3::ZERO, 800, 600);
        assert!(player.damage(2, GameMode::Survival));
        player.update(0.05, &world, 75.0, false, GameMode::Survival);
        assert!(
            player.camera.hurt_roll.abs() > 8.0_f32.to_radians(),
            "крен после удара: {}",
            player.camera.hurt_roll
        );
        let first_dir = player.camera.hurt_roll.signum();
        player.hurt_timer = 0.0;
        assert!(player.damage(2, GameMode::Survival));
        player.update(0.05, &world, 75.0, false, GameMode::Survival);
        assert_ne!(
            player.camera.hurt_roll.signum(),
            first_dir,
            "удары должны наклонять камеру в разные стороны"
        );
        for _ in 0..15 {
            player.update(0.05, &world, 75.0, false, GameMode::Survival);
        }
        assert_eq!(player.camera.hurt_roll, 0.0);
    }
}
