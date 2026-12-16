use crate::{gameplay::game::interaction::InteractResult, gpu::GpuState, player::GameMode};
use std::time::Instant;
use winit::event::{Touch, TouchPhase};

const TAP_MAX_DURATION: f32 = 0.22;
const TAP_MAX_MOVE_PX: f32 = 18.0;

const SLOT_SIZE: f32 = 44.0;
const JOYSTICK_RADIUS: f32 = 78.0;
const JOYSTICK_KNOB: f32 = 32.0;
const JOYSTICK_DEADZONE: f32 = 0.14;
const JUMP_RADIUS: f32 = 42.0;
const SPRINT_RADIUS: f32 = 29.0;
const SNEAK_RADIUS: f32 = 26.0;

#[derive(Default)]
struct LookTouch {
    id: u64,
    start_pos: [f32; 2],
    last_pos: [f32; 2],
    start_time: Option<Instant>,
    moved: bool,
    is_mining: bool,
}

/// Раскладка всех сенсорных элементов. Используется и для отрисовки,
/// и для обработки нажатий — поэтому кнопки всегда совпадают с картинкой.
#[derive(Clone, Copy)]
struct TouchLayout {
    pause: egui::Rect,
    hotbar: egui::Rect,
    inventory: egui::Rect,
    drop: egui::Rect,
    joystick: egui::Rect,
    jump: egui::Rect,
    sprint: egui::Rect,
    sneak: egui::Rect,
}

impl TouchLayout {
    fn new(screen_w: f32, screen_h: f32) -> Self {
        let pause =
            egui::Rect::from_center_size(egui::pos2(screen_w * 0.5, 25.0), egui::vec2(44.0, 34.0));

        let total_w = SLOT_SIZE * 9.0;
        let bar_left = (screen_w - total_w) * 0.5;
        let bar_top = screen_h - 14.0 - SLOT_SIZE;
        let hotbar = egui::Rect::from_min_size(
            egui::pos2(bar_left, bar_top),
            egui::vec2(total_w, SLOT_SIZE),
        );

        let inventory = egui::Rect::from_min_size(
            egui::pos2(bar_left + total_w + 6.0, bar_top),
            egui::vec2(SLOT_SIZE, SLOT_SIZE),
        );
        let drop = egui::Rect::from_min_size(
            egui::pos2(inventory.max.x + 6.0, bar_top),
            egui::vec2(SLOT_SIZE, SLOT_SIZE),
        );

        let joystick = egui::Rect::from_center_size(
            egui::pos2(26.0 + JOYSTICK_RADIUS, screen_h - 24.0 - JOYSTICK_RADIUS),
            egui::vec2(JOYSTICK_RADIUS * 2.0, JOYSTICK_RADIUS * 2.0),
        );

        // Кнопки справа снизу расположены над хотбаром, как в MCPE.
        // Отступ справа больше, чтобы не залезать под системную панель навигации.
        let jump_center = egui::pos2(screen_w - 60.0 - JUMP_RADIUS, screen_h - 70.0 - JUMP_RADIUS);
        let jump = egui::Rect::from_center_size(
            jump_center,
            egui::vec2(JUMP_RADIUS * 2.0, JUMP_RADIUS * 2.0),
        );
        let sprint = egui::Rect::from_center_size(
            egui::pos2(
                jump_center.x,
                jump_center.y - JUMP_RADIUS - 14.0 - SPRINT_RADIUS,
            ),
            egui::vec2(SPRINT_RADIUS * 2.0, SPRINT_RADIUS * 2.0),
        );
        let sneak = egui::Rect::from_center_size(
            egui::pos2(
                jump_center.x - JUMP_RADIUS - 12.0 - SNEAK_RADIUS,
                jump_center.y + 4.0,
            ),
            egui::vec2(SNEAK_RADIUS * 2.0, SNEAK_RADIUS * 2.0),
        );

        Self {
            pause,
            hotbar,
            inventory,
            drop,
            joystick,
            jump,
            sprint,
            sneak,
        }
    }

    fn pos(px: f32, py: f32) -> egui::Pos2 {
        egui::pos2(px, py)
    }
}

/// Круглые кнопки проверяем по радиусу, а не по квадрату.
fn hits_round(rect: &egui::Rect, pos: egui::Pos2) -> bool {
    rect.center().distance(pos) <= rect.width() * 0.5 + 8.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TouchUiAction {
    #[default]
    None,
    TogglePause,
    ToggleInventory,
    OpenCraftingTable,
    OpenFurnace([i32; 3]),
    OpenChest([i32; 3]),
    DropItem,
}

#[derive(Default)]
pub struct TouchController {
    active_look: Option<LookTouch>,
    move_touch_id: Option<u64>,
    jump_touch_id: Option<u64>,
    last_jump_tap: Option<Instant>,
    pub move_axis: [f32; 2], // x: strafe (-1..1), y: forward (-1..1)
    pub jump_held: bool,
    pub sneak_toggled: bool,
    pub sprint_toggled: bool,
    pub pending_action: TouchUiAction,
}

impl TouchController {
    pub fn reset_inputs(&mut self) {
        self.active_look = None;
        self.move_touch_id = None;
        self.jump_touch_id = None;
        self.move_axis = [0.0, 0.0];
        self.jump_held = false;
    }

    pub fn take_action(&mut self) -> TouchUiAction {
        let act = self.pending_action;
        self.pending_action = TouchUiAction::None;
        act
    }

    fn handle_button_down(
        &mut self,
        id: u64,
        px: f32,
        py: f32,
        layout: &TouchLayout,
        gpu: &mut GpuState,
    ) -> bool {
        let pos = TouchLayout::pos(px, py);
        let mode = gpu.game.game_mode;

        // 1. Кнопка паузы сверху по центру
        if layout.pause.contains(pos) {
            self.pending_action = TouchUiAction::TogglePause;
            return true;
        }

        // 2. Кнопки инвентаря и выброса предмета справа от хотбара
        if mode != GameMode::Spectator {
            if layout.inventory.contains(pos) {
                self.pending_action = TouchUiAction::ToggleInventory;
                return true;
            }
            if layout.drop.contains(pos) {
                self.pending_action = TouchUiAction::DropItem;
                return true;
            }
        }

        // 3. Переключатель бега
        if hits_round(&layout.sprint, pos) {
            self.sprint_toggled = !self.sprint_toggled;
            if self.sprint_toggled {
                self.sneak_toggled = false;
                gpu.game.player.is_sneaking = false;
            } else {
                gpu.game.player.is_sprinting = false;
            }
            return true;
        }

        // 4. Приседание
        if hits_round(&layout.sneak, pos) {
            self.sneak_toggled = !self.sneak_toggled;
            gpu.game.player.is_sneaking = self.sneak_toggled;
            if self.sneak_toggled {
                self.sprint_toggled = false;
                gpu.game.player.is_sprinting = false;
            }
            return true;
        }

        // 5. Прыжок (двойное нажатие в креативе включает/выключает полёт)
        if hits_round(&layout.jump, pos) {
            if mode == GameMode::Creative {
                let now = Instant::now();
                let double_tap = self
                    .last_jump_tap
                    .map(|prev| now.duration_since(prev).as_secs_f32() <= 0.30)
                    .unwrap_or(false);
                self.last_jump_tap = Some(now);

                if double_tap {
                    let flying = !gpu.game.player.is_flying;
                    gpu.game.player.is_flying = flying;
                    gpu.game.player.velocity.y = 0.0;
                    if flying {
                        gpu.game.player.is_sneaking = false;
                        self.sneak_toggled = false;
                    }
                    self.last_jump_tap = None;
                    self.jump_held = false;
                    return true;
                }
            }

            self.jump_touch_id = Some(id);
            self.jump_held = true;
            return true;
        }

        // 6. Хотбар снизу по центру
        if layout.hotbar.contains(pos) {
            if mode != GameMode::Spectator {
                let slot = ((px - layout.hotbar.min.x) / SLOT_SIZE).floor() as usize;
                gpu.game.hotbar.select_slot(slot.min(8));
            }
            return true;
        }

        // 7. Аналоговый джойстик движения в левом нижнем углу
        if hits_round(&layout.joystick, pos) {
            self.move_touch_id = Some(id);
            self.update_joystick_dir(px, py, layout);
            return true;
        }

        false
    }

    fn update_joystick_dir(&mut self, px: f32, py: f32, layout: &TouchLayout) {
        let c = layout.joystick.center();
        let travel = JOYSTICK_RADIUS - JOYSTICK_KNOB * 0.5;
        let vx = (px - c.x) / travel;
        let vy = (c.y - py) / travel;

        let len = (vx * vx + vy * vy).sqrt();
        if len < JOYSTICK_DEADZONE {
            self.move_axis = [0.0, 0.0];
            return;
        }

        let clamped = len.min(1.0);
        self.move_axis = [vx / len * clamped, vy / len * clamped];
    }

    pub fn handle_touch(
        &mut self,
        touch: Touch,
        scale_factor: f32,
        screen_w_phys: u32,
        screen_h_phys: u32,
        gpu: &mut GpuState,
    ) {
        let px = touch.location.x as f32 / scale_factor;
        let py = touch.location.y as f32 / scale_factor;
        let sw = screen_w_phys as f32 / scale_factor;
        let sh = screen_h_phys as f32 / scale_factor;
        let layout = TouchLayout::new(sw, sh);

        match touch.phase {
            TouchPhase::Started => {
                if self.handle_button_down(touch.id, px, py, &layout, gpu) {
                    return;
                }
                if self.active_look.is_none() {
                    self.active_look = Some(LookTouch {
                        id: touch.id,
                        start_pos: [px, py],
                        last_pos: [px, py],
                        start_time: Some(Instant::now()),
                        moved: false,
                        is_mining: false,
                    });
                }
            }
            TouchPhase::Moved => {
                if self.move_touch_id == Some(touch.id) {
                    self.update_joystick_dir(px, py, &layout);
                    return;
                }
                if let Some(look) = &mut self.active_look {
                    if look.id == touch.id {
                        let dx = px - look.last_pos[0];
                        let dy = py - look.last_pos[1];
                        look.last_pos = [px, py];

                        let total_dx = px - look.start_pos[0];
                        let total_dy = py - look.start_pos[1];
                        if total_dx.hypot(total_dy) > TAP_MAX_MOVE_PX {
                            look.moved = true;
                            if look.is_mining {
                                look.is_mining = false;
                                gpu.set_mining(false);
                            }
                        }

                        let sens = gpu.game.settings.mouse_sensitivity * 2.0;
                        gpu.game
                            .player
                            .process_touch_look(dx as f64, dy as f64, sens);
                    }
                }
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                if self.move_touch_id == Some(touch.id) {
                    self.move_touch_id = None;
                    self.move_axis = [0.0, 0.0];
                    return;
                }
                if self.jump_touch_id == Some(touch.id) {
                    self.jump_touch_id = None;
                    self.jump_held = false;
                    return;
                }
                if let Some(look) = self.active_look.as_ref() {
                    if look.id == touch.id {
                        let Some(look) = self.active_look.take() else {
                            return;
                        };
                        if look.is_mining {
                            gpu.set_mining(false);
                        } else if !look.moved && touch.phase == TouchPhase::Ended {
                            let dx = px - look.start_pos[0];
                            let dy = py - look.start_pos[1];
                            if dx.abs() > TAP_MAX_MOVE_PX || dy.abs() > TAP_MAX_MOVE_PX {
                                // При низком FPS Android может не прислать промежуточные
                                // move-события — обрабатываем весь путь как обзор.
                                let sens = gpu.game.settings.mouse_sensitivity * 2.0;
                                gpu.game
                                    .player
                                    .process_touch_look(dx as f64, dy as f64, sens);
                            } else {
                                // Время удержания здесь не проверяем: на медленных
                                // устройствах и эмуляторах короткий тап может занять
                                // больше TAP_MAX_DURATION из-за задержки обработки
                                // событий. Раз палец не двигался и добыча не началась —
                                // это тап, а значит ставим блок / открываем контейнер.
                                match gpu.place_block() {
                                    InteractResult::OpenCraftingTable => {
                                        self.pending_action = TouchUiAction::OpenCraftingTable;
                                    }
                                    InteractResult::OpenFurnace(coord) => {
                                        self.pending_action = TouchUiAction::OpenFurnace(coord);
                                    }
                                    InteractResult::OpenChest(coord) => {
                                        self.pending_action = TouchUiAction::OpenChest(coord);
                                    }
                                    InteractResult::None => {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Вызывается каждый кадр перед обновлением физики.
    pub fn update_hold(&mut self, gpu: &mut GpuState) {
        gpu.game.player.touch_move = self.move_axis;
        gpu.game.player.touch_jump = self.jump_held;
        gpu.game.player.touch_sprint = self.sprint_toggled;
        gpu.game.player.is_sneaking = self.sneak_toggled;

        if let Some(look) = &mut self.active_look {
            if !look.moved && !look.is_mining {
                if let Some(st) = look.start_time {
                    if st.elapsed().as_secs_f32() >= TAP_MAX_DURATION {
                        look.is_mining = true;
                        gpu.set_mining(true);
                    }
                }
            }
        }
    }
}

fn draw_joystick(ui: &mut egui::Ui, touch: &TouchController, layout: &TouchLayout) {
    let painter = ui.painter();
    let center = layout.joystick.center();
    let active = touch.move_touch_id.is_some();

    let ring_alpha = if active { 200 } else { 130 };
    painter.circle_filled(
        center,
        JOYSTICK_RADIUS,
        egui::Color32::from_rgba_unmultiplied(18, 20, 26, 120),
    );
    painter.circle_stroke(
        center,
        JOYSTICK_RADIUS,
        egui::Stroke::new(
            2.0,
            egui::Color32::from_rgba_unmultiplied(228, 234, 244, ring_alpha),
        ),
    );
    painter.circle_stroke(
        center,
        JOYSTICK_RADIUS - 7.0,
        egui::Stroke::new(1.0, egui::Color32::from_white_alpha(30)),
    );

    // Лёгкие ориентиры по сторонам, чтобы стик читался на любом фоне.
    for dir in [
        egui::vec2(0.0, -1.0),
        egui::vec2(1.0, 0.0),
        egui::vec2(0.0, 1.0),
        egui::vec2(-1.0, 0.0),
    ] {
        painter.circle_filled(
            center + dir * (JOYSTICK_RADIUS - 16.0),
            2.5,
            egui::Color32::from_white_alpha(80),
        );
    }

    let max_offset = JOYSTICK_RADIUS - JOYSTICK_KNOB - 6.0;
    let knob = center + egui::vec2(touch.move_axis[0], -touch.move_axis[1]) * max_offset;

    // Тень под рукояткой.
    painter.circle_filled(
        knob + egui::vec2(0.0, 3.0),
        JOYSTICK_KNOB,
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 70),
    );
    painter.circle_filled(
        knob,
        JOYSTICK_KNOB,
        if active {
            egui::Color32::from_rgba_unmultiplied(120, 172, 238, 230)
        } else {
            egui::Color32::from_rgba_unmultiplied(72, 80, 96, 215)
        },
    );
    painter.circle_stroke(
        knob,
        JOYSTICK_KNOB,
        egui::Stroke::new(
            2.0,
            egui::Color32::from_rgba_unmultiplied(235, 240, 248, 210),
        ),
    );
    painter.circle_filled(
        knob + egui::vec2(-JOYSTICK_KNOB * 0.3, -JOYSTICK_KNOB * 0.35),
        JOYSTICK_KNOB * 0.22,
        egui::Color32::from_white_alpha(55),
    );
}

#[derive(Clone, Copy)]
enum RoundIcon {
    Jump,
    Sprint,
    Sneak,
}

fn draw_round_button(ui: &mut egui::Ui, rect: egui::Rect, active: bool, icon: RoundIcon) {
    let painter = ui.painter();
    let center = rect.center();
    let radius = rect.width() * 0.5;

    painter.circle_filled(
        center + egui::vec2(0.0, 3.0),
        radius,
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 60),
    );
    painter.circle_filled(
        center,
        radius,
        if active {
            egui::Color32::from_rgba_unmultiplied(100, 152, 222, 210)
        } else {
            egui::Color32::from_rgba_unmultiplied(26, 28, 36, 145)
        },
    );
    painter.circle_stroke(
        center,
        radius,
        egui::Stroke::new(
            2.0,
            egui::Color32::from_rgba_unmultiplied(232, 238, 247, if active { 235 } else { 150 }),
        ),
    );
    painter.circle_stroke(
        center,
        radius - 5.0,
        egui::Stroke::new(1.0, egui::Color32::from_white_alpha(30)),
    );

    let color = egui::Color32::from_white_alpha(if active { 250 } else { 215 });
    let p = |dx: f32, dy: f32| egui::pos2(center.x + dx, center.y + dy);

    match icon {
        RoundIcon::Jump => {
            let stroke = egui::Stroke::new(4.5, color);
            painter.line_segment([p(-13.0, 7.0), p(0.0, -6.0)], stroke);
            painter.line_segment([p(0.0, -6.0), p(13.0, 7.0)], stroke);
        }
        RoundIcon::Sprint => {
            let stroke = egui::Stroke::new(3.5, color);
            for i in 0..2 {
                let ox = -11.0 + i as f32 * 11.0;
                painter.line_segment([p(ox, -9.0), p(ox + 9.0, 0.0)], stroke);
                painter.line_segment([p(ox + 9.0, 0.0), p(ox, 9.0)], stroke);
            }
        }
        RoundIcon::Sneak => {
            let stroke = egui::Stroke::new(3.5, color);
            painter.line_segment([p(-11.0, -7.0), p(0.0, 4.0)], stroke);
            painter.line_segment([p(0.0, 4.0), p(11.0, -7.0)], stroke);
            painter.line_segment([p(-11.0, 9.0), p(11.0, 9.0)], stroke);
        }
    }
}

fn draw_square_button(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    label: &str,
    active: bool,
    font_size: f32,
) {
    let bg = egui::Color32::from_rgba_unmultiplied(30, 30, 36, 130);
    let bg_active = egui::Color32::from_rgba_unmultiplied(95, 115, 165, 185);
    let border = egui::Stroke::new(
        1.5,
        egui::Color32::from_rgba_unmultiplied(220, 220, 230, 150),
    );
    let painter = ui.painter();

    painter.rect_filled(rect, 4.0, if active { bg_active } else { bg });
    painter.rect_stroke(rect, 4.0, border, egui::StrokeKind::Inside);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(font_size),
        egui::Color32::from_white_alpha(220),
    );
}

pub fn draw_touch_hud(ui: &mut egui::Ui, touch: &TouchController, mode: GameMode) {
    let screen = ui.max_rect();
    let layout = TouchLayout::new(screen.width(), screen.height());

    draw_square_button(ui, layout.pause, "||", false, 16.0);

    // Движение и вертикаль доступны во всех режимах (в наблюдателе — полёт)
    draw_joystick(ui, touch, &layout);

    draw_round_button(ui, layout.sneak, touch.sneak_toggled, RoundIcon::Sneak);
    draw_round_button(ui, layout.sprint, touch.sprint_toggled, RoundIcon::Sprint);
    draw_round_button(ui, layout.jump, touch.jump_held, RoundIcon::Jump);

    if mode != GameMode::Spectator {
        draw_square_button(ui, layout.inventory, "...", false, 20.0);
        draw_square_button(ui, layout.drop, "▼", false, 20.0);
    }
}
