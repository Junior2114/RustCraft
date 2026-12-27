use crate::{
    hud::{draw_block_icon, draw_durability_bar},
    items::ItemStack,
    ui::BlockIcons,
};

pub(super) fn draw_inventory_slot(
    ui: &mut egui::Ui,
    slot_rect: egui::Rect,
    stack: Option<ItemStack>,
    is_hotbar_selected: bool,
    icons: &BlockIcons,
    pointer_pos: Option<egui::Pos2>,
) -> bool {
    draw_slot_impl(
        ui,
        slot_rect,
        stack,
        is_hotbar_selected,
        icons,
        pointer_pos,
        None,
    )
}

/// Слот брони: пустой слот показывает полупрозрачную подсказку
/// (шлем/нагрудник/поножи/ботинки), какой предмет сюда надевается.
pub(super) fn draw_armor_slot(
    ui: &mut egui::Ui,
    slot_rect: egui::Rect,
    stack: Option<ItemStack>,
    icons: &BlockIcons,
    pointer_pos: Option<egui::Pos2>,
    hint: egui::TextureId,
) -> bool {
    draw_slot_impl(ui, slot_rect, stack, false, icons, pointer_pos, Some(hint))
}

fn draw_slot_impl(
    ui: &mut egui::Ui,
    slot_rect: egui::Rect,
    stack: Option<ItemStack>,
    is_hotbar_selected: bool,
    icons: &BlockIcons,
    pointer_pos: Option<egui::Pos2>,
    hint: Option<egui::TextureId>,
) -> bool {
    let hovered = pointer_pos.map(|p| slot_rect.contains(p)).unwrap_or(false);
    let painter = ui.painter();

    painter.rect_filled(slot_rect, 0.0, egui::Color32::from_rgb(139, 139, 139));

    let dark = egui::Color32::from_rgb(55, 55, 55);
    let light = egui::Color32::from_rgb(255, 255, 255);
    painter.line_segment(
        [slot_rect.left_top(), slot_rect.right_top()],
        egui::Stroke::new(2.5, dark),
    );
    painter.line_segment(
        [slot_rect.left_top(), slot_rect.left_bottom()],
        egui::Stroke::new(2.5, dark),
    );
    painter.line_segment(
        [slot_rect.left_bottom(), slot_rect.right_bottom()],
        egui::Stroke::new(2.5, light),
    );
    painter.line_segment(
        [slot_rect.right_top(), slot_rect.right_bottom()],
        egui::Stroke::new(2.5, light),
    );

    if is_hotbar_selected {
        painter.rect_stroke(
            slot_rect.shrink(2.5),
            0.0,
            egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 235, 110)),
            egui::StrokeKind::Inside,
        );
    }

    if let Some(item) = stack {
        draw_block_icon(painter, slot_rect.center(), item.block, icons, 38.0);
        draw_durability_bar(painter, slot_rect, item);

        if item.count > 1 {
            let count_str = item.count.to_string();
            let pos = slot_rect.right_bottom() - egui::vec2(4.0, 3.0);
            let font = egui::FontId::proportional(15.0);
            painter.text(
                pos + egui::vec2(1.5, 1.5),
                egui::Align2::RIGHT_BOTTOM,
                &count_str,
                font.clone(),
                egui::Color32::from_rgb(35, 35, 35),
            );
            painter.text(
                pos,
                egui::Align2::RIGHT_BOTTOM,
                &count_str,
                font,
                egui::Color32::WHITE,
            );
        }
    } else if let Some(hint) = hint {
        // Подсказка пустого слота брони: бледный силуэт предмета.
        let size = slot_rect.width() * 0.62;
        let rect = egui::Rect::from_center_size(slot_rect.center(), egui::vec2(size, size));
        let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        let alpha = if hovered { 165 } else { 105 };
        painter.image(
            hint,
            rect,
            uv,
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, alpha),
        );
    }

    if hovered {
        painter.rect_filled(
            slot_rect.shrink(2.5),
            0.0,
            egui::Color32::from_white_alpha(75),
        );
    }

    hovered
}

pub(super) fn draw_steve_portrait_frame(painter: &egui::Painter, rect: egui::Rect) {
    painter.rect_filled(rect, 0.0, egui::Color32::BLACK);
    let dark = egui::Color32::from_rgb(55, 55, 55);
    let light = egui::Color32::from_rgb(255, 255, 255);
    painter.line_segment(
        [rect.left_top(), rect.right_top()],
        egui::Stroke::new(2.5, dark),
    );
    painter.line_segment(
        [rect.left_top(), rect.left_bottom()],
        egui::Stroke::new(2.5, dark),
    );
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        egui::Stroke::new(2.5, light),
    );
    painter.line_segment(
        [rect.right_top(), rect.right_bottom()],
        egui::Stroke::new(2.5, light),
    );
}

pub(super) fn draw_cursor_item(
    ui: &mut egui::Ui,
    cursor_stack: ItemStack,
    pos: egui::Pos2,
    icons: &BlockIcons,
) {
    egui::Area::new(egui::Id::unique("cursor_held_item"))
        .fixed_pos(pos - egui::vec2(24.0, 24.0))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(48.0, 48.0), egui::Sense::hover());
            let painter = ui.painter();
            draw_block_icon(painter, rect.center(), cursor_stack.block, icons, 38.0);
            draw_durability_bar(painter, rect, cursor_stack);
            if cursor_stack.count > 1 {
                let count_str = cursor_stack.count.to_string();
                let font = egui::FontId::proportional(15.0);
                painter.text(
                    rect.right_bottom() + egui::vec2(1.5, 1.5),
                    egui::Align2::RIGHT_BOTTOM,
                    &count_str,
                    font.clone(),
                    egui::Color32::from_rgb(30, 30, 30),
                );
                painter.text(
                    rect.right_bottom(),
                    egui::Align2::RIGHT_BOTTOM,
                    &count_str,
                    font,
                    egui::Color32::WHITE,
                );
            }
        });
}
