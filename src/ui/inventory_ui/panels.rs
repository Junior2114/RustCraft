use super::slots::{draw_armor_slot, draw_inventory_slot, draw_steve_portrait_frame};
use crate::{
    block::{BlockType, CreativeCategory},
    items::{Inventory, ItemStack, SlotTarget},
    ui::BlockIcons,
};

pub(super) struct InputSnapshot {
    pub pointer_pos: Option<egui::Pos2>,
    pub primary_pressed: bool,
    pub secondary_pressed: bool,
    pub shift_held: bool,
}

/// Творческое меню: заголовок, вкладки разделов, сетка 9x5, хотбар и
/// карточка с подсказкой под 3D-портретом Стива.
#[allow(clippy::too_many_arguments)] // параметры отрисовки egui
pub(super) fn draw_creative_menu<F>(
    ui: &mut egui::Ui,
    inventory: &mut Inventory,
    icons: &BlockIcons,
    input: &InputSnapshot,
    win_rect: egui::Rect,
    pad: f32,
    slot_size: f32,
    hovered_stack: &mut Option<ItemStack>,
    handle_slot: &mut F,
) -> Option<(egui::Rect, f32, f32)>
where
    F: FnMut(&mut Inventory, SlotTarget, bool),
{
    let left_pad = win_rect.left() + pad;
    let top_pad = win_rect.top() + pad;
    let painter = ui.painter();

    let ink = egui::Color32::from_rgb(42, 46, 43);
    let muted_ink = egui::Color32::from_rgb(88, 92, 89);
    let accent = egui::Color32::from_rgb(72, 138, 92);
    let accent_dark = egui::Color32::from_rgb(42, 88, 58);

    // 0. Шапка: акцентная полоска, название и счётчик предметов.
    let accent_rect =
        egui::Rect::from_min_size(egui::pos2(left_pad, top_pad + 5.0), egui::vec2(4.0, 18.0));
    painter.rect_filled(accent_rect, 2.0, accent);
    painter.text(
        egui::pos2(left_pad + 13.0, top_pad + 2.0),
        egui::Align2::LEFT_TOP,
        "Творческий инвентарь",
        egui::FontId::proportional(18.0),
        ink,
    );

    let total_creative = BlockType::ALL.iter().filter(|b| b.in_creative()).count();
    let badge_rect = egui::Rect::from_min_size(
        egui::pos2(win_rect.right() - 48.0 - 96.0, top_pad + 3.0),
        egui::vec2(96.0, 22.0),
    );
    painter.rect_filled(badge_rect, 11.0, egui::Color32::from_rgb(184, 184, 184));
    painter.rect_stroke(
        badge_rect,
        11.0,
        egui::Stroke::new(1.0, egui::Color32::from_rgb(146, 146, 146)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        badge_rect.center(),
        egui::Align2::CENTER_CENTER,
        format!("Всего: {total_creative}"),
        egui::FontId::proportional(12.0),
        ink,
    );

    // 1. Вкладки разделов: выбранная — акцентная, с белой подписью.
    let cols = 9;
    let rows = 5;
    let tabs_top = top_pad + 26.0;
    let tab_gap = 4.0;
    let tabs_width = cols as f32 * slot_size;
    let tab_w = (tabs_width - tab_gap * (CreativeCategory::ALL.len() - 1) as f32)
        / CreativeCategory::ALL.len() as f32;
    let tab_h = 27.0;

    let pointer = input.pointer_pos;
    for (i, category) in CreativeCategory::ALL.iter().enumerate() {
        let rect = egui::Rect::from_min_size(
            egui::pos2(left_pad + i as f32 * (tab_w + tab_gap), tabs_top),
            egui::vec2(tab_w, tab_h),
        );
        let selected = inventory.creative_tab == i;
        let hovered = pointer.map(|p| rect.contains(p)).unwrap_or(false);

        let (fill, stroke_color, text_color) = if selected {
            (
                if hovered {
                    egui::Color32::from_rgb(82, 150, 102)
                } else {
                    accent
                },
                accent_dark,
                egui::Color32::WHITE,
            )
        } else if hovered {
            (
                egui::Color32::from_rgb(210, 210, 210),
                egui::Color32::from_rgb(124, 124, 124),
                ink,
            )
        } else {
            (
                egui::Color32::from_rgb(176, 176, 176),
                egui::Color32::from_rgb(116, 116, 116),
                ink,
            )
        };
        painter.rect_filled(rect, 4.0, fill);
        painter.rect_stroke(
            rect,
            4.0,
            egui::Stroke::new(if selected { 1.5 } else { 1.0 }, stroke_color),
            egui::StrokeKind::Inside,
        );
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            category.short_name(),
            egui::FontId::proportional(11.0),
            text_color,
        );

        if hovered && input.primary_pressed {
            inventory.creative_tab = i;
        }
    }

    // 2. Сетка предметов выбранного раздела (9 колонок x 5 рядов = 45 ячеек)
    //    на утопленной подложке.
    let grid_top = tabs_top + tab_h + 8.0;
    let category =
        CreativeCategory::ALL[inventory.creative_tab.min(CreativeCategory::ALL.len() - 1)];
    let tray_rect = egui::Rect::from_min_size(
        egui::pos2(left_pad - 5.0, grid_top - 5.0),
        egui::vec2(
            cols as f32 * slot_size + 10.0,
            rows as f32 * slot_size + 10.0,
        ),
    );
    painter.rect_filled(tray_rect, 3.0, egui::Color32::from_rgb(166, 166, 166));
    painter.rect_stroke(
        tray_rect,
        3.0,
        egui::Stroke::new(1.5, egui::Color32::from_rgb(112, 112, 112)),
        egui::StrokeKind::Inside,
    );

    let storage_tab = category == CreativeCategory::Storage;
    let creative_items: Vec<BlockType> = if storage_tab {
        Vec::new()
    } else {
        BlockType::ALL
            .iter()
            .copied()
            .filter(|b| b.in_creative() && b.creative_category() == Some(category))
            .collect()
    };

    if storage_tab {
        // Вкладка «Хранилище»: 27 слотов рюкзака (9..36), которых не видно
        // на хотбаре. С предметами работают обычные клики инвентаря.
        for r in 0..3 {
            for c in 0..cols {
                let slot_idx = 9 + r * cols + c;
                let s_min = egui::pos2(
                    left_pad + c as f32 * slot_size,
                    grid_top + r as f32 * slot_size,
                );
                let s_rect = egui::Rect::from_min_size(s_min, egui::vec2(slot_size, slot_size));
                let stack = inventory.slots[slot_idx];
                let hov = draw_inventory_slot(ui, s_rect, stack, false, icons, input.pointer_pos);
                if hov {
                    *hovered_stack = stack;
                }
                handle_slot(inventory, SlotTarget::Inv(slot_idx), hov);
            }
        }
    } else {
        for r in 0..rows {
            for c in 0..cols {
                let idx = r * cols + c;
                let s_min = egui::pos2(
                    left_pad + c as f32 * slot_size,
                    grid_top + r as f32 * slot_size,
                );
                let s_rect = egui::Rect::from_min_size(s_min, egui::vec2(slot_size, slot_size));
                let stack = creative_items.get(idx).map(|&b| ItemStack::new(b, 1));
                let hov = draw_inventory_slot(ui, s_rect, stack, false, icons, input.pointer_pos);

                if hov {
                    *hovered_stack = stack;
                    if input.primary_pressed {
                        if let Some(st) = stack {
                            let amount = if input.shift_held {
                                st.block.max_stack_size()
                            } else {
                                1
                            };
                            inventory.cursor_item = Some(ItemStack::new(st.block, amount));
                        } else {
                            inventory.cursor_item = None;
                        }
                    } else if input.secondary_pressed {
                        inventory.cursor_item = None;
                    }
                }
            }
        }
    }

    // 3. Хотбар: подпись и девять слотов.
    let hotbar_label_y = tray_rect.bottom() + 6.0;
    ui.painter().text(
        egui::pos2(left_pad + 1.0, hotbar_label_y),
        egui::Align2::LEFT_TOP,
        "Быстрый доступ",
        egui::FontId::proportional(12.0),
        muted_ink,
    );
    let hotbar_top = hotbar_label_y + 12.0;
    for col in 0..9 {
        let s_min = egui::pos2(left_pad + col as f32 * slot_size, hotbar_top);
        let s_rect = egui::Rect::from_min_size(s_min, egui::vec2(slot_size, slot_size));
        let stack = inventory.slots[col];
        let hov = draw_inventory_slot(
            ui,
            s_rect,
            stack,
            inventory.selected == col,
            icons,
            input.pointer_pos,
        );
        if hov {
            *hovered_stack = stack;
        }
        handle_slot(inventory, SlotTarget::Inv(col), hov);
    }

    // 4. Справа — слоты брони, 3D-превью Стива и карточка раздела.
    // Слоты брони стоят слева от Стива, с подсказками в пустых ячейках.
    let armor_x = left_pad + cols as f32 * slot_size + 8.0;
    let skin_x = armor_x + slot_size + 10.0;
    let portrait_rect = egui::Rect::from_min_size(
        egui::pos2(skin_x, grid_top),
        egui::vec2(136.0, rows as f32 * slot_size),
    );
    draw_steve_portrait_frame(ui.painter(), portrait_rect);

    ui.painter().text(
        egui::pos2(armor_x, tabs_top),
        egui::Align2::LEFT_TOP,
        "Броня",
        egui::FontId::proportional(12.0),
        muted_ink,
    );
    // Лёгкая подложка под столбцом слотов брони.
    let armor_tray = egui::Rect::from_min_size(
        egui::pos2(armor_x - 4.0, grid_top - 4.0),
        egui::vec2(slot_size + 8.0, 4.0 * slot_size + 8.0),
    );
    ui.painter()
        .rect_filled(armor_tray, 3.0, egui::Color32::from_rgb(176, 176, 176));
    ui.painter().rect_stroke(
        armor_tray,
        3.0,
        egui::Stroke::new(1.0, egui::Color32::from_rgb(120, 120, 120)),
        egui::StrokeKind::Inside,
    );
    for armor_idx in 0..4 {
        let s_min = egui::pos2(armor_x, grid_top + armor_idx as f32 * slot_size);
        let s_rect = egui::Rect::from_min_size(s_min, egui::vec2(slot_size, slot_size));
        let stack = inventory.armor_slots[armor_idx];
        let hov = draw_armor_slot(
            ui,
            s_rect,
            stack,
            icons,
            input.pointer_pos,
            icons.armor_hints[armor_idx].id(),
        );
        if hov {
            *hovered_stack = stack;
        }
        handle_slot(inventory, SlotTarget::Armor(armor_idx), hov);
    }

    // Слот фонаря: под слотами брони, с подсказкой-иконкой фонаря.
    let lantern_y = grid_top + 4.0 * slot_size + 12.0;
    ui.painter().text(
        egui::pos2(armor_x, lantern_y - 14.0),
        egui::Align2::LEFT_TOP,
        "Фонарь",
        egui::FontId::proportional(11.0),
        muted_ink,
    );
    let lantern_tray = egui::Rect::from_min_size(
        egui::pos2(armor_x - 4.0, lantern_y - 4.0),
        egui::vec2(slot_size + 8.0, slot_size + 8.0),
    );
    ui.painter()
        .rect_filled(lantern_tray, 3.0, egui::Color32::from_rgb(176, 176, 176));
    ui.painter().rect_stroke(
        lantern_tray,
        3.0,
        egui::Stroke::new(1.0, egui::Color32::from_rgb(120, 120, 120)),
        egui::StrokeKind::Inside,
    );
    let lantern_rect = egui::Rect::from_min_size(
        egui::pos2(armor_x, lantern_y),
        egui::vec2(slot_size, slot_size),
    );
    let lantern_stack = inventory.lantern_slot;
    let lantern_hov = draw_armor_slot(
        ui,
        lantern_rect,
        lantern_stack,
        icons,
        input.pointer_pos,
        icons
            .get(BlockType::Lantern)
            .unwrap_or_else(|| icons.armor_hints[0].id()),
    );
    if lantern_hov {
        *hovered_stack = lantern_stack;
    }
    handle_slot(inventory, SlotTarget::Lantern, lantern_hov);

    let info_rect = egui::Rect::from_min_size(
        egui::pos2(skin_x, portrait_rect.bottom() + 8.0),
        egui::vec2(
            136.0,
            hotbar_top + slot_size - (portrait_rect.bottom() + 8.0),
        ),
    );
    let p = ui.painter();
    p.rect_filled(info_rect, 3.0, egui::Color32::from_rgb(224, 224, 224));
    p.rect_stroke(
        info_rect,
        3.0,
        egui::Stroke::new(1.5, egui::Color32::from_rgb(124, 124, 124)),
        egui::StrokeKind::Inside,
    );
    p.rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(info_rect.left() + 1.0, info_rect.top() + 8.0),
            egui::vec2(3.0, info_rect.height() - 16.0),
        ),
        1.5,
        accent,
    );
    p.text(
        egui::pos2(info_rect.left() + 11.0, info_rect.top() + 7.0),
        egui::Align2::LEFT_TOP,
        category.name(),
        egui::FontId::proportional(15.0),
        ink,
    );
    if storage_tab {
        let used = inventory.slots[9..36]
            .iter()
            .filter(|s| s.is_some())
            .count();
        p.text(
            egui::pos2(info_rect.left() + 11.0, info_rect.top() + 26.0),
            egui::Align2::LEFT_TOP,
            format!("Занято: {used} из 27"),
            egui::FontId::proportional(11.0),
            muted_ink,
        );
        p.text(
            egui::pos2(info_rect.left() + 11.0, info_rect.top() + 41.0),
            egui::Align2::LEFT_TOP,
            "ЛКМ — взять · ПКМ — 1",
            egui::FontId::proportional(10.5),
            muted_ink,
        );
    } else {
        p.text(
            egui::pos2(info_rect.left() + 11.0, info_rect.top() + 26.0),
            egui::Align2::LEFT_TOP,
            format!("{} из {} ячеек", creative_items.len(), rows * cols),
            egui::FontId::proportional(11.0),
            muted_ink,
        );
        p.text(
            egui::pos2(info_rect.left() + 11.0, info_rect.top() + 41.0),
            egui::Align2::LEFT_TOP,
            "ЛКМ — 1 · Shift — стак",
            egui::FontId::proportional(10.5),
            muted_ink,
        );
    }

    let (look_x, look_y) = if let Some(cp) = input.pointer_pos {
        (
            ((cp.x - portrait_rect.center().x) / 180.0).clamp(-1.0, 1.0),
            ((cp.y - (portrait_rect.top() + 52.0)) / 180.0).clamp(-1.0, 1.0),
        )
    } else {
        (0.0, 0.0)
    };

    Some((portrait_rect.shrink(2.5), look_x, look_y))
}

#[allow(clippy::too_many_arguments)] // параметры отрисовки egui
pub(super) fn draw_crafting_table_panel<F>(
    ui: &mut egui::Ui,
    inventory: &mut Inventory,
    icons: &BlockIcons,
    input: &InputSnapshot,
    left_pad: f32,
    top_pad: f32,
    slot_size: f32,
    hovered_stack: &mut Option<ItemStack>,
    handle_slot: &mut F,
) -> f32
where
    F: FnMut(&mut Inventory, SlotTarget, bool),
{
    let craft_x = left_pad + slot_size * 1.5;
    let craft_y = top_pad + 26.0;

    ui.painter().text(
        egui::pos2(craft_x, top_pad + 2.0),
        egui::Align2::LEFT_TOP,
        "Верстак",
        egui::FontId::proportional(18.0),
        egui::Color32::from_rgb(64, 64, 64),
    );

    for r in 0..3 {
        for c in 0..3 {
            let craft_idx = r * 3 + c;
            let s_min = egui::pos2(
                craft_x + c as f32 * slot_size,
                craft_y + r as f32 * slot_size,
            );
            let s_rect = egui::Rect::from_min_size(s_min, egui::vec2(slot_size, slot_size));
            let stack = inventory.craft_grid[craft_idx];
            let hov = draw_inventory_slot(ui, s_rect, stack, false, icons, input.pointer_pos);
            if hov {
                *hovered_stack = stack;
            }
            handle_slot(inventory, SlotTarget::Craft(craft_idx), hov);
        }
    }

    let arrow_x = craft_x + slot_size * 3.0 + 18.0;
    let arrow_y = craft_y + slot_size * 1.5;
    ui.painter().text(
        egui::pos2(arrow_x, arrow_y),
        egui::Align2::LEFT_CENTER,
        "➡",
        egui::FontId::proportional(28.0),
        egui::Color32::from_rgb(85, 85, 85),
    );

    let res_rect = egui::Rect::from_min_size(
        egui::pos2(arrow_x + 42.0, craft_y + slot_size),
        egui::vec2(slot_size, slot_size),
    );
    let result_stack = inventory.crafting_output();
    let res_hov = draw_inventory_slot(ui, res_rect, result_stack, false, icons, input.pointer_pos);
    if res_hov {
        *hovered_stack = result_stack;
        if input.primary_pressed || input.secondary_pressed {
            inventory.take_craft_result(input.shift_held);
        }
    }

    craft_y + slot_size * 3.0 + 30.0
}

/// Подложка группы слотов: серая плитка с тонкой тёмной рамкой.
fn draw_slot_tray(painter: &egui::Painter, rect: egui::Rect) {
    painter.rect_filled(rect, 3.0, egui::Color32::from_rgb(166, 166, 166));
    painter.rect_stroke(
        rect,
        3.0,
        egui::Stroke::new(1.5, egui::Color32::from_rgb(112, 112, 112)),
        egui::StrokeKind::Inside,
    );
}

#[allow(clippy::too_many_arguments)] // параметры отрисовки egui
pub(super) fn draw_survival_top_panel<F>(
    ui: &mut egui::Ui,
    inventory: &mut Inventory,
    icons: &BlockIcons,
    input: &InputSnapshot,
    left_pad: f32,
    top_pad: f32,
    slot_size: f32,
    hovered_stack: &mut Option<ItemStack>,
    handle_slot: &mut F,
) -> (f32, Option<(egui::Rect, f32, f32)>)
where
    F: FnMut(&mut Inventory, SlotTarget, bool),
{
    // Верхняя часть окна — ровный прямоугольный блок: колонка брони,
    // портрет Стива и колонка справа (создание + слот второй руки).
    // У всех трёх колонок общие верх и низ, заголовки стоят на одной
    // высоте, а все подложки слотов имеют одинаковую рамку и отступ 4 px.
    let ink = egui::Color32::from_rgb(64, 64, 64);
    let label_y = top_pad + 4.0;
    let tray_top = top_pad + 30.0;
    let tray_h = 4.0 * slot_size + 8.0;
    let slot_inset = 4.0;

    // 1. Слева — четыре слота брони с подсказками, какие предметы
    //    надеваются в каждый слот.
    let armor_x = left_pad + slot_inset;
    ui.painter().text(
        egui::pos2(armor_x, label_y),
        egui::Align2::LEFT_TOP,
        "Броня",
        egui::FontId::proportional(15.0),
        ink,
    );
    let armor_tray = egui::Rect::from_min_size(
        egui::pos2(left_pad, tray_top),
        egui::vec2(slot_size + slot_inset * 2.0, tray_h),
    );
    draw_slot_tray(ui.painter(), armor_tray);
    for armor_idx in 0..4 {
        let s_min = egui::pos2(
            armor_x,
            tray_top + slot_inset + armor_idx as f32 * slot_size,
        );
        let s_rect = egui::Rect::from_min_size(s_min, egui::vec2(slot_size, slot_size));
        let stack = inventory.armor_slots[armor_idx];
        let hov = draw_armor_slot(
            ui,
            s_rect,
            stack,
            icons,
            input.pointer_pos,
            icons.armor_hints[armor_idx].id(),
        );
        if hov {
            *hovered_stack = stack;
        }
        handle_slot(inventory, SlotTarget::Armor(armor_idx), hov);
    }

    // 2. Рядом со слотами брони — портрет Стива во всю высоту блока.
    let portrait_rect = egui::Rect::from_min_size(
        egui::pos2(armor_tray.right() + 12.0, tray_top),
        egui::vec2(128.0, tray_h),
    );
    draw_steve_portrait_frame(ui.painter(), portrait_rect);

    let (look_x, look_y) = if let Some(cp) = input.pointer_pos {
        (
            ((cp.x - portrait_rect.center().x) / 180.0).clamp(-1.0, 1.0),
            ((cp.y - (portrait_rect.top() + 36.0)) / 180.0).clamp(-1.0, 1.0),
        )
    } else {
        (0.0, 0.0)
    };
    let portrait_out = Some((portrait_rect.shrink(2.5), look_x, look_y));

    // 3. Справа от портрета — сетка создания 2x2.
    let right_x = portrait_rect.right() + 18.0;
    ui.painter().text(
        egui::pos2(right_x, label_y),
        egui::Align2::LEFT_TOP,
        "Создание",
        egui::FontId::proportional(18.0),
        ink,
    );
    let grid_top = tray_top + slot_inset;
    let craft_tray = egui::Rect::from_min_size(
        egui::pos2(right_x - slot_inset, tray_top),
        egui::vec2(
            slot_size * 2.0 + slot_inset * 2.0,
            slot_size * 2.0 + slot_inset * 2.0,
        ),
    );
    draw_slot_tray(ui.painter(), craft_tray);

    for r in 0..2 {
        for c in 0..2 {
            let craft_idx = r * 3 + c;
            let s_min = egui::pos2(
                right_x + c as f32 * slot_size,
                grid_top + r as f32 * slot_size,
            );
            let s_rect = egui::Rect::from_min_size(s_min, egui::vec2(slot_size, slot_size));
            let stack = inventory.craft_grid[craft_idx];
            let hov = draw_inventory_slot(ui, s_rect, stack, false, icons, input.pointer_pos);
            if hov {
                *hovered_stack = stack;
            }
            handle_slot(inventory, SlotTarget::Craft(craft_idx), hov);
        }
    }
    let arrow_x = craft_tray.right() + 10.0;
    let center_y = grid_top + slot_size;
    ui.painter().text(
        egui::pos2(arrow_x, center_y),
        egui::Align2::LEFT_CENTER,
        "➡",
        egui::FontId::proportional(26.0),
        egui::Color32::from_rgb(85, 85, 85),
    );
    let res_rect = egui::Rect::from_center_size(
        egui::pos2(arrow_x + 16.0 + 10.0 + slot_size * 0.5, center_y),
        egui::vec2(slot_size, slot_size),
    );
    let result_stack = inventory.crafting_output();
    let res_hov = draw_inventory_slot(ui, res_rect, result_stack, false, icons, input.pointer_pos);
    if res_hov {
        *hovered_stack = result_stack;
        if input.primary_pressed || input.secondary_pressed {
            inventory.take_craft_result(input.shift_held);
        }
    }

    // 4. Слот второй руки (фонарь) — справа от портрета, под сеткой
    //    создания; нижним краем выровнен с портретом и бронёй.
    let lantern_tray = egui::Rect::from_min_size(
        egui::pos2(
            right_x - slot_inset,
            portrait_rect.bottom() - slot_size - 8.0,
        ),
        egui::vec2(slot_size + slot_inset * 2.0, slot_size + slot_inset * 2.0),
    );
    ui.painter().text(
        egui::pos2(right_x, lantern_tray.top() - 22.0),
        egui::Align2::LEFT_TOP,
        "Фонарь",
        egui::FontId::proportional(15.0),
        ink,
    );
    draw_slot_tray(ui.painter(), lantern_tray);
    let lantern_rect = egui::Rect::from_min_size(
        lantern_tray.min + egui::vec2(slot_inset, slot_inset),
        egui::vec2(slot_size, slot_size),
    );
    let lantern_stack = inventory.lantern_slot;
    let lantern_hov = draw_armor_slot(
        ui,
        lantern_rect,
        lantern_stack,
        icons,
        input.pointer_pos,
        icons
            .get(BlockType::Lantern)
            .unwrap_or_else(|| icons.armor_hints[0].id()),
    );
    if lantern_hov {
        *hovered_stack = lantern_stack;
    }
    handle_slot(inventory, SlotTarget::Lantern, lantern_hov);

    (portrait_rect.bottom() + 34.0, portrait_out)
}
