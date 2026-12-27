mod chest_panel;
mod furnace_panel;
mod panels;
mod slots;

use crate::{
    chest::ChestView,
    furnace::FurnaceState,
    items::{Inventory, ItemStack, SlotTarget},
    player::GameMode,
    ui::BlockIcons,
};
use chest_panel::draw_chest_panel;
use furnace_panel::draw_furnace_panel;
use panels::{
    draw_crafting_table_panel, draw_creative_menu, draw_survival_top_panel, InputSnapshot,
};
use slots::{draw_cursor_item, draw_inventory_slot};

/// Что вернул экран инвентаря/контейнера за текущий кадр.
pub struct InventoryUiResult {
    /// Прямоугольник 3D-портрета Стива и направление его взгляда.
    pub portrait: Option<(egui::Rect, f32, f32)>,
    /// Игрок нажал кнопку «X».
    pub close_clicked: bool,
    /// Прямоугольник всплывающей подсказки с названием предмета:
    /// 3D-портрет Стива не должен рисоваться поверх неё.
    pub tooltip_rect: Option<egui::Rect>,
}

pub fn draw_inventory(
    ui: &mut egui::Ui,
    inventory: &mut Inventory,
    mode: GameMode,
    is_crafting_table: bool,
    mut open_furnace: Option<&mut FurnaceState>,
    mut open_chest: Option<&mut ChestView>,
    icons: &BlockIcons,
) -> InventoryUiResult {
    let screen_rect = ui.ctx().content_rect();
    let input = InputSnapshot {
        shift_held: ui.input(|i| i.modifiers.shift),
        pointer_pos: ui.input(|i| i.pointer.interact_pos().or_else(|| i.pointer.hover_pos())),
        primary_pressed: ui.input(|i| i.pointer.primary_pressed()),
        secondary_pressed: ui.input(|i| i.pointer.secondary_pressed()),
    };
    let primary_down = ui.input(|i| i.pointer.primary_down());

    if !primary_down {
        inventory.end_drag_distribute();
    }

    let mut handle_slot = |inv: &mut Inventory, target: SlotTarget, hovered: bool| {
        if !hovered {
            return;
        }
        if input.secondary_pressed {
            match target {
                SlotTarget::Inv(idx) => inv.handle_right_click(idx),
                SlotTarget::Craft(idx) => inv.handle_craft_slot_click(idx, true),
                SlotTarget::Armor(idx) => inv.handle_armor_slot_click(idx, false),
                SlotTarget::Lantern => inv.handle_lantern_slot_click(false),
            }
            return;
        }
        if input.primary_pressed {
            if let SlotTarget::Armor(idx) = target {
                inv.handle_armor_slot_click(idx, input.shift_held);
                return;
            }
            if let SlotTarget::Lantern = target {
                inv.handle_lantern_slot_click(input.shift_held);
                return;
            }
            if input.shift_held || inv.cursor_item.is_none() {
                match target {
                    SlotTarget::Inv(idx) => inv.handle_left_click(idx, input.shift_held),
                    SlotTarget::Craft(idx) => inv.handle_craft_slot_click(idx, false),
                    SlotTarget::Armor(idx) => inv.handle_armor_slot_click(idx, input.shift_held),
                    SlotTarget::Lantern => inv.handle_lantern_slot_click(input.shift_held),
                }
                return;
            }
            if let Some(c) = inv.cursor_item {
                let existing = match target {
                    SlotTarget::Inv(i) => inv.slots[i],
                    SlotTarget::Craft(i) => inv.craft_grid[i],
                    SlotTarget::Armor(i) => inv.armor_slots[i],
                    SlotTarget::Lantern => inv.lantern_slot,
                };
                if existing
                    .map(|s| s.block == c.block && s.count < c.block.max_stack_size())
                    .unwrap_or(true)
                {
                    inv.update_drag_distribute(target);
                } else {
                    match target {
                        SlotTarget::Inv(idx) => inv.handle_left_click(idx, false),
                        SlotTarget::Craft(idx) => inv.handle_craft_slot_click(idx, false),
                        SlotTarget::Armor(idx) => inv.handle_armor_slot_click(idx, false),
                        SlotTarget::Lantern => inv.handle_lantern_slot_click(false),
                    }
                }
            }
        } else if primary_down && inv.drag_distribute.is_some() {
            inv.update_drag_distribute(target);
        }
    };

    egui::Area::new(egui::Id::unique("inventory_backdrop"))
        .fixed_pos(screen_rect.min)
        .default_size(screen_rect.size())
        .order(egui::Order::Background)
        .show(ui.ctx(), |ui| {
            ui.painter()
                .rect_filled(screen_rect, 0.0, egui::Color32::from_black_alpha(150));
        });

    let mut hovered_stack: Option<ItemStack> = None;
    let mut portrait_out: Option<(egui::Rect, f32, f32)> = None;
    let mut close_clicked = false;
    let mut tooltip_rect_out: Option<egui::Rect> = None;
    let is_creative_menu = mode == GameMode::Creative
        && !is_crafting_table
        && open_furnace.is_none()
        && open_chest.is_none();

    egui::Area::new(egui::Id::unique("mc_inventory_window"))
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .order(egui::Order::Middle)
        .show(ui.ctx(), |ui| {
            let slot_size = 52.0;
            let pad = 18.0;
            let (win_w, win_h) = if is_creative_menu {
                // Справа от сетки — колонка слотов брони, затем портрет Стива.
                (
                    slot_size * 9.0 + pad * 2.0 + 8.0 + slot_size + 10.0 + 136.0 + 8.0,
                    428.0,
                )
            } else if open_furnace.is_some() {
                (slot_size * 9.0 + pad * 2.0, 526.0)
            } else if let Some(chest) = open_chest.as_ref() {
                // Каждый дополнительный ряд сундука (большой сундук) добавляет
                // высоту, чтобы панель не наезжала на инвентарь игрока.
                let extra_rows = chest.rows.saturating_sub(3) as f32;
                (slot_size * 9.0 + pad * 2.0, 486.0 + extra_rows * slot_size)
            } else {
                (slot_size * 9.0 + pad * 2.0, 540.0)
            };

            let (win_rect, _) =
                ui.allocate_exact_size(egui::vec2(win_w, win_h), egui::Sense::click_and_drag());

            let painter = ui.painter();
            painter.rect_filled(win_rect, 4.0, egui::Color32::from_rgb(198, 198, 198));
            painter.rect_stroke(
                win_rect,
                4.0,
                egui::Stroke::new(2.5, egui::Color32::BLACK),
                egui::StrokeKind::Outside,
            );
            let inner = win_rect.shrink(2.5);
            painter.line_segment(
                [inner.left_top(), inner.right_top()],
                egui::Stroke::new(3.5, egui::Color32::WHITE),
            );
            painter.line_segment(
                [inner.left_top(), inner.left_bottom()],
                egui::Stroke::new(3.5, egui::Color32::WHITE),
            );
            painter.line_segment(
                [inner.left_bottom(), inner.right_bottom()],
                egui::Stroke::new(3.5, egui::Color32::from_rgb(85, 85, 85)),
            );
            painter.line_segment(
                [inner.right_top(), inner.right_bottom()],
                egui::Stroke::new(3.5, egui::Color32::from_rgb(85, 85, 85)),
            );

            // Кнопка закрытия живёт в том же слое, что и панель: так она
            // надёжно получает касания и на телефоне, и мышью.
            let close_rect = egui::Rect::from_min_size(
                egui::pos2(win_rect.right() - pad - 30.0, win_rect.top() + 16.0),
                egui::vec2(30.0, 30.0),
            );
            let close_hovered = input
                .pointer_pos
                .map(|p| close_rect.contains(p))
                .unwrap_or(false);
            ui.painter().rect_filled(
                close_rect,
                4.0,
                if close_hovered {
                    egui::Color32::from_rgb(170, 55, 55)
                } else {
                    egui::Color32::from_rgb(64, 64, 64)
                },
            );
            ui.painter().rect_stroke(
                close_rect,
                4.0,
                egui::Stroke::new(2.0, egui::Color32::from_gray(225)),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                close_rect.center(),
                egui::Align2::CENTER_CENTER,
                "X",
                egui::FontId::proportional(18.0),
                egui::Color32::WHITE,
            );
            if close_hovered && input.primary_pressed {
                close_clicked = true;
            }

            if is_creative_menu {
                portrait_out = draw_creative_menu(
                    ui,
                    inventory,
                    icons,
                    &input,
                    win_rect,
                    pad,
                    slot_size,
                    &mut hovered_stack,
                    &mut handle_slot,
                );
                return;
            }

            let left_pad = win_rect.left() + pad;
            let top_pad = win_rect.top() + pad;

            let inv_top = if let Some(chest) = open_chest.as_deref_mut() {
                draw_chest_panel(
                    ui,
                    inventory,
                    chest,
                    icons,
                    &input,
                    left_pad,
                    top_pad,
                    slot_size,
                    &mut hovered_stack,
                )
            } else if let Some(furnace) = open_furnace.as_deref_mut() {
                draw_furnace_panel(
                    ui,
                    inventory,
                    furnace,
                    icons,
                    &input,
                    left_pad,
                    top_pad,
                    slot_size,
                    &mut hovered_stack,
                )
            } else if is_crafting_table {
                draw_crafting_table_panel(
                    ui,
                    inventory,
                    icons,
                    &input,
                    left_pad,
                    top_pad,
                    slot_size,
                    &mut hovered_stack,
                    &mut handle_slot,
                )
            } else {
                let (next_y, p_out) = draw_survival_top_panel(
                    ui,
                    inventory,
                    icons,
                    &input,
                    left_pad,
                    top_pad,
                    slot_size,
                    &mut hovered_stack,
                    &mut handle_slot,
                );
                portrait_out = p_out;
                next_y
            };

            ui.painter().text(
                egui::pos2(left_pad, inv_top - 24.0),
                egui::Align2::LEFT_TOP,
                "Инвентарь",
                egui::FontId::proportional(17.0),
                egui::Color32::from_rgb(64, 64, 64),
            );

            for row in 0..3 {
                for col in 0..9 {
                    let slot_idx = 9 + row * 9 + col;
                    let s_min = egui::pos2(
                        left_pad + col as f32 * slot_size,
                        inv_top + row as f32 * slot_size,
                    );
                    let s_rect = egui::Rect::from_min_size(s_min, egui::vec2(slot_size, slot_size));
                    let stack = inventory.slots[slot_idx];
                    let hov =
                        draw_inventory_slot(ui, s_rect, stack, false, icons, input.pointer_pos);

                    if hov {
                        hovered_stack = stack;
                    }
                    // Shift+ЛКМ по слоту инвентаря переносит стак в открытый
                    // сундук или печь, как в Minecraft.
                    let shift_to_container = hov
                        && input.primary_pressed
                        && input.shift_held
                        && inventory.cursor_item.is_none()
                        && (open_chest.is_some() || open_furnace.is_some());
                    if shift_to_container {
                        if let Some(chest) = open_chest.as_deref_mut() {
                            chest.insert_from_inventory(inventory, slot_idx);
                        } else if let Some(furnace) = open_furnace.as_deref_mut() {
                            furnace.insert_from_inventory(inventory, slot_idx);
                        }
                    } else {
                        handle_slot(inventory, SlotTarget::Inv(slot_idx), hov);
                    }
                }
            }

            let hotbar_top = inv_top + slot_size * 3.0 + 16.0;
            for col in 0..9 {
                let slot_idx = col;
                let s_min = egui::pos2(left_pad + col as f32 * slot_size, hotbar_top);
                let s_rect = egui::Rect::from_min_size(s_min, egui::vec2(slot_size, slot_size));
                let stack = inventory.slots[slot_idx];
                let hov = draw_inventory_slot(
                    ui,
                    s_rect,
                    stack,
                    inventory.selected == slot_idx,
                    icons,
                    input.pointer_pos,
                );

                if hov {
                    hovered_stack = stack;
                }
                handle_slot(inventory, SlotTarget::Inv(slot_idx), hov);
            }
        });

    if let (Some(cursor_stack), Some(pos)) = (inventory.cursor_item, input.pointer_pos) {
        draw_cursor_item(ui, cursor_stack, pos, icons);
    } else if let (Some(stack), Some(pos)) = (hovered_stack, input.pointer_pos) {
        let tooltip_response = egui::Area::new(egui::Id::unique("item_tooltip"))
            .fixed_pos(pos + egui::vec2(16.0, -20.0))
            .order(egui::Order::Tooltip)
            .interactable(false)
            .show(ui.ctx(), |ui| {
                egui::Frame::NONE
                    .fill(egui::Color32::from_rgba_unmultiplied(16, 4, 24, 235))
                    .stroke(egui::Stroke::new(2.0, egui::Color32::from_rgb(44, 12, 92)))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(stack.block.name_only())
                                    .color(egui::Color32::WHITE)
                                    .size(16.0),
                            )
                            .extend(),
                        );

                        if let Some(max_dur) = stack.block.max_durability() {
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!(
                                        "Прочность: {} / {}",
                                        stack.durability, max_dur
                                    ))
                                    .color(egui::Color32::from_gray(185))
                                    .size(14.0),
                                )
                                .extend(),
                            );
                        }
                    });
            });
        tooltip_rect_out = Some(tooltip_response.response.rect);
    }

    InventoryUiResult {
        portrait: portrait_out,
        close_clicked,
        tooltip_rect: tooltip_rect_out,
    }
}
