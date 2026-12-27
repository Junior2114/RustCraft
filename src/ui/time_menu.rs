//! Меню выбора времени суток по F3+T — в стиле меню Minecraft:
//! затемнённый экран, панель с кнопками «Восход», «День», «Вечер», «Ночь».

use crate::game::commands::TIME_PRESETS;
use crate::ui_widgets::{mc_button, mc_text};

/// Что выбрал игрок в меню времени.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeMenuAction {
    None,
    /// Выбран пресет с данным индексом (см. `TIME_PRESETS`).
    Preset(usize),
}

/// Рисует меню времени. `current_time` — текущее время в формате ЧЧ:ММ,
/// `current_preset` — индекс совпадающего пресета (если время с ним совпало).
pub fn draw(
    ctx: &egui::Context,
    current_time: &str,
    current_preset: Option<usize>,
) -> TimeMenuAction {
    let screen = ctx.content_rect();
    let mut action = TimeMenuAction::None;

    egui::Area::new(egui::Id::unique("time_menu_backdrop"))
        .fixed_pos(screen.min)
        .default_size(screen.size())
        .order(egui::Order::Background)
        .interactable(false)
        .show(ctx, |ui| {
            let painter = ui.painter();
            painter.rect_filled(screen, 0.0, egui::Color32::from_black_alpha(170));
        });

    egui::Area::new(egui::Id::unique("time_menu"))
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(egui::Color32::from_rgba_unmultiplied(22, 24, 34, 236))
                .stroke(egui::Stroke::new(
                    2.0,
                    egui::Color32::from_rgb(120, 128, 150),
                ))
                .corner_radius(4)
                .inner_margin(egui::Margin::symmetric(30, 22))
                .show(ui, |ui| {
                    ui.set_width(380.0);
                    ui.vertical_centered(|ui| {
                        let (title_rect, _) =
                            ui.allocate_exact_size(egui::vec2(380.0, 34.0), egui::Sense::hover());
                        mc_text(
                            ui,
                            title_rect.center(),
                            "Время суток",
                            26.0,
                            egui::Color32::from_rgb(255, 250, 220),
                        );
                        ui.add_space(2.0);

                        let (time_rect, _) =
                            ui.allocate_exact_size(egui::vec2(380.0, 22.0), egui::Sense::hover());
                        mc_text(
                            ui,
                            time_rect.center(),
                            &format!("Сейчас: {current_time}"),
                            15.0,
                            egui::Color32::from_gray(190),
                        );
                        ui.add_space(12.0);

                        for (idx, (label, _)) in TIME_PRESETS.iter().enumerate() {
                            let is_current = current_preset == Some(idx);
                            let text = if is_current {
                                format!("{label}  •")
                            } else {
                                (*label).to_owned()
                            };
                            if mc_button(ui, egui::vec2(340.0, 44.0), &text, is_current) {
                                action = TimeMenuAction::Preset(idx);
                            }
                            ui.add_space(6.0);
                        }

                        ui.add_space(6.0);
                        let (hint_rect, _) =
                            ui.allocate_exact_size(egui::vec2(380.0, 18.0), egui::Sense::hover());
                        mc_text(
                            ui,
                            hint_rect.center(),
                            "06:00 · 12:00 · 18:00 · 00:00 — Esc, чтобы закрыть",
                            11.5,
                            egui::Color32::from_gray(150),
                        );
                    });
                });
        });

    action
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_match_day_cycle() {
        assert_eq!(TIME_PRESETS.len(), 4);
        assert!(TIME_PRESETS.iter().any(|(name, _)| *name == "Восход"));
        assert!(TIME_PRESETS.iter().any(|(name, _)| *name == "День"));
        assert!(TIME_PRESETS.iter().any(|(name, _)| *name == "Вечер"));
        assert!(TIME_PRESETS.iter().any(|(name, _)| *name == "Ночь"));
        for (_, value) in TIME_PRESETS {
            assert!((0.0..1.0).contains(&value));
        }
    }
}
