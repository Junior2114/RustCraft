use super::{GameMode, Player};
use std::time::Instant;
use winit::keyboard::KeyCode;

impl Player {
    pub fn process_keyboard(&mut self, key: KeyCode, is_pressed: bool, game_mode: GameMode) {
        if game_mode == GameMode::Spectator {
            self.is_flying = true;
        } else if game_mode != GameMode::Creative {
            self.is_flying = false;
        }

        match key {
            KeyCode::KeyW | KeyCode::ArrowUp => {
                if is_pressed && !self.forward_pressed {
                    let now = Instant::now();
                    if let Some(prev) = self.last_w_press {
                        if now.duration_since(prev).as_secs_f32() <= 0.28
                            && (!self.is_sneaking || self.is_flying)
                        {
                            self.is_sprinting = true;
                        }
                    }
                    self.last_w_press = Some(now);
                }
                if !is_pressed {
                    self.is_sprinting = false;
                }
                self.forward_pressed = is_pressed;
            }
            KeyCode::KeyS | KeyCode::ArrowDown => self.backward_pressed = is_pressed,
            KeyCode::KeyA | KeyCode::ArrowLeft => self.left_pressed = is_pressed,
            KeyCode::KeyD | KeyCode::ArrowRight => self.right_pressed = is_pressed,
            KeyCode::Space => {
                if is_pressed && !self.jump_pressed && game_mode == GameMode::Creative {
                    let now = Instant::now();
                    if let Some(prev) = self.last_space_press {
                        if now.duration_since(prev).as_secs_f32() <= 0.28 {
                            self.is_flying = !self.is_flying;
                            self.velocity.y = 0.0;
                            if self.is_flying {
                                self.is_sneaking = false;
                            }
                        }
                    }
                    self.last_space_press = Some(now);
                }
                self.jump_pressed = is_pressed;
            }
            KeyCode::ControlLeft => {
                self.sprint_key_pressed = is_pressed;
                if is_pressed && self.forward_pressed && (!self.is_sneaking || self.is_flying) {
                    self.is_sprinting = true;
                }
            }
            KeyCode::ShiftLeft => {
                self.is_sneaking = is_pressed;
                if !self.is_flying && is_pressed {
                    self.is_sprinting = false;
                }
            }
            _ => {}
        }
    }

    pub fn process_mouse(&mut self, mouse_dx: f64, mouse_dy: f64, sensitivity_mult: f32) {
        // Игнорируем аномальные скачки курсора при захвате окна на Linux/Wayland
        if mouse_dx.abs() > 500.0 || mouse_dy.abs() > 500.0 {
            return;
        }
        self.apply_look(mouse_dx, mouse_dy, sensitivity_mult);
    }

    /// Поворот камеры пальцем. Android может объединять несколько move-событий
    /// в один большой скачок, поэтому здесь не отбрасываем его, а ограничиваем.
    pub fn process_touch_look(&mut self, touch_dx: f64, touch_dy: f64, sensitivity_mult: f32) {
        self.apply_look(
            touch_dx.clamp(-500.0, 500.0),
            touch_dy.clamp(-500.0, 500.0),
            sensitivity_mult,
        );
    }

    fn apply_look(&mut self, mouse_dx: f64, mouse_dy: f64, sensitivity_mult: f32) {
        let mult = if sensitivity_mult.is_finite() {
            sensitivity_mult.clamp(0.2, 4.0)
        } else {
            1.0
        };

        let sensitivity = 0.0022 * mult;
        self.camera.yaw += mouse_dx as f32 * sensitivity;
        self.camera.pitch -= mouse_dy as f32 * sensitivity;

        let max_pitch = 89.0_f32.to_radians();
        self.camera.pitch = self.camera.pitch.clamp(-max_pitch, max_pitch);

        self.hand_away.x = (self.hand_away.x - mouse_dx as f32 * 0.0018).clamp(-0.14, 0.14);
        self.hand_away.y = (self.hand_away.y + mouse_dy as f32 * 0.0018).clamp(-0.14, 0.14);
    }
}
