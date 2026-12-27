//! Команды чата в стиле Minecraft: `/gamemode`, `/tp`, `/give`, `/seed`,
//! `/time set`, а также старые `/hunger` и `/health`.

use super::GameState;
use crate::{block::BlockType, chat::ChatKind, player::GameMode};
use glam::Vec3;

/// Предел координат телепортации (мировой барьер Minecraft).
const MAX_TP_COORD: f32 = 30_000_000.0;

/// Имена всех команд для автодополнения по Tab.
pub const COMMAND_NAMES: &[&str] = &[
    "gamemode", "give", "health", "help", "hunger", "seed", "time", "tp",
];

/// Пресеты меню времени F3+T: название и доля суток.
/// 0.25 — 06:00 (восход), 0.5 — полдень, 0.75 — 18:00 (закат), 0.0 — полночь.
pub const TIME_PRESETS: [(&str, f32); 4] = [
    ("Восход", 0.25),
    ("День", 0.5),
    ("Вечер", 0.75),
    ("Ночь", 0.0),
];

/// Варианты аргументов для автодополнения команды.
pub fn argument_suggestions(command: &str, arg_index: usize) -> Vec<String> {
    let items: &[&str] = match (command, arg_index) {
        ("gamemode", 0) => &["survival", "creative", "spectator"],
        ("time", 0) => &["add", "set"],
        ("time", 1) => &["day", "noon", "night", "midnight", "sunrise", "sunset"],
        _ => &[],
    };
    items.iter().map(|s| (*s).to_owned()).collect()
}

/// Выполняет команду (строка начинается с `/`) и возвращает текст ответа
/// и его вид (обычный ответ или ошибка).
pub fn execute(game: &mut GameState, line: &str) -> (String, ChatKind) {
    let line = line.trim();
    let mut parts = line.split_whitespace();
    let command = parts
        .next()
        .unwrap_or("/")
        .trim_start_matches('/')
        .to_ascii_lowercase();
    let args: Vec<&str> = parts.collect();
    match command.as_str() {
        "gamemode" | "gm" => cmd_gamemode(game, &args),
        "tp" | "teleport" => cmd_tp(game, &args),
        "give" | "i" => cmd_give(game, &args),
        "seed" => (format!("Семя мира: [{}]", game.seed), ChatKind::Info),
        "time" => cmd_time(game, &args),
        "hunger" => cmd_hunger(game, &args),
        "health" => cmd_health(game, &args),
        "help" => (
            "Команды: /gamemode <survival|creative|spectator>, /tp <x> <y> <z>, \
             /give <предмет> [количество], /seed, /time set <day|noon|night|midnight|sunrise|sunset|тики>, \
             /time add <тики>, /time query, /hunger <0..20>, /health <сердец>"
                .to_owned(),
            ChatKind::Info,
        ),
        _ => (
            format!("Неизвестная команда: /{command}. Введите /help для списка."),
            ChatKind::Error,
        ),
    }
}

fn error(text: impl Into<String>) -> (String, ChatKind) {
    (text.into(), ChatKind::Error)
}

fn parse_mode(arg: &str) -> Option<GameMode> {
    match arg.trim().to_ascii_lowercase().as_str() {
        "survival" | "s" | "0" | "выживание" => Some(GameMode::Survival),
        "creative" | "c" | "1" | "творческий" | "креатив" => {
            Some(GameMode::Creative)
        }
        "spectator" | "sp" | "2" | "наблюдатель" => Some(GameMode::Spectator),
        _ => None,
    }
}

fn cmd_gamemode(game: &mut GameState, args: &[&str]) -> (String, ChatKind) {
    let Some(arg) = args.first() else {
        return error("Использование: /gamemode <survival|creative|spectator>");
    };
    let Some(mode) = parse_mode(arg) else {
        return error(format!(
            "Неизвестный режим: {arg}. Доступны: survival, creative, spectator"
        ));
    };
    if game.game_mode == mode {
        return (
            format!("Режим игры уже «{}»", game.game_mode_name()),
            ChatKind::Info,
        );
    }
    game.set_game_mode(mode);
    (
        format!("Режим игры изменён на «{}»", game.game_mode_name()),
        ChatKind::Info,
    )
}

/// Разбирает координату команды /tp: число или `~` / `~смещение`.
fn parse_coord(arg: &str, current: f32) -> Option<f32> {
    let value = if let Some(rest) = arg.strip_prefix('~') {
        if rest.is_empty() {
            current
        } else {
            current + rest.parse::<f32>().ok()?
        }
    } else {
        arg.parse::<f32>().ok()?
    };
    value
        .is_finite()
        .then_some(value.clamp(-MAX_TP_COORD, MAX_TP_COORD))
}

fn cmd_tp(game: &mut GameState, args: &[&str]) -> (String, ChatKind) {
    if args.len() != 3 {
        return error("Использование: /tp <x> <y> <z> (можно с ~ для смещения)");
    }
    let cur = game.player.position;
    let (Some(x), Some(y), Some(z)) = (
        parse_coord(args[0], cur.x),
        parse_coord(args[1], cur.y),
        parse_coord(args[2], cur.z),
    ) else {
        return error("Координаты должны быть числами или ~смещением");
    };
    game.player.teleport(Vec3::new(x, y, z));
    game.is_mining = false;
    game.mining_block = None;
    game.mining_progress = 0.0;
    (
        format!("Игрок перемещён в {x:.1} {y:.1} {z:.1}"),
        ChatKind::Info,
    )
}

fn cmd_give(game: &mut GameState, args: &[&str]) -> (String, ChatKind) {
    let Some(item) = args.first() else {
        return error("Использование: /give <предмет> [количество]");
    };
    let Some(block) = BlockType::from_command_name(item) else {
        return error(format!("Неизвестный предмет: {item}"));
    };
    let count = match args.get(1) {
        Some(raw) => match raw.parse::<i64>() {
            Ok(n) if n > 0 => n.min(u8::MAX as i64) as u8,
            _ => return error("Количество должно быть целым числом больше нуля"),
        },
        None => 1,
    };
    let leftover = game.hotbar.give(block, count);
    let given = count - leftover;
    if given == 0 {
        return error(format!("Инвентарь заполнен: {given} из {count}"));
    }
    let mut text = format!("Выдано: {} ×{given}", block.name_only());
    if leftover > 0 {
        text.push_str(&format!(" (не поместилось: {leftover})"));
    }
    (text, ChatKind::Info)
}

fn named_time_ticks(word: &str) -> Option<i64> {
    match word.trim().to_ascii_lowercase().as_str() {
        "day" | "день" => Some(1_000),
        "noon" | "полдень" => Some(6_000),
        "sunset" | "закат" | "вечер" => Some(12_000),
        "night" | "ночь" => Some(13_000),
        "midnight" | "полночь" => Some(18_000),
        "sunrise" | "восход" => Some(23_000),
        _ => None,
    }
}

fn cmd_time(game: &mut GameState, args: &[&str]) -> (String, ChatKind) {
    let action = args.first().map(|s| s.to_ascii_lowercase());
    match action.as_deref() {
        Some("set") => {
            let Some(value) = args.get(1) else {
                return error(
                    "Использование: /time set <day|noon|night|midnight|sunrise|sunset|тики>",
                );
            };
            let ticks = match named_time_ticks(value) {
                Some(ticks) => ticks,
                None => match value.parse::<i64>() {
                    Ok(ticks) => ticks,
                    Err(_) => return error(format!("Неизвестное время: {value}")),
                },
            };
            game.set_mc_time_ticks(ticks);
            (
                format!(
                    "Время установлено: {} ({} тиков)",
                    game.formatted_time(),
                    game.mc_time_ticks()
                ),
                ChatKind::Info,
            )
        }
        Some("add") => {
            let Some(value) = args.get(1) else {
                return error("Использование: /time add <тики>");
            };
            let Ok(delta) = value.parse::<i64>() else {
                return error("Количество тиков должно быть целым числом");
            };
            let ticks = game.mc_time_ticks() + delta;
            game.set_mc_time_ticks(ticks);
            (
                format!(
                    "Время теперь: {} ({} тиков)",
                    game.formatted_time(),
                    game.mc_time_ticks()
                ),
                ChatKind::Info,
            )
        }
        Some("query") | None => (
            format!(
                "Время: {} ({} тиков)",
                game.formatted_time(),
                game.mc_time_ticks()
            ),
            ChatKind::Info,
        ),
        Some(other) => error(format!(
            "Неизвестное действие: {other}. Доступны: set, add, query"
        )),
    }
}

fn cmd_hunger(game: &mut GameState, args: &[&str]) -> (String, ChatKind) {
    match args.first().and_then(|v| v.parse::<i32>().ok()) {
        Some(value) => {
            let value = value.clamp(0, game.player.max_hunger as i32) as u8;
            game.player.hunger = value;
            (
                format!("Голод установлен: {value} из {}", game.player.max_hunger),
                ChatKind::Info,
            )
        }
        None => error(format!(
            "Использование: /hunger <0..{}>",
            game.player.max_hunger
        )),
    }
}

fn cmd_health(game: &mut GameState, args: &[&str]) -> (String, ChatKind) {
    match args.first().and_then(|v| v.parse::<i32>().ok()) {
        Some(hearts) => {
            let max_hearts = (game.player.max_health / 2).max(1) as i32;
            let hearts = hearts.clamp(1, max_hearts) as u8;
            game.player.health = hearts.saturating_mul(2).min(game.player.max_health);
            (
                format!(
                    "Здоровье установлено: {hearts} сердец ({} HP)",
                    game.player.health
                ),
                ChatKind::Info,
            )
        }
        None => error(format!(
            "Использование: /health <1..{}> (в сердцах)",
            (game.player.max_health / 2).max(1)
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_tp(arg: &str, current: f32) -> Option<f32> {
        parse_coord(arg, current)
    }

    #[test]
    fn coordinates_parse_absolute_and_relative() {
        assert_eq!(parse_tp("12.5", 0.0), Some(12.5));
        assert_eq!(parse_tp("~", 7.0), Some(7.0));
        assert_eq!(parse_tp("~-2.5", 7.0), Some(4.5));
        assert_eq!(parse_tp("abc", 0.0), None);
        assert_eq!(parse_tp("~abc", 0.0), None);
        assert_eq!(parse_tp("inf", 0.0), None);
        assert_eq!(parse_tp("1e10", 0.0), Some(MAX_TP_COORD));
    }

    #[test]
    fn modes_and_time_names_are_recognized() {
        assert_eq!(parse_mode("Creative"), Some(GameMode::Creative));
        assert_eq!(parse_mode("1"), Some(GameMode::Creative));
        assert_eq!(parse_mode("наблюдатель"), Some(GameMode::Spectator));
        assert_eq!(parse_mode("unknown"), None);
        assert_eq!(named_time_ticks("day"), Some(1_000));
        assert_eq!(named_time_ticks("noon"), Some(6_000));
        assert_eq!(named_time_ticks("night"), Some(13_000));
        assert_eq!(named_time_ticks("midnight"), Some(18_000));
        assert_eq!(named_time_ticks("sunrise"), Some(23_000));
        assert_eq!(named_time_ticks("sunset"), Some(12_000));
        assert_eq!(named_time_ticks("утро"), None);
    }

    #[test]
    fn item_names_understand_english_russian_and_ids() {
        assert_eq!(
            BlockType::from_command_name("stone"),
            Some(BlockType::Stone)
        );
        assert_eq!(
            BlockType::from_command_name("minecraft:oak_log"),
            Some(BlockType::OakLog)
        );
        assert_eq!(
            BlockType::from_command_name("Камень"),
            Some(BlockType::Stone)
        );
        assert_eq!(BlockType::from_command_name("3"), Some(BlockType::Stone));
        // Лестница-предмет всегда каноническая, а не повёрнутый блок.
        let ladder = BlockType::from_command_name("ladder").expect("лестница есть");
        assert_eq!(ladder, ladder.canonical_item());
        assert_eq!(BlockType::from_command_name("нет-такого"), None);
        assert_eq!(BlockType::from_command_name("air"), None);
    }

    #[test]
    fn argument_suggestions_cover_commands() {
        assert_eq!(
            argument_suggestions("gamemode", 0),
            vec!["survival", "creative", "spectator"]
        );
        assert!(argument_suggestions("time", 1).contains(&"midnight".to_owned()));
        assert!(argument_suggestions("seed", 0).is_empty());
    }
}
