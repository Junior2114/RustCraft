//! Дополнительное состояние блоков дверей и люков.
//!
//! Числовые ID блоков (`BlockType`) хранят только вид дерева, половину
//! и открытость. Ориентация, сторона петель и половина люка лежат в
//! отдельном байте состояния клетки (как свойства blockstate в Minecraft).
//! Нулевой байт — состояние по умолчанию: север, левые петли, нижняя
//! половина люка. Поэтому старые сохранения без состояний читаются как есть.

/// Направление по горизонтали в той же системе, что и в Minecraft:
/// север — это −Z, восток — +X, юг — +Z, запад — −X.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum HorizontalFacing {
    #[default]
    North = 0,
    East = 1,
    South = 2,
    West = 3,
}

impl HorizontalFacing {
    pub const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    #[inline]
    pub const fn from_index(index: u8) -> Self {
        match index & 0b11 {
            0 => Self::North,
            1 => Self::East,
            2 => Self::South,
            _ => Self::West,
        }
    }

    #[inline]
    pub const fn index(self) -> u8 {
        self as u8
    }

    /// Вектор направления (X, Z).
    #[inline]
    pub const fn dir(self) -> (i32, i32) {
        match self {
            Self::North => (0, -1),
            Self::East => (1, 0),
            Self::South => (0, 1),
            Self::West => (-1, 0),
        }
    }

    /// Горизонтальное направление по вектору взгляда/нормали.
    #[inline]
    pub fn from_look(look_x: f32, look_z: f32) -> Self {
        if look_x.abs() > look_z.abs() {
            if look_x > 0.0 {
                Self::East
            } else {
                Self::West
            }
        } else if look_z > 0.0 {
            Self::South
        } else {
            Self::North
        }
    }

    #[inline]
    pub fn from_dir(x: i32, z: i32) -> Option<Self> {
        match (x.signum(), z.signum()) {
            (0, -1) => Some(Self::North),
            (1, 0) => Some(Self::East),
            (0, 1) => Some(Self::South),
            (-1, 0) => Some(Self::West),
            _ => None,
        }
    }

    /// Поворот на 90° по часовой стрелке (вид сверху).
    #[inline]
    pub const fn clockwise(self) -> Self {
        Self::from_index(self.index().wrapping_add(1))
    }

    /// Поворот на 90° против часовой стрелки (вид сверху).
    #[inline]
    pub const fn counter_clockwise(self) -> Self {
        Self::from_index(self.index().wrapping_add(3))
    }

    #[inline]
    pub const fn opposite(self) -> Self {
        Self::from_index(self.index().wrapping_add(2))
    }
}

/// Бит 2 байта состояния: у двери — петли справа, у люка — верхняя половина.
pub const STATE_FLAG: u8 = 1 << 2;

// --- Дверь -----------------------------------------------------------------

/// Петли двери с правой стороны (со стороны игрока, который её поставил).
#[inline]
pub const fn door_hinge_right(state: u8) -> bool {
    state & STATE_FLAG != 0
}

/// Направление, в котором смотрит полотно двери (свойство `facing`).
#[inline]
pub const fn door_facing(state: u8) -> HorizontalFacing {
    HorizontalFacing::from_index(state & 0b11)
}

/// Байт состояния двери.
#[inline]
pub const fn door_state(facing: HorizontalFacing, hinge_right: bool) -> u8 {
    facing.index() | if hinge_right { STATE_FLAG } else { 0 }
}

// --- Люк -------------------------------------------------------------------

/// Люк занимает верхнюю половину блока.
#[inline]
pub const fn trapdoor_is_top(state: u8) -> bool {
    state & STATE_FLAG != 0
}

/// Направление люка (свойство `facing`).
#[inline]
pub const fn trapdoor_facing(state: u8) -> HorizontalFacing {
    HorizontalFacing::from_index(state & 0b11)
}

/// Байт состояния люка.
#[inline]
pub const fn trapdoor_state(facing: HorizontalFacing, top: bool) -> u8 {
    facing.index() | if top { STATE_FLAG } else { 0 }
}

/// Толщина полотна двери и люка — 3 пикселя из 16, как в Minecraft.
pub const PANEL_THICKNESS: f32 = 3.0 / 16.0;

/// Прямоугольный параллелепипед в локальных координатах блока (0..1).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BlockBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl BlockBox {
    /// Ось, вдоль которой панель имеет толщину 3 px (0 = X, 1 = Y, 2 = Z).
    pub fn thickness_axis(&self) -> usize {
        let extents = [
            self.max[0] - self.min[0],
            self.max[1] - self.min[1],
            self.max[2] - self.min[2],
        ];
        if extents[0] <= extents[1] && extents[0] <= extents[2] {
            0
        } else if extents[1] <= extents[2] {
            1
        } else {
            2
        }
    }
}

/// UV широкой грани панели — вся исходная текстура 16×16.
pub const PANEL_BROAD_UV: [f32; 4] = [0.001, 0.001, 0.999, 0.999];
/// UV грани толщины — первые 3 пикселя (столбцы 0..3 из 16) исходной
/// текстуры двери или люка.
pub const PANEL_THICKNESS_UV: [f32; 4] = [0.001, 0.001, 3.0 / 16.0 - 0.001, 0.999];

/// UV-прямоугольник грани панели.
///
/// `face_axis` — ось нормали грани, `thickness_axis` — ось толщины панели.
/// Грань с нормалью вдоль толщины широкая (вся текстура); остальные четыре
/// — торцы толщиной 3 px, на них показываются первые 3 пикселя текстуры.
pub const fn panel_face_uv(face_axis: usize, thickness_axis: usize) -> [f32; 4] {
    if face_axis == thickness_axis {
        PANEL_BROAD_UV
    } else {
        PANEL_THICKNESS_UV
    }
}

/// Полоса-панель у грани, противоположной направлению `dir`.
///
/// Так устроены и дверь, и люк в Minecraft: `facing` задаёт направление,
/// а полотно стоит у противоположного края клетки (для вертикальных
/// направлений `Up`/`Down` — нижняя или верхняя половина).
pub fn panel_box(dir: HorizontalFacing) -> BlockBox {
    const T: f32 = PANEL_THICKNESS;
    let (min, max) = match dir {
        HorizontalFacing::North => ([0.0, 0.0, 1.0 - T], [1.0, 1.0, 1.0]),
        HorizontalFacing::South => ([0.0, 0.0, 0.0], [1.0, 1.0, T]),
        HorizontalFacing::East => ([0.0, 0.0, 0.0], [T, 1.0, 1.0]),
        HorizontalFacing::West => ([1.0 - T, 0.0, 0.0], [1.0, 1.0, 1.0]),
    };
    BlockBox { min, max }
}

/// Направление полотна двери по её состоянию (`getShape` из DoorBlock).
#[inline]
pub fn door_panel_dir(open: bool, state: u8) -> HorizontalFacing {
    let facing = door_facing(state);
    if !open {
        facing
    } else if door_hinge_right(state) {
        facing.counter_clockwise()
    } else {
        facing.clockwise()
    }
}

/// Габарит закрытой или открытой двери (локально, 0..1).
pub fn door_box(open: bool, state: u8) -> BlockBox {
    panel_box(door_panel_dir(open, state))
}

/// Габарит люка (локально, 0..1).
pub fn trapdoor_box(open: bool, state: u8) -> BlockBox {
    if open {
        panel_box(trapdoor_facing(state))
    } else {
        const T: f32 = PANEL_THICKNESS;
        if trapdoor_is_top(state) {
            BlockBox {
                min: [0.0, 1.0 - T, 0.0],
                max: [1.0, 1.0, 1.0],
            }
        } else {
            BlockBox {
                min: [0.0, 0.0, 0.0],
                max: [1.0, T, 1.0],
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facing_rotation_and_opposite_match_minecraft() {
        assert_eq!(HorizontalFacing::North.clockwise(), HorizontalFacing::East);
        assert_eq!(HorizontalFacing::East.clockwise(), HorizontalFacing::South);
        assert_eq!(HorizontalFacing::South.clockwise(), HorizontalFacing::West);
        assert_eq!(HorizontalFacing::West.clockwise(), HorizontalFacing::North);
        assert_eq!(HorizontalFacing::North.opposite(), HorizontalFacing::South);
        assert_eq!(
            HorizontalFacing::from_look(0.0, -1.0),
            HorizontalFacing::North
        );
        assert_eq!(
            HorizontalFacing::from_look(1.0, 0.0),
            HorizontalFacing::East
        );
        assert_eq!(
            HorizontalFacing::from_look(0.0, 1.0),
            HorizontalFacing::South
        );
        assert_eq!(
            HorizontalFacing::from_look(-1.0, 0.0),
            HorizontalFacing::West
        );
    }

    #[test]
    fn closed_north_door_sits_on_south_edge() {
        let state = door_state(HorizontalFacing::North, false);
        let b = door_box(false, state);
        assert!((b.min[2] - 13.0 / 16.0).abs() < 1e-6);
        assert!((b.max[2] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn open_door_swings_to_hinge_side() {
        // Игрок смотрит на север, петли слева (запад): полотно у западного края.
        let left = door_state(HorizontalFacing::North, false);
        let b = door_box(true, left);
        assert!((b.max[0] - 3.0 / 16.0).abs() < 1e-6);
        // Петли справа (восток): полотно у восточного края.
        let right = door_state(HorizontalFacing::North, true);
        let b = door_box(true, right);
        assert!((b.min[0] - 13.0 / 16.0).abs() < 1e-6);
    }

    #[test]
    fn trapdoor_shapes_match_minecraft() {
        let bottom = trapdoor_state(HorizontalFacing::North, false);
        let b = trapdoor_box(false, bottom);
        assert!((b.max[1] - 3.0 / 16.0).abs() < 1e-6);
        let top = trapdoor_state(HorizontalFacing::North, true);
        let b = trapdoor_box(false, top);
        assert!((b.min[1] - 13.0 / 16.0).abs() < 1e-6);
        // Открытый люк с направлением на север стоит у южного края.
        let open = trapdoor_box(true, bottom);
        assert!((open.min[2] - 13.0 / 16.0).abs() < 1e-6);
    }

    #[test]
    fn panel_thickness_axis_matches_orientation() {
        // Закрытая дверь на север тонкая по Z; открытая — по X.
        let north = door_state(HorizontalFacing::North, false);
        assert_eq!(door_box(false, north).thickness_axis(), 2);
        assert_eq!(door_box(true, north).thickness_axis(), 0);
        // Закрытый люк тонкий по Y, открытый — по горизонтали.
        let trap = trapdoor_state(HorizontalFacing::North, false);
        assert_eq!(trapdoor_box(false, trap).thickness_axis(), 1);
        assert_eq!(trapdoor_box(true, trap).thickness_axis(), 2);
    }

    #[test]
    fn thickness_faces_sample_first_three_texture_pixels() {
        // Широкая грань показывает всю текстуру.
        assert_eq!(panel_face_uv(2, 2), PANEL_BROAD_UV);
        // Грань толщины: U занимает ровно первые 3 пикселя из 16.
        let strip = panel_face_uv(0, 2);
        assert_eq!(strip, PANEL_THICKNESS_UV);
        assert!((strip[2] - strip[0] - (3.0 / 16.0 - 0.002)).abs() < 1e-6);
        assert!(
            strip[2] < 3.0 / 16.0,
            "полоса не должна заходить на 4-й пиксель"
        );
    }
}
