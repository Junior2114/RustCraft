use crate::{
    block::BlockType,
    chat::{ChatKind, ChatState, VISIBLE_LINES},
    items::{Hotbar, ItemStack},
    player::GameMode,
    ui::BlockIcons,
    ui_widgets::{mc_button, mc_text},
};

pub fn draw_death_screen(ui: &mut egui::Ui) -> bool {
    let screen = ui.max_rect();
    ui.painter().rect_filled(
        screen,
        0.0,
        egui::Color32::from_rgba_unmultiplied(125, 18, 18, 155),
    );

    let mut respawn_clicked = false;
    egui::Area::new(egui::Id::unique("death_screen"))
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            ui.vertical_centered(|ui| {
                let (title_rect, _) =
                    ui.allocate_exact_size(egui::vec2(380.0, 44.0), egui::Sense::hover());
                mc_text(
                    ui,
                    title_rect.center(),
                    "Вы погибли!",
                    34.0,
                    egui::Color32::WHITE,
                );

                ui.add_space(28.0);

                if mc_button(ui, egui::vec2(320.0, 44.0), "Возродиться", false) {
                    respawn_clicked = true;
                }
            });
        });

    respawn_clicked
}

pub fn draw_crosshair(
    ui: &mut egui::Ui,
    hotbar: &Hotbar,
    mode: GameMode,
    health: u8,
    hunger: u8,
    hurt_timer: f32,
    icons: &BlockIcons,
) {
    let center = ui.max_rect().center();
    let painter = ui.painter();
    let arm = 9.0;
    let stroke = egui::Stroke::new(2.0, egui::Color32::from_white_alpha(220));

    if mode == GameMode::Spectator {
        return;
    }

    painter.line_segment(
        [
            egui::pos2(center.x - arm, center.y),
            egui::pos2(center.x + arm, center.y),
        ],
        stroke,
    );
    painter.line_segment(
        [
            egui::pos2(center.x, center.y - arm),
            egui::pos2(center.x, center.y + arm),
        ],
        stroke,
    );

    draw_hotbar(ui, hotbar, mode, health, hunger, hurt_timer, icons);
}

pub fn draw_gamemode_switcher(
    ui: &mut egui::Ui,
    selected_mode: GameMode,
    hotbar: &Hotbar,
    health: u8,
    hunger: u8,
    hurt_timer: f32,
    icons: &BlockIcons,
) {
    draw_crosshair(ui, hotbar, selected_mode, health, hunger, hurt_timer, icons);

    egui::Area::new(egui::Id::unique("gamemode_switcher"))
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, -55.0))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            egui::Frame::NONE
                .fill(egui::Color32::from_rgba_unmultiplied(20, 20, 24, 225))
                .stroke(egui::Stroke::new(
                    2.0,
                    egui::Color32::from_rgb(130, 130, 145),
                ))
                .inner_margin(egui::Margin::symmetric(20, 14))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        let title = match selected_mode {
                            GameMode::Survival => "Выживание",
                            GameMode::Creative => "Творческий режим",
                            GameMode::Spectator => "Наблюдатель",
                        };
                        let (t_rect, _) =
                            ui.allocate_exact_size(egui::vec2(260.0, 24.0), egui::Sense::hover());
                        mc_text(
                            ui,
                            t_rect.center(),
                            title,
                            18.0,
                            egui::Color32::from_rgb(255, 255, 160),
                        );

                        ui.add_space(10.0);

                        ui.horizontal(|ui| {
                            let modes = [
                                (GameMode::Survival, "Выживание"),
                                (GameMode::Creative, "Творческий"),
                                (GameMode::Spectator, "Наблюдатель"),
                            ];
                            for (mode, label) in modes {
                                let is_sel = mode == selected_mode;
                                let (rect, _) = ui.allocate_exact_size(
                                    egui::vec2(124.0, 46.0),
                                    egui::Sense::hover(),
                                );
                                let bg = if is_sel {
                                    egui::Color32::from_rgb(95, 115, 165)
                                } else {
                                    egui::Color32::from_rgb(55, 55, 62)
                                };
                                let border = if is_sel {
                                    egui::Stroke::new(2.5, egui::Color32::from_rgb(255, 235, 110))
                                } else {
                                    egui::Stroke::new(1.5, egui::Color32::from_rgb(110, 110, 120))
                                };
                                ui.painter().rect_filled(rect, 2.0, bg);
                                ui.painter().rect_stroke(
                                    rect,
                                    2.0,
                                    border,
                                    egui::StrokeKind::Inside,
                                );
                                mc_text(ui, rect.center(), label, 15.0, egui::Color32::WHITE);
                            }
                        });

                        ui.add_space(8.0);
                        let (h_rect, _) =
                            ui.allocate_exact_size(egui::vec2(260.0, 18.0), egui::Sense::hover());
                        mc_text(
                            ui,
                            h_rect.center(),
                            "[F3 + G] Переключить  |  Отпустите F3",
                            12.0,
                            egui::Color32::from_gray(180),
                        );
                    });
                });
        });
}

pub fn draw_block_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    block: BlockType,
    icons: &BlockIcons,
    size: f32,
) {
    if let Some(tex_id) = icons.get(block) {
        let rect = egui::Rect::from_center_size(center, egui::vec2(size, size));
        painter.image(
            tex_id,
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
    }
}

pub fn draw_durability_bar(painter: &egui::Painter, slot_rect: egui::Rect, stack: ItemStack) {
    let Some(max_dur) = stack.block.max_durability() else {
        return;
    };
    if max_dur == 0 || stack.durability >= max_dur {
        return;
    }

    let ratio = (stack.durability as f32 / max_dur as f32).clamp(0.0, 1.0);
    let pad_x = slot_rect.width() * 0.14;
    let bar_w = slot_rect.width() - pad_x * 2.0;
    let bar_h = 3.5;

    let bg_rect = egui::Rect::from_min_size(
        egui::pos2(slot_rect.left() + pad_x, slot_rect.bottom() - 6.5),
        egui::vec2(bar_w, bar_h),
    );
    painter.rect_filled(bg_rect, 0.0, egui::Color32::BLACK);

    let fill_rect = egui::Rect::from_min_size(
        bg_rect.min,
        egui::vec2((bar_w * ratio).max(1.0), bar_h * 0.65),
    );
    let r = ((1.0 - ratio) * 2.0).clamp(0.0, 1.0);
    let g = (ratio * 2.0).clamp(0.0, 1.0);
    let color = egui::Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, 20);
    painter.rect_filled(fill_rect, 0.0, color);
}

pub fn draw_hotbar(
    ui: &mut egui::Ui,
    hotbar: &Hotbar,
    mode: GameMode,
    health: u8,
    hunger: u8,
    hurt_timer: f32,
    icons: &BlockIcons,
) {
    let slot_size = 44.0;
    let total_w = slot_size * 9.0;

    egui::Area::new(egui::Id::unique("mc_hotbar"))
        .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -14.0))
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            ui.vertical_centered(|ui| {
                if hotbar.drop_notice_timer > 0.0 {
                    let alpha = (hotbar.drop_notice_timer.min(1.0) * 255.0) as u8;
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(total_w, 32.0), egui::Sense::hover());
                    let painter = ui.painter();
                    let bg_alpha = (alpha as f32 * 0.82) as u8;
                    painter.rect_filled(
                        rect,
                        4.0,
                        egui::Color32::from_rgba_unmultiplied(46, 26, 8, bg_alpha),
                    );
                    painter.rect_stroke(
                        rect,
                        4.0,
                        egui::Stroke::new(
                            2.0,
                            egui::Color32::from_rgba_unmultiplied(255, 205, 70, alpha),
                        ),
                        egui::StrokeKind::Inside,
                    );
                    mc_text(
                        ui,
                        rect.center(),
                        hotbar.drop_notice_text,
                        18.0,
                        egui::Color32::from_rgba_unmultiplied(255, 235, 130, alpha),
                    );
                    ui.add_space(4.0);
                }

                if hotbar.pickup_banner_timer > 0.0 {
                    if let Some(active) = hotbar.active_block(mode) {
                        let alpha = (hotbar.pickup_banner_timer.min(1.0) * 255.0) as u8;
                        let (t_rect, _) =
                            ui.allocate_exact_size(egui::vec2(total_w, 22.0), egui::Sense::hover());
                        mc_text(
                            ui,
                            t_rect.center(),
                            active.name_only(),
                            15.0,
                            egui::Color32::from_rgba_unmultiplied(255, 255, 255, alpha),
                        );
                        ui.add_space(4.0);
                    }
                }

                if mode == GameMode::Survival {
                    let armor_pts = hotbar.total_armor_points();
                    if armor_pts > 0 {
                        let (armor_rect, _) =
                            ui.allocate_exact_size(egui::vec2(total_w, 16.0), egui::Sense::hover());
                        let p = ui.painter();
                        for i in 0..10u8 {
                            let icon_x = armor_rect.left() + i as f32 * 18.0;
                            let icon_r = egui::Rect::from_min_size(
                                egui::pos2(icon_x, armor_rect.top()),
                                egui::vec2(15.0, 14.0),
                            );
                            p.rect_filled(icon_r, 2.0, egui::Color32::from_rgb(35, 35, 40));
                            p.rect_stroke(
                                icon_r,
                                2.0,
                                egui::Stroke::new(1.5, egui::Color32::BLACK),
                                egui::StrokeKind::Inside,
                            );

                            let threshold = (i + 1) * 2;
                            if armor_pts >= threshold {
                                p.rect_filled(
                                    icon_r.shrink(2.0),
                                    1.0,
                                    egui::Color32::from_rgb(185, 195, 210),
                                );
                            } else if armor_pts + 1 == threshold {
                                let mut half = icon_r.shrink(2.0);
                                half.max.x = half.center().x;
                                p.rect_filled(half, 1.0, egui::Color32::from_rgb(185, 195, 210));
                            }
                        }
                        ui.add_space(3.0);
                    }

                    let (hp_rect, _) =
                        ui.allocate_exact_size(egui::vec2(total_w, 18.0), egui::Sense::hover());
                    let p = ui.painter();
                    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));

                    for i in 0..10u8 {
                        let hx = hp_rect.left() + i as f32 * 18.0;
                        let shake_y = if health <= 4 || hurt_timer > 0.0 {
                            (((i as f32 * 1.7 + hurt_timer * 40.0).sin()) * 1.5).round()
                        } else {
                            0.0
                        };
                        let r = egui::Rect::from_min_size(
                            egui::pos2(hx, hp_rect.top() + shake_y),
                            egui::vec2(18.0, 18.0),
                        );

                        p.image(icons.heart_container.id(), r, uv, egui::Color32::WHITE);

                        let full_threshold = (i + 1) * 2;
                        if health >= full_threshold {
                            p.image(icons.heart_full.id(), r, uv, egui::Color32::WHITE);
                        } else if health + 1 == full_threshold {
                            p.image(icons.heart_half.id(), r, uv, egui::Color32::WHITE);
                        }
                    }

                    // Сытость — справа от сердец, как в Minecraft. Иконки берутся
                    // из food_*.png; при нуле шкала остаётся пустой.
                    for i in 0..10u8 {
                        let fx = hp_rect.right() - (10 - i) as f32 * 18.0;
                        let r = egui::Rect::from_min_size(
                            egui::pos2(fx, hp_rect.top()),
                            egui::vec2(18.0, 18.0),
                        );
                        p.image(icons.food_empty.id(), r, uv, egui::Color32::WHITE);
                        let full_threshold = (i + 1) * 2;
                        if hunger >= full_threshold {
                            p.image(icons.food_full.id(), r, uv, egui::Color32::WHITE);
                        } else if hunger + 1 == full_threshold {
                            p.image(icons.food_half.id(), r, uv, egui::Color32::WHITE);
                        }
                    }
                    ui.add_space(4.0);
                }

                let (bar_rect, _) =
                    ui.allocate_exact_size(egui::vec2(total_w, slot_size), egui::Sense::hover());
                let painter = ui.painter();

                painter.rect_filled(
                    bar_rect,
                    0.0,
                    egui::Color32::from_rgba_unmultiplied(22, 22, 26, 200),
                );
                painter.rect_stroke(
                    bar_rect,
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::from_rgb(45, 45, 50)),
                    egui::StrokeKind::Outside,
                );

                for idx in 0..9 {
                    let slot_min =
                        egui::pos2(bar_rect.left() + idx as f32 * slot_size, bar_rect.top());
                    let slot_rect =
                        egui::Rect::from_min_size(slot_min, egui::vec2(slot_size, slot_size));

                    painter.rect_stroke(
                        slot_rect.shrink(1.0),
                        0.0,
                        egui::Stroke::new(1.5, egui::Color32::from_rgb(75, 75, 82)),
                        egui::StrokeKind::Inside,
                    );

                    if let Some(stack) = hotbar.display_slot(idx, mode) {
                        draw_block_icon(painter, slot_rect.center(), stack.block, icons, 30.0);

                        if mode == GameMode::Survival {
                            draw_durability_bar(painter, slot_rect, stack);

                            if stack.count > 1 {
                                let count_str = stack.count.to_string();
                                let pos = slot_rect.right_bottom() - egui::vec2(3.5, 2.0);
                                let font = egui::FontId::proportional(16.5);
                                painter.text(
                                    pos + egui::vec2(1.8, 1.8),
                                    egui::Align2::RIGHT_BOTTOM,
                                    &count_str,
                                    font.clone(),
                                    egui::Color32::from_rgb(30, 30, 30),
                                );
                                painter.text(
                                    pos,
                                    egui::Align2::RIGHT_BOTTOM,
                                    &count_str,
                                    font,
                                    egui::Color32::WHITE,
                                );
                            }
                        }
                    }
                }

                let sel_min = egui::pos2(
                    bar_rect.left() + hotbar.selected as f32 * slot_size - 2.0,
                    bar_rect.top() - 2.0,
                );
                let sel_rect = egui::Rect::from_min_size(
                    sel_min,
                    egui::vec2(slot_size + 4.0, slot_size + 4.0),
                );
                painter.rect_stroke(
                    sel_rect,
                    0.0,
                    egui::Stroke::new(3.0, egui::Color32::from_rgb(235, 235, 240)),
                    egui::StrokeKind::Inside,
                );
                painter.rect_stroke(
                    sel_rect.expand(1.0),
                    0.0,
                    egui::Stroke::new(1.5, egui::Color32::BLACK),
                    egui::StrokeKind::Outside,
                );
            });
        });
}

/// Цвет текста сообщения чата по его виду.
fn chat_text_color(kind: ChatKind) -> egui::Color32 {
    match kind {
        ChatKind::Player => egui::Color32::WHITE,
        ChatKind::Info => egui::Color32::from_rgb(225, 225, 225),
        ChatKind::Error => egui::Color32::from_rgb(255, 85, 85),
    }
}

/// Чат в стиле Minecraft: история сообщений слева над хотбаром с тёмной
/// подложкой и полоса ввода во всю ширину экрана внизу.
///
/// Пока чат открыт, видны последние `VISIBLE_LINES` строк (с учётом
/// прокрутки), старые сообщения не исчезают. Закрытый чат показывает
/// только сообщения с оставшимся временем показа и плавно их растворяет.
/// Всё рисуется в одном слое поверх хотбара, чтобы полоса ввода не
/// пряталась под ним.
pub fn draw_chat(ui: &mut egui::Ui, chat: &ChatState) {
    let screen = ui.max_rect();
    let lines: Vec<(&str, ChatKind, u8)> = if chat.open {
        let end = chat.messages.len().saturating_sub(chat.scroll);
        let start = end.saturating_sub(VISIBLE_LINES);
        chat.messages[start..end]
            .iter()
            .map(|m| (m.text.as_str(), m.kind, 255))
            .collect()
    } else {
        chat.messages
            .iter()
            .filter(|m| m.ttl > 0.0)
            .map(|m| {
                let alpha = (m.ttl.clamp(0.0, 1.0) * 255.0) as u8;
                (m.text.as_str(), m.kind, alpha)
            })
            .collect()
    };

    if !chat.open && lines.is_empty() {
        return;
    }

    egui::Area::new(egui::Id::unique("mc_chat"))
        .fixed_pos(screen.min)
        .default_size(screen.size())
        .order(egui::Order::Foreground)
        .interactable(false)
        .show(ui.ctx(), |ui| {
            let p = ui.painter().with_clip_rect(screen);
            let font = egui::FontId::proportional(17.0);
            let line_h = 21.0;

            // История: снизу вверх, новые сообщения ближе к полосе ввода.
            for (idx, (text, kind, alpha)) in lines.iter().rev().take(VISIBLE_LINES).enumerate() {
                let alpha = (*alpha as f32 / 255.0).clamp(0.0, 1.0);
                let galley =
                    p.layout_no_wrap((*text).to_owned(), font.clone(), egui::Color32::WHITE);
                let width = (galley.size().x + 8.0).min(screen.width() * 0.72);
                let bottom = screen.bottom() - 58.0 - idx as f32 * line_h;
                let rect = egui::Rect::from_min_size(
                    egui::pos2(screen.left() + 4.0, bottom - line_h),
                    egui::vec2(width, line_h),
                );
                p.rect_filled(
                    rect,
                    0.0,
                    egui::Color32::from_black_alpha((alpha * 115.0) as u8),
                );
                let color = chat_text_color(*kind);
                let text_color = egui::Color32::from_rgba_unmultiplied(
                    color.r(),
                    color.g(),
                    color.b(),
                    (alpha * 255.0) as u8,
                );
                let pos = rect.left_center() + egui::vec2(4.0, 0.0);
                p.text(
                    pos + egui::vec2(1.0, 1.0),
                    egui::Align2::LEFT_CENTER,
                    *text,
                    font.clone(),
                    egui::Color32::from_black_alpha((alpha * 200.0) as u8),
                );
                p.text(
                    pos,
                    egui::Align2::LEFT_CENTER,
                    *text,
                    font.clone(),
                    text_color,
                );
            }

            // Полоса ввода во всю ширину экрана, как в оригинальном Minecraft.
            if chat.open {
                let bar_h = 28.0;
                let bar = egui::Rect::from_min_max(
                    egui::pos2(screen.left(), screen.bottom() - bar_h),
                    screen.right_bottom(),
                );
                p.rect_filled(bar, 0.0, egui::Color32::from_black_alpha(175));
                let pos = egui::pos2(bar.left() + 8.0, bar.center().y);
                let input_font = egui::FontId::proportional(19.0);
                let input = format!("{}_", chat.input);
                p.text(
                    pos + egui::vec2(1.0, 1.0),
                    egui::Align2::LEFT_CENTER,
                    &input,
                    input_font.clone(),
                    egui::Color32::from_black_alpha(220),
                );
                p.text(
                    pos,
                    egui::Align2::LEFT_CENTER,
                    &input,
                    input_font,
                    egui::Color32::WHITE,
                );
            }
        });
}

/// Отладочный экран F3: строки в левом верхнем углу с тёмной подложкой,
/// моноширинным шрифтом и тенью, как в Minecraft.
pub fn draw_debug_overlay(ui: &mut egui::Ui, lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    let screen = ui.max_rect();
    egui::Area::new(egui::Id::unique("mc_debug_overlay"))
        .anchor(egui::Align2::LEFT_TOP, egui::vec2(2.0, 2.0))
        .order(egui::Order::Foreground)
        .interactable(false)
        .show(ui.ctx(), |ui| {
            let p = ui.painter();
            let font = egui::FontId::monospace(14.0);
            let line_h = 17.0;
            for (idx, line) in lines.iter().enumerate() {
                let galley = p.layout_no_wrap(line.clone(), font.clone(), egui::Color32::WHITE);
                let width = (galley.size().x + 8.0).min(screen.width() - 8.0);
                let y = screen.top() + 2.0 + idx as f32 * line_h;
                let rect = egui::Rect::from_min_size(
                    egui::pos2(screen.left() + 2.0, y),
                    egui::vec2(width, line_h),
                );
                p.rect_filled(rect, 0.0, egui::Color32::from_black_alpha(105));
                let pos = egui::pos2(rect.left() + 3.0, rect.center().y);
                p.text(
                    pos + egui::vec2(1.0, 1.0),
                    egui::Align2::LEFT_CENTER,
                    line,
                    font.clone(),
                    egui::Color32::from_black_alpha(200),
                );
                p.text(
                    pos,
                    egui::Align2::LEFT_CENTER,
                    line,
                    font.clone(),
                    egui::Color32::WHITE,
                );
            }
        });
}
