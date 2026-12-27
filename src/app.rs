use crate::audio::SoundEvent;
use crate::gameplay::game::interaction::InteractResult;
use crate::gpu::{FrameOverlays, GpuState};
use crate::main_menu::MainMenuAction;
use crate::pause_menu::PauseAction;
use crate::player::GameMode;
use crate::save;
use crate::touch_controls::{TouchController, TouchUiAction};
use crate::ui::Overlay;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    event::{
        DeviceEvent, DeviceId, ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent,
    },
    event_loop::{ActiveEventLoop, ControlFlow},
    keyboard::{Key, KeyCode, NamedKey, PhysicalKey},
    window::{Window, WindowId},
};

#[cfg(not(target_os = "android"))]
use winit::window::CursorGrabMode;

/// Что сейчас на экране: главное меню или сам мир.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Screen {
    #[default]
    Menu,
    /// Экран загрузки мира: чанки вокруг спавна ещё генерируются.
    Loading,
    Playing,
}

pub(crate) struct App {
    window: Option<Arc<Window>>,
    gpu: Option<GpuState>,
    last_frame: Instant,
    fps_timer: Instant,
    autosave_timer: Instant,
    frame_count: u32,
    paused: bool,
    /// Единственный открытый экран поверх мира; см. `Overlay`.
    overlay: Overlay,
    f3_held: bool,
    audio_disabled: bool,
    touch: TouchController,
    touch_enabled: bool,
    cursor_unlocked_for_death: bool,
    screen: Screen,
    /// Название мира, который сейчас загружается (для экрана загрузки).
    loading_name: String,
    loading_started: Instant,
    /// Отладочный экран F3 (координаты, чанк, биом, время).
    debug_enabled: bool,
    /// Последний измеренный FPS (показывается на экране F3).
    fps: u32,
}

impl App {
    pub(crate) fn new(audio_disabled: bool) -> Self {
        Self {
            audio_disabled,
            ..Self::default()
        }
    }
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
            overlay: Overlay::None,
            f3_held: false,
            audio_disabled: false,
            touch: TouchController::default(),
            touch_enabled: cfg!(target_os = "android"),
            cursor_unlocked_for_death: false,
            screen: Screen::Menu,
            loading_name: String::new(),
            loading_started: now,
            debug_enabled: false,
            fps: 0,
        }
    }
}

impl App {
    fn is_player_dead(&self) -> bool {
        self.gpu
            .as_ref()
            .map(|g| g.game.player.is_dead(g.game.game_mode))
            .unwrap_or(false)
    }

    fn in_menu(&self) -> bool {
        self.screen == Screen::Menu
    }

    fn is_ui_open(&self) -> bool {
        self.in_menu()
            || self.screen == Screen::Loading
            || self.paused
            || self.overlay.is_open()
            || self.is_player_dead()
            || self.gpu.as_ref().is_some_and(|gpu| gpu.game.chat.open)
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
            gpu.game.stop_eating();
            gpu.game.player.clear_inputs();
            // Восстанавливаем тач-переключатель приседания после clear_inputs().
            gpu.game.player.is_sneaking = self.touch.sneak_toggled();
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
        self.cursor_unlocked_for_death = false;
        self.last_frame = Instant::now();
        if let Some(gpu) = &mut self.gpu {
            let overflow = gpu.game.hotbar.return_cursor_item();
            gpu.game.drop_overflow_items(overflow);
        }
    }

    fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        if paused {
            self.overlay = Overlay::None;
        }
        self.f3_held = false;
        if paused {
            self.unlock_cursor();
            if let Some(gpu) = &mut self.gpu {
                gpu.game.gamemode_menu_open = false;
                let overflow = gpu.game.hotbar.return_cursor_item();
                gpu.game.drop_overflow_items(overflow);
                gpu.game.save_all();
            }
        } else if !self.is_player_dead() {
            self.lock_cursor();
        }
        if let Some(gpu) = &mut self.gpu {
            gpu.reset_pause_menu(); // всегда, в т.ч. для мёртвого игрока (иначе после возрождения меню открывается на вкладке Настроек)
        }
    }

    /// Открывает экран поверх мира. Любой уже открытый экран закрывается
    /// неявно: `overlay` хранит ровно одно значение.
    fn open_overlay(&mut self, overlay: Overlay) {
        debug_assert_ne!(overlay, Overlay::None);
        self.overlay = overlay;
        self.unlock_cursor();
    }

    /// Закрывает открытый экран и возвращает курсор в игру.
    /// Если экранов нет — это no-op.
    fn close_overlay(&mut self) {
        if self.overlay == Overlay::None {
            return;
        }
        let closing_chest = matches!(self.overlay, Overlay::Chest(_));
        let closing_door = matches!(self.overlay, Overlay::CraftingTable | Overlay::Furnace(_));
        self.overlay = Overlay::None;
        if closing_chest || closing_door {
            if let Some(gpu) = &mut self.gpu {
                let sound = if closing_chest {
                    SoundEvent::ContainerClose
                } else {
                    SoundEvent::DoorClose
                };
                gpu.game.audio.play(sound);
            }
        }
        self.lock_cursor();
    }

    /// Клавиша E: инвентарь переключается, контейнеры закрываются.
    fn toggle_inventory(&mut self) {
        if self.overlay == Overlay::Inventory {
            self.close_overlay();
        } else {
            self.open_overlay(Overlay::Inventory);
        }
    }

    /// Escape/кнопка «Назад» на Android: закрывает открытый экран
    /// или ставит игру на паузу.
    fn close_or_pause(&mut self) {
        if self.overlay.is_open() {
            self.close_overlay();
        } else {
            self.set_paused(!self.paused);
        }
    }

    fn handle_touch_action(&mut self, action: TouchUiAction) {
        match action {
            TouchUiAction::None => {}
            TouchUiAction::TogglePause => {
                self.set_paused(!self.paused);
            }
            TouchUiAction::ToggleInventory => {
                if !self.paused && !self.is_player_dead() {
                    self.toggle_inventory();
                }
            }
            TouchUiAction::OpenCraftingTable => {
                if !self.paused && !self.is_player_dead() {
                    self.open_overlay(Overlay::CraftingTable);
                }
            }
            TouchUiAction::OpenFurnace(coord) => {
                if !self.paused && !self.is_player_dead() {
                    self.open_overlay(Overlay::Furnace(coord));
                }
            }
            TouchUiAction::OpenChest(coord) => {
                if !self.paused && !self.is_player_dead() {
                    self.open_overlay(Overlay::Chest(coord));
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
    /// Пейсинг кадров без `sleep` в обработчике событий: при ограничении FPS
    /// цикл ждёт до ближайшего дедлайна через `ControlFlow::WaitUntil`, поэтому
    /// ввод и системные события обрабатываются вовремя.
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let (Some(window), Some(gpu)) = (&self.window, &self.gpu) else {
            return;
        };
        let max_fps = gpu.game.settings.max_fps;
        if max_fps == 0 || max_fps >= 240 {
            event_loop.set_control_flow(ControlFlow::Poll);
            window.request_redraw();
        } else {
            let interval = Duration::from_secs_f64(1.0 / max_fps as f64);
            let deadline = self.last_frame + interval;
            if Instant::now() >= deadline {
                window.request_redraw();
            }
            event_loop.set_control_flow(ControlFlow::WaitUntil(deadline));
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.touch.reset_inputs();
        // Клавиша F3 могла остаться «зажатой», пока окно скрыто.
        self.f3_held = false;
        if let Some(gpu) = &mut self.gpu {
            gpu.game.gamemode_menu_open = false;
        }
        if let Some(gpu) = &mut self.gpu {
            gpu.set_mining(false);
            let overflow = gpu.game.hotbar.return_cursor_item();
            gpu.game.drop_overflow_items(overflow);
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

            let window = Arc::new(
                event_loop
                    .create_window(window_attrs)
                    .expect("Не удалось создать окно winit"),
            );
            let gpu = pollster::block_on(GpuState::new(window.clone(), self.audio_disabled));

            self.window = Some(window.clone());
            self.gpu = Some(gpu);
            let now = Instant::now();
            self.last_frame = now;
            self.fps_timer = now;
            self.autosave_timer = now;
            self.screen = Screen::Menu;
            self.paused = false;
            self.unlock_cursor();
            if let Some(gpu) = &mut self.gpu {
                gpu.menu.open_title();
            }
            window.request_redraw();
        }
    }

    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        if self.is_ui_open() {
            return;
        }
        if let (Some(gpu), DeviceEvent::MouseMotion { delta }) = (&mut self.gpu, event) {
            let sens = gpu.game.settings.mouse_sensitivity;
            let delta_y = if gpu.game.settings.invert_mouse_y {
                -delta.1
            } else {
                delta.1
            };
            gpu.game.player.process_mouse(delta.0, delta_y, sens);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        // egui-winit обновляет позицию указателя из любого события мыши/тача,
        // а не только когда UI открыт — иначе первый клик после открытия меню
        // попадает в не тот слот (указатель «отстаёт» на кадр).
        let ui_open = self.is_ui_open();
        if let (Some(window), Some(gpu)) = (&self.window, &mut self.gpu) {
            let consumed = gpu.handle_ui_event(window, &event);
            if ui_open && consumed {
                return;
            }
        }

        match event {
            WindowEvent::CloseRequested => {
                if let Some(gpu) = &mut self.gpu {
                    let overflow = gpu.game.hotbar.return_cursor_item();
                    gpu.game.drop_overflow_items(overflow);
                    gpu.game.save_all();
                }
                event_loop.exit();
            }
            WindowEvent::Resized(physical_size) => {
                self.touch.reset_inputs();
                if let Some(gpu) = &mut self.gpu {
                    gpu.set_mining(false);
                    gpu.resize(physical_size);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let scroll_y = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(pos) => pos.y as f32 * 0.05,
                };
                // Колесо мыши листает историю открытого чата.
                if let Some(gpu) = &mut self.gpu {
                    if gpu.game.chat.open {
                        gpu.game.chat.scroll_by(scroll_y.round() as i32);
                        return;
                    }
                }
                if !self.is_ui_open() {
                    if let Some(gpu) = &mut self.gpu {
                        if gpu.game.game_mode == GameMode::Spectator {
                            gpu.game.player.spectator_speed = (gpu.game.player.spectator_speed
                                + scroll_y * 0.15)
                                .clamp(0.25, 4.0);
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
                                    self.open_overlay(Overlay::CraftingTable);
                                }
                                InteractResult::OpenFurnace(coord) => {
                                    self.open_overlay(Overlay::Furnace(coord));
                                }
                                InteractResult::OpenChest(coord) => {
                                    self.open_overlay(Overlay::Chest(coord));
                                }
                                InteractResult::None => {}
                            },
                            MouseButton::Right => gpu.stop_eating(),
                            _ => {}
                        }
                    }
                }
            }
            WindowEvent::Touch(touch) => {
                if self.is_ui_open() {
                    return;
                }

                self.touch_enabled = true;
                let mut action = TouchUiAction::None;

                if let (Some(window), Some(gpu)) = (&self.window, &mut self.gpu) {
                    let scale = window.scale_factor() as f32 * gpu.ui_zoom();
                    let size = window.inner_size();
                    self.touch
                        .handle_touch(touch, scale, size.width, size.height, gpu);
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
                if let Some(gpu) = &mut self.gpu {
                    if gpu.game.chat.open {
                        gpu.game.chat.close();
                        return;
                    }
                }
                self.close_or_pause();
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state,
                        text,
                        repeat,
                        ..
                    },
                ..
            } => {
                if self.screen != Screen::Playing {
                    return;
                }
                let is_pressed = state == ElementState::Pressed;
                // Командная строка (чат): пока она открыта, клавиши идут
                // только в поле ввода, а не в управление игрой. Автоповтор
                // нужен для стирания и ввода символов, но не для Escape/Enter.
                if let Some(gpu) = &mut self.gpu {
                    if gpu.game.chat.open {
                        if is_pressed {
                            match code {
                                KeyCode::Escape if !repeat => gpu.game.chat.close(),
                                KeyCode::Enter | KeyCode::NumpadEnter if !repeat => {
                                    gpu.game.submit_chat();
                                }
                                KeyCode::Backspace => gpu.game.chat.backspace(),
                                KeyCode::Tab if !repeat => gpu.game.chat.complete(),
                                KeyCode::ArrowUp if !repeat => gpu.game.chat.cycle_history(true),
                                KeyCode::ArrowDown if !repeat => gpu.game.chat.cycle_history(false),
                                KeyCode::PageUp => gpu.game.chat.scroll_by(1),
                                KeyCode::PageDown => gpu.game.chat.scroll_by(-1),
                                _ => {
                                    if let Some(text) = text.as_deref() {
                                        gpu.game.chat.type_text(text);
                                    }
                                }
                            }
                        }
                        return;
                    }
                }
                // Автоповтор клавиш не меняет состояние удержания в игре.
                if repeat {
                    return;
                }
                if code == KeyCode::Escape && is_pressed {
                    self.close_or_pause();
                    return;
                }

                if code == KeyCode::KeyE && is_pressed && !self.paused && !self.is_player_dead() {
                    if let Some(gpu) = &self.gpu {
                        if gpu.game.game_mode == GameMode::Spectator {
                            return;
                        }
                    }
                    if self.overlay.is_open() && self.overlay != Overlay::Inventory {
                        self.close_overlay();
                    } else {
                        self.toggle_inventory();
                    }
                    return;
                }
                if code == KeyCode::F3 {
                    self.f3_held = is_pressed;
                    if is_pressed {
                        // F3 переключает отладочный экран, как в Minecraft.
                        self.debug_enabled = !self.debug_enabled;
                    } else if let Some(gpu) = &mut self.gpu {
                        gpu.game.gamemode_menu_open = false;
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
                                        self.overlay = Overlay::None;
                                    }
                                }
                                return;
                            }
                            // F3+T — меню выбора времени суток.
                            if code == KeyCode::KeyT && self.f3_held {
                                self.open_overlay(Overlay::TimeMenu);
                                return;
                            }
                            // «/» открывает чат с готовым слэшем, как в Minecraft.
                            if !self.f3_held && text.as_deref() == Some("/") {
                                gpu.game.chat.open_command();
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
                                KeyCode::Backquote | KeyCode::IntlBackslash => {
                                    gpu.game.toggle_feller_mode()
                                }
                                KeyCode::KeyT => gpu.game.chat.open_input(),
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
                let dt = (now - self.last_frame).as_secs_f32().min(0.1);
                self.last_frame = now;
                self.frame_count += 1;

                if self.in_menu() {
                    let mut play_world = None;
                    let mut quit = false;
                    if let (Some(window), Some(gpu)) = (&self.window, &mut self.gpu) {
                        match gpu.render_menu(window) {
                            MainMenuAction::Play { id, .. } => play_world = Some(id),
                            MainMenuAction::Quit => quit = true,
                            MainMenuAction::None | MainMenuAction::UiClick => {}
                        }
                    }
                    if quit {
                        event_loop.exit();
                        return;
                    }
                    if let Some(id) = play_world {
                        if let Some(gpu) = &mut self.gpu {
                            gpu.enter_world(&id);
                        }
                        // Сначала экран загрузки, затем мир.
                        self.loading_name = save::world_name(&id);
                        self.loading_started = Instant::now();
                        self.screen = Screen::Loading;
                        self.paused = false;
                        self.overlay = Overlay::None;
                        self.cursor_unlocked_for_death = false;
                        self.debug_enabled = false;
                        self.unlock_cursor();
                    }
                    return;
                }

                if self.screen == Screen::Loading {
                    let mut done = false;
                    if let (Some(window), Some(gpu)) = (&self.window, &mut self.gpu) {
                        let (progress, chunks_ready) = gpu.loading_step();
                        let elapsed = self.loading_started.elapsed().as_secs_f32();
                        // Экран виден хотя бы 0.7 с; через 12 с показываем мир
                        // в любом случае, даже если чанки ещё догружаются.
                        done = (chunks_ready && elapsed >= 0.7) || elapsed >= 12.0;
                        gpu.render_loading(window, progress, &self.loading_name);
                    }
                    if done {
                        self.screen = Screen::Playing;
                        self.paused = false;
                        self.overlay = Overlay::None;
                        self.cursor_unlocked_for_death = false;
                        self.last_frame = Instant::now();
                        self.fps_timer = Instant::now();
                        self.autosave_timer = Instant::now();
                        self.lock_cursor();
                    }
                    return;
                }

                let mut pending_action = PauseAction::None;
                let mut close_broken_container = false;
                let ui_open = self.is_ui_open();

                let autosave_interval = if cfg!(target_os = "android") {
                    15.0
                } else {
                    5.0
                };

                // Автосейв не пишет мир при открытом инвентаре/верстаке/сундуке,
                // иначе предмет «в руке» и сетка крафта не попадут в world.dat.
                if !ui_open && (now - self.autosave_timer).as_secs_f32() >= autosave_interval {
                    if let Some(gpu) = &mut self.gpu {
                        let overflow = gpu.game.hotbar.return_cursor_item();
                        gpu.game.drop_overflow_items(overflow);
                        gpu.game.save_all_async();
                        self.autosave_timer = now;
                    }
                }

                if let (Some(window), Some(gpu)) = (&self.window, &mut self.gpu) {
                    if !self.paused {
                        if self.touch_enabled && !ui_open {
                            self.touch.update_hold(gpu);
                        }

                        gpu.game.set_open_chest(self.overlay.chest_coord());
                        gpu.update(dt);

                        // Контейнер мог быть разрушен, пока интерфейс открыт:
                        // в этом случае окно закрывается ниже.
                        close_broken_container = match self.overlay {
                            Overlay::Furnace(coord) => !gpu.game.furnaces.contains_key(&coord),
                            Overlay::Chest(coord) => !gpu.game.chests.contains_key(&coord),
                            _ => false,
                        };
                    }
                    let touch = if self.touch_enabled && !ui_open {
                        Some(&self.touch)
                    } else {
                        None
                    };
                    pending_action = gpu.render(
                        window,
                        FrameOverlays {
                            paused: self.paused,
                            overlay: self.overlay,
                            debug: self.debug_enabled,
                            fps: self.fps,
                        },
                        touch,
                    );

                    let elapsed = (now - self.fps_timer).as_secs_f32();
                    if elapsed >= 0.25 {
                        let fps = (self.frame_count as f32 / elapsed).round() as u32;
                        self.fps = fps;
                        // На Android заголовка окна нет: не тратим кадр на
                        // подсчёт статистики и вызов set_title.
                        if !cfg!(target_os = "android") {
                            let blocks = gpu.game.block_count();
                            let status = if self.paused {
                                " [ПАУЗА]"
                            } else if gpu.game.player.is_dead(gpu.game.game_mode) {
                                " [ПОГИБ]"
                            } else {
                                self.overlay.title_suffix()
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
                        }
                        self.frame_count = 0;
                        self.fps_timer = now;
                    }
                }

                // Если игрок погиб — закрываем открытые окна и освобождаем курсор для кнопки «Возродиться».
                if self.is_player_dead() && !self.cursor_unlocked_for_death {
                    self.overlay = Overlay::None;
                    self.unlock_cursor();
                    self.cursor_unlocked_for_death = true;
                }

                if close_broken_container {
                    self.close_overlay();
                }

                match pending_action {
                    PauseAction::Resume => self.set_paused(false),
                    PauseAction::Respawn => {
                        if let Some(gpu) = &mut self.gpu {
                            gpu.game.respawn_player();
                        }
                        self.lock_cursor();
                    }
                    PauseAction::Quit => {
                        if let Some(gpu) = &self.gpu {
                            gpu.game.save_all();
                        }
                        event_loop.exit();
                    }
                    PauseAction::QuitToMenu => {
                        if let Some(gpu) = &mut self.gpu {
                            let overflow = gpu.game.hotbar.return_cursor_item();
                            gpu.game.drop_overflow_items(overflow);
                            gpu.game.save_all();
                            gpu.menu.open_title();
                        }
                        self.paused = false;
                        self.overlay = Overlay::None;
                        self.screen = Screen::Menu;
                        self.unlock_cursor();
                    }
                    PauseAction::CycleGameMode => {
                        if let Some(gpu) = &mut self.gpu {
                            gpu.game.cycle_game_mode();
                        }
                    }
                    PauseAction::CloseOverlay => self.close_overlay(),
                    PauseAction::UiClick => {
                        if let Some(gpu) = &mut self.gpu {
                            gpu.game.audio.play(SoundEvent::UiClick);
                        }
                    }
                    PauseAction::None => {}
                }
            }
            _ => {}
        }
    }
}
