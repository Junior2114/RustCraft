mod input;
mod physics;

use crate::camera::Camera;
use glam::{Vec2, Vec3};
use std::time::Instant;

pub(super) const PLAYER_HALF_WIDTH: f32 = 0.3;
pub(super) const PLAYER_HEIGHT: f32 = 1.8;
pub(super) const EYE_HEIGHT_NORMAL: f32 = 1.62;
pub(super) const EYE_HEIGHT_SNEAK: f32 = 1.27;

pub(super) const WALK_SPEED: f32 = 4.317;
pub(super) const SPRINT_SPEED: f32 = 5.612;
pub(super) const SNEAK_SPEED: f32 = 1.31;

pub(super) const GRAVITY: f32 = 28.0;
pub(super) const JUMP_SPEED: f32 = 8.4;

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
    pub(super) current_eye_height: f32,
    pub(super) forward_pressed: bool,
    pub(super) backward_pressed: bool,
    pub(super) left_pressed: bool,
    pub(super) right_pressed: bool,
    pub(super) jump_pressed: bool,
    pub(super) sprint_key_pressed: bool,
    pub(super) last_w_press: Option<Instant>,
    pub(super) last_space_press: Option<Instant>,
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
            camera,
            spectator_speed: 1.0,
            perspective: CameraPerspective::FirstPerson,
            body_yaw: -45.0_f32.to_radians(),
            walk_phase: 0.0,
            limb_swing: 0.0,
            punch_timer: 0.0,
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
