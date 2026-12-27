//! Единый тип ошибок игры. Позволяет возвращать `Result<T, GameError>`
//! из операций, которые могут не удаться (сохранение, загрузка, сеть).

use std::io;

#[derive(Debug)]
pub enum GameError {
    Io(io::Error),
    WorldNotFound(String),
    InvalidSave(String),
    Serialization(String),
    Other(String),
}

impl std::fmt::Display for GameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "ошибка ввода-вывода: {e}"),
            Self::WorldNotFound(name) => write!(f, "мир не найден: {name}"),
            Self::InvalidSave(msg) => write!(f, "повреждённое сохранение: {msg}"),
            Self::Serialization(msg) => write!(f, "ошибка сериализации: {msg}"),
            Self::Other(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for GameError {}

impl From<io::Error> for GameError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

pub type GameResult<T> = Result<T, GameError>;
