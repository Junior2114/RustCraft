mod gameplay;
mod render;
mod ui;
mod world;

pub use gameplay::{block, crafting, dropped_items, game, items, player};
pub use render::{assets, camera, cube, gpu, particles, pipelines, renderer, steve, texture};
pub use ui::{hud, inventory_ui, pause_menu, ui_widgets};
pub use world::{chunk, noise, save};

use gpu::GpuState;
use pause_menu::PauseAction;
use player::GameMode;
use std::{sync::Arc, time::Instant};
use winit::{
    application::ApplicationHandler,
    event::{DeviceEvent, DeviceId, ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, Window, WindowId},
};

struct App {
    window: Option<Arc<Window>>,
    gpu: Option<GpuState>,
    last_frame: Instant,
    fps_timer: Instant,
    autosave_timer: Instant,
    frame_count: u32,
    paused: bool,
    inventory_open: bool,
    crafting_table_open: bool,
    f3_held: bool,
}

impl Default for App {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            window: None,
            gpu: None,
            last_frame: now,
            fps_timer: now,
            autosave_timer: now,
            frame_count: 0,
            paused: false,
            inventory_open: false,
            crafting_table_open: false,
            f3_held: false,
        }
    }
}

impl App {
    fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        if paused {
            self.inventory_open = false;
            self.crafting_table_open = false;
        }
        self.f3_held = false;
        if let Some(window) = &self.window {
            if paused {
                let _ = window.set_cursor_grab(CursorGrabMode::None);
                window.set_cursor_visible(true);
                if let Some(gpu) = &mut self.gpu {
                    gpu.set_mining(false);
                    gpu.game.player.clear_inputs();
                    gpu.game.gamemode_menu_open = false;
                    gpu.game.hotbar.return_cursor_item();
                    gpu.game.save_all();
                }
            } else {
                let _ = window
                    .set_cursor_grab(CursorGrabMode::Locked)
                    .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined));
                window.set_cursor_visible(false);
                self.last_frame = Instant::now();
                if let Some(gpu) = &mut self.gpu {
                    gpu.reset_pause_menu();
                }
            }
        }
    }

    fn set_inventory_open(&mut self, open: bool) {
        self.inventory_open = open;
        if open {
            self.crafting_table_open = false;
        }
        if let Some(window) = &self.window {
            if open {
                let _ = window.set_cursor_grab(CursorGrabMode::None);
                window.set_cursor_visible(true);
                if let Some(gpu) = &mut self.gpu {
                    gpu.set_mining(false);
                    gpu.game.player.clear_inputs();
                }
            } else {
                let _ = window
                    .set_cursor_grab(CursorGrabMode::Locked)
                    .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined));
                window.set_cursor_visible(false);
                self.last_frame = Instant::now();
                if let Some(gpu) = &mut self.gpu {
                    gpu.game.hotbar.return_cursor_item();
                }
            }
        }
    }

    fn set_crafting_table_open(&mut self, open: bool) {
        self.crafting_table_open = open;
        if open {
            self.inventory_open = false;
        }
        if let Some(window) = &self.window {
            if open {
                let _ = window.set_cursor_grab(CursorGrabMode::None);
                window.set_cursor_visible(true);
                if let Some(gpu) = &mut self.gpu {
                    gpu.set_mining(false);
                    gpu.game.player.clear_inputs();
                }
            } else {
                let _ = window
                    .set_cursor_grab(CursorGrabMode::Locked)
                    .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined));
                window.set_cursor_visible(false);
                self.last_frame = Instant::now();
                if let Some(gpu) = &mut self.gpu {
                    gpu.game.hotbar.return_cursor_item();
                }
            }
        }
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window_attrs = Window::default_attributes()
                .with_title("RustCraft")
                .with_inner_size(winit::dpi::LogicalSize::new(1280, 720));

            let window = Arc::new(event_loop.create_window(window_attrs).unwrap());
            let gpu = pollster::block_on(GpuState::new(window.clone()));

            self.window = Some(window);
            self.gpu = Some(gpu);
            let now = Instant::now();
            self.last_frame = now;
            self.fps_timer = now;
            self.autosave_timer = now;
            self.set_paused(false);
        }
    }

    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        if self.paused || self.inventory_open || self.crafting_table_open {
            return;
        }
        if let (Some(gpu), DeviceEvent::MouseMotion { delta }) = (&mut self.gpu, event) {
            let sens = gpu.game.settings.mouse_sensitivity;
            gpu.game.player.process_mouse(delta.0, delta.1, sens);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if self.paused || self.inventory_open || self.crafting_table_open {
            if let (Some(window), Some(gpu)) = (&self.window, &mut self.gpu) {
                if gpu.handle_ui_event(window, &event) {
                    return;
                }
            }
        }

        match event {
            WindowEvent::CloseRequested => {
                if let Some(gpu) = &self.gpu {
                    gpu.game.save_all();
                }
                event_loop.exit();
            }
            WindowEvent::Resized(physical_size) => {
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(physical_size);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if !self.paused && !self.inventory_open && !self.crafting_table_open {
                    if let Some(gpu) = &mut self.gpu {
                        let scroll_y = match delta {
                            MouseScrollDelta::LineDelta(_, y) => y,
                            MouseScrollDelta::PixelDelta(pos) => pos.y as f32 * 0.05,
                        };
                        if gpu.game.game_mode == GameMode::Spectator {
                            gpu.game.player.spectator_speed =
                                (gpu.game.player.spectator_speed + scroll_y * 0.15).clamp(0.25, 4.0);
                        } else {
                            gpu.game.hotbar.scroll(scroll_y);
                        }
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if !self.paused && !self.inventory_open && !self.crafting_table_open {
                    if let Some(gpu) = &mut self.gpu {
                        if gpu.game.game_mode == GameMode::Spectator {
                            return;
                        }
                        let is_pressed = state == ElementState::Pressed;
                        match button {
                            MouseButton::Left => gpu.set_mining(is_pressed),
                            MouseButton::Right if is_pressed => {
                                if gpu.place_block() {
                                    self.set_crafting_table_open(true);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state,
                        repeat: false,
                        ..
                    },
                ..
            } => {
                let is_pressed = state == ElementState::Pressed;
                if code == KeyCode::Escape && is_pressed {
                    if self.crafting_table_open {
                        self.set_crafting_table_open(false);
                    } else if self.inventory_open {
                        self.set_inventory_open(false);
                    } else {
                        self.set_paused(!self.paused);
                    }
                    return;
                }

                if code == KeyCode::KeyE && is_pressed && !self.paused {
                    if let Some(gpu) = &self.gpu {
                        if gpu.game.game_mode == GameMode::Spectator {
                            return;
                        }
                    }
                    if self.crafting_table_open {
                        self.set_crafting_table_open(false);
                    } else {
                        self.set_inventory_open(!self.inventory_open);
                    }
                    return;
                }

                if code == KeyCode::F3 {
                    self.f3_held = is_pressed;
                    if !is_pressed {
                        if let Some(gpu) = &mut self.gpu {
                            gpu.game.gamemode_menu_open = false;
                        }
                    }
                    return;
                }

                if !self.paused && !self.inventory_open && !self.crafting_table_open {
                    if let Some(gpu) = &mut self.gpu {
                        if is_pressed {
                            if code == KeyCode::KeyG && self.f3_held {
                                if !gpu.game.gamemode_menu_open {
                                    gpu.game.gamemode_menu_open = true;
                                } else {
                                    gpu.game.cycle_game_mode();
                                    if gpu.game.game_mode == GameMode::Spectator {
                                        self.inventory_open = false;
                                        self.crafting_table_open = false;
                                    }
                                }
                                return;
                            }

                            match code {
                                KeyCode::Digit1 => gpu.game.hotbar.select_slot(0),
                                KeyCode::Digit2 => gpu.game.hotbar.select_slot(1),
                                KeyCode::Digit3 => gpu.game.hotbar.select_slot(2),
                                KeyCode::Digit4 => gpu.game.hotbar.select_slot(3),
                                KeyCode::Digit5 => gpu.game.hotbar.select_slot(4),
                                KeyCode::Digit6 => gpu.game.hotbar.select_slot(5),
                                KeyCode::Digit7 => gpu.game.hotbar.select_slot(6),
                                KeyCode::Digit8 => gpu.game.hotbar.select_slot(7),
                                KeyCode::Digit9 => gpu.game.hotbar.select_slot(8),
                                KeyCode::KeyQ => gpu.game.drop_held_item(),
                                KeyCode::KeyT => gpu.game.advance_time_hours(3.0),
                                KeyCode::F5 => gpu.game.player.toggle_perspective(),
                                _ => {}
                            }
                        }
                        let mode = gpu.game.game_mode;
                        gpu.game.player.process_keyboard(code, is_pressed, mode);
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();

                if let Some(gpu) = &self.gpu {
                    let max_fps = gpu.game.settings.max_fps;
                    if max_fps < 240 {
                        let min_frame_time =
                            std::time::Duration::from_secs_f64(1.0 / max_fps as f64);
                        let elapsed = now - self.last_frame;
                        if elapsed < min_frame_time {
                            std::thread::sleep(min_frame_time - elapsed);
                        }
                    }
                }

                let now = Instant::now();
                let dt = (now - self.last_frame).as_secs_f32().min(0.1);
                self.last_frame = now;
                self.frame_count += 1;

                let mut pending_action = PauseAction::None;

                if let (Some(window), Some(gpu)) = (&self.window, &mut self.gpu) {
                    if !self.paused {
                        gpu.update(dt);

                        if (now - self.autosave_timer).as_secs_f32() >= 5.0 {
                            gpu.game.save_all();
                            self.autosave_timer = now;
                        }
                    }
                    pending_action = gpu.render(
                        window,
                        self.paused,
                        self.inventory_open,
                        self.crafting_table_open,
                    );

                    let elapsed = (now - self.fps_timer).as_secs_f32();
                    if elapsed >= 0.25 {
                        let fps = (self.frame_count as f32 / elapsed).round() as u32;
                        let blocks = gpu.game.block_count();
                        let status = if self.paused {
                            " [ПАУЗА]"
                        } else if self.crafting_table_open {
                            " [ВЕРСТАК]"
                        } else if self.inventory_open {
                            " [ИНВЕНТАРЬ]"
                        } else {
                            ""
                        };
                        window.set_title(&format!(
                            "RustCraft{} | {} | Время: {} | FPS: {} | Блоков: {} | В руке: {}",
                            status,
                            gpu.game.game_mode_name(),
                            gpu.game.formatted_time(),
                            fps,
                            blocks,
                            gpu.game.selected_block_name()
                        ));
                        self.frame_count = 0;
                        self.fps_timer = now;
                    }

                    window.request_redraw();
                }

                match pending_action {
                    PauseAction::Resume => self.set_paused(false),
                    PauseAction::Quit => {
                        if let Some(gpu) = &self.gpu {
                            gpu.game.save_all();
                        }
                        event_loop.exit();
                    }
                    PauseAction::None => {}
                }
            }
            _ => {}
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::default();
    event_loop.run_app(&mut app).unwrap();
}