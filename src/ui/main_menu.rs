//! Главное меню игры в стиле Minecraft: движущаяся панорама на фоне,
//! заголовок, список миров, создание и удаление миров, настройки.

use super::BlockIcons;
use crate::{
    chunk::WorldType,
    pause_menu::PauseMenu,
    player::GameMode,
    save::{self, GameSettings, WorldInfo},
    ui_widgets::{mc_button, mc_text},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MainMenuAction {
    None,
    /// Начать игру в мире с данным id (`""` — основной мир).
    Play {
        id: String,
        fresh: bool,
    },
    Quit,
    UiClick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Title,
    Worlds,
    Create,
    Delete,
}

pub struct MainMenu {
    page: Page,
    worlds: Vec<WorldInfo>,
    worlds_dirty: bool,
    create_name: String,
    create_mode: GameMode,
    create_kind: WorldType,
    /// Поле «Семя мира»: число, текст (хешируется) или пусто — случайное.
    create_seed: String,
    delete_target: Option<WorldInfo>,
    settings: PauseMenu,
    /// Момент (в секундах глобального времени egui), с которого началось
    /// текущее воспроизведение панорамы. 0.0 — ещё не инициализировано.
    panorama_start: f64,
}

impl Default for MainMenu {
    fn default() -> Self {
        Self {
            page: Page::Title,
            worlds: Vec::new(),
            worlds_dirty: true,
            create_name: String::new(),
            create_mode: GameMode::Survival,
            create_kind: WorldType::Natural,
            create_seed: String::new(),
            delete_target: None,
            settings: PauseMenu::default(),
            panorama_start: 0.0,
        }
    }
}

fn mode_name(mode: GameMode) -> &'static str {
    match mode {
        GameMode::Survival => "Выживание",
        GameMode::Creative => "Творческий",
        GameMode::Spectator => "Наблюдатель",
    }
}

fn mode_color(mode: GameMode) -> egui::Color32 {
    match mode {
        GameMode::Survival => egui::Color32::from_rgb(120, 214, 130),
        GameMode::Creative => egui::Color32::from_rgb(130, 182, 255),
        GameMode::Spectator => egui::Color32::from_rgb(190, 190, 205),
    }
}

fn mode_hint(mode: GameMode) -> &'static str {
    match mode {
        GameMode::Survival => "Здоровье, голод и ресурсы",
        GameMode::Creative => "Полёт и бесконечные блоки",
        GameMode::Spectator => "Полёт сквозь блоки",
    }
}

fn kind_hint(kind: WorldType) -> &'static str {
    match kind {
        WorldType::Natural => "Холмы, пещеры, деревья, реки",
        WorldType::Flat => "Трава, земля, камень и бедрок",
    }
}

/// Разбирает поле «Семя мира»: число (включая отрицательные) или
/// произвольный текст, превращаемый в число хешем, как в Minecraft.
/// Пустая строка — «случайное семя» (`None`).
fn parse_seed_input(input: &str) -> Option<u32> {
    let text = input.trim();
    if text.is_empty() {
        return None;
    }
    if let Ok(value) = text.parse::<i64>() {
        return Some(value as u32);
    }
    let mut hash: u32 = 2_166_136_261;
    for byte in text.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(16_777_619);
    }
    Some(hash)
}

/// Дата в формате ДД.ММ.ГГГГ по секундам с эпохи (UTC).
fn format_date(secs: u64) -> String {
    if secs == 0 {
        return "—".to_owned();
    }
    let days = (secs / 86_400) as i64;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    if month <= 2 {
        year += 1;
    }
    format!("{day:02}.{month:02}.{year:04}")
}

/// Текст с тенью, выровненный по левому краю.
fn mc_text_left(ui: &mut egui::Ui, pos: egui::Pos2, text: &str, size: f32, color: egui::Color32) {
    let font = egui::FontId::proportional(size);
    let painter = ui.painter();
    painter.text(
        pos + egui::vec2(1.5, 1.5),
        egui::Align2::LEFT_CENTER,
        text,
        font.clone(),
        egui::Color32::from_rgb(18, 18, 22),
    );
    painter.text(pos, egui::Align2::LEFT_CENTER, text, font, color);
}

/// Подпись раздела слева.
fn section_label(ui: &mut egui::Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(640.0, 22.0), egui::Sense::hover());
    mc_text_left(
        ui,
        egui::pos2(rect.left() + 6.0, rect.center().y),
        text,
        14.0,
        egui::Color32::from_gray(190),
    );
}

/// Карточка выбора (режим игры или тип мира) с иконкой, названием и
/// описанием. Выбранная карточка подсвечена золотой рамкой и галочкой.
fn option_card(
    ui: &mut egui::Ui,
    size: egui::Vec2,
    selected: bool,
    icon: Option<egui::TextureId>,
    title: &str,
    desc: &str,
    accent: egui::Color32,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();

    let bg = if pressed {
        egui::Color32::from_rgb(40, 46, 66)
    } else if selected {
        egui::Color32::from_rgb(54, 66, 100)
    } else if hovered {
        egui::Color32::from_rgb(46, 52, 72)
    } else {
        egui::Color32::from_rgb(28, 31, 42)
    };
    let border = if selected {
        egui::Color32::from_rgb(255, 222, 128)
    } else if hovered {
        egui::Color32::from_rgb(150, 164, 204)
    } else {
        egui::Color32::from_rgb(74, 80, 100)
    };

    let painter = ui.painter();
    painter.rect_filled(rect, 6.0, bg);
    painter.rect_stroke(
        rect,
        6.0,
        egui::Stroke::new(if selected { 2.5 } else { 1.5 }, border),
        egui::StrokeKind::Inside,
    );
    // Мягкий блик сверху.
    painter.line_segment(
        [
            rect.left_top() + egui::vec2(5.0, 2.0),
            egui::pos2(rect.right() - 5.0, rect.top() + 2.0),
        ],
        egui::Stroke::new(
            1.0,
            egui::Color32::from_white_alpha(if hovered || selected { 36 } else { 16 }),
        ),
    );

    let text_left = if let Some(tex) = icon {
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(rect.left() + 34.0, rect.center().y),
            egui::vec2(36.0, 36.0),
        );
        painter.image(
            tex,
            icon_rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
        rect.left() + 62.0
    } else {
        rect.left() + 16.0
    };

    let title_y = rect.top() + 10.0;
    let desc_y = rect.top() + 33.0;
    let title_color = if selected {
        accent
    } else if hovered {
        egui::Color32::from_rgb(255, 252, 220)
    } else {
        egui::Color32::WHITE
    };
    let title_font = egui::FontId::proportional(17.0);
    let desc_font = egui::FontId::proportional(12.0);
    painter.text(
        egui::pos2(text_left + 1.5, title_y + 1.0 + 1.5),
        egui::Align2::LEFT_TOP,
        title,
        title_font.clone(),
        egui::Color32::from_rgb(16, 16, 20),
    );
    painter.text(
        egui::pos2(text_left, title_y + 1.0),
        egui::Align2::LEFT_TOP,
        title,
        title_font,
        title_color,
    );
    painter.text(
        egui::pos2(text_left + 1.0, desc_y + 1.0 + 1.0),
        egui::Align2::LEFT_TOP,
        desc,
        desc_font.clone(),
        egui::Color32::from_rgb(14, 14, 18),
    );
    painter.text(
        egui::pos2(text_left, desc_y + 1.0),
        egui::Align2::LEFT_TOP,
        desc,
        desc_font,
        egui::Color32::from_gray(170),
    );

    if selected {
        // Галочка выбора в правом верхнем углу карточки.
        let c = egui::pos2(rect.right() - 16.0, rect.top() + 15.0);
        painter.circle_filled(c, 7.5, accent);
        painter.line_segment(
            [c + egui::vec2(-3.6, 0.0), c + egui::vec2(-1.0, 2.6)],
            egui::Stroke::new(1.8, egui::Color32::from_rgb(18, 20, 26)),
        );
        painter.line_segment(
            [c + egui::vec2(-1.0, 2.6), c + egui::vec2(3.8, -2.6)],
            egui::Stroke::new(1.8, egui::Color32::from_rgb(18, 20, 26)),
        );
    }

    response.clicked()
}

impl MainMenu {
    /// Возвращает меню на главный экран и помечает список миров к обновлению.
    pub fn open_title(&mut self) {
        self.page = Page::Title;
        self.worlds_dirty = true;
        self.settings.reset_page();
        // При каждом возврате в меню панорама начинается с самого начала.
        self.panorama_start = 0.0;
    }

    pub fn refresh_worlds(&mut self) {
        self.worlds = save::list_worlds();
        self.worlds_dirty = false;
    }

    /// Движущаяся панорама на весь экран, как в оригинальном Minecraft:
    /// 6 кадров `panorama_0..5.png` плывут справа налево широкой лентой.
    ///
    /// Кадры сжаты по горизонтали (а не квадратные), поэтому в экран
    /// попадает больше панорамы — вид «широким углом», с большим FOV,
    /// как у ванильной панорамы. Плюс лёгкое покачивание по вертикали.
    fn draw_panorama(ctx: &egui::Context, screen_rect: egui::Rect, icons: &BlockIcons, start: f64) {
        egui::Area::new(egui::Id::unique("main_menu_backdrop"))
            .fixed_pos(screen_rect.min)
            .default_size(screen_rect.size())
            .order(egui::Order::Background)
            .show(ctx, |ui| {
                let painter = ui.painter().with_clip_rect(screen_rect);
                if let Some(first) = icons.panorama.first() {
                    let time = (ctx.input(|i| i.time) - start) as f32;
                    let n = icons.panorama.len() as f32;
                    // Высота кадра больше экрана, а ширина сжата до 0.62
                    // высоты: в кадре ~2.7 кадра панорамы — широкий угол.
                    // Более широкий угол (меньший tile_w) и чуть большая
                    // высота, чтобы при покачивании не было пустых краёв.
                    let tile_h = screen_rect.height() * 1.15;
                    let tile_w = tile_h * 0.45;
                    let total = tile_w * n;
                    // Медленный ход: один кадр панорамы за ~20 секунд.
                    let offset = (time * tile_w * 0.05).rem_euclid(total);
                    let start_x = screen_rect.left() - offset.rem_euclid(tile_w);
                    let first_idx = (offset / tile_w).floor() as i64;
                    let bob = (time * 0.13).sin() * screen_rect.height() * 0.006;
                    let y = screen_rect.center().y - tile_h * 0.5 + bob;
                    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                    let count = (screen_rect.width() / tile_w).ceil() as i64 + 2;
                    for k in 0..count {
                        let idx = (first_idx + k).rem_euclid(n as i64) as usize;
                        let handle = icons.panorama.get(idx).unwrap_or(first);
                        let rect = egui::Rect::from_min_size(
                            egui::pos2(start_x + k as f32 * tile_w, y),
                            egui::vec2(tile_w, tile_h),
                        );
                        painter.image(handle.id(), rect, uv, egui::Color32::WHITE);
                    }
                }
                // Затемнение, чтобы надписи читались на любом кадре панорамы.
                painter.rect_filled(screen_rect, 0.0, egui::Color32::from_black_alpha(118));
            });
    }

    fn draw_title(&mut self, ui: &mut egui::Ui) -> MainMenuAction {
        let mut action = MainMenuAction::None;

        // Крупный логотип с обводкой и тенью, как вывеска Minecraft.
        let (logo_rect, _) = ui.allocate_exact_size(egui::vec2(620.0, 112.0), egui::Sense::hover());
        let painter = ui.painter();
        let font = egui::FontId::proportional(74.0);
        let center = logo_rect.center() - egui::vec2(0.0, 12.0);
        for (dx, dy) in [
            (-4.0, 0.0),
            (4.0, 0.0),
            (0.0, -4.0),
            (0.0, 4.0),
            (-3.0, -3.0),
            (3.0, -3.0),
            (-3.0, 3.0),
            (3.0, 3.0),
        ] {
            painter.text(
                center + egui::vec2(dx, dy),
                egui::Align2::CENTER_CENTER,
                "RUSTCRAFT",
                font.clone(),
                egui::Color32::from_rgb(20, 20, 24),
            );
        }
        painter.text(
            center + egui::vec2(0.0, 6.0),
            egui::Align2::CENTER_CENTER,
            "RUSTCRAFT",
            font.clone(),
            egui::Color32::from_rgb(92, 92, 102),
        );
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            "RUSTCRAFT",
            font,
            egui::Color32::from_rgb(250, 250, 250),
        );
        // Жёлтая «фирменная» надпись, как splash text в Minecraft.
        let splash = "Теперь с мирами!";
        let splash_pos = egui::pos2(logo_rect.center().x + 172.0, logo_rect.center().y + 22.0);
        painter.text(
            splash_pos + egui::vec2(2.0, 2.0),
            egui::Align2::CENTER_CENTER,
            splash,
            egui::FontId::proportional(18.0),
            egui::Color32::from_rgb(40, 32, 0),
        );
        painter.text(
            splash_pos,
            egui::Align2::CENTER_CENTER,
            splash,
            egui::FontId::proportional(18.0),
            egui::Color32::from_rgb(255, 232, 70),
        );

        ui.add_space(58.0);

        let btn = egui::vec2(420.0, 46.0);
        if mc_button(ui, btn, "Одиночная игра", false) {
            self.worlds_dirty = true;
            self.page = Page::Worlds;
            action = MainMenuAction::UiClick;
        }
        ui.add_space(12.0);
        if mc_button(ui, btn, "Настройки...", false) {
            self.settings.open_settings();
            action = MainMenuAction::UiClick;
        }
        ui.add_space(12.0);
        if mc_button(ui, btn, "Выход", false) {
            action = MainMenuAction::Quit;
        }

        ui.add_space(34.0);
        let (footer_rect, _) =
            ui.allocate_exact_size(egui::vec2(620.0, 20.0), egui::Sense::hover());
        mc_text(
            ui,
            footer_rect.center(),
            "RustCraft 1.0 — сделано на Rust",
            13.0,
            egui::Color32::from_gray(185),
        );

        action
    }

    fn draw_worlds(&mut self, ui: &mut egui::Ui, icons: &BlockIcons) -> MainMenuAction {
        let mut action = MainMenuAction::None;
        if self.worlds_dirty {
            self.refresh_worlds();
        }

        let (title_rect, _) = ui.allocate_exact_size(egui::vec2(660.0, 40.0), egui::Sense::hover());
        mc_text(
            ui,
            title_rect.center(),
            "Выберите мир",
            28.0,
            egui::Color32::from_rgb(255, 250, 220),
        );
        ui.add_space(10.0);

        let worlds = self.worlds.clone();
        let mut play_world: Option<String> = None;
        let mut delete_world: Option<WorldInfo> = None;
        if worlds.is_empty() {
            let (empty_rect, _) =
                ui.allocate_exact_size(egui::vec2(640.0, 120.0), egui::Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(empty_rect, 8.0, egui::Color32::from_rgb(24, 27, 37));
            painter.rect_stroke(
                empty_rect,
                8.0,
                egui::Stroke::new(1.5, egui::Color32::from_rgb(70, 76, 96)),
                egui::StrokeKind::Inside,
            );
            mc_text(
                ui,
                empty_rect.center() - egui::vec2(0.0, 14.0),
                "Миров пока нет",
                20.0,
                egui::Color32::from_rgb(240, 236, 210),
            );
            mc_text(
                ui,
                empty_rect.center() + egui::vec2(0.0, 18.0),
                "Нажмите «Создать новый мир», чтобы начать игру.",
                14.0,
                egui::Color32::from_gray(175),
            );
        } else {
            egui::ScrollArea::vertical()
                .max_height(320.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    for world in &worlds {
                        match Self::draw_world_row(ui, world, icons) {
                            RowAction::None => {}
                            RowAction::Play => play_world = Some(world.id.clone()),
                            RowAction::Delete => delete_world = Some(world.clone()),
                        }
                    }
                });
        }
        if let Some(id) = play_world {
            action = MainMenuAction::Play { id, fresh: false };
        }
        if let Some(world) = delete_world {
            self.delete_target = Some(world);
            self.page = Page::Delete;
            action = MainMenuAction::UiClick;
        }

        ui.add_space(14.0);
        if mc_button(ui, egui::vec2(640.0, 42.0), "+ Создать новый мир", false) {
            self.create_name = "Новый мир".to_owned();
            self.create_mode = GameMode::Survival;
            self.create_kind = WorldType::Natural;
            self.create_seed.clear();
            self.page = Page::Create;
            action = MainMenuAction::UiClick;
        }
        ui.add_space(8.0);
        if mc_button(ui, egui::vec2(640.0, 38.0), "Назад", false) {
            self.page = Page::Title;
            action = MainMenuAction::UiClick;
        }
        action
    }

    fn draw_world_row(ui: &mut egui::Ui, world: &WorldInfo, icons: &BlockIcons) -> RowAction {
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(640.0, 70.0), egui::Sense::click());
        let hovered = response.hovered();

        let del_rect = egui::Rect::from_center_size(
            egui::pos2(rect.right() - 50.0, rect.center().y),
            egui::vec2(80.0, 30.0),
        );
        let del_response = ui.interact(
            del_rect,
            ui.make_persistent_id(("del_world", &world.id)),
            egui::Sense::click(),
        );
        let del_hovered = del_response.hovered();
        let play_hover = hovered && !del_hovered;

        let bg = if play_hover {
            egui::Color32::from_rgb(58, 66, 92)
        } else if hovered {
            egui::Color32::from_rgb(38, 42, 56)
        } else {
            egui::Color32::from_rgb(28, 31, 42)
        };
        let border = if play_hover {
            egui::Color32::from_rgb(255, 222, 130)
        } else {
            egui::Color32::from_rgb(74, 80, 100)
        };

        let painter = ui.painter();
        painter.rect_filled(rect, 7.0, bg);
        painter.rect_stroke(
            rect,
            7.0,
            egui::Stroke::new(if play_hover { 2.0 } else { 1.5 }, border),
            egui::StrokeKind::Inside,
        );
        // Цветная полоска слева: цвет режима мира.
        painter.rect_filled(
            egui::Rect::from_min_size(rect.min + egui::vec2(5.0, 8.0), egui::vec2(4.0, 54.0)),
            2.0,
            mode_color(world.mode),
        );

        // Иконка мира: блок травы для обычного, бедрок для плоского.
        let icon_block = match world.kind {
            WorldType::Natural => crate::block::BlockType::Grass,
            WorldType::Flat => crate::block::BlockType::Bedrock,
        };
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(rect.left() + 44.0, rect.center().y),
            egui::vec2(42.0, 42.0),
        );
        if let Some(tex) = icons.get(icon_block) {
            painter.image(
                tex,
                icon_rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        painter.rect_stroke(
            icon_rect.expand(1.0),
            4.0,
            egui::Stroke::new(1.0, egui::Color32::from_black_alpha(160)),
            egui::StrokeKind::Outside,
        );

        // Название мира.
        painter.text(
            rect.left_top() + egui::vec2(76.0 + 1.5, 11.0 + 1.5),
            egui::Align2::LEFT_TOP,
            &world.name,
            egui::FontId::proportional(19.0),
            egui::Color32::from_rgb(16, 16, 20),
        );
        painter.text(
            rect.left_top() + egui::vec2(76.0, 11.0),
            egui::Align2::LEFT_TOP,
            &world.name,
            egui::FontId::proportional(19.0),
            if play_hover {
                egui::Color32::from_rgb(255, 250, 190)
            } else {
                egui::Color32::WHITE
            },
        );

        // Строка сведений: цветная метка режима, тип мира и дата.
        let info_y = rect.top() + 44.0;
        let mode_font = egui::FontId::proportional(12.5);
        let mode_text = mode_name(world.mode);
        let mode_galley = painter.layout_no_wrap(
            mode_text.to_owned(),
            mode_font.clone(),
            mode_color(world.mode),
        );
        let pill_w = mode_galley.size().x + 22.0;
        let pill_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + 76.0, info_y - 10.0),
            egui::vec2(pill_w, 20.0),
        );
        painter.rect_filled(pill_rect, 10.0, egui::Color32::from_rgb(22, 26, 36));
        painter.rect_stroke(
            pill_rect,
            10.0,
            egui::Stroke::new(1.0, mode_color(world.mode)),
            egui::StrokeKind::Inside,
        );
        painter.circle_filled(
            egui::pos2(pill_rect.left() + 9.0, pill_rect.center().y),
            3.0,
            mode_color(world.mode),
        );
        painter.galley(
            egui::pos2(
                pill_rect.left() + 15.0,
                pill_rect.center().y - mode_galley.size().y * 0.5,
            ),
            mode_galley,
            egui::Color32::WHITE,
        );

        let kind_text = match world.kind {
            WorldType::Natural => "Обычный мир",
            WorldType::Flat => "Плоский мир",
        };
        painter.text(
            egui::pos2(pill_rect.right() + 12.0, info_y),
            egui::Align2::LEFT_CENTER,
            format!("{kind_text} · Семя: {}", world.seed),
            egui::FontId::proportional(12.5),
            egui::Color32::from_rgb(205, 210, 225),
        );
        painter.text(
            egui::pos2(del_rect.left() - 14.0, info_y),
            egui::Align2::RIGHT_CENTER,
            format_date(world.last_played),
            egui::FontId::proportional(12.0),
            egui::Color32::from_gray(150),
        );

        // Кнопка удаления.
        let del_bg = if del_hovered {
            egui::Color32::from_rgb(158, 62, 62)
        } else {
            egui::Color32::from_rgb(84, 44, 50)
        };
        painter.rect_filled(del_rect, 5.0, del_bg);
        painter.rect_stroke(
            del_rect,
            5.0,
            egui::Stroke::new(
                1.5,
                if del_hovered {
                    egui::Color32::from_rgb(255, 180, 180)
                } else {
                    egui::Color32::from_rgb(20, 14, 14)
                },
            ),
            egui::StrokeKind::Inside,
        );
        mc_text(
            ui,
            del_rect.center(),
            "Удалить",
            13.5,
            egui::Color32::from_rgb(255, 220, 220),
        );

        if del_response.clicked() {
            RowAction::Delete
        } else if response.clicked() {
            RowAction::Play
        } else {
            RowAction::None
        }
    }

    fn draw_create(&mut self, ui: &mut egui::Ui, icons: &BlockIcons) -> MainMenuAction {
        let mut action = MainMenuAction::None;

        let (title_rect, _) = ui.allocate_exact_size(egui::vec2(660.0, 40.0), egui::Sense::hover());
        mc_text(
            ui,
            title_rect.center(),
            "Создание мира",
            28.0,
            egui::Color32::from_rgb(255, 250, 220),
        );
        ui.add_space(8.0);

        // Название мира.
        section_label(ui, "Название мира");
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(6.0);
            egui::Frame::new()
                .fill(egui::Color32::from_rgb(14, 16, 23))
                .stroke(egui::Stroke::new(2.0, egui::Color32::from_rgb(70, 78, 104)))
                .corner_radius(6)
                .inner_margin(egui::Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.create_name)
                            .frame(egui::Frame::NONE)
                            .desired_width(604.0)
                            .font(egui::FontId::proportional(18.0))
                            .text_color(egui::Color32::WHITE),
                    );
                });
        });

        ui.add_space(12.0);
        // Режим игры: три карточки в ряд.
        section_label(ui, "Режим игры");
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.add_space(4.0);
            for mode in [GameMode::Survival, GameMode::Creative, GameMode::Spectator] {
                if option_card(
                    ui,
                    egui::vec2(204.0, 62.0),
                    self.create_mode == mode,
                    None,
                    mode_name(mode),
                    mode_hint(mode),
                    mode_color(mode),
                ) {
                    self.create_mode = mode;
                    action = MainMenuAction::UiClick;
                }
            }
        });

        ui.add_space(12.0);
        // Тип мира: обычный или плоский.
        section_label(ui, "Тип мира");
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.add_space(4.0);
            for kind in [WorldType::Natural, WorldType::Flat] {
                let icon = match kind {
                    WorldType::Natural => crate::block::BlockType::Grass,
                    WorldType::Flat => crate::block::BlockType::Bedrock,
                };
                if option_card(
                    ui,
                    egui::vec2(310.0, 66.0),
                    self.create_kind == kind,
                    icons.get(icon),
                    kind.label(),
                    kind_hint(kind),
                    egui::Color32::from_rgb(255, 226, 140),
                ) {
                    self.create_kind = kind;
                    action = MainMenuAction::UiClick;
                }
            }
        });

        ui.add_space(8.0);
        let hint = match self.create_kind {
            WorldType::Natural => "Глубина до -60, под ней бедрок. В выживании бедрок не сломать.",
            WorldType::Flat => "1 слой травы, 2–5 земля, 6–89 камень, последний слой — бедрок.",
        };
        let (hint_rect, _) = ui.allocate_exact_size(egui::vec2(640.0, 18.0), egui::Sense::hover());
        mc_text(
            ui,
            hint_rect.center(),
            hint,
            12.5,
            egui::Color32::from_gray(168),
        );

        ui.add_space(10.0);
        // Семя мира: число или текст; пусто — случайное семя.
        section_label(ui, "Семя мира");
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(6.0);
            egui::Frame::new()
                .fill(egui::Color32::from_rgb(14, 16, 23))
                .stroke(egui::Stroke::new(2.0, egui::Color32::from_rgb(70, 78, 104)))
                .corner_radius(6)
                .inner_margin(egui::Margin::symmetric(12, 6))
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.create_seed)
                            .frame(egui::Frame::NONE)
                            .hint_text("Оставьте пустым — случайное семя")
                            .desired_width(604.0)
                            .font(egui::FontId::proportional(17.0))
                            .text_color(egui::Color32::WHITE),
                    );
                });
        });
        let seed_hint = match parse_seed_input(&self.create_seed) {
            Some(seed) => format!("Семя: {seed} — одинаковое семя даёт одинаковый рельеф"),
            None => "Пустое поле — игра выберет случайное семя".to_owned(),
        };
        let (seed_hint_rect, _) =
            ui.allocate_exact_size(egui::vec2(640.0, 16.0), egui::Sense::hover());
        mc_text(
            ui,
            seed_hint_rect.center(),
            &seed_hint,
            12.0,
            egui::Color32::from_gray(160),
        );

        ui.add_space(10.0);
        let mut created: Option<WorldInfo> = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.add_space(4.0);
            if mc_button(ui, egui::vec2(420.0, 44.0), "Создать мир", false) {
                created = Some(save::create_world(
                    &self.create_name,
                    self.create_mode,
                    self.create_kind,
                    parse_seed_input(&self.create_seed),
                ));
                action = MainMenuAction::UiClick;
            }
            if mc_button(ui, egui::vec2(206.0, 44.0), "Отмена", false) {
                self.page = Page::Worlds;
                action = MainMenuAction::UiClick;
            }
        });
        if let Some(world) = created {
            self.worlds_dirty = true;
            self.page = Page::Worlds;
            action = MainMenuAction::Play {
                id: world.id,
                fresh: true,
            };
        }
        action
    }

    fn draw_delete(&mut self, ui: &mut egui::Ui, icons: &BlockIcons) -> MainMenuAction {
        let mut action = MainMenuAction::None;
        let name = self
            .delete_target
            .as_ref()
            .map(|w| w.name.clone())
            .unwrap_or_default();
        let kind = self
            .delete_target
            .as_ref()
            .map(|w| w.kind)
            .unwrap_or(WorldType::Natural);

        let (title_rect, _) = ui.allocate_exact_size(egui::vec2(660.0, 40.0), egui::Sense::hover());
        mc_text(
            ui,
            title_rect.center(),
            "Удалить мир?",
            28.0,
            egui::Color32::from_rgb(255, 165, 165),
        );
        ui.add_space(8.0);

        let (card, _) = ui.allocate_exact_size(egui::vec2(640.0, 70.0), egui::Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(card, 7.0, egui::Color32::from_rgb(30, 30, 42));
        painter.rect_stroke(
            card,
            7.0,
            egui::Stroke::new(1.5, egui::Color32::from_rgb(96, 70, 80)),
            egui::StrokeKind::Inside,
        );
        let icon = match kind {
            WorldType::Natural => crate::block::BlockType::Grass,
            WorldType::Flat => crate::block::BlockType::Bedrock,
        };
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(card.left() + 40.0, card.center().y),
            egui::vec2(40.0, 40.0),
        );
        if let Some(tex) = icons.get(icon) {
            painter.image(
                tex,
                icon_rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        mc_text_left(
            ui,
            egui::pos2(card.left() + 72.0, card.center().y),
            &name,
            19.0,
            egui::Color32::WHITE,
        );

        ui.add_space(14.0);
        let (line1, _) = ui.allocate_exact_size(egui::vec2(640.0, 24.0), egui::Sense::hover());
        mc_text(
            ui,
            line1.center(),
            "Мир будет удалён навсегда. Это действие нельзя отменить!",
            14.5,
            egui::Color32::from_gray(200),
        );
        ui.add_space(18.0);
        let mut confirmed = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.add_space(4.0);
            if mc_button(ui, egui::vec2(420.0, 44.0), "Удалить навсегда", true) {
                confirmed = true;
                action = MainMenuAction::UiClick;
            }
            if mc_button(ui, egui::vec2(206.0, 44.0), "Отмена", false) {
                self.page = Page::Worlds;
                action = MainMenuAction::UiClick;
            }
        });
        if confirmed {
            if let Some(world) = self.delete_target.take() {
                save::delete_world(&world.id);
            }
            self.worlds_dirty = true;
            self.page = Page::Worlds;
        }
        action
    }

    pub fn draw(
        &mut self,
        ctx: &egui::Context,
        settings: &mut GameSettings,
        icons: &BlockIcons,
    ) -> MainMenuAction {
        // Экран настроек из главного меню — тот же, что в паузе.
        if self.settings.is_settings_open() {
            let done = self.settings.draw_settings_only(ctx, settings);
            let clicked = ctx.input(|i| i.pointer.button_clicked(egui::PointerButton::Primary));
            return if done || clicked {
                MainMenuAction::UiClick
            } else {
                MainMenuAction::None
            };
        }

        let mut action = MainMenuAction::None;
        let screen_rect = ctx.content_rect();

        if self.panorama_start == 0.0 {
            self.panorama_start = ctx.input(|i| i.time);
        }
        Self::draw_panorama(ctx, screen_rect, icons, self.panorama_start);

        egui::Area::new(egui::Id::unique("main_menu_center"))
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.set_width(700.0);
                    action = match self.page {
                        Page::Title => self.draw_title(ui),
                        Page::Worlds => {
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgba_unmultiplied(14, 16, 24, 228))
                                .stroke(egui::Stroke::new(
                                    2.0,
                                    egui::Color32::from_rgb(72, 80, 104),
                                ))
                                .corner_radius(10)
                                .inner_margin(egui::Margin::same(16))
                                .show(ui, |ui| {
                                    ui.set_width(660.0);
                                    self.draw_worlds(ui, icons)
                                })
                                .inner
                        }
                        Page::Create => {
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgba_unmultiplied(14, 16, 24, 228))
                                .stroke(egui::Stroke::new(
                                    2.0,
                                    egui::Color32::from_rgb(72, 80, 104),
                                ))
                                .corner_radius(10)
                                .inner_margin(egui::Margin::same(16))
                                .show(ui, |ui| {
                                    ui.set_width(660.0);
                                    self.draw_create(ui, icons)
                                })
                                .inner
                        }
                        Page::Delete => {
                            egui::Frame::new()
                                .fill(egui::Color32::from_rgba_unmultiplied(20, 14, 18, 232))
                                .stroke(egui::Stroke::new(
                                    2.0,
                                    egui::Color32::from_rgb(120, 76, 84),
                                ))
                                .corner_radius(10)
                                .inner_margin(egui::Margin::same(16))
                                .show(ui, |ui| {
                                    ui.set_width(660.0);
                                    self.draw_delete(ui, icons)
                                })
                                .inner
                        }
                    };
                });
            });

        if action == MainMenuAction::None
            && ctx.input(|i| i.pointer.button_clicked(egui::PointerButton::Primary))
        {
            action = MainMenuAction::UiClick;
        }
        action
    }
}

enum RowAction {
    None,
    Play,
    Delete,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_input_parses_numbers_text_and_empty() {
        assert_eq!(parse_seed_input(""), None);
        assert_eq!(parse_seed_input("   "), None);
        assert_eq!(parse_seed_input("12345"), Some(12345));
        assert_eq!(parse_seed_input("-1"), Some(u32::MAX));
        // Текст даёт стабильное число и зависит от регистра/символов.
        let a = parse_seed_input("RustCraft");
        assert!(a.is_some());
        assert_eq!(a, parse_seed_input("  RustCraft  "));
        assert_ne!(a, parse_seed_input("rustcraft"));
    }

    #[test]
    fn world_date_formats_as_day_month_year() {
        assert_eq!(format_date(0), "—");
        assert_eq!(format_date(86_400 * 19_723 + 43_200), "01.01.2024");
        assert_eq!(format_date(86_400 * 6_000 + 43_200), "06.06.1986");
    }
}
