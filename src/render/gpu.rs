use crate::{
    audio::SoundEvent,
    game::GameState,
    gameplay::game::interaction::InteractResult,
    pause_menu::{PauseAction, PauseMenu},
    renderer::Renderer,
    touch_controls::{draw_touch_hud, TouchController},
    ui::{self, UiContext},
};
use std::sync::Arc;
use winit::window::Window;

/// Какие оверлеи открыты в текущем кадре. Сгруппированы в структуру, чтобы
/// сигнатура `GpuState::render` не разрасталась с новыми экранами.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameOverlays {
    pub paused: bool,
    pub inventory_open: bool,
    pub crafting_table_open: bool,
    pub open_furnace: Option<[i32; 3]>,
    pub open_chest: Option<[i32; 3]>,
}

pub struct GpuState {
    instance: wgpu::Instance,
    surface: Option<wgpu::Surface<'static>>,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: winit::dpi::PhysicalSize<u32>,
    ui_zoom: f32,

    renderer: Renderer,
    pub game: GameState,
    ui: UiContext,
    pause_menu: PauseMenu,
}

impl GpuState {
    fn pick_present_mode(caps: &wgpu::SurfaceCapabilities, vsync: bool) -> wgpu::PresentMode {
        if vsync {
            if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) {
                wgpu::PresentMode::Mailbox
            } else {
                wgpu::PresentMode::Fifo
            }
        } else if caps.present_modes.contains(&wgpu::PresentMode::Immediate) {
            wgpu::PresentMode::Immediate
        } else if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) {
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

        let present_mode = Self::pick_present_mode(&surface_caps, game.settings.vsync);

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

        let scale = window.scale_factor() as f32;
        let ui_zoom = ui::ui_zoom_for(width as f32 / scale, height as f32 / scale);
        ui.set_zoom(ui_zoom);

        Self {
            instance,
            surface: Some(surface),
            adapter,
            device,
            queue,
            config,
            size,
            ui_zoom,
            renderer,
            game,
            ui,
            pause_menu,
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
        self.game.set_mining(&self.device, mining);
    }

    pub fn place_block(&mut self) -> InteractResult {
        self.game.place_block(&self.device)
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

    pub fn render(
        &mut self,
        window: &Arc<Window>,
        overlays: FrameOverlays,
        touch: Option<&TouchController>,
    ) -> PauseAction {
        let FrameOverlays {
            paused: is_paused,
            inventory_open: is_inventory_open,
            crafting_table_open: is_crafting_table,
            open_furnace,
            open_chest,
        } = overlays;
        let Some(surface) = &self.surface else {
            return PauseAction::None;
        };

        let scale_factor = window.scale_factor() as f32;
        self.ui_zoom = ui::ui_zoom_for(
            self.config.width as f32 / scale_factor,
            self.config.height as f32 / scale_factor,
        );
        self.ui.set_zoom(self.ui_zoom);

        let output = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                surface.configure(&self.device, &self.config);
                return PauseAction::None;
            }
            _ => return PauseAction::None,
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

        let mut action = PauseAction::None;
        if is_paused {
            let pos = self.game.player.position;
            let loaded_chunks = self.game.world.chunks.len();
            let pause_menu = &mut self.pause_menu;
            let settings = &mut self.game.settings;
            let game_mode = self.game.game_mode;

            self.ui.render(
                &self.device,
                &self.queue,
                &mut encoder,
                window,
                &view,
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

            if let Some(surface) = &self.surface {
                let target_present = Self::pick_present_mode(
                    &surface.get_capabilities(&self.adapter),
                    self.game.settings.vsync,
                );
                if self.config.present_mode != target_present {
                    self.config.present_mode = target_present;
                    surface.configure(&self.device, &self.config);
                }
            }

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
        } else if is_inventory_open
            || is_crafting_table
            || open_furnace.is_some()
            || open_chest.is_some()
        {
            let hotbar = &mut self.game.hotbar;
            let game_mode = self.game.game_mode;
            let mut furnace_ref = open_furnace.and_then(|coord| self.game.furnaces.get_mut(&coord));

            // Открытый сундук: если рядом стоит вторая половина, показываем
            // единый контейнер на 54 слота. Слоты копируются сюда, а после
            // отрисовки записываются обратно в половины.
            let mut chest_data: Option<(crate::chest::ChestView, [i32; 3], Option<[i32; 3]>)> =
                open_chest.and_then(|coord| {
                    let block = self.game.world.get_block(coord[0], coord[1], coord[2]);
                    if !block.is_chest() {
                        return None;
                    }
                    let own = self.game.chests.get(&coord).cloned().unwrap_or_default();
                    match self.game.world.chest_pair(coord, block) {
                        Some(pair) if pair.self_is_left => {
                            let primary = self
                                .game
                                .chests
                                .get(&pair.partner)
                                .cloned()
                                .unwrap_or_default();
                            Some((
                                crate::chest::ChestView::double(&primary, &own),
                                pair.partner,
                                Some(coord),
                            ))
                        }
                        Some(pair) => {
                            let secondary = self
                                .game
                                .chests
                                .get(&pair.partner)
                                .cloned()
                                .unwrap_or_default();
                            Some((
                                crate::chest::ChestView::double(&own, &secondary),
                                coord,
                                Some(pair.partner),
                            ))
                        }
                        None => Some((crate::chest::ChestView::single(&own), coord, None)),
                    }
                });
            let mut chest_ref = chest_data.as_mut().map(|data| &mut data.0);
            let mut portrait_info: Option<(egui::Rect, f32, f32)> = None;
            let mut close_requested = false;
            // Счётчик крафтов до отрисовки — для звука успешного крафта ниже.
            let crafts_before = hotbar.crafts_total;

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
                    close_requested = result.close_clicked;
                },
            );

            // Сохраняем изменения слотов обратно в половины сундука.
            if let Some((view, primary, secondary)) = chest_data.take() {
                let mut primary_state = crate::chest::ChestState::default();
                if let Some(second) = secondary {
                    let mut secondary_state = crate::chest::ChestState::default();
                    view.write_double(&mut primary_state, &mut secondary_state);
                    // Если половина уже разрушена, её состояние не восстанавливаем.
                    if self
                        .game
                        .world
                        .get_block(primary[0], primary[1], primary[2])
                        .is_chest()
                    {
                        self.game.chests.insert(primary, primary_state);
                    }
                    if self
                        .game
                        .world
                        .get_block(second[0], second[1], second[2])
                        .is_chest()
                    {
                        self.game.chests.insert(second, secondary_state);
                    }
                } else {
                    view.write_single(&mut primary_state);
                    if self
                        .game
                        .world
                        .get_block(primary[0], primary[1], primary[2])
                        .is_chest()
                    {
                        self.game.chests.insert(primary, primary_state);
                    }
                }
            }

            if close_requested {
                action = PauseAction::CloseOverlay;
            }

            if hotbar.crafts_total > crafts_before {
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

                self.renderer.render_steve_preview(
                    &self.queue,
                    &mut encoder,
                    &view,
                    &self.game,
                    crate::renderer::StevePreview {
                        viewport: [vx, vy, vw, vh],
                        look: [look_x, look_y],
                    },
                );
            }
        } else {
            let gamemode_open = self.game.gamemode_menu_open;
            let game_mode = self.game.game_mode;
            let health = self.game.player.health;
            let hunger = self.game.player.hunger;
            let hurt_timer = self.game.player.hurt_timer;
            let is_dead = self.game.player.is_dead(game_mode);
            let hotbar = &self.game.hotbar;
            self.ui.render(
                &self.device,
                &self.queue,
                &mut encoder,
                window,
                &view,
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
                    }
                },
            );
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);

        action
    }
}
