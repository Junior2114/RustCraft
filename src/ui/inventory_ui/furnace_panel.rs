use super::{panels::InputSnapshot, slots::draw_inventory_slot};
use crate::{
    furnace::{FurnaceState, SMELT_DURATION},
    items::{Inventory, ItemStack},
    ui::BlockIcons,
};

/// Классический пиксельный спрайт огня печи из Minecraft (14x14):
/// '.' = пусто, 'R' = красный край, 'O' = оранжевое пламя, 'Y' = ярко-жёлтое ядро
const FLAME_SPRITE_14X14: [&str; 14] = [
    "....R.....R...",
    "...RR....RR...",
    "..ROR...ROR...",
    "..ROR..ROOR...",
    ".ROOR..ROOR.R.",
    ".ROOORROOORRR.",
    "ROOOYOOOOOORR.",
    "ROOYYYOOOYOOR.",
    "ROOYYYYOYYOOR.",
    "ROYYYYYYYYOOR.",
    "ROYYYYYYYYOOR.",
    ".ROYYYYYYOOR..",
    "..ROOOOOOOR...",
    "...RRRRRRR....",
];

/// Классическая пиксельная стрелка прогресса плавки из Minecraft (22x15):
/// '.' = прозрачно, '#' = тело стрелки
const ARROW_SPRITE_22X15: [&str; 15] = [
    "..............#.......",
    "..............##......",
    "..............###.....",
    "..............####....",
    "..............#####...",
    "####################..",
    "#####################.",
    "######################.",
    "#####################.",
    "####################..",
    "..............#####...",
    "..............####....",
    "..............###.....",
    "..............##......",
    "..............#.......",
];

fn draw_flame_indicator(painter: &egui::Painter, center: egui::Pos2, ratio: f32) {
    let px_size = 2.4;
    let total_w = 14.0 * px_size;
    let total_h = 14.0 * px_size;
    let origin = egui::pos2(center.x - total_w * 0.5, center.y - total_h * 0.5);

    // В оригинальном Minecraft огонь сгорает сверху вниз по строкам пикселей
    let lit_rows = (ratio.clamp(0.0, 1.0) * 14.0).ceil() as usize;
    let first_lit_row = 14usize.saturating_sub(lit_rows);

    let unlit_color = egui::Color32::from_rgb(139, 139, 139);
    let red_tip = egui::Color32::from_rgb(218, 52, 18);
    let orange_body = egui::Color32::from_rgb(252, 148, 28);
    let yellow_core = egui::Color32::from_rgb(255, 240, 95);

    for (row, line) in FLAME_SPRITE_14X14.iter().enumerate() {
        for (col, ch) in line.bytes().enumerate() {
            if ch == b'.' {
                continue;
            }
            let p_min = egui::pos2(
                origin.x + col as f32 * px_size,
                origin.y + row as f32 * px_size,
            );
            let p_rect = egui::Rect::from_min_size(p_min, egui::vec2(px_size, px_size));

            let color = if row >= first_lit_row && lit_rows > 0 {
                match ch {
                    b'R' => red_tip,
                    b'O' => orange_body,
                    _ => yellow_core,
                }
            } else {
                unlit_color
            };
            painter.rect_filled(p_rect, 0.0, color);
        }
    }
}

fn draw_progress_arrow(painter: &egui::Painter, left_center: egui::Pos2, ratio: f32) {
    let px_size = 2.4;
    let total_h = 15.0 * px_size;
    let origin = egui::pos2(left_center.x, left_center.y - total_h * 0.5);

    let filled_cols = (ratio.clamp(0.0, 1.0) * 22.0).round() as usize;
    let bg_color = egui::Color32::from_rgb(139, 139, 139);

    for (row, line) in ARROW_SPRITE_22X15.iter().enumerate() {
        for (col, ch) in line.bytes().enumerate() {
            if ch == b'.' {
                continue;
            }
            let p_min = egui::pos2(
                origin.x + col as f32 * px_size,
                origin.y + row as f32 * px_size,
            );
            let p_rect = egui::Rect::from_min_size(p_min, egui::vec2(px_size, px_size));
            let color = if col < filled_cols {
                egui::Color32::WHITE
            } else {
                bg_color
            };
            painter.rect_filled(p_rect, 0.0, color);
        }
    }
}

#[allow(clippy::too_many_arguments)] // параметры отрисовки egui
pub(super) fn draw_furnace_panel(
    ui: &mut egui::Ui,
    inventory: &mut Inventory,
    furnace: &mut FurnaceState,
    icons: &BlockIcons,
    input: &InputSnapshot,
    left_pad: f32,
    top_pad: f32,
    slot_size: f32,
    hovered_stack: &mut Option<ItemStack>,
) -> f32 {
    let col_x = left_pad + slot_size * 2.15;
    let top_y = top_pad + 24.0;

    ui.painter().text(
        egui::pos2(left_pad, top_pad + 2.0),
        egui::Align2::LEFT_TOP,
        "Печь",
        egui::FontId::proportional(18.0),
        egui::Color32::from_rgb(64, 64, 64),
    );

    // 0. Верхний слот — Сырьё
    let input_rect =
        egui::Rect::from_min_size(egui::pos2(col_x, top_y), egui::vec2(slot_size, slot_size));
    let inp_hov = draw_inventory_slot(
        ui,
        input_rect,
        furnace.input,
        false,
        icons,
        input.pointer_pos,
    );
    if inp_hov {
        *hovered_stack = furnace.input;
        if input.primary_pressed || input.secondary_pressed {
            furnace.handle_slot_click(0, input.secondary_pressed, input.shift_held, inventory);
        }
    }

    // Пиксельный индикатор пламени между слотами сырья и топлива
    let flame_center = egui::pos2(col_x + slot_size * 0.5, top_y + slot_size + 20.0);
    let burn_ratio = if furnace.max_burn_time > 0.0 {
        furnace.burn_time / furnace.max_burn_time
    } else {
        0.0
    };
    draw_flame_indicator(ui.painter(), flame_center, burn_ratio);

    // 1. Нижний слот — Топливо
    let fuel_rect = egui::Rect::from_min_size(
        egui::pos2(col_x, top_y + slot_size + 40.0),
        egui::vec2(slot_size, slot_size),
    );
    let fuel_hov =
        draw_inventory_slot(ui, fuel_rect, furnace.fuel, false, icons, input.pointer_pos);
    if fuel_hov {
        *hovered_stack = furnace.fuel;
        if input.primary_pressed || input.secondary_pressed {
            furnace.handle_slot_click(1, input.secondary_pressed, input.shift_held, inventory);
        }
    }

    // Пиксельная стрелка прогресса плавки
    let arrow_pos = egui::pos2(col_x + slot_size + 18.0, flame_center.y);
    draw_progress_arrow(ui.painter(), arrow_pos, furnace.cook_time / SMELT_DURATION);

    // 2. Правый слот — Готовый результат
    let out_rect = egui::Rect::from_min_size(
        egui::pos2(arrow_pos.x + 68.0, flame_center.y - slot_size * 0.5),
        egui::vec2(slot_size, slot_size),
    );
    let out_hov = draw_inventory_slot(
        ui,
        out_rect,
        furnace.output,
        false,
        icons,
        input.pointer_pos,
    );
    if out_hov {
        *hovered_stack = furnace.output;
        if input.primary_pressed || input.secondary_pressed {
            furnace.handle_slot_click(2, input.secondary_pressed, input.shift_held, inventory);
        }
    }

    fuel_rect.bottom() + 26.0
}
