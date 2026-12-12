mod gameplay;
mod render;
mod ui;
mod world;

pub use gameplay::{block, crafting, dropped_items, furnace, game, items, player};
pub use render::{
    assets, camera, cube, first_person_hand, gpu, mesh_builder, particles, pipelines, renderer,
    steve, texture,
};
pub use ui::{hud, inventory_ui, pause_menu, touch_controls, ui_widgets};
pub use world::{chunk, noise, save};

use gameplay::game::interaction::InteractResult;
use gpu::GpuState;
use pause_menu::PauseAction;
use player::GameMode;
use std::{sync::Arc, time::Instant};
use touch_controls::{TouchController, TouchUiAction};
use winit::{
    application::ApplicationHandler,
    event::{DeviceEvent, DeviceId, ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, KeyCode, NamedKey, PhysicalKey},
    window::{Window, WindowId},
};

#[cfg(not(target_os = "android"))]
use winit::window::CursorGrabMode;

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
    open_furnace: Option<[i32; 3]>,
    f3_held: bool,
    touch: TouchController,
    touch_enabled: bool,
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
            open_furnace: None,
            f3_held: false,
            touch: TouchController::default(),
            touch_enabled: cfg!(target_os = "android"),
        }
    }
}

impl App {
    fn is_ui_open(&self) -> bool {
        self.paused || self.inventory_open || self.crafting_table_open || self.open_furnace.is_some()
    }

    fn unlock_cursor(&mut self) {
        #[cfg(not(target_os = "android"))]
        if let Some(window) = &self.window {
            let _ = window.set_cursor_grab(CursorGrabMode::None);
            window.set_cursor_visible(true);
        }
        self.touch.reset_inputs();
        if let Some(gpu) = &mut self.gpu {
            gpu.set_mining(false);
            gpu.game.player.clear_inputs();
        }
    }

    fn lock_cursor(&mut self) {
        #[cfg(not(target_os = "android"))]
        if let Some(window) = &self.window {
            let _ = window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined));
            window.set_cursor_visible(false);
        }
        self.last_frame = Instant::now();
        if let Some(gpu) = &mut self.gpu {
            gpu.game.hotbar.return_cursor_item();
        }
    }

    fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        if paused {
            self.inventory_open = false;
            self.crafting_table_open = false;
            self.open_furnace = None;
        }
        self.f3_held = false;
        if paused {
            self.unlock_cursor();
            if let Some(gpu) = &mut self.gpu {
                gpu.game.gamemode_menu_open = false;
                gpu.game.hotbar.return_cursor_item();
                gpu.game.save_all();
            }
        } else {
            self.lock_cursor();
            if let Some(gpu) = &mut self.gpu {
                gpu.reset_pause_menu();
            }
        }
    }

    fn set_inventory_open(&mut self, open: bool) {
        self.inventory_open = open;
        if open {
            self.crafting_table_open = false;
            self.open_furnace = None;
            self.unlock_cursor();
        } else {
            self.lock_cursor();
        }
    }

    fn set_crafting_table_open(&mut self, open: bool) {
        self.crafting_table_open = open;
        if open {
            self.inventory_open = false;
            self.open_furnace = None;
            self.unlock_cursor();
        } else {
            self.lock_cursor();
        }
    }

    fn set_furnace_open(&mut self, coord: Option<[i32; 3]>) {
        self.open_furnace = coord;
        if coord.is_some() {
            self.inventory_open = false;
            self.crafting_table_open = false;
            self.unlock_cursor();
        } else {
            self.lock_cursor();
        }
    }

    /// Escape/кнопка «Назад» на Android: закрывает верхний экран или ставит игру на паузу.
    fn close_or_pause(&mut self) {
        if self.open_furnace.is_some() {
            self.set_furnace_open(None);
        } else if self.crafting_table_open {
            self.set_crafting_table_open(false);
        } else if self.inventory_open {
            self.set_inventory_open(false);
        } else {
            self.set_paused(!self.paused);
        }
    }

    fn handle_touch_action(&mut self, action: TouchUiAction) {
        match action {
            TouchUiAction::None => {}
            TouchUiAction::TogglePause => {
                if !self.paused {
                    self.set_paused(true);
                } else {
                    self.set_paused(false);
                }
            }
            TouchUiAction::ToggleInventory => {
                if !self.paused {
                    if self.inventory_open {
                        self.set_inventory_open(false);
                    } else {
                        self.set_inventory_open(true);
                    }
                }
            }
            TouchUiAction::OpenCraftingTable => {
                if !self.paused {
                    self.set_crafting_table_open(true);
                }
            }
            TouchUiAction::OpenFurnace(coord) => {
                if !self.paused {
                    self.set_furnace_open(Some(coord));
                }
            }
            TouchUiAction::DropItem => {
                if !self.is_ui_open() {
                    if let Some(gpu) = &mut self.gpu {
                        gpu.game.drop_held_item();
                    }
                }
            }
        }
    }
}
impl ApplicationHandler for App {
    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.touch.reset_inputs();
        if let Some(gpu) = &mut self.gpu {
            gpu.game.save_all();
            gpu.suspend_surface();
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let (Some(window), Some(gpu)) = (&self.window, &mut self.gpu) {
            gpu.resume_surface(window.clone());
            self.last_frame = Instant::now();
            window.request_redraw();
            return;
        }

        if self.window.is_none() {
            let window_attrs = Window::default_attributes()
                .with_title("RustCraft")
                .with_inner_size(winit::dpi::LogicalSize::new(1280, 720));

            let window = Arc::new(event_loop.create_window(window_attrs).unwrap());
            let gpu = pollster::block_on(GpuState::new(window.clone()));

            self.window = Some(window.clone());
            self.gpu = Some(gpu);
            let now = Instant::now();
            self.last_frame = now;
            self.fps_timer = now;
            self.autosave_timer = now;
            self.set_paused(false);
            window.request_redraw();
        }
    }

    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        if self.is_ui_open() {
            return;
        }
        if let (Some(gpu), DeviceEvent::MouseMotion { delta }) = (&mut self.gpu, event) {
            let sens = gpu.game.settings.mouse_sensitivity;
            gpu.game.player.process_mouse(delta.0, delta.1, sens);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if self.is_ui_open() {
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
                self.touch.reset_inputs();
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(physical_size);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if !self.is_ui_open() {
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
                if !self.is_ui_open() {
                    if let Some(gpu) = &mut self.gpu {
                        if gpu.game.game_mode == GameMode::Spectator {
                            return;
                        }
                        let is_pressed = state == ElementState::Pressed;
                        match button {
                            MouseButton::Left => gpu.set_mining(is_pressed),
                            MouseButton::Right if is_pressed => match gpu.place_block() {
                                InteractResult::OpenCraftingTable => {
                                    self.set_crafting_table_open(true);
                                }
                                InteractResult::OpenFurnace(coord) => {
                                    self.set_furnace_open(Some(coord));
                                }
                                InteractResult::None => {}
                            },
                            _ => {}
                        }
                    }
                }
            }
            WindowEvent::Touch(touch) => {
                // Когда открыт интерфейс (инвентарь/меню), касания получает egui.
                if self.is_ui_open() {
                    return;
                }

                self.touch_enabled = true;
                let mut action = TouchUiAction::None;

                if let (Some(window), Some(gpu)) = (&self.window, &mut self.gpu) {
                    let scale = window.scale_factor() as f32 * gpu.ui_zoom();
                    let size = window.inner_size();
                    self.touch.handle_touch(
                        touch,
                        scale,
                        size.width,
                        size.height,
                        gpu,
                    );
                    action = self.touch.take_action();
                }

                self.handle_touch_action(action);
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        logical_key: Key::Named(NamedKey::BrowserBack),
                        state: ElementState::Pressed,
                        repeat: false,
                        ..
                    },
                ..
            } => {
                // Аппаратная/системная кнопка «Назад» на Android.
                self.close_or_pause();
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
                    self.close_or_pause();
                    return;
                }

                if code == KeyCode::KeyE && is_pressed && !self.paused {
                    if let Some(gpu) = &self.gpu {
                        if gpu.game.game_mode == GameMode::Spectator {
                            return;
                        }
                    }
                    if self.open_furnace.is_some() {
                        self.set_furnace_open(None);
                    } else if self.crafting_table_open {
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

                if !self.is_ui_open() {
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
                                        self.open_furnace = None;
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
                let mut close_broken_furnace = false;
                let ui_open = self.is_ui_open();

                if let (Some(window), Some(gpu)) = (&self.window, &mut self.gpu) {
                    if !self.paused {
                        if self.touch_enabled && !ui_open {
                            self.touch.update_hold(gpu);
                        }

                        gpu.update(dt);

                        if let Some(coord) = self.open_furnace {
                            if !gpu.game.furnaces.contains_key(&coord) {
                                close_broken_furnace = true;
                            }
                        }

                        if (now - self.autosave_timer).as_secs_f32() >= 5.0 {
                            gpu.game.save_all();
                            self.autosave_timer = now;
                        }
                    }
                    let touch = if self.touch_enabled && !ui_open {
                        Some(&self.touch)
                    } else {
                        None
                    };
                    pending_action = gpu.render(
                        window,
                        self.paused,
                        self.inventory_open,
                        self.crafting_table_open,
                        self.open_furnace,
                        touch,
                    );

                    let elapsed = (now - self.fps_timer).as_secs_f32();
                    if elapsed >= 0.25 {
                        let fps = (self.frame_count as f32 / elapsed).round() as u32;
                        let blocks = gpu.game.block_count();
                        let status = if self.paused {
                            " [ПАУЗА]"
                        } else if self.open_furnace.is_some() {
                            " [ПЕЧЬ]"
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

                if close_broken_furnace {
                    self.set_furnace_open(None);
                }

                match pending_action {
                    PauseAction::Resume => self.set_paused(false),
                    PauseAction::Quit => {
                        if let Some(gpu) = &self.gpu {
                            gpu.game.save_all();
                        }
                        event_loop.exit();
                    }
                    PauseAction::CycleGameMode => {
                        if let Some(gpu) = &mut self.gpu {
                            gpu.game.cycle_game_mode();
                        }
                    }
                    PauseAction::CloseOverlay => {
                        if self.open_furnace.is_some() {
                            self.set_furnace_open(None);
                        } else if self.crafting_table_open {
                            self.set_crafting_table_open(false);
                        } else if self.inventory_open {
                            self.set_inventory_open(false);
                        }
                    }
                    PauseAction::None => {}
                }
            }
            _ => {}
        }
    }
}

fn run_event_loop(event_loop: EventLoop<()>) {
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App::default();
    event_loop.run_app(&mut app).unwrap();
}

#[cfg(not(target_os = "android"))]
pub fn run_desktop() {
    save::init_storage_dir(std::path::PathBuf::from("."));
    let event_loop = EventLoop::new().unwrap();
    run_event_loop(event_loop);
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    if let Some(path) = app.internal_data_path() {
        save::init_storage_dir(path);
    }
    let event_loop = EventLoop::builder()
        .with_android_app(app)
        .build()
        .unwrap();
    run_event_loop(event_loop);
}