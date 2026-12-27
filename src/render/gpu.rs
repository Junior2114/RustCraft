use crate::{
    assets::Assets,
    audio::SoundEvent,
    game::GameState,
    gameplay::game::interaction::InteractResult,
    main_menu::{MainMenu, MainMenuAction},
    pause_menu::{PauseAction, PauseMenu},
    renderer::Renderer,
    save,
    touch_controls::{draw_touch_hud, TouchController},
    ui::{self, Overlay, UiContext},
};
use std::sync::Arc;
use winit::window::Window;

/// Что рисуется поверх мира в текущем кадре.
///
/// Группировка в структуру — чтобы сигнатура `GpuState::render` не
/// разрасталась с новыми экранами.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameOverlays {
    /// Игра на паузе: поверх мира рисуется меню паузы.
    pub paused: bool,
    /// Открытый экран инвентаря/верстака/контейнера (`Overlay::None` — HUD).
    pub overlay: Overlay,
    /// Включён ли отладочный экран F3.
    pub debug: bool,
    /// Текущий FPS для отладочного экрана.
    pub fps: u32,
}

pub struct GpuState {
    instance: wgpu::Instance,
    surface: Option<wgpu::Surface<'static>>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: winit::dpi::PhysicalSize<u32>,
    ui_zoom: f32,
    present_modes: Vec<wgpu::PresentMode>, // кэш возможных режимов, заполняется один раз в new()

    renderer: Renderer,
    pub game: GameState,
    ui: UiContext,
    pause_menu: PauseMenu,
    assets: Arc<Assets>,
    audio_disabled: bool,
    pub menu: MainMenu,
}

impl GpuState {
    fn pick_present_mode(present_modes: &[wgpu::PresentMode], vsync: bool) -> wgpu::PresentMode {
        if vsync {
            if present_modes.contains(&wgpu::PresentMode::Mailbox) {
                wgpu::PresentMode::Mailbox
            } else {
                wgpu::PresentMode::Fifo
            }
        } else if present_modes.contains(&wgpu::PresentMode::Immediate) {
            wgpu::PresentMode::Immediate
        } else if present_modes.contains(&wgpu::PresentMode::Mailbox) {
            wgpu::PresentMode::Mailbox
        } else {
            wgpu::PresentMode::Fifo
        }
    }

    pub async fn new(window: Arc<Window>, audio_disabled: bool) -> Self {
        let size = window.inner_size();

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            flags: wgpu::InstanceFlags::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        });

        let surface = instance
            .create_surface(window.clone())
            .expect("Не удалось создать поверхность wgpu");

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .expect("Не найден подходящий GPU-адаптер");

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("RustCraft Device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                experimental_features: Default::default(),
                memory_hints: Default::default(),
                trace: Default::default(),
            })
            .await
            .expect("Не удалось создать логическое устройство wgpu");

        let width = size.width.max(1);
        let height = size.height.max(1);
        let assets = Arc::new(crate::assets::Assets::load());
        let game = GameState::new(&device, assets.clone(), width, height, audio_disabled);

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let present_modes = surface_caps.present_modes.clone();
        let present_mode = Self::pick_present_mode(&present_modes, game.settings.vsync);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width,
            height,
            present_mode,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: Default::default(),
        };
        surface.configure(&device, &config);

        let renderer = Renderer::new(
            &device,
            &queue,
            surface_format,
            config.width,
            config.height,
            &game,
        );
        let ui = UiContext::new(&device, config.format, &window, &assets);
        let pause_menu = PauseMenu::default();
        let menu = MainMenu::default();

        let scale = window.scale_factor() as f32;
        let ui_zoom = ui::ui_zoom_for(width as f32 / scale, height as f32 / scale);
        ui.set_zoom(ui_zoom);

        Self {
            instance,
            surface: Some(surface),
            device,
            queue,
            config,
            size,
            ui_zoom,
            present_modes,
            renderer,
            game,
            ui,
            pause_menu,
            assets,
            audio_disabled,
            menu,
        }
    }

    /// Загружает мир с данным id ("" — основной мир в корне данных) и
    /// применяет его настройки к рендеру и звуку. Текущий мир должен быть
    /// уже сохранён вызывающим кодом (кнопка «Выйти в меню» сохраняет его).
    pub fn enter_world(&mut self, id: &str) {
        save::set_active_world(id);
        self.game = GameState::new(
            &self.device,
            self.assets.clone(),
            self.config.width,
            self.config.height,
            self.audio_disabled,
        );
        self.game.audio.set_volume(self.game.settings.volume);
        self.game.player.camera.fovy = self.game.settings.fov.to_radians();
        self.renderer
            .set_shadow_resolution(&self.device, self.game.settings.shadow_resolution);
        self.renderer.sync_uniforms(&self.queue, &self.game);
        self.pause_menu.reset_page();
        // Сразу создаём файл сохранения нового мира (в т.ч. в выбранном режиме).
        self.game.save_all();
    }

    /// Забирает кадр поверхности для рисования.
    fn acquire_frame(&mut self) -> Option<wgpu::SurfaceTexture> {
        let surface = self.surface.as_ref()?;
        match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => Some(frame),
            wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                surface.configure(&self.device, &self.config);
                None
            }
            _ => None,
        }
    }

    /// Отправляет кадр на экран и обновляет режим показа (VSync).
    fn finish_frame(&mut self, encoder: wgpu::CommandEncoder, output: wgpu::SurfaceTexture) {
        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);
        // configure() теперь безопасен: output из get_current_texture уже
        // отправлен в present().
        if let Some(surface) = &self.surface {
            let target_present =
                Self::pick_present_mode(&self.present_modes, self.game.settings.vsync);
            if self.config.present_mode != target_present {
                self.config.present_mode = target_present;
                surface.configure(&self.device, &self.config);
            }
        }
    }

    /// Рисует главное меню с панорамой на фоне и возвращает действие игрока.
    pub fn render_menu(&mut self, window: &Arc<Window>) -> MainMenuAction {
        let scale_factor = window.scale_factor() as f32;
        self.ui_zoom = ui::ui_zoom_for(
            self.config.width as f32 / scale_factor,
            self.config.height as f32 / scale_factor,
        );
        self.ui.set_zoom(self.ui_zoom);

        let Some(output) = self.acquire_frame() else {
            return MainMenuAction::None;
        };
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Menu Render Encoder"),
            });
        // Фон меню — панорама из текстур (рисуется в UI), поэтому кадр
        // сначала очищается, а 3D-мир в меню не рендерится.
        Self::clear_frame(&mut encoder, &view);

        let mut action = MainMenuAction::None;
        let menu = &mut self.menu;
        let settings = &mut self.game.settings;
        self.ui.render(
            &self.device,
            &self.queue,
            &mut encoder,
            window,
            &view,
            self.config.width,
            self.config.height,
            true,
            |ctx, icons| {
                action = menu.draw(ctx, settings, icons);
            },
        );
        self.game.audio.set_volume(self.game.settings.volume);
        self.game.player.camera.fovy = self.game.settings.fov.to_radians();
        self.renderer
            .set_shadow_resolution(&self.device, self.game.settings.shadow_resolution);
        self.finish_frame(encoder, output);

        if action == MainMenuAction::UiClick {
            self.game.audio.play(SoundEvent::UiClick);
        }
        action
    }

    /// Очищает кадр сплошным тёмным цветом (меню и экран загрузки рисуются
    /// целиком в UI, без 3D-мира).
    fn clear_frame(encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Menu Clear Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.05,
                        g: 0.06,
                        b: 0.09,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });
    }

    /// Радиус чанков вокруг игрока, которые ждёт экран загрузки, прежде
    /// чем показать мир. Дальние чанки догенерируются уже в игре.
    const LOADING_RADIUS: i32 = 2;

    /// Шаг экрана загрузки: догружает чанки вокруг игрока и возвращает
    /// (прогресс 0..1, все ли стартовые чанки готовы).
    pub fn loading_step(&mut self) -> (f32, bool) {
        let pos = self.game.player.position;
        self.game
            .world
            .update(&self.device, pos, Self::LOADING_RADIUS);
        let (pcx, pcz) = crate::world::World::world_to_chunk_coords(pos);
        let side = (Self::LOADING_RADIUS * 2 + 1) as u32;
        let expected = side * side;
        let mut loaded = 0u32;
        for dz in -Self::LOADING_RADIUS..=Self::LOADING_RADIUS {
            for dx in -Self::LOADING_RADIUS..=Self::LOADING_RADIUS {
                if self.game.world.chunks.contains_key(&(pcx + dx, pcz + dz)) {
                    loaded += 1;
                }
            }
        }
        let progress = loaded as f32 / expected as f32;
        (progress.clamp(0.0, 1.0), loaded >= expected)
    }

    /// Рисует экран загрузки мира поверх очищенного кадра.
    pub fn render_loading(&mut self, window: &Arc<Window>, progress: f32, world_name: &str) {
        let scale_factor = window.scale_factor() as f32;
        self.ui_zoom = ui::ui_zoom_for(
            self.config.width as f32 / scale_factor,
            self.config.height as f32 / scale_factor,
        );
        self.ui.set_zoom(self.ui_zoom);

        let Some(output) = self.acquire_frame() else {
            return;
        };
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Loading Render Encoder"),
            });
        Self::clear_frame(&mut encoder, &view);

        let detail = if progress < 0.35 {
            "Генерация ландшафта"
        } else {
            "Загрузка чанков"
        };
        self.ui.render(
            &self.device,
            &self.queue,
            &mut encoder,
            window,
            &view,
            self.config.width,
            self.config.height,
            true,
            |ctx, icons| {
                crate::ui::loading_screen::draw(ctx, icons, progress, world_name, detail);
            },
        );
        self.finish_frame(encoder, output);
    }

    /// Рисует меню времени суток (F3+T). Возвращает действие игрока.
    fn draw_time_menu(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        window: &Arc<Window>,
        view: &wgpu::TextureView,
    ) -> PauseAction {
        let current = self.game.formatted_time();
        let current_preset = crate::game::commands::TIME_PRESETS
            .iter()
            .position(|&(_, value)| (value - self.game.time_of_day).abs() < 0.005);
        let mut action = crate::ui::time_menu::TimeMenuAction::None;
        self.ui.render(
            &self.device,
            &self.queue,
            encoder,
            window,
            view,
            self.config.width,
            self.config.height,
            true,
            |ctx, _icons| {
                action = crate::ui::time_menu::draw(ctx, &current, current_preset);
            },
        );
        match action {
            crate::ui::time_menu::TimeMenuAction::None => PauseAction::None,
            crate::ui::time_menu::TimeMenuAction::Preset(idx) => {
                self.game.apply_time_preset(idx);
                self.game.audio.play(SoundEvent::UiClick);
                PauseAction::CloseOverlay
            }
        }
    }

    /// Масштаб интерфейса (учитывает маленькие экраны телефонов).
    pub fn ui_zoom(&self) -> f32 {
        self.ui_zoom
    }

    pub fn suspend_surface(&mut self) {
        self.surface = None;
    }

    pub fn resume_surface(&mut self, window: Arc<Window>) {
        if self.surface.is_some() {
            return;
        }
        let new_size = window.inner_size();
        if let Ok(surface) = self.instance.create_surface(window) {
            let width = new_size.width.max(1);
            let height = new_size.height.max(1);
            self.size = new_size;
            self.config.width = width;
            self.config.height = height;
            surface.configure(&self.device, &self.config);
            self.renderer.resize(&self.device, width, height);
            self.game.player.camera.resize(width, height);
            self.surface = Some(surface);
        }
    }

    pub fn handle_ui_event(&mut self, window: &Window, event: &winit::event::WindowEvent) -> bool {
        self.ui.handle_event(window, event)
    }

    pub fn reset_pause_menu(&mut self) {
        self.pause_menu.reset_page();
    }

    pub fn set_mining(&mut self, mining: bool) {
        self.game.set_mining(mining);
    }

    pub fn place_block(&mut self) -> InteractResult {
        self.game.place_block()
    }

    /// Отпущена ПКМ: прервать поедание, если оно шло.
    pub fn stop_eating(&mut self) {
        self.game.stop_eating();
    }

    pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            if let Some(surface) = &self.surface {
                surface.configure(&self.device, &self.config);
            }
            self.renderer
                .resize(&self.device, self.config.width, self.config.height);
            self.game
                .player
                .camera
                .resize(new_size.width, new_size.height);
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.game.update(&self.device, &self.queue, dt);
        self.renderer.sync_uniforms(&self.queue, &self.game);
    }

    /// Рисует кадр: мир, затем один из трёх оверлеев (пауза / контейнер / HUD).
    ///
    /// Сама сборка кадра разнесена по `draw_pause_menu`, `draw_container_ui`
    /// и `draw_hud`: каждый оверлей владеет только своими ресурсами и не
    /// мешает друг другу заимствовать поля `GpuState`.
    pub fn render(
        &mut self,
        window: &Arc<Window>,
        overlays: FrameOverlays,
        touch: Option<&TouchController>,
    ) -> PauseAction {
        let FrameOverlays {
            paused,
            overlay,
            debug,
            fps,
        } = overlays;

        let scale_factor = window.scale_factor() as f32;
        self.ui_zoom = ui::ui_zoom_for(
            self.config.width as f32 / scale_factor,
            self.config.height as f32 / scale_factor,
        );
        self.ui.set_zoom(self.ui_zoom);

        // Текстура кадра добывается до любых &mut self-вызовов: заимствование
        // `self.surface` не должно жить дольше `get_current_texture`.
        let Some(output) = self.acquire_frame() else {
            return PauseAction::None;
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        self.renderer.render_world(&mut encoder, &view, &self.game);

        let action = if paused {
            self.draw_pause_menu(&mut encoder, window, &view)
        } else if overlay == Overlay::TimeMenu {
            self.draw_time_menu(&mut encoder, window, &view)
        } else if overlay.is_open() {
            self.draw_container_ui(&mut encoder, window, &view, overlay)
        } else {
            self.draw_hud(&mut encoder, window, &view, touch, debug, fps)
        };

        self.finish_frame(encoder, output);

        action
    }

    /// Оверлей паузы: меню настроек плюс продолжение потока чанков.
    ///
    /// Мир продолжает генерироваться и обновляться на паузе, иначе при
    /// открытом меню подгрузка чанков останавливалась бы.
    fn draw_pause_menu(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        window: &Arc<Window>,
        view: &wgpu::TextureView,
    ) -> PauseAction {
        let pos = self.game.player.position;
        let loaded_chunks = self.game.world.chunks.len();
        let game_mode = self.game.game_mode;
        // Разделяем заимствования полей: `self.ui.render` должен видеть
        // только `self.ui`, `self.device` и `self.queue`.
        let pause_menu = &mut self.pause_menu;
        let settings = &mut self.game.settings;

        let mut action = PauseAction::None;
        self.ui.render(
            &self.device,
            &self.queue,
            encoder,
            window,
            view,
            self.config.width,
            self.config.height,
            true,
            |ctx, _icons| {
                action = pause_menu.draw(
                    ctx,
                    [pos.x, pos.y, pos.z],
                    loaded_chunks,
                    settings,
                    game_mode,
                );
            },
        );

        self.renderer
            .set_shadow_resolution(&self.device, self.game.settings.shadow_resolution);

        self.game.player.camera.fovy = self.game.settings.fov.to_radians();
        // Громкость из настроек применяется сразу (слайдер в паузе).
        self.game.audio.set_volume(self.game.settings.volume);
        self.game.world.update(
            &self.device,
            self.game.player.position,
            self.game.settings.render_distance,
        );
        self.renderer.sync_uniforms(&self.queue, &self.game);

        action
    }

    /// Оверлей открытого инвентаря, верстака, печи или сундука.
    fn draw_container_ui(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        window: &Arc<Window>,
        view: &wgpu::TextureView,
        overlay: Overlay,
    ) -> PauseAction {
        let is_crafting_table = overlay == Overlay::CraftingTable;
        let furnace_coord = overlay.furnace_coord();
        let chest_coord = overlay.chest_coord();

        // Двойной сундук показывается единым контейнером на 54 слота:
        // половины копируются в представление и возвращаются в мир ниже.
        // Считаем до заимствований `&mut self.game`: `open_chest_view`
        // читает целиком.
        let mut chest_data = chest_coord.and_then(|coord| self.game.open_chest_view(coord));
        let mut chest_ref = chest_data.as_mut().map(|chest| &mut chest.view);

        let hotbar = &mut self.game.hotbar;
        let game_mode = self.game.game_mode;
        let mut furnace_ref = furnace_coord.and_then(|coord| self.game.furnaces.get_mut(&coord));
        let mut portrait_info: Option<(egui::Rect, f32, f32)> = None;
        let mut tooltip_rect: Option<egui::Rect> = None;
        let mut close_requested = false;
        let crafts_before = hotbar.crafts_total;

        let mut action = PauseAction::None;
        self.ui.render(
            &self.device,
            &self.queue,
            encoder,
            window,
            view,
            self.config.width,
            self.config.height,
            true,
            |ctx, icons| {
                let result = crate::inventory_ui::draw_inventory(
                    ctx,
                    hotbar,
                    game_mode,
                    is_crafting_table,
                    furnace_ref.as_deref_mut(),
                    chest_ref.as_deref_mut(),
                    icons,
                );
                portrait_info = result.portrait;
                tooltip_rect = result.tooltip_rect;
                close_requested = result.close_clicked;
            },
        );
        let crafts_after = hotbar.crafts_total;

        // Возвращаем изменения слотов в половины сундука.
        if let Some(chest) = chest_data.take() {
            self.game.store_chest(chest);
        }

        if close_requested {
            action = PauseAction::CloseOverlay;
        }
        if crafts_after > crafts_before {
            self.game.audio.play(SoundEvent::Craft);
        }

        if let Some((rect, look_x, look_y)) = portrait_info {
            let ppp = window.scale_factor() as f32 * self.ui_zoom;
            let vx = (rect.min.x * ppp).max(0.0);
            let vy = (rect.min.y * ppp).max(0.0);
            let vw = (rect.width() * ppp)
                .min(self.config.width as f32 - vx)
                .max(0.0);
            let vh = (rect.height() * ppp)
                .min(self.config.height as f32 - vy)
                .max(0.0);

            let exclude = tooltip_rect.map(|r| {
                [
                    r.min.x * ppp,
                    r.min.y * ppp,
                    r.width() * ppp,
                    r.height() * ppp,
                ]
            });
            self.renderer.render_steve_preview(
                &self.queue,
                encoder,
                view,
                &self.game,
                crate::renderer::StevePreview {
                    viewport: [vx, vy, vw, vh],
                    look: [look_x, look_y],
                    exclude,
                },
            );
        }

        action
    }

    /// HUD: прицел, хотбар, здоровье, чат, отладка F3, экран смерти и
    /// сенсорные кнопки.
    #[allow(clippy::too_many_arguments)]
    fn draw_hud(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        window: &Arc<Window>,
        view: &wgpu::TextureView,
        touch: Option<&TouchController>,
        debug: bool,
        fps: u32,
    ) -> PauseAction {
        let gamemode_open = self.game.gamemode_menu_open;
        let game_mode = self.game.game_mode;
        let health = self.game.player.health;
        let hunger = self.game.player.hunger;
        let hurt_timer = self.game.player.hurt_timer;
        // Платформенный ввод (курсор) egui обрабатывает только на экране
        // смерти: в обычном режиме курсор захвачен и менять его нельзя.
        let is_dead = self.game.player.is_dead(game_mode);
        let hotbar = &self.game.hotbar;
        let chat = &self.game.chat;
        let debug_lines = if debug {
            self.game.debug_lines(fps)
        } else {
            Vec::new()
        };

        let mut action = PauseAction::None;
        self.ui.render(
            &self.device,
            &self.queue,
            encoder,
            window,
            view,
            self.config.width,
            self.config.height,
            is_dead,
            |ctx, icons| {
                if is_dead {
                    if crate::hud::draw_death_screen(ctx) {
                        action = PauseAction::Respawn;
                    }
                } else {
                    if gamemode_open {
                        crate::hud::draw_gamemode_switcher(
                            ctx, game_mode, hotbar, health, hunger, hurt_timer, icons,
                        );
                    } else {
                        crate::hud::draw_crosshair(
                            ctx, hotbar, game_mode, health, hunger, hurt_timer, icons,
                        );
                    }

                    if let Some(touch) = touch {
                        draw_touch_hud(ctx, touch, game_mode);
                    }

                    crate::hud::draw_chat(ctx, chat);
                    if !debug_lines.is_empty() {
                        crate::hud::draw_debug_overlay(ctx, &debug_lines);
                    }
                }
            },
        );

        action
    }
}
