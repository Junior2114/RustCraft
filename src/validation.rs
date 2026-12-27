//! Вспомогательные проверки входных данных (команды, координаты, имена).

/// Проверяет, что координата в пределах мира.
pub fn in_world_bounds(x: i32, y: i32, z: i32) -> bool {
    (-30_000_000..=30_000_000).contains(&x)
        && (-64..=320).contains(&y)
        && (-30_000_000..=30_000_000).contains(&z)
}

/// Проверяет, что имя предмета непустое и не содержит пробелов.
pub fn valid_item_name(name: &str) -> bool {
    !name.is_empty() && !name.chars().any(char::is_whitespace)
}

/// Ограничивает значение в диапазон.
pub fn clamp<T: PartialOrd>(value: T, min: T, max: T) -> T {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}
