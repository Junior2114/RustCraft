use crate::{
    player::GameMode,
    save::GameSettings,
    ui_widgets::{mc_button, mc_slider, mc_text},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseAction {
    None,
    Resume,
    Respawn,
    Quit,
    /// Сохранить мир и выйти в главное меню.
    QuitToMenu,
    CycleGameMode,
    CloseOverlay,
    /// Клик по интерфейсу паузы/настроек (звук `UiClick`, без смены экрана).
    UiClick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum SettingsTab {
    #[default]
    Graphics,
    Performance,
    Controls,
    Sound,
}

#[derive(Default)]
pub struct PauseMenu {
    show_settings: bool,
    active_tab: SettingsTab,
}

impl PauseMenu {
    pub fn reset_page(&mut self) {
        self.show_settings = false;
        self.active_tab = SettingsTab::Graphics;
    }

    fn draw_tab_button(ui: &mut egui::Ui, size: egui::Vec2, label: &str, selected: bool) -> bool {
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        let hovered = response.hovered();

        let bg = if selected {
            egui::Color32::from_rgb(72, 92, 146)
        } else if hovered {
            egui::Color32::from_rgb(58, 62, 78)
        } else {
            egui::Color32::from_rgb(40, 42, 52)
        };

        let painter = ui.painter();
        painter.rect_filled(rect, 7.0, bg);
        if selected {
            // Светлая полоска сверху и золотая черта снизу у активной вкладки.
            let top = egui::Rect::from_min_size(
                rect.min + egui::vec2(7.0, 2.0),
                egui::vec2(rect.width() - 14.0, 2.0),
            );
            painter.rect_filled(top, 1.0, egui::Color32::from_rgb(150, 175, 235));
            let bottom = egui::Rect::from_min_size(
                egui::pos2(rect.left() + 14.0, rect.bottom() - 4.0),
                egui::vec2(rect.width() - 28.0, 2.0),
            );
            painter.rect_filled(bottom, 1.0, egui::Color32::from_rgb(255, 225, 120));
        }
        painter.rect_stroke(
            rect,
            7.0,
            if selected {
                egui::Stroke::new(1.5, egui::Color32::from_rgb(190, 206, 250))
            } else {
                egui::Stroke::new(1.0, egui::Color32::from_rgb(16, 16, 20))
            },
            egui::StrokeKind::Inside,
        );

        let text_color = if selected {
            egui::Color32::from_rgb(255, 255, 200)
        } else if hovered {
            egui::Color32::from_rgb(255, 245, 170)
        } else {
            egui::Color32::from_gray(200)
        };
        mc_text(ui, rect.center(), label, 15.0, text_color);

        response.clicked()
    }

    fn draw_graphics_tab(
        ui: &mut egui::Ui,
        settings: &mut GameSettings,
        col_size: egui::Vec2,
        gap: f32,
    ) {
        // 1-й ряд: Качество теней и Облака
        ui.horizontal(|ui| {
            let shadows_label = if !settings.shadows_enabled {
                "Тени: ВЫКЛ"
            } else {
                match settings.shadow_resolution {
                    1024 => "Тени: Низкие (1024)",
                    2048 => "Тени: Средние (2048)",
                    _ => "Тени: Высокие (4096)",
                }
            };
            if mc_button(ui, col_size, shadows_label, false) {
                if !settings.shadows_enabled {
                    settings.shadows_enabled = true;
                    settings.shadow_resolution = 1024;
                } else if settings.shadow_resolution == 1024 {
                    settings.shadow_resolution = 2048;
                } else if settings.shadow_resolution == 2048 {
                    settings.shadow_resolution = 4096;
                } else {
                    settings.shadows_enabled = false;
                }
            }

            ui.add_space(gap);

            let clouds_label = match settings.cloud_quality {
                0 => "Облака: ВЫКЛ",
                1 => "Облака: Быстро",
                _ => "Облака: Красиво",
            };
            if mc_button(ui, col_size, clouds_label, false) {
                settings.cloud_quality = (settings.cloud_quality + 1) % 3;
            }
        });

        ui.add_space(10.0);

        // 2-й ряд: Туман и Яркость
        ui.horizontal(|ui| {
            let fog_label = if settings.fog_enabled {
                "Туман: ВКЛ"
            } else {
                "Туман: ВЫКЛ"
            };
            if mc_button(ui, col_size, fog_label, false) {
                settings.fog_enabled = !settings.fog_enabled;
            }

            ui.add_space(gap);

            let mut bright_pct = settings.brightness * 100.0;
            let bright_label = match bright_pct.round() as i32 {
                0 => "Яркость: Тускло".to_owned(),
                100 => "Яркость: Ярко".to_owned(),
                v => format!("Яркость: {}%", v),
            };
            mc_slider(
                ui,
                col_size,
                &mut bright_pct,
                0.0,
                100.0,
                5.0,
                &bright_label,
            );
            settings.brightness = bright_pct / 100.0;
        });

        ui.add_space(10.0);

        // 3-й ряд: Частицы и Смена дня и ночи
        ui.horizontal(|ui| {
            let particles_label = if settings.particles_enabled {
                "Частицы: ВКЛ"
            } else {
                "Частицы: ВЫКЛ"
            };
            if mc_button(ui, col_size, particles_label, false) {
                settings.particles_enabled = !settings.particles_enabled;
            }

            ui.add_space(gap);

            let cycle_label = if settings.day_night_cycle {
                "Смена дня и ночи: ВКЛ"
            } else {
                "Смена дня и ночи: ВЫКЛ"
            };
            if mc_button(ui, col_size, cycle_label, false) {
                settings.day_night_cycle = !settings.day_night_cycle;
            }
        });
    }

    fn draw_performance_tab(
        ui: &mut egui::Ui,
        settings: &mut GameSettings,
        col_size: egui::Vec2,
        gap: f32,
    ) {
        // 1-й ряд: Дальность прорисовки и Частота кадров
        ui.horizontal(|ui| {
            let mut rd_f32 = settings.render_distance as f32;
            let rd_label = format!("Прорисовка: {} чанков", settings.render_distance);
            mc_slider(ui, col_size, &mut rd_f32, 2.0, 24.0, 1.0, &rd_label);
            settings.render_distance = rd_f32.round() as i32;

            ui.add_space(gap);

            let mut fps_f32 = settings.max_fps as f32;
            let fps_label = if settings.max_fps >= 240 {
                "Частота кадров: Максимум".to_owned()
            } else {
                format!("Частота кадров: {} FPS", settings.max_fps)
            };
            mc_slider(ui, col_size, &mut fps_f32, 30.0, 240.0, 10.0, &fps_label);
            settings.max_fps = fps_f32.round() as u32;
        });

        ui.add_space(10.0);

        // 2-й ряд: Вертикальная синхронизация (VSync)
        ui.horizontal(|ui| {
            let vsync_label = if settings.vsync {
                "VSync: ВКЛ"
            } else {
                "VSync: ВЫКЛ"
            };
            if mc_button(ui, col_size, vsync_label, false) {
                settings.vsync = !settings.vsync;
            }
        });
    }

    fn draw_controls_tab(
        ui: &mut egui::Ui,
        settings: &mut GameSettings,
        col_size: egui::Vec2,
        gap: f32,
    ) {
        // 1-й ряд: Поле зрения (FOV) и Чувствительность мыши
        ui.horizontal(|ui| {
            let fov_label = match settings.fov.round() as i32 {
                75 => "Поле зрения: Нормальное".to_owned(),
                110 => "Поле зрения: Quake Pro".to_owned(),
                v => format!("Поле зрения: {}°", v),
            };
            mc_slider(
                ui,
                col_size,
                &mut settings.fov,
                50.0,
                110.0,
                1.0,
                &fov_label,
            );

            ui.add_space(gap);

            let mut sens_pct = settings.mouse_sensitivity * 100.0;
            let sens_label = format!("Чувствительность: {}%", sens_pct.round() as i32);
            mc_slider(ui, col_size, &mut sens_pct, 20.0, 200.0, 5.0, &sens_label);
            settings.mouse_sensitivity = sens_pct / 100.0;
        });

        ui.add_space(10.0);

        // 2-й ряд: Покачивание камеры и инверсия мыши по Y
        ui.horizontal(|ui| {
            let bob_label = if settings.view_bobbing {
                "Покачивание камеры: ВКЛ"
            } else {
                "Покачивание камеры: ВЫКЛ"
            };
            if mc_button(ui, col_size, bob_label, false) {
                settings.view_bobbing = !settings.view_bobbing;
            }

            ui.add_space(gap);

            let invert_label = if settings.invert_mouse_y {
                "Инверсия мыши по Y: ВКЛ"
            } else {
                "Инверсия мыши по Y: ВЫКЛ"
            };
            if mc_button(ui, col_size, invert_label, false) {
                settings.invert_mouse_y = !settings.invert_mouse_y;
            }
        });
    }
    fn draw_sound_tab(
        ui: &mut egui::Ui,
        settings: &mut GameSettings,
        col_size: egui::Vec2,
        gap: f32,
    ) {
        // Громкость синтезированных звуков (0..100%).
        let mut vol_pct = settings.volume * 100.0;
        let vol_label = if vol_pct.round() as i32 >= 100 {
            "Звук: Максимум".to_owned()
        } else if vol_pct.round() as i32 <= 0 {
            "Звук: Отключён".to_owned()
        } else {
            format!("Звук: {}%", vol_pct.round() as i32)
        };
        let full = egui::vec2(col_size.x * 2.0 + gap, col_size.y);
        mc_slider(ui, full, &mut vol_pct, 0.0, 100.0, 5.0, &vol_label);
        settings.volume = (vol_pct / 100.0).clamp(0.0, 1.0);
    }

    /// Вся страница настроек (заголовок, вкладки, карточка, кнопки).
    /// Используется и в паузе, и в главном меню.
    fn draw_settings_body(&mut self, ui: &mut egui::Ui, settings: &mut GameSettings) {
        let content_w = 662.0;
        let col_size = egui::vec2(306.0, 42.0);
        let gap = 14.0;

        // Заголовок и декоративная линия под ним.
        let (title_rect, _) =
            ui.allocate_exact_size(egui::vec2(content_w, 36.0), egui::Sense::hover());
        mc_text(
            ui,
            title_rect.center(),
            "Настройки",
            26.0,
            egui::Color32::from_rgb(255, 250, 215),
        );
        let (line_rect, _) =
            ui.allocate_exact_size(egui::vec2(content_w, 8.0), egui::Sense::hover());
        let mid_y = line_rect.center().y;
        let painter = ui.painter();
        painter.line_segment(
            [line_rect.left_top(), line_rect.right_top()],
            egui::Stroke::new(1.0, egui::Color32::from_rgb(64, 68, 86)),
        );
        painter.line_segment(
            [
                egui::pos2(line_rect.center().x - 70.0, mid_y),
                egui::pos2(line_rect.center().x + 70.0, mid_y),
            ],
            egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 225, 120)),
        );

        ui.add_space(10.0);

        // Панель вкладок: ровные промежутки без
        // стандартных отступов egui.
        let tab_w = 158.0;
        let tab_h = 36.0;
        let tab_gap = 10.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if Self::draw_tab_button(
                ui,
                egui::vec2(tab_w, tab_h),
                "Графика",
                self.active_tab == SettingsTab::Graphics,
            ) {
                self.active_tab = SettingsTab::Graphics;
            }
            ui.add_space(tab_gap);
            if Self::draw_tab_button(
                ui,
                egui::vec2(tab_w, tab_h),
                "Производительность",
                self.active_tab == SettingsTab::Performance,
            ) {
                self.active_tab = SettingsTab::Performance;
            }
            ui.add_space(tab_gap);
            if Self::draw_tab_button(
                ui,
                egui::vec2(tab_w, tab_h),
                "Камера и управление",
                self.active_tab == SettingsTab::Controls,
            ) {
                self.active_tab = SettingsTab::Controls;
            }
            ui.add_space(tab_gap);
            if Self::draw_tab_button(
                ui,
                egui::vec2(tab_w, tab_h),
                "Звук",
                self.active_tab == SettingsTab::Sound,
            ) {
                self.active_tab = SettingsTab::Sound;
            }
        });

        ui.add_space(14.0);

        // Карточка с настройками активной вкладки.
        egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(33, 35, 45, 235))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(70, 75, 94)))
            .corner_radius(10)
            .inner_margin(egui::Margin::symmetric(18, 22))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                match self.active_tab {
                    SettingsTab::Graphics => {
                        Self::draw_graphics_tab(ui, settings, col_size, gap);
                    }
                    SettingsTab::Performance => {
                        Self::draw_performance_tab(ui, settings, col_size, gap);
                    }
                    SettingsTab::Controls => {
                        Self::draw_controls_tab(ui, settings, col_size, gap);
                    }
                    SettingsTab::Sound => {
                        Self::draw_sound_tab(ui, settings, col_size, gap);
                    }
                }
            });

        ui.add_space(16.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(73.0);
            if mc_button(ui, egui::vec2(300.0, 42.0), "Сбросить настройки", false)
            {
                *settings = GameSettings::default();
                crate::save::save_settings(settings);
            }
            ui.add_space(16.0);
            if mc_button(ui, egui::vec2(200.0, 42.0), "Готово", false) {
                crate::save::save_settings(settings);
                self.show_settings = false;
            }
        });
    }

    /// Открыть страницу настроек (например, из главного меню).
    pub fn open_settings(&mut self) {
        self.show_settings = true;
    }

    pub fn is_settings_open(&self) -> bool {
        self.show_settings
    }

    /// Рисует только экран настроек поверх затемнённого фона (главное меню).
    /// Возвращает `true`, когда игрок нажал «Готово».
    pub fn draw_settings_only(&mut self, ctx: &egui::Context, settings: &mut GameSettings) -> bool {
        let screen_rect = ctx.content_rect();
        egui::Area::new(egui::Id::unique("pause_backdrop"))
            .fixed_pos(screen_rect.min)
            .default_size(screen_rect.size())
            .order(egui::Order::Background)
            .show(ctx, |ui| {
                ui.painter()
                    .rect_filled(screen_rect, 0.0, egui::Color32::from_black_alpha(165));
            });
        egui::Area::new(egui::Id::unique("pause_center"))
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(20, 21, 27, 232))
                    .stroke(egui::Stroke::new(
                        2.0,
                        egui::Color32::from_rgb(118, 124, 148),
                    ))
                    .corner_radius(12)
                    .inner_margin(egui::Margin::symmetric(30, 22))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            self.draw_settings_body(ui, settings);
                        });
                    });
            });
        !self.show_settings
    }

    pub fn draw(
        &mut self,
        ctx: &egui::Context,
        player_pos: [f32; 3],
        loaded_chunks: usize,
        settings: &mut GameSettings,
        game_mode: GameMode,
    ) -> PauseAction {
        let mut action = PauseAction::None;
        let screen_rect = ctx.content_rect();

        egui::Area::new(egui::Id::unique("pause_backdrop"))
            .fixed_pos(screen_rect.min)
            .default_size(screen_rect.size())
            .order(egui::Order::Background)
            .show(ctx, |ui| {
                ui.painter()
                    .rect_filled(screen_rect, 0.0, egui::Color32::from_black_alpha(165));
            });

        egui::Area::new(egui::Id::unique("pause_center"))
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(20, 21, 27, 232))
                    .stroke(egui::Stroke::new(
                        2.0,
                        egui::Color32::from_rgb(118, 124, 148),
                    ))
                    .corner_radius(12)
                    .inner_margin(egui::Margin::symmetric(30, 22))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            if !self.show_settings {
                                let (title_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(360.0, 32.0),
                                    egui::Sense::hover(),
                                );
                                mc_text(
                                    ui,
                                    title_rect.center(),
                                    "Меню игры",
                                    24.0,
                                    egui::Color32::WHITE,
                                );

                                let (coords_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(420.0, 24.0),
                                    egui::Sense::hover(),
                                );
                                mc_text(
                                    ui,
                                    coords_rect.center(),
                                    &format!(
                                        "XYZ: {:.1} / {:.1} / {:.1}   |   Чанков: {}",
                                        player_pos[0], player_pos[1], player_pos[2], loaded_chunks
                                    ),
                                    14.0,
                                    egui::Color32::from_gray(190),
                                );

                                ui.add_space(20.0);

                                let btn_size = egui::vec2(360.0, 42.0);

                                if mc_button(ui, btn_size, "Вернуться в игру", false)
                                {
                                    action = PauseAction::Resume;
                                }

                                ui.add_space(10.0);

                                if mc_button(ui, btn_size, "Настройки...", false) {
                                    self.show_settings = true;
                                }

                                ui.add_space(10.0);

                                let mode_label = format!(
                                    "Режим игры: {}",
                                    match game_mode {
                                        GameMode::Survival => "Выживание",
                                        GameMode::Creative => "Творческий",
                                        GameMode::Spectator => "Наблюдатель",
                                    }
                                );
                                if mc_button(ui, btn_size, &mode_label, false) {
                                    action = PauseAction::CycleGameMode;
                                }

                                ui.add_space(10.0);

                                if mc_button(ui, btn_size, "Сохранить и выйти в меню", true)
                                {
                                    action = PauseAction::QuitToMenu;
                                }
                            } else {
                                self.draw_settings_body(ui, settings);
                            }
                        });
                    });
            });

        // Звук клика интерфейса: завершённый клик ЛКМ (нажатие + отпускание),
        // который не превратился в другое действие. `button_clicked`
        // требует реального press+release (`click: Some(_)`), поэтому фальшивый
        // release от тач-кнопки паузы не порождает звук клика сам по себе.
        if action == PauseAction::None
            && ctx.input(|i| i.pointer.button_clicked(egui::PointerButton::Primary))
        {
            action = PauseAction::UiClick;
        }

        action
    }
}
