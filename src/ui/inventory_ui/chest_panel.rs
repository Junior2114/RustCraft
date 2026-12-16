use super::{panels::InputSnapshot, slots::draw_inventory_slot};
use crate::{
    chest::ChestView,
    items::{Inventory, ItemStack},
    ui::BlockIcons,
};

/// Панель сундука: 3 ряда по 9 слотов (у большого — 6 рядов), ниже — инвентарь.
/// Возвращает Y, с которого начинается сетка инвентаря игрока.
#[allow(clippy::too_many_arguments)] // параметры отрисовки egui
pub(super) fn draw_chest_panel(
    ui: &mut egui::Ui,
    inventory: &mut Inventory,
    chest: &mut ChestView,
    icons: &BlockIcons,
    input: &InputSnapshot,
    left_pad: f32,
    top_pad: f32,
    slot_size: f32,
    hovered_stack: &mut Option<ItemStack>,
) -> f32 {
    ui.painter().text(
        egui::pos2(left_pad, top_pad + 2.0),
        egui::Align2::LEFT_TOP,
        "Сундук",
        egui::FontId::proportional(18.0),
        egui::Color32::from_rgb(64, 64, 64),
    );

    let grid_top = top_pad + 28.0;
    for row in 0..chest.rows {
        for col in 0..9 {
            let idx = row * 9 + col;
            let s_min = egui::pos2(
                left_pad + col as f32 * slot_size,
                grid_top + row as f32 * slot_size,
            );
            let s_rect = egui::Rect::from_min_size(s_min, egui::vec2(slot_size, slot_size));
            let stack = chest.slots[idx];
            let hov = draw_inventory_slot(ui, s_rect, stack, false, icons, input.pointer_pos);
            if hov {
                *hovered_stack = stack;
                if input.primary_pressed || input.secondary_pressed {
                    chest.handle_slot_click(
                        idx,
                        input.secondary_pressed,
                        input.shift_held,
                        inventory,
                    );
                }
            }
        }
    }

    grid_top + slot_size * chest.rows as f32 + 34.0
}
