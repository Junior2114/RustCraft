pub fn mc_text(ui: &mut egui::Ui, pos: egui::Pos2, text: &str, size: f32, color: egui::Color32) {
    let font_id = egui::FontId::proportional(size);
    let painter = ui.painter();
    painter.text(
        pos + egui::vec2(2.0, 2.0),
        egui::Align2::CENTER_CENTER,
        text,
        font_id.clone(),
        egui::Color32::from_rgb(35, 35, 35),
    );
    painter.text(pos, egui::Align2::CENTER_CENTER, text, font_id, color);
}

pub fn mc_button(ui: &mut egui::Ui, size: egui::Vec2, text: &str, danger: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let hovered = response.hovered();
    let active = response.is_pointer_button_down_on();

    let bg_color = if active {
        egui::Color32::from_rgb(80, 88, 120)
    } else if hovered {
        egui::Color32::from_rgb(112, 125, 175)
    } else {
        egui::Color32::from_rgb(110, 110, 110)
    };

    let highlight = if hovered {
        egui::Color32::from_rgb(185, 198, 245)
    } else {
        egui::Color32::from_rgb(170, 170, 170)
    };
    let shadow = egui::Color32::from_rgb(65, 65, 65);

    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, bg_color);
    painter.rect_stroke(
        rect,
        0.0,
        egui::Stroke::new(2.0, egui::Color32::BLACK),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink(2.0);
    painter.line_segment(
        [inner.left_top(), inner.right_top()],
        egui::Stroke::new(2.0, highlight),
    );
    painter.line_segment(
        [inner.left_top(), inner.left_bottom()],
        egui::Stroke::new(2.0, highlight),
    );
    painter.line_segment(
        [inner.left_bottom(), inner.right_bottom()],
        egui::Stroke::new(3.0, shadow),
    );
    painter.line_segment(
        [inner.right_top(), inner.right_bottom()],
        egui::Stroke::new(2.0, shadow),
    );

    let text_color = if danger {
        egui::Color32::from_rgb(255, 160, 160)
    } else if hovered {
        egui::Color32::from_rgb(255, 255, 160)
    } else {
        egui::Color32::WHITE
    };

    mc_text(ui, rect.center(), text, 17.0, text_color);
    response.clicked()
}

pub fn mc_slider(
    ui: &mut egui::Ui,
    size: egui::Vec2,
    value: &mut f32,
    min: f32,
    max: f32,
    step: f32,
    label: &str,
) {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());

    if response.is_pointer_button_down_on() {
        if let Some(pointer_pos) = response.interact_pointer_pos() {
            let t = ((pointer_pos.x - rect.left() - 8.0) / (rect.width() - 16.0)).clamp(0.0, 1.0);
            let raw = min + t * (max - min);
            *value = ((raw / step).round() * step).clamp(min, max);
        }
    }

    let hovered = response.hovered() || response.is_pointer_button_down_on();
    let t = ((*value - min) / (max - min)).clamp(0.0, 1.0);

    let painter = ui.painter();
    painter.rect_filled(rect, 5.0, egui::Color32::from_rgb(30, 32, 40));

    let knob_w = 16.0;
    let knob_x = rect.left() + 2.0 + t * (rect.width() - knob_w - 4.0);
    let knob_rect = egui::Rect::from_min_size(
        egui::pos2(knob_x, rect.top() + 3.0),
        egui::vec2(knob_w, rect.height() - 6.0),
    );

    // Заполненная часть шкалы показывает текущее значение.
    if knob_x > rect.left() + 4.0 {
        let fill = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 3.0, rect.top() + 3.0),
            egui::pos2(knob_x + knob_w * 0.5, rect.bottom() - 3.0),
        );
        let fill_color = if hovered {
            egui::Color32::from_rgb(92, 124, 196)
        } else {
            egui::Color32::from_rgb(72, 98, 158)
        };
        painter.rect_filled(fill, 4.0, fill_color);
    }

    painter.rect_stroke(
        rect,
        5.0,
        egui::Stroke::new(2.0, egui::Color32::from_rgb(12, 12, 16)),
        egui::StrokeKind::Inside,
    );
    painter.rect_stroke(
        rect.shrink(2.0),
        4.0,
        egui::Stroke::new(1.0, egui::Color32::from_rgb(78, 84, 106)),
        egui::StrokeKind::Inside,
    );

    let knob_bg = if hovered {
        egui::Color32::from_rgb(215, 224, 250)
    } else {
        egui::Color32::from_rgb(190, 196, 214)
    };
    painter.rect_filled(knob_rect, 3.0, knob_bg);
    painter.rect_stroke(
        knob_rect,
        3.0,
        egui::Stroke::new(1.5, egui::Color32::from_rgb(20, 22, 30)),
        egui::StrokeKind::Inside,
    );
    // Блик на ручке.
    painter.line_segment(
        [
            knob_rect.left_top() + egui::vec2(3.0, 3.0),
            egui::pos2(knob_rect.right() - 3.0, knob_rect.top() + 3.0),
        ],
        egui::Stroke::new(1.5, egui::Color32::from_rgb(245, 248, 255)),
    );

    let text_color = if hovered {
        egui::Color32::from_rgb(255, 255, 170)
    } else {
        egui::Color32::WHITE
    };
    mc_text(ui, rect.center(), label, 16.0, text_color);
}
