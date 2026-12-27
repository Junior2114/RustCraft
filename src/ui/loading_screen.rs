//! Экран загрузки мира в стиле Minecraft: плиточный фон из земли,
//! заголовок «Загрузка мира», полоса прогресса и название мира.

use super::BlockIcons;
use crate::block::BlockType;

/// Рисует экран загрузки. `progress` — от 0.0 до 1.0.
pub fn draw(
    ctx: &egui::Context,
    icons: &BlockIcons,
    progress: f32,
    world_name: &str,
    detail: &str,
) {
    let screen = ctx.content_rect();
    let progress = progress.clamp(0.0, 1.0);

    egui::Area::new(egui::Id::unique("loading_screen"))
        .fixed_pos(screen.min)
        .default_size(screen.size())
        .order(egui::Order::Background)
        .interactable(false)
        .show(ctx, |ui| {
            let painter = ui.painter().with_clip_rect(screen);

            // Фон — плитка земли 64×64, как в оригинальном экране загрузки.
            if let Some(dirt) = icons.get(BlockType::Dirt) {
                let tile = 64.0;
                let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                let cols = (screen.width() / tile).ceil() as i32 + 1;
                let rows = (screen.height() / tile).ceil() as i32 + 1;
                for row in 0..rows {
                    for col in 0..cols {
                        let rect = egui::Rect::from_min_size(
                            egui::pos2(
                                screen.left() + col as f32 * tile,
                                screen.top() + row as f32 * tile,
                            ),
                            egui::vec2(tile, tile),
                        );
                        painter.image(dirt, rect, uv, egui::Color32::WHITE);
                    }
                }
            } else {
                painter.rect_filled(screen, 0.0, egui::Color32::from_rgb(56, 42, 30));
            }
            // Затемнение, чтобы заголовок и полоса читались на плитке.
            painter.rect_filled(screen, 0.0, egui::Color32::from_black_alpha(150));

            let center = screen.center();

            // Заголовок с тенью.
            let title_font = egui::FontId::proportional(30.0);
            let title_pos = egui::pos2(center.x, center.y - 64.0);
            painter.text(
                title_pos + egui::vec2(2.0, 2.0),
                egui::Align2::CENTER_CENTER,
                "Загрузка мира",
                title_font.clone(),
                egui::Color32::from_rgb(30, 30, 30),
            );
            painter.text(
                title_pos,
                egui::Align2::CENTER_CENTER,
                "Загрузка мира",
                title_font,
                egui::Color32::WHITE,
            );

            // Полоса прогресса 320×12 с рамкой и зелёным заполнением.
            let bar = egui::Rect::from_center_size(
                egui::pos2(center.x, center.y - 16.0),
                egui::vec2(320.0, 12.0),
            );
            painter.rect_filled(bar.expand(2.0), 0.0, egui::Color32::from_rgb(20, 20, 20));
            painter.rect_filled(bar, 0.0, egui::Color32::from_rgb(48, 48, 48));
            let fill_w = (bar.width() * progress).max(0.0);
            if fill_w > 0.0 {
                let fill = egui::Rect::from_min_size(bar.min, egui::vec2(fill_w, bar.height()));
                painter.rect_filled(fill, 0.0, egui::Color32::from_rgb(96, 200, 78));
                // Светлая полоска сверху у заполнения — объём, как у кнопок.
                painter.rect_filled(
                    egui::Rect::from_min_size(fill.min, egui::vec2(fill_w, 3.0)),
                    0.0,
                    egui::Color32::from_rgb(150, 232, 126),
                );
            }
            painter.rect_stroke(
                bar.expand(2.0),
                0.0,
                egui::Stroke::new(2.0, egui::Color32::from_gray(225)),
                egui::StrokeKind::Outside,
            );

            // Название мира и текущий этап загрузки.
            let small_font = egui::FontId::proportional(15.0);
            let name_pos = egui::pos2(center.x, center.y + 24.0);
            painter.text(
                name_pos + egui::vec2(1.5, 1.5),
                egui::Align2::CENTER_CENTER,
                world_name,
                small_font.clone(),
                egui::Color32::from_rgb(25, 25, 25),
            );
            painter.text(
                name_pos,
                egui::Align2::CENTER_CENTER,
                world_name,
                small_font,
                egui::Color32::from_rgb(235, 235, 235),
            );

            let detail_font = egui::FontId::proportional(13.0);
            let detail_pos = egui::pos2(center.x, center.y + 48.0);
            let percent = format!("{detail}  {}%", (progress * 100.0).round() as u32);
            painter.text(
                detail_pos + egui::vec2(1.0, 1.0),
                egui::Align2::CENTER_CENTER,
                &percent,
                detail_font.clone(),
                egui::Color32::from_rgb(25, 25, 25),
            );
            painter.text(
                detail_pos,
                egui::Align2::CENTER_CENTER,
                &percent,
                detail_font,
                egui::Color32::from_gray(190),
            );
        });
}
