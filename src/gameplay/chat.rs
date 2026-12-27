//! Чат и командная строка в стиле Minecraft.
//!
//! Клавиша T открывает ввод, `/` открывает ввод с готовым слэшем, Enter
//! отправляет строку, Escape закрывает. Tab дополняет команды и аргументы,
//! стрелки вверх/вниз листают историю введённых строк, PageUp/PageDown
//! прокручивают историю сообщений.
//!
//! Сами команды живут в `game::commands`; здесь — состояние чата и
//! автодополнение.

use crate::block::BlockType;
use crate::game::commands;

/// Сколько секунд сообщения чата остаются на экране после закрытия чата.
pub const MESSAGE_TTL_SECONDS: f32 = 10.0;
/// Сколько строк истории чата хранится всего.
pub const MAX_HISTORY: usize = 100;
/// Сколько строк видно одновременно на экране.
pub const VISIBLE_LINES: usize = 10;
/// Максимальная длина вводимой строки.
pub const MAX_INPUT_CHARS: usize = 256;

/// Вид сообщения чата: от него зависит цвет текста.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatKind {
    /// Обычное сообщение игрока.
    Player,
    /// Ответ системы или команды.
    Info,
    /// Ошибка команды (красный текст, как в Minecraft).
    Error,
}

#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub text: String,
    pub kind: ChatKind,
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
    /// Введённые строки для стрелок вверх/вниз.
    history: Vec<String>,
    /// Текущая позиция в истории; `None` — черновик.
    history_pos: Option<usize>,
    /// Черновик, который восстанавливается, когда листание истории
    /// возвращается к самому низу.
    draft: String,
    /// На сколько строк вверх прокручена история (0 — к последним).
    pub scroll: usize,
}

impl ChatState {
    /// Открыть пустую строку ввода (клавиша T).
    pub fn open_input(&mut self) {
        self.open = true;
        self.input.clear();
        self.history_pos = None;
        self.draft.clear();
        self.scroll = 0;
    }

    /// Открыть строку ввода с готовой командой (`/`).
    pub fn open_command(&mut self) {
        self.open_input();
        self.input.push('/');
    }

    /// Закрыть строку ввода без отправки.
    pub fn close(&mut self) {
        self.open = false;
        self.input.clear();
        self.history_pos = None;
        self.draft.clear();
        self.scroll = 0;
        // Истёкшие сообщения убираются, как только чат закрыли.
        self.messages.retain(|m| m.ttl > 0.0);
    }

    /// Забрать введённую строку из поля ввода и закрыть чат.
    pub fn take_input_line(&mut self) -> String {
        let line = self.input.trim().to_string();
        self.close();
        line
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
    pub fn push_message(&mut self, text: impl Into<String>, kind: ChatKind) {
        self.messages.push(ChatMessage {
            text: text.into(),
            kind,
            ttl: MESSAGE_TTL_SECONDS,
        });
        if self.messages.len() > MAX_HISTORY {
            let extra = self.messages.len() - MAX_HISTORY;
            self.messages.drain(..extra);
        }
    }

    /// Запомнить отправленную строку для истории ввода.
    pub fn remember(&mut self, line: &str) {
        if self.history.last().is_some_and(|last| last == line) {
            return;
        }
        self.history.push(line.to_owned());
        if self.history.len() > MAX_HISTORY {
            let extra = self.history.len() - MAX_HISTORY;
            self.history.drain(..extra);
        }
    }

    /// Стрелки вверх/вниз: листание ранее введённых строк.
    pub fn cycle_history(&mut self, older: bool) {
        if self.history.is_empty() {
            return;
        }
        let next = match (self.history_pos, older) {
            (None, true) => {
                self.draft = self.input.clone();
                Some(self.history.len() - 1)
            }
            (None, false) => return,
            (Some(0), true) => Some(0),
            (Some(pos), true) => Some(pos - 1),
            (Some(pos), false) if pos + 1 < self.history.len() => Some(pos + 1),
            (Some(_), false) => None,
        };
        self.history_pos = next;
        self.input = match next {
            Some(pos) => self.history[pos].clone(),
            None => self.draft.clone(),
        };
    }

    /// Прокрутить историю сообщений (PageUp / PageDown, колесо мыши).
    /// `delta > 0` — к более старым сообщениям.
    pub fn scroll_by(&mut self, delta: i32) {
        let max_scroll = self.messages.len().saturating_sub(VISIBLE_LINES);
        let next = self.scroll as i32 + delta;
        self.scroll = next.clamp(0, max_scroll as i32) as usize;
    }

    /// Tab: дополнить текущее слово команды или аргумента.
    pub fn complete(&mut self) {
        let Some((start, suggestions)) = completion_for(&self.input) else {
            return;
        };
        if suggestions.is_empty() {
            return;
        }
        if suggestions.len() == 1 {
            self.input.truncate(start);
            self.input.push_str(&suggestions[0]);
            self.input.push(' ');
            return;
        }
        let prefix = common_prefix(&suggestions);
        if prefix.len() > self.input[start..].len() {
            self.input.truncate(start);
            self.input.push_str(&prefix);
        }
    }

    /// Уменьшить время показа сообщений; истёкшие удаляются, пока чат
    /// закрыт (открытый чат держит историю для прокрутки).
    pub fn tick(&mut self, dt: f32) {
        let dt = dt.max(0.0);
        for m in &mut self.messages {
            m.ttl -= dt;
        }
        if !self.open {
            self.messages.retain(|m| m.ttl > 0.0);
            let max_scroll = self.messages.len().saturating_sub(VISIBLE_LINES);
            self.scroll = self.scroll.min(max_scroll);
        }
    }
}

/// Ищет слово под курсором (последнее в строке) и варианты его дополнения.
/// Возвращает начало слова и отсортированный список кандидатов.
fn completion_for(input: &str) -> Option<(usize, Vec<String>)> {
    if !input.starts_with('/') {
        return None;
    }
    let start = input.rfind(char::is_whitespace).map(|i| i + 1).unwrap_or(0);
    let word = &input[start..];
    let typed = input[..start].split_whitespace().collect::<Vec<_>>();
    let candidates: Vec<String> = if typed.is_empty() {
        // Ещё печатается само имя команды: в строке только "/..." без пробела.
        let root = &input[1..];
        commands::COMMAND_NAMES
            .iter()
            .filter(|name| name.starts_with(&root.to_ascii_lowercase()))
            .map(|name| format!("/{name}"))
            .collect()
    } else {
        let command = typed[0].trim_start_matches('/').to_ascii_lowercase();
        let arg_index = typed.len() - 1;
        let mut items: Vec<String> = commands::argument_suggestions(&command, arg_index);
        if arg_index == 0 && command == "give" {
            items = BlockType::ALL
                .iter()
                .filter(|b| **b != BlockType::Air)
                .map(|b| snake_case(&format!("{b:?}")))
                .collect();
        }
        items
    };
    let word_lower = word.to_ascii_lowercase();
    let mut filtered: Vec<String> = candidates
        .into_iter()
        .filter(|c| c.to_ascii_lowercase().starts_with(&word_lower))
        .collect();
    filtered.sort();
    filtered.dedup();
    Some((start, filtered))
}

/// `DiamondPickaxe` → `diamond_pickaxe`: имена предметов для /give
/// в том же виде, что и в Minecraft.
fn snake_case(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for (i, ch) in name.chars().enumerate() {
        if ch.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.extend(ch.to_lowercase());
    }
    out
}

/// Наибольший общий префикс набора строк (в байтах, по границе символа).
fn common_prefix(items: &[String]) -> String {
    let Some(first) = items.first() else {
        return String::new();
    };
    let mut len = first.len();
    for item in &items[1..] {
        len = len.min(item.len());
        while len > 0 && !item.is_char_boundary(len) {
            len -= 1;
        }
        while len > 0 && !item.as_bytes()[..len].eq_ignore_ascii_case(&first.as_bytes()[..len]) {
            len -= 1;
        }
    }
    while len > 0 && !first.is_char_boundary(len) {
        len -= 1;
    }
    first[..len].to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_typing_history_and_tab_completion() {
        let mut chat = ChatState::default();
        chat.open_input();
        assert!(chat.open);
        chat.type_text("/gam");
        chat.complete();
        assert_eq!(chat.input, "/gamemode ");

        chat.type_text("cr");
        chat.complete();
        assert_eq!(chat.input, "/gamemode creative ");

        chat.type_text("extra");
        chat.backspace();
        assert_eq!(chat.input, "/gamemode creative extr");

        // История строк листается стрелками вверх/вниз.
        chat.remember("/seed");
        chat.remember("/time set day");
        chat.input = "draft".to_owned();
        chat.cycle_history(true);
        assert_eq!(chat.input, "/time set day");
        chat.cycle_history(true);
        assert_eq!(chat.input, "/seed");
        chat.cycle_history(true);
        assert_eq!(chat.input, "/seed");
        chat.cycle_history(false);
        assert_eq!(chat.input, "/time set day");
        chat.cycle_history(false);
        assert_eq!(chat.input, "draft");
    }

    #[test]
    fn chat_messages_scroll_and_expire_only_when_closed() {
        let mut chat = ChatState::default();
        for i in 0..15 {
            chat.push_message(format!("строка {i}"), ChatKind::Info);
        }
        assert_eq!(chat.messages.len(), 15);
        chat.scroll_by(2);
        assert_eq!(chat.scroll, 2);
        chat.scroll_by(100);
        assert_eq!(chat.scroll, 15 - VISIBLE_LINES);
        chat.scroll_by(-100);
        assert_eq!(chat.scroll, 0);

        // Открытый чат держит строки, даже если время показа прошло.
        chat.open_input();
        chat.tick(MESSAGE_TTL_SECONDS + 1.0);
        assert_eq!(chat.messages.len(), 15);
        // После закрытия истёкшие строки исчезают.
        chat.close();
        assert!(chat.messages.is_empty());

        // История ограничена MAX_HISTORY строками.
        let mut chat = ChatState::default();
        for i in 0..(MAX_HISTORY + 20) {
            chat.push_message(format!("m{i}"), ChatKind::Info);
        }
        assert_eq!(chat.messages.len(), MAX_HISTORY);
        assert_eq!(chat.messages[0].text, format!("m{}", 20));
    }

    #[test]
    fn chat_complete_time_and_give_arguments() {
        let mut chat = ChatState::default();
        // «su» подходит и к sunrise, и к sunset — дополняется общий префикс «sun».
        chat.open_command();
        chat.type_text("time set su");
        chat.complete();
        assert_eq!(chat.input, "/time set sun");
        chat.open_command();
        chat.type_text("time set sun");
        chat.complete();
        assert_eq!(chat.input, "/time set sun");
        chat.open_command();
        chat.type_text("time set suns");
        chat.complete();
        assert_eq!(chat.input, "/time set sunset ");
        chat.open_command();
        chat.type_text("time set mid");
        chat.complete();
        assert_eq!(chat.input, "/time set midnight ");

        chat.open_command();
        chat.type_text("give diam");
        chat.complete();
        // Несколько предметов на «diam…» — дополняется общий префикс.
        assert_eq!(chat.input, "/give diamond");
        chat.open_command();
        chat.type_text("give diamond_pi");
        chat.complete();
        assert_eq!(chat.input, "/give diamond_pickaxe ");
        assert_eq!(snake_case("OakLog"), "oak_log");
    }

    #[test]
    fn common_prefix_works_with_multibyte_text() {
        let items = vec!["камень".to_owned(), "камера".to_owned()];
        assert_eq!(common_prefix(&items), "каме");
        assert_eq!(common_prefix(&["один".to_owned()]), "один");
    }
}
