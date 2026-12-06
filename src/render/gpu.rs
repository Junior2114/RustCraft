use crate::{
    game::GameState,
    pause_menu::{PauseAction, PauseMenu},
    renderer::Renderer,
    ui::UiContext,
};
use std::sync::Arc;
use winit::window::Window;

pub struct GpuState {
    surface: wgpu::Surface<'static>,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: winit::dpi::PhysicalSize<u32>,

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

    pub async fn new(window: Arc<Window>) -> Self {
        let size = window.inner_size();

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            flags: wgpu::InstanceFlags::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        });

        let surface = instance.create_surface(window.clone()).unwrap();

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
        let game = GameState::new(&device, assets.clone(), width, height);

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

        Self {
            surface,
            adapter,
            device,
            queue,
            config,
            size,
            renderer,
            game,
            ui,
            pause_menu,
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

    pub fn place_block(&mut self) -> bool {
        self.game.place_block(&self.device)
    }

    pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
            self.renderer
                .resize(&self.device, self.config.width, self.config.height);
            self.game.player.camera.resize(new_size.width, new_size.height);
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.game.update(&self.device, &self.queue, dt);
        self.renderer.sync_uniforms(&self.queue, &self.game);
    }

    pub fn render(
        &mut self,
        window: &Arc<Window>,
        is_paused: bool,
        is_inventory_open: bool,
        is_crafting_table: bool,
    ) -> PauseAction {
        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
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
                    action = pause_menu.draw(ctx, [pos.x, pos.y, pos.z], loaded_chunks, settings);
                },
            );

            let target_present = Self::pick_present_mode(
                &self.surface.get_capabilities(&self.adapter),
                self.game.settings.vsync,
            );
            if self.config.present_mode != target_present {
                self.config.present_mode = target_present;
                self.surface.configure(&self.device, &self.config);
            }

            self.renderer
                .set_shadow_resolution(&self.device, self.game.settings.shadow_resolution);

            self.game.player.camera.fovy = self.game.settings.fov.to_radians();
            self.game.world.update(
                &self.device,
                self.game.player.position,
                self.game.settings.render_distance,
            );
            self.renderer.sync_uniforms(&self.queue, &self.game);
        } else if is_inventory_open || is_crafting_table {
            let hotbar = &mut self.game.hotbar;
            let game_mode = self.game.game_mode;
            let mut portrait_info: Option<(egui::Rect, f32, f32)> = None;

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
                    portrait_info = crate::inventory_ui::draw_inventory(
                        ctx,
                        hotbar,
                        game_mode,
                        is_crafting_table,
                        icons,
                    );
                },
            );

            if let Some((rect, look_x, look_y)) = portrait_info {
                let ppp = window.scale_factor() as f32;
                let vx = (rect.min.x * ppp).max(0.0);
                let vy = (rect.min.y * ppp).max(0.0);
                let vw = (rect.width() * ppp).min(self.config.width as f32 - vx).max(0.0);
                let vh = (rect.height() * ppp).min(self.config.height as f32 - vy).max(0.0);

                self.renderer.render_steve_preview(
                    &self.queue,
                    &mut encoder,
                    &view,
                    &self.game,
                    [vx, vy, vw, vh],
                    look_x,
                    look_y,
                );
            }
        } else {
            let gamemode_open = self.game.gamemode_menu_open;
            let game_mode = self.game.game_mode;
            let hotbar = &self.game.hotbar;
            self.ui.render(
                &self.device,
                &self.queue,
                &mut encoder,
                window,
                &view,
                self.config.width,
                self.config.height,
                false,

                |ctx, icons| {
                    if gamemode_open {
                        crate::hud::draw_gamemode_switcher(ctx, game_mode, hotbar, icons);
                    } else {
                        crate::hud::draw_crosshair(ctx, hotbar, game_mode, icons);
                    }
                },
            );
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);

        action
    }
}