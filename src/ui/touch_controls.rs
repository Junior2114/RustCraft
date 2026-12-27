use crate::{gameplay::game::interaction::InteractResult, gpu::GpuState, player::GameMode};
use std::time::Instant;
use winit::event::{Touch, TouchPhase};

/// Сколько палец должен неподвижно лежать на экране, чтобы началась добыча.
/// Короткое касание — установка блока / открытие контейнера.
const HOLD_TO_MINE: f32 = 0.18;
/// Допустимое смещение пальца, после которого касание считается обзором.
const TAP_MAX_MOVE_PX: f32 = 16.0;

/// Размер слота хотбара должен совпадать с HUD (`draw_hotbar`), иначе
/// нажатия на слоты разойдутся с картинкой.
const HOTBAR_SLOT: f32 = 44.0;
const HOTBAR_BOTTOM_MARGIN: f32 = 14.0;
const JOYSTICK_DEADZONE: f32 = 0.12;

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
    scale: f32,
    screen_w: f32,
    screen_h: f32,
    pause: egui::Rect,
    hotbar: egui::Rect,
    inventory: egui::Rect,
    drop: egui::Rect,
    joystick_home: egui::Pos2,
    jump: egui::Rect,
    sprint: egui::Rect,
    sneak: egui::Rect,
    move_zone: egui::Rect,
    joystick_radius: f32,
    joystick_knob: f32,
}

impl TouchLayout {
    fn new(screen_w: f32, screen_h: f32) -> Self {
        // Логические размеры уже учитывают ui_zoom, поэтому здесь только
        // адаптируем элементы под высоту экрана: на телефоне они крупнее
        // относительно HUD, на планшете — компактнее.
        let s = (screen_h / 390.0).clamp(0.82, 1.5);
        let margin = 14.0 * s;

        let pause_size = egui::vec2(50.0 * s, 34.0 * s);
        let pause = egui::Rect::from_center_size(
            egui::pos2(screen_w * 0.5, margin + pause_size.y * 0.5),
            pause_size,
        );

        let total_w = HOTBAR_SLOT * 9.0;
        let bar_left = ((screen_w - total_w) * 0.5).max(margin);
        let bar_top = screen_h - HOTBAR_BOTTOM_MARGIN - HOTBAR_SLOT;
        let hotbar = egui::Rect::from_min_size(
            egui::pos2(bar_left, bar_top),
            egui::vec2(total_w, HOTBAR_SLOT),
        );

        // Инвентарь и выброс — сверху справа, чтобы не пересекаться с
        // кластером прыжка/бега/приседания в правом нижнем углу.
        let side_size = 42.0 * s;
        let inventory = egui::Rect::from_min_size(
            egui::pos2(screen_w - margin - side_size, margin),
            egui::vec2(side_size, side_size),
        );
        let drop = egui::Rect::from_min_size(
            egui::pos2(inventory.min.x, inventory.max.y + 8.0 * s),
            egui::vec2(side_size, side_size),
        );

        let jump_r = 40.0 * s;
        let sneak_r = 27.0 * s;
        let sprint_r = 25.0 * s;
        let jump_center = egui::pos2(screen_w - margin - jump_r, bar_top - 10.0 * s - jump_r);
        let jump =
            egui::Rect::from_center_size(jump_center, egui::vec2(jump_r * 2.0, jump_r * 2.0));
        let sneak = egui::Rect::from_center_size(
            egui::pos2(
                jump_center.x - jump_r - 9.0 * s - sneak_r,
                jump_center.y + 7.0 * s,
            ),
            egui::vec2(sneak_r * 2.0, sneak_r * 2.0),
        );
        let sprint = egui::Rect::from_center_size(
            egui::pos2(jump_center.x, jump_center.y - jump_r - 8.0 * s - sprint_r),
            egui::vec2(sprint_r * 2.0, sprint_r * 2.0),
        );

        let joystick_radius = 72.0 * s;
        let joystick_knob = 27.0 * s;
        let fits_beside_hotbar = bar_left - margin >= joystick_radius * 2.0 + 8.0;
        let joystick_center = if fits_beside_hotbar {
            egui::pos2(
                margin + joystick_radius,
                screen_h - margin - joystick_radius,
            )
        } else {
            egui::pos2(margin + joystick_radius, bar_top - margin - joystick_radius)
        };

        // Вся левая часть экрана — зона движения: касание в любом её месте
        // поднимает плавающий джойстик (как в MCPE), а не только по центру.
        let move_zone = egui::Rect::from_min_max(
            egui::pos2(0.0, 0.0),
            egui::pos2((screen_w * 0.45).min(384.0 * s), screen_h),
        );

        Self {
            scale: s,
            screen_w,
            screen_h,
            pause,
            hotbar,
            inventory,
            drop,
            joystick_home: joystick_center,
            jump,
            sprint,
            sneak,
            move_zone,
            joystick_radius,
            joystick_knob,
        }
    }

    fn pos(px: f32, py: f32) -> egui::Pos2 {
        egui::pos2(px, py)
    }

    fn hit_square(&self, rect: &egui::Rect, pos: egui::Pos2) -> bool {
        rect.expand(4.0 * self.scale).contains(pos)
    }
}

/// Круглые кнопки проверяем по радиусу, а не по квадрату.
fn hits_round(rect: &egui::Rect, pos: egui::Pos2, scale: f32) -> bool {
    rect.center().distance(pos) <= rect.width() * 0.5 + 8.0 * scale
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
    joystick_center: Option<[f32; 2]>,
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
        self.joystick_center = None;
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
        if layout.hit_square(&layout.pause, pos) {
            self.pending_action = TouchUiAction::TogglePause;
            return true;
        }

        // 2. Инвентарь и выброс предмета сверху справа
        if mode != GameMode::Spectator {
            if layout.hit_square(&layout.inventory, pos) {
                self.pending_action = TouchUiAction::ToggleInventory;
                return true;
            }
            if layout.hit_square(&layout.drop, pos) {
                self.pending_action = TouchUiAction::DropItem;
                return true;
            }
        }

        // 3. Переключатель бега
        if hits_round(&layout.sprint, pos, layout.scale) {
            self.sprint_toggled = !self.sprint_toggled;
            if self.sprint_toggled {
                self.sneak_toggled = false;
                gpu.game.player.is_sneaking = false;
            } else {
                gpu.game.player.is_sprinting = false;
            }
            return true;
        }

        // 4. Приседание / спуск в полёте
        if hits_round(&layout.sneak, pos, layout.scale) {
            self.sneak_toggled = !self.sneak_toggled;
            gpu.game.player.is_sneaking = self.sneak_toggled;
            if self.sneak_toggled {
                self.sprint_toggled = false;
                gpu.game.player.is_sprinting = false;
            }
            return true;
        }

        // 5. Прыжок (двойное нажатие в креативе включает/выключает полёт)
        if hits_round(&layout.jump, pos, layout.scale) {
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
                    self.jump_touch_id = None;
                    return true;
                }
            }

            self.jump_touch_id = Some(id);
            self.jump_held = true;
            return true;
        }

        // 6. Хотбар снизу по центру
        if layout.hotbar.contains(pos) && mode != GameMode::Spectator {
            let slot = ((px - layout.hotbar.min.x) / HOTBAR_SLOT).floor();
            if slot >= 0.0 {
                gpu.game.hotbar.select_slot((slot as usize).min(8));
            }
            return true;
        }

        false
    }

    fn start_joystick(&mut self, id: u64, px: f32, py: f32, layout: &TouchLayout) {
        // Плавающий центр: джойстик появляется под пальцем, но не уезжает
        // за край экрана.
        let cx = px.clamp(12.0, (layout.screen_w * 0.45).min(384.0 * layout.scale));
        let cy = py.clamp(12.0, layout.screen_h - 12.0);
        self.joystick_center = Some([cx, cy]);
        self.move_touch_id = Some(id);
        self.move_axis = [0.0, 0.0];
    }

    fn update_joystick_dir(&mut self, px: f32, py: f32, layout: &TouchLayout) {
        let Some([cx, cy]) = self.joystick_center else {
            return;
        };
        let travel = (layout.joystick_radius - layout.joystick_knob * 0.35).max(1.0);
        let vx = (px - cx) / travel;
        let vy = (cy - py) / travel;

        let len = (vx * vx + vy * vy).sqrt();
        if len < JOYSTICK_DEADZONE {
            self.move_axis = [0.0, 0.0];
            return;
        }

        let clamped = len.min(1.0);
        // Небольшая нелинейность даёт точное управление возле центра и
        // полную скорость у края, как у аналогового стика.
        let magnitude = ((clamped - JOYSTICK_DEADZONE) / (1.0 - JOYSTICK_DEADZONE))
            .clamp(0.0, 1.0)
            .powf(1.15);
        self.move_axis = [vx / len * magnitude, vy / len * magnitude];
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
                let pos = TouchLayout::pos(px, py);
                if layout.move_zone.contains(pos) && self.move_touch_id.is_none() {
                    self.start_joystick(touch.id, px, py, &layout);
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
                        let dy = if gpu.game.settings.invert_mouse_y {
                            -dy
                        } else {
                            dy
                        };
                        gpu.game
                            .player
                            .process_touch_look(dx as f64, dy as f64, sens);
                    }
                }
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                if self.move_touch_id == Some(touch.id) {
                    self.move_touch_id = None;
                    self.joystick_center = None;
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
                                let dy = if gpu.game.settings.invert_mouse_y {
                                    -dy
                                } else {
                                    dy
                                };
                                gpu.game
                                    .player
                                    .process_touch_look(dx as f64, dy as f64, sens);
                            } else {
                                // Короткое касание без движения — установка/взаимодействие.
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
        // is_sneaking восстанавливается из приложения после clear_inputs(),
        // иначе Shift с клавиатуры затирается тач-переключателем навсегда.

        if let Some(look) = &mut self.active_look {
            if !look.moved && !look.is_mining {
                if let Some(st) = look.start_time {
                    if st.elapsed().as_secs_f32() >= HOLD_TO_MINE {
                        look.is_mining = true;
                        gpu.set_mining(true);
                    }
                }
            }
        }
    }

    pub fn sneak_toggled(&self) -> bool {
        self.sneak_toggled
    }
}

fn draw_joystick(ui: &mut egui::Ui, touch: &TouchController, layout: &TouchLayout) {
    let painter = ui.painter();
    let active = touch.move_touch_id.is_some();
    let center = touch
        .joystick_center
        .map(|[x, y]| egui::pos2(x, y))
        .unwrap_or(layout.joystick_home);
    let radius = layout.joystick_radius;
    let knob_r = layout.joystick_knob;

    let ring_alpha = if active { 200 } else { 130 };
    painter.circle_filled(
        center,
        radius,
        egui::Color32::from_rgba_unmultiplied(18, 20, 26, if active { 145 } else { 115 }),
    );
    painter.circle_stroke(
        center,
        radius,
        egui::Stroke::new(
            2.0,
            egui::Color32::from_rgba_unmultiplied(228, 234, 244, ring_alpha),
        ),
    );
    painter.circle_stroke(
        center,
        radius - 7.0 * layout.scale,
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
            center + dir * (radius - 16.0 * layout.scale),
            2.5 * layout.scale,
            egui::Color32::from_white_alpha(80),
        );
    }

    let max_offset = radius - knob_r - 6.0 * layout.scale;
    let knob = center + egui::vec2(touch.move_axis[0], -touch.move_axis[1]) * max_offset;

    // Тень под рукояткой.
    painter.circle_filled(
        knob + egui::vec2(0.0, 3.0),
        knob_r,
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 70),
    );
    painter.circle_filled(
        knob,
        knob_r,
        if active {
            egui::Color32::from_rgba_unmultiplied(120, 172, 238, 230)
        } else {
            egui::Color32::from_rgba_unmultiplied(72, 80, 96, 215)
        },
    );
    painter.circle_stroke(
        knob,
        knob_r,
        egui::Stroke::new(
            2.0,
            egui::Color32::from_rgba_unmultiplied(235, 240, 248, 210),
        ),
    );
    painter.circle_filled(
        knob + egui::vec2(-knob_r * 0.3, -knob_r * 0.35),
        knob_r * 0.22,
        egui::Color32::from_white_alpha(55),
    );
}

#[derive(Clone, Copy)]
enum RoundIcon {
    Jump,
    Sprint,
    Sneak,
}

fn draw_round_button(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    scale: f32,
    active: bool,
    icon: RoundIcon,
) {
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
        radius - 5.0 * scale,
        egui::Stroke::new(1.0, egui::Color32::from_white_alpha(30)),
    );

    let color = egui::Color32::from_white_alpha(if active { 250 } else { 215 });
    let p = |dx: f32, dy: f32| egui::pos2(center.x + dx * scale, center.y + dy * scale);

    match icon {
        RoundIcon::Jump => {
            let stroke = egui::Stroke::new(4.5 * scale, color);
            painter.line_segment([p(-13.0, 7.0), p(0.0, -6.0)], stroke);
            painter.line_segment([p(0.0, -6.0), p(13.0, 7.0)], stroke);
        }
        RoundIcon::Sprint => {
            let stroke = egui::Stroke::new(3.5 * scale, color);
            for i in 0..2 {
                let ox = -11.0 + i as f32 * 11.0;
                painter.line_segment([p(ox, -9.0), p(ox + 9.0, 0.0)], stroke);
                painter.line_segment([p(ox + 9.0, 0.0), p(ox, 9.0)], stroke);
            }
        }
        RoundIcon::Sneak => {
            let stroke = egui::Stroke::new(3.5 * scale, color);
            painter.line_segment([p(-11.0, -7.0), p(0.0, 4.0)], stroke);
            painter.line_segment([p(0.0, 4.0), p(11.0, -7.0)], stroke);
            painter.line_segment([p(-11.0, 9.0), p(11.0, 9.0)], stroke);
        }
    }
}

fn draw_square_button(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    scale: f32,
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

    painter.rect_filled(rect, 4.0 * scale, if active { bg_active } else { bg });
    painter.rect_stroke(rect, 4.0 * scale, border, egui::StrokeKind::Inside);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(font_size * scale),
        egui::Color32::from_white_alpha(220),
    );
}

pub fn draw_touch_hud(ui: &mut egui::Ui, touch: &TouchController, mode: GameMode) {
    let screen = ui.max_rect();
    let layout = TouchLayout::new(screen.width(), screen.height());

    draw_square_button(ui, layout.pause, layout.scale, "||", false, 16.0);

    // Движение и вертикаль доступны во всех режимах (в наблюдателе — полёт)
    draw_joystick(ui, touch, &layout);

    draw_round_button(
        ui,
        layout.sneak,
        layout.scale,
        touch.sneak_toggled,
        RoundIcon::Sneak,
    );
    draw_round_button(
        ui,
        layout.sprint,
        layout.scale,
        touch.sprint_toggled,
        RoundIcon::Sprint,
    );
    draw_round_button(
        ui,
        layout.jump,
        layout.scale,
        touch.jump_held,
        RoundIcon::Jump,
    );

    if mode != GameMode::Spectator {
        draw_square_button(ui, layout.inventory, layout.scale, "...", false, 20.0);
        draw_square_button(ui, layout.drop, layout.scale, "▼", false, 20.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touch_layout_fits_various_phone_screens() {
        for (w, h) in [
            (640.0, 360.0),
            (800.0, 360.0),
            (960.0, 540.0),
            (1280.0, 720.0),
        ] {
            let layout = TouchLayout::new(w, h);
            for r in [
                layout.pause,
                layout.hotbar,
                layout.inventory,
                layout.drop,
                layout.jump,
                layout.sprint,
                layout.sneak,
            ] {
                assert!(r.min.x >= 0.0 && r.min.y >= 0.0, "rect off-screen: {r:?}");
                assert!(
                    r.max.x <= w + 0.5 && r.max.y <= h + 0.5,
                    "rect off-screen: {r:?}"
                );
            }
            // Кнопки правого кластера не налезают на хотбар.
            assert!(layout.jump.max.y < layout.hotbar.min.y);
            assert!(layout.sneak.max.y < layout.hotbar.min.y);
            assert!(layout.sprint.max.y < layout.jump.min.y);
        }
    }

    #[test]
    fn inventory_and_drop_are_above_right_cluster() {
        let layout = TouchLayout::new(800.0, 360.0);
        assert!(layout.inventory.max.y <= layout.sprint.min.y);
        assert!(layout.drop.max.y <= layout.sprint.min.y);
    }
}
