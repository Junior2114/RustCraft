pub mod hud;
pub mod inventory_ui;
pub mod pause_menu;
pub mod ui_widgets;

use crate::block::BlockType;
use image::{imageops::FilterType, Rgba, RgbaImage};
use std::{collections::HashMap, sync::Arc};
use winit::{event::WindowEvent, window::Window};

pub struct BlockIcons {
    pub textures: HashMap<BlockType, egui::TextureHandle>,
}

impl BlockIcons {
    pub fn get(&self, block: BlockType) -> Option<egui::TextureId> {
        self.textures.get(&block).map(|t| t.id())
    }
}

fn load_tile(bytes: &[u8], crop_oak_log: bool, remove_white_bg: bool) -> RgbaImage {
    let mut img = image::load_from_memory(bytes).expect("Ошибка загрузки текстуры иконки");
    if crop_oak_log {
        let raw = img.to_rgba8();
        let (w, h) = raw.dimensions();
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (w, h, 0, 0);
        for (x, y, p) in raw.enumerate_pixels() {
            if p[0] < 180 && p[1] < 180 && p[2] < 180 {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
        if max_x > min_x + 4 && max_y > min_y + 4 {
            img = img.crop_imm(
                min_x + 2,
                min_y + 2,
                (max_x - min_x).saturating_sub(3),
                (max_y - min_y).saturating_sub(3),
            );
        }
    }
    let mut rgba = img.resize_exact(16, 16, FilterType::Nearest).to_rgba8();
    if remove_white_bg {
        for p in rgba.pixels_mut() {
            if p[0] > 215 && p[1] > 215 && p[2] > 215 {
                p[3] = 0;
            }
        }
    }
    rgba
}

fn extract_grass_faces(bytes: &[u8]) -> (RgbaImage, RgbaImage) {
    let img = image::load_from_memory(bytes).expect("Ошибка загрузки grass.jpg");
    let (w, h) = (img.width(), img.height());
    let top = img
        .crop_imm(w / 4, 0, w / 4, h / 3)
        .resize_exact(16, 16, FilterType::Nearest)
        .to_rgba8();
    let side = img
        .crop_imm(w / 4, h / 3, w / 4, h / 3)
        .resize_exact(16, 16, FilterType::Nearest)
        .to_rgba8();
    (top, side)
}

fn render_iso_cube(top: &RgbaImage, left: &RgbaImage, right: &RgbaImage) -> RgbaImage {
    let mut out = RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]));

    let shade = |p: &Rgba<u8>, factor: f32| -> Rgba<u8> {
        Rgba([
            ((p[0] as f32 * factor).min(255.0)) as u8,
            ((p[1] as f32 * factor).min(255.0)) as u8,
            ((p[2] as f32 * factor).min(255.0)) as u8,
            p[3],
        ])
    };

    for v in 0..16i32 {
        for u in 0..16i32 {
            // Верхняя грань (ромб)
            let tp = top.get_pixel(u as u32, v as u32);
            if tp[3] > 20 {
                let sx = 16 + (u - v);
                let sy = 1 + ((u + v) / 2);
                for dy in 0..=1 {
                    if sx >= 0 && sx < 32 && sy + dy >= 0 && sy + dy < 32 {
                        out.put_pixel(sx as u32, (sy + dy) as u32, shade(tp, 1.0));
                    }
                }
            }

            // Левая грань
            let lp = left.get_pixel(u as u32, v as u32);
            if lp[3] > 20 {
                let sx = 2 + u;
                let sy = 9 + (u / 2) + v;
                if sx >= 0 && sx < 32 && sy >= 0 && sy < 32 {
                    out.put_pixel(sx as u32, sy as u32, shade(lp, 0.82));
                }
            }

            // Правая грань
            let rp = right.get_pixel(u as u32, v as u32);
            if rp[3] > 20 {
                let sx = 16 + u;
                let sy = 16 - (u / 2) + v;
                if sx >= 0 && sx < 32 && sy >= 0 && sy < 32 {
                    out.put_pixel(sx as u32, sy as u32, shade(rp, 0.65));
                }
            }
        }
    }

    out
}

pub fn render_stick_icon() -> RgbaImage {
    let mut out = RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]));
    let outline = Rgba([40, 29, 12, 255]);
    let light = Rgba([137, 103, 39, 255]);
    let dark = Rgba([104, 78, 30, 255]);

    for i in 2..14i32 {
        let x = i;
        let y = 15 - i;
        let put2x2 = |img: &mut RgbaImage, px: i32, py: i32, col: Rgba<u8>| {
            if px >= 0 && px < 16 && py >= 0 && py < 16 {
                for dy in 0..2 {
                    for dx in 0..2 {
                        img.put_pixel((px * 2 + dx) as u32, (py * 2 + dy) as u32, col);
                    }
                }
            }
        };
        put2x2(&mut out, x, y, if i % 2 == 0 { light } else { dark });
        put2x2(&mut out, x - 1, y, outline);
        put2x2(&mut out, x + 1, y, outline);
        put2x2(&mut out, x, y - 1, outline);
        put2x2(&mut out, x, y + 1, outline);
    }
    out
}

pub fn load_tool_icon(bytes: &[u8]) -> RgbaImage {
    let img = image::load_from_memory(bytes).expect("Ошибка загрузки текстуры инструмента");
    let small = img.resize_exact(16, 16, FilterType::Nearest).to_rgba8();

    let is_light_bg = |x: u32, y: u32| -> bool {
        let p = *small.get_pixel(x, y);
        p[3] < 128 || (p[0] > 205 && p[1] > 205 && p[2] > 205)
    };

    // Помечаем только те светлые пиксели, которые связаны с краем картинки (внешний фон)
    let mut bg_mask = [[false; 16]; 16];
    let mut stack = Vec::with_capacity(64);

    for i in 0..16u32 {
        for (x, y) in [(i, 0), (i, 15), (0, i), (15, i)] {
            if is_light_bg(x, y) && !bg_mask[y as usize][x as usize] {
                bg_mask[y as usize][x as usize] = true;
                stack.push((x, y));
            }
        }
    }

    while let Some((x, y)) = stack.pop() {
        let neighbors = [
            (x.wrapping_sub(1), y),
            (x + 1, y),
            (x, y.wrapping_sub(1)),
            (x, y + 1),
        ];
        for (nx, ny) in neighbors {
            if nx < 16 && ny < 16 && !bg_mask[ny as usize][nx as usize] && is_light_bg(nx, ny) {
                bg_mask[ny as usize][nx as usize] = true;
                stack.push((nx, ny));
            }
        }
    }

    let mut out = RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]));
    for y in 0..16u32 {
        for x in 0..16u32 {
            let col = if bg_mask[y as usize][x as usize] {
                Rgba([0, 0, 0, 0])
            } else {
                *small.get_pixel(x, y)
            };
            for dy in 0..2 {
                for dx in 0..2 {
                    out.put_pixel(x * 2 + dx, y * 2 + dy, col);
                }
            }
        }
    }
    out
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

        let (grass_top, grass_side) =
            extract_grass_faces(include_bytes!("../../textures/grass.jpg"));
        let dirt = load_tile(include_bytes!("../../textures/dirt.webp"), false, false);
        let stone = load_tile(include_bytes!("../../textures/stone.png"), false, false);
        let cobblestone = load_tile(
            include_bytes!("../../textures/cobblestone.png"),
            false,
            false,
        );
        let oak_log_side = load_tile(include_bytes!("../../textures/oak_log.jpg"), true, false);
        let oak_log_top = load_tile(
            include_bytes!("../../textures/oak_log_top.jpeg"),
            false,
            false,
        );
        let leaves = load_tile(include_bytes!("../../textures/leaves.webp"), false, true);
        let compacted_dirt = load_tile(
            include_bytes!("../../textures/compacted_dirt.jpeg"),
            false,
            false,
        );
        let oak_planks = load_tile(
            include_bytes!("../../textures/oak_planks.png"),
            false,
            false,
        );
        let ct_top = load_tile(
            include_bytes!("../../textures/crafting_table_top.png"),
            false,
            false,
        );
        let ct_front = load_tile(
            include_bytes!("../../textures/crafting_table_front.png"),
            false,
            false,
        );
        let ct_side = load_tile(
            include_bytes!("../../textures/crafting_table_side.png"),
            false,
            false,
        );

        let coal_ore = load_tile(include_bytes!("../../textures/coal_ore.png"), false, false);
        let iron_ore = load_tile(include_bytes!("../../textures/iron_ore.png"), false, false);

        let raw_icons: [(BlockType, RgbaImage); 20] = [
            (
                BlockType::Grass,
                render_iso_cube(&grass_top, &grass_side, &grass_side),
            ),
            (BlockType::Dirt, render_iso_cube(&dirt, &dirt, &dirt)),
            (BlockType::Stone, render_iso_cube(&stone, &stone, &stone)),
            (
                BlockType::Cobblestone,
                render_iso_cube(&cobblestone, &cobblestone, &cobblestone),
            ),
            (
                BlockType::OakLog,
                render_iso_cube(&oak_log_top, &oak_log_side, &oak_log_side),
            ),
            (BlockType::Leaves, render_iso_cube(&leaves, &leaves, &leaves)),
            (
                BlockType::CompactedDirt,
                render_iso_cube(&compacted_dirt, &compacted_dirt, &compacted_dirt),
            ),
            (
                BlockType::OakPlanks,
                render_iso_cube(&oak_planks, &oak_planks, &oak_planks),
            ),
            (
                BlockType::CraftingTable,
                render_iso_cube(&ct_top, &ct_front, &ct_side),
            ),
            (BlockType::Stick, render_stick_icon()),
            (
                BlockType::WoodenShovel,
                load_tool_icon(include_bytes!("../../textures/wooden_shovel.png")),
            ),
            (
                BlockType::WoodenPickaxe,
                load_tool_icon(include_bytes!("../../textures/wooden_pickaxe.png")),
            ),
            (
                BlockType::WoodenAxe,
                load_tool_icon(include_bytes!("../../textures/wooden_axe.png")),
            ),
            (
                BlockType::CoalOre,
                render_iso_cube(&coal_ore, &coal_ore, &coal_ore),
            ),
            (
                BlockType::IronOre,
                render_iso_cube(&iron_ore, &iron_ore, &iron_ore),
            ),
            (
                BlockType::Coal,
                load_tool_icon(include_bytes!("../../textures/coal.png")),
            ),
            (
                BlockType::RawIron,
                load_tool_icon(include_bytes!("../../textures/raw_iron.png")),
            ),
            (
            BlockType::StoneShovel,
            load_tool_icon(include_bytes!("../../textures/stone_shovel.png")),
            ),
            (
                BlockType::StonePickaxe,
                load_tool_icon(include_bytes!("../../textures/stone_pickaxe.png")),
            ),
            (
                BlockType::StoneAxe,
                load_tool_icon(include_bytes!("../../textures/stone_axe.png")),
            ),
        ];

        let mut textures = HashMap::new();
        for (block, rgba) in raw_icons {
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
        let full_output = self.ctx.run_ui(raw_input, |ui| build_ui(ui, block_icons));

        if handle_platform {
            self.state
                .handle_platform_output(window, full_output.platform_output);
        }

        let tris = self
            .ctx
            .tessellate(full_output.shapes, full_output.pixels_per_point);

        for (id, deltas) in &full_output.textures_delta.set {
            for image_delta in deltas {
                self.renderer
                    .update_texture(device, queue, *id, image_delta);
            }
        }

        let screen_descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [screen_width.max(1), screen_height.max(1)],
            pixels_per_point: window.scale_factor() as f32,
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
    }
}