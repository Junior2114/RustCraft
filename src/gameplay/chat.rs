//! Командная строка (чат), как в Minecraft: клавиша T открывает ввод,
//! Enter отправляет строку, Escape закрывает.
//!
//! Команды меняют состояние игрока:
//! - `/hunger <n>` — голод, единицы 0..20;
//! - `/health <n>` — здоровье в сердцах (1 сердце = 2 HP).

use crate::player::Player;

/// Сколько секунд сообщения чата остаются на экране.
const MESSAGE_TTL_SECONDS: f32 = 10.0;
/// Максимум сообщений в истории на экране.
const MAX_MESSAGES: usize = 8;
/// Максимальная длина вводимой строки.
const MAX_INPUT_CHARS: usize = 120;

#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub text: String,
    /// Оставшееся время показа, секунды.
    pub ttl: f32,
}

#[derive(Default)]
pub struct ChatState {
    /// Открыта ли строка ввода.
    pub open: bool,
    /// Текущий текст в строке ввода.
    pub input: String,
    /// Последние сообщения (старые — в начале).
    pub messages: Vec<ChatMessage>,
}

impl ChatState {
    /// Открыть строку ввода (клавиша T). Текст прошлой команды стирается.
    pub fn open_input(&mut self) {
        self.open = true;
        self.input.clear();
    }

    /// Закрыть строку ввода без отправки.
    pub fn close(&mut self) {
        self.open = false;
        self.input.clear();
    }

    /// Добавить введённый текст (учитывает раскладку клавиатуры).
    pub fn type_text(&mut self, text: &str) {
        for ch in text.chars() {
            if !ch.is_control() && self.input.chars().count() < MAX_INPUT_CHARS {
                self.input.push(ch);
            }
        }
    }

    /// Стереть последний символ.
    pub fn backspace(&mut self) {
        self.input.pop();
    }

    /// Добавить сообщение в историю.
    pub fn push_message(&mut self, text: impl Into<String>) {
        self.messages.push(ChatMessage {
            text: text.into(),
            ttl: MESSAGE_TTL_SECONDS,
        });
        if self.messages.len() > MAX_MESSAGES {
            let extra = self.messages.len() - MAX_MESSAGES;
            self.messages.drain(..extra);
        }
    }

    /// Уменьшить время показа сообщений; истёкшие удаляются.
    pub fn tick(&mut self, dt: f32) {
        for m in &mut self.messages {
            m.ttl -= dt.max(0.0);
        }
        self.messages.retain(|m| m.ttl > 0.0);
    }

    /// Отправить строку из поля ввода (Enter): выполнить команду или
    /// показать сообщение. Строка ввода закрывается.
    pub fn submit(&mut self, player: &mut Player) {
        let line = self.input.trim().to_string();
        self.close();
        if line.is_empty() {
            return;
        }
        let answer = execute_line(&line, player);
        self.push_message(answer);
    }
}

/// Выполняет строку чата и возвращает текст ответа для истории.
/// Строка без `/` считается обычным сообщением.
pub fn execute_line(line: &str, player: &mut Player) -> String {
    let line = line.trim();
    if !line.starts_with('/') {
        return format!("Вы: {line}");
    }
    let mut parts = line.split_whitespace();
    let command = parts.next().unwrap_or("/");
    let arg = parts.next();
    match command {
        "/hunger" => match arg.and_then(|v| v.parse::<i32>().ok()) {
            Some(value) => {
                let value = value.clamp(0, player.max_hunger as i32) as u8;
                player.hunger = value;
                format!("Голод установлен: {value} из {}", player.max_hunger)
            }
            None => format!("Использование: /hunger <0..{}>", player.max_hunger),
        },
        "/health" => match arg.and_then(|v| v.parse::<i32>().ok()) {
            Some(hearts) => {
                let max_hearts = (player.max_health / 2).max(1) as i32;
                let hearts = hearts.clamp(1, max_hearts) as u8;
                player.health = hearts.saturating_mul(2).min(player.max_health);
                format!(
                    "Здоровье установлено: {hearts} сердец ({} HP)",
                    player.health
                )
            }
            None => format!(
                "Использование: /health <1..{}> (в сердцах)",
                (player.max_health / 2).max(1)
            ),
        },
        _ => format!("Неизвестная команда: {command}. Доступны: /hunger, /health"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::{DEFAULT_MAX_HEALTH, DEFAULT_MAX_HUNGER};
    use glam::Vec3;

    fn player() -> Player {
        Player::new(Vec3::ZERO, 800, 600)
    }

    #[test]
    fn hunger_command_sets_and_clamps_hunger() {
        let mut p = player();
        let msg = execute_line("/hunger 7", &mut p);
        assert_eq!(p.hunger, 7);
        assert!(msg.contains('7'));
        execute_line("/hunger 100", &mut p);
        assert_eq!(p.hunger, DEFAULT_MAX_HUNGER);
        execute_line("/hunger -5", &mut p);
        assert_eq!(p.hunger, 0);
    }

    #[test]
    fn health_command_sets_hearts_and_clamps() {
        let mut p = player();
        execute_line("/health 5", &mut p);
        assert_eq!(p.health, 10);
        execute_line("/health 99", &mut p);
        assert_eq!(p.health, DEFAULT_MAX_HEALTH);
        execute_line("/health 0", &mut p);
        assert_eq!(p.health, 2, "минимум одно сердце");
    }

    #[test]
    fn bad_arguments_and_unknown_commands_give_hints() {
        let mut p = player();
        assert!(execute_line("/hunger", &mut p).contains("Использование"));
        assert!(execute_line("/hunger abc", &mut p).contains("Использование"));
        assert!(execute_line("/health", &mut p).contains("Использование"));
        assert!(execute_line("/fly 1", &mut p).contains("Неизвестная команда"));
        // Ошибка не меняет состояние игрока.
        p.hunger = 12;
        execute_line("/hunger abc", &mut p);
        assert_eq!(p.hunger, 12);
        // Обычный текст показывается как сообщение.
        assert_eq!(execute_line("привет", &mut p), "Вы: привет");
    }

    #[test]
    fn chat_state_typing_and_submit() {
        let mut chat = ChatState::default();
        let mut p = player();
        chat.open_input();
        assert!(chat.open);
        chat.type_text("/health");
        chat.type_text(" 4");
        chat.submit(&mut p);
        assert!(!chat.open);
        assert!(chat.input.is_empty());
        assert_eq!(p.health, 8);
        assert_eq!(chat.messages.len(), 1);
        // Сообщения исчезают по истечении времени показа.
        chat.tick(MESSAGE_TTL_SECONDS + 0.1);
        assert!(chat.messages.is_empty());
        // Backspace и пустой ввод.
        chat.open_input();
        chat.type_text("abc");
        chat.backspace();
        assert_eq!(chat.input, "ab");
    }
}
