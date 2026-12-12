pub mod hud;
pub mod inventory_ui;
pub mod pause_menu;
pub mod touch_controls;
pub mod ui_widgets;

use crate::{assets::Assets, block::BlockType};
use std::{collections::HashMap, sync::Arc};
use winit::{event::WindowEvent, window::Window};

/// Подбирает масштаб интерфейса под размер окна.
///
/// Возвращает коэффициент < 1.0, если экран маленький (телефон в ландшафте),
/// чтобы инвентарь, меню и сенсорные кнопки помещались целиком.
pub fn ui_zoom_for(logical_width: f32, logical_height: f32) -> f32 {
    let by_width = logical_width / 900.0;
    let by_height = logical_height / 520.0;
    by_width.min(by_height).min(1.0).clamp(0.45, 1.0)
}

/// Кнопка закрытия текущего экрана (инвентарь, верстак, печь).
/// Возвращает true, если игрок на неё нажал.
pub fn draw_overlay_close_button(ctx: &egui::Context) -> bool {
    let mut clicked = false;

    egui::Area::new(egui::Id::unique("overlay_close_button"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-14.0, 14.0))
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::click());
            let fill = if response.is_pointer_button_down_on() {
                egui::Color32::from_rgb(170, 55, 55)
            } else if response.hovered() {
                egui::Color32::from_rgb(140, 45, 45)
            } else {
                egui::Color32::from_rgba_unmultiplied(28, 28, 34, 215)
            };

            ui.painter().rect_filled(rect, 4.0, fill);
            ui.painter().rect_stroke(
                rect,
                4.0,
                egui::Stroke::new(2.0, egui::Color32::from_gray(225)),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "X",
                egui::FontId::proportional(22.0),
                egui::Color32::WHITE,
            );

            clicked = response.clicked();
        });

    clicked
}

pub struct BlockIcons {
    pub textures: HashMap<BlockType, egui::TextureHandle>,
}

impl BlockIcons {
    pub fn get(&self, block: BlockType) -> Option<egui::TextureId> {
        self.textures.get(&block).map(|t| t.id())
    }
}

pub struct UiContext {
    ctx: egui::Context,
    state: egui_winit::State,
    renderer: egui_wgpu::Renderer,
    pub block_icons: BlockIcons,
}

impl UiContext {
    pub fn new(
        device: &wgpu::Device,
        surface_format: wgpu::TextureFormat,
        window: &Window,
        assets: &Assets,
    ) -> Self {
        let ctx = egui::Context::default();

        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "custom_cyrillic".to_owned(),
            Arc::new(egui::FontData::from_static(include_bytes!(
                "../../textures/font.ttf"
            ))),
        );
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "custom_cyrillic".to_owned());
        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .insert(0, "custom_cyrillic".to_owned());
        ctx.set_fonts(fonts);

        let mut textures = HashMap::new();
        for block in BlockType::ALL {
            let rgba = assets.icon(block.icon_texture());
            let color_image = egui::ColorImage::from_rgba_unmultiplied([32, 32], rgba.as_raw());
            let handle = ctx.load_texture(
                format!("block_icon_{:?}", block),
                color_image,
                egui::TextureOptions::NEAREST,
            );
            textures.insert(block, handle);
        }

        let viewport_id = ctx.viewport_id();
        let state = egui_winit::State::new(
            ctx.clone(),
            viewport_id,
            window,
            Some(window.scale_factor() as f32),
            None,
            None,
        );

        let renderer = egui_wgpu::Renderer::new(
            device,
            surface_format,
            egui_wgpu::RendererOptions {
                msaa_samples: 1,
                depth_stencil_format: None,
                dithering: false,
                predictable_texture_filtering: false,
            },
        );

        Self {
            ctx,
            state,
            renderer,
            block_icons: BlockIcons { textures },
        }
    }

    pub fn handle_event(&mut self, window: &Window, event: &WindowEvent) -> bool {
        self.state.on_window_event(window, event).consumed
    }

    /// Масштаб всего интерфейса. Значение < 1.0 уменьшает его на маленьких экранах.
    pub fn set_zoom(&self, zoom: f32) {
        self.ctx.set_zoom_factor(zoom.clamp(0.45, 1.0));
    }

    pub fn render<F>(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        window: &Arc<Window>,
        target_view: &wgpu::TextureView,
        screen_width: u32,
        screen_height: u32,
        handle_platform: bool,
        mut build_ui: F,
    ) where
        F: FnMut(&mut egui::Ui, &BlockIcons),
    {
        let block_icons = &self.block_icons;
        let raw_input = self.state.take_egui_input(window);
        let mut full_output = self.ctx.run_ui(raw_input, |ui| build_ui(ui, block_icons));

        if handle_platform {
            self.state
                .handle_platform_output(window, full_output.platform_output);
        }

        // pixels_per_point учитывает и системный DPI, и наш zoom-фактор
        let pixels_per_point = full_output.pixels_per_point;
        let tris = self.ctx.tessellate(full_output.shapes, pixels_per_point);

        for (id, deltas) in &full_output.textures_delta.set {
            for image_delta in deltas {
                self.renderer
                    .update_texture(device, queue, *id, image_delta);
            }
        }

        let screen_descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [screen_width.max(1), screen_height.max(1)],
            pixels_per_point,
        };

        self.renderer
            .update_buffers(device, queue, encoder, &tris, &screen_descriptor);

        {
            let render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Egui UI Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            let mut render_pass = render_pass.forget_lifetime();
            self.renderer
                .render(&mut render_pass, &tris, &screen_descriptor);
        }

        for id in &full_output.textures_delta.free {
            self.renderer.free_texture(id);
        }

        // Все текстуры применены — иначе в debug-сборке сработает assert при Drop.
        full_output.textures_delta.clear();
    }
}