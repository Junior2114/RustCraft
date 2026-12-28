use crate::assets::TextureId;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ToolKind {
    Pickaxe,
    Axe,
    Shovel,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ToolTier {
    Wood = 1,
    Stone = 2,
    Iron = 3,
    Gold = 4,
    Diamond = 5,
}

impl ToolTier {
    #[inline]
    pub const fn speed_multiplier(self) -> f32 {
        match self {
            Self::Wood => 2.0,
            Self::Stone => 4.0,
            Self::Iron => 6.0,
            Self::Gold => 12.0,
            Self::Diamond => 8.0,
        }
    }

    /// Уровень добычи, как в Minecraft: дерево и золото — 0, камень — 1,
    /// железо — 2, алмаз — 3. Золото быстрое, но не добывает руды железа и выше.
    #[inline]
    pub const fn harvest_level(self) -> u8 {
        match self {
            Self::Wood | Self::Gold => 0,
            Self::Stone => 1,
            Self::Iron => 2,
            Self::Diamond => 3,
        }
    }

    #[inline]
    pub const fn max_durability(self) -> u16 {
        match self {
            Self::Wood => 59,
            Self::Stone => 131,
            Self::Iron => 250,
            Self::Gold => 32,
            Self::Diamond => 1561,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BlockVisual {
    Empty,
    CubeAll(TextureId),
    CubeTopBottom {
        top: TextureId,
        bottom: TextureId,
        side: TextureId,
    },
    CubeDirectional {
        top: TextureId,
        bottom: TextureId,
        front: TextureId,
        side: TextureId,
        front_face: usize,
    },
    FlatItem(TextureId),
    /// Факел: тонкая палка + крест-пламя (строится отдельно в медере).
    Torch,
    /// Растение-крест (короткая трава): две скрещённые плоскости с alpha-cutout.
    CrossPlant(TextureId),
    /// Лестница: плоская панель на стене (строится отдельно в медере).
    Ladder,
    /// Котёл: полый блок с бортиком, внутренними стенками и дном.
    Cauldron,
}

pub struct BlockDef {
    pub name: &'static str,
    pub hardness: f32,
    pub preferred_tool: Option<ToolKind>,
    pub min_tier: Option<ToolTier>,
    pub tool_info: Option<(ToolKind, ToolTier)>,
    pub visual: BlockVisual,
    pub is_opaque: bool,
    pub in_creative: bool,
    pub drop: Option<BlockType>,
}

/// Пищевая ценность предмета. Отдельная маленькая структура, чтобы
/// еду можно было добавлять без изменения сигнатур `BlockDef`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FoodInfo {
    /// На сколько очков восстанавливается сытость.
    pub hunger: u8,
    /// На сколько очков восстанавливается здоровье.
    pub heal: u8,
}

#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum BlockType {
    Air = 0,
    Grass = 1,
    Dirt = 2,
    Stone = 3,
    OakLog = 4,
    Leaves = 5,
    CompactedDirt = 6,
    OakPlanks = 7,
    CraftingTable = 8,
    Stick = 9,
    WoodenShovel = 10,
    WoodenPickaxe = 11,
    WoodenAxe = 12,
    Cobblestone = 13,
    CoalOre = 14,
    IronOre = 15,
    Coal = 16,
    RawIron = 17,
    StoneShovel = 18,
    StonePickaxe = 19,
    StoneAxe = 20,
    Furnace = 21,
    IronIngot = 22,
    FurnaceLit = 23,
    FurnaceNorth = 24,
    FurnaceEast = 25,
    FurnaceWest = 26,
    FurnaceLitNorth = 27,
    FurnaceLitEast = 28,
    FurnaceLitWest = 29,
    IronShovel = 30,
    IronPickaxe = 31,
    IronAxe = 32,
    GoldOre = 33,
    DiamondOre = 34,
    RawGold = 35,
    GoldIngot = 36,
    Diamond = 37,
    GoldShovel = 38,
    GoldPickaxe = 39,
    GoldAxe = 40,
    DiamondShovel = 41,
    DiamondPickaxe = 42,
    DiamondAxe = 43,
    Chest = 44,
    ChestNorth = 45,
    ChestEast = 46,
    ChestWest = 47,
    Torch = 48,
    ShortGrass = 49,
    Ladder = 50,
    LadderNorth = 51,
    LadderEast = 52,
    LadderWest = 53,
    Apple = 54,
    /// Дубовые листья с яблоком: появляются ПКМ яблоком по листве.
    LeavesApple = 55,
    /// Варианты листвы с яблоками: яблоко лежит в разных местах / их два.
    LeavesApple2 = 56,
    LeavesApple3 = 57,
    LeavesApple4 = 58,
    LeavesApple5 = 59,
    LeavesApple6 = 60,
    /// Золотое яблоко: крафтится из яблока и золотых слитков.
    GoldenApple = 61,
    /// Песок: сыпучий блок, падает при отсутствии опоры.
    Sand = 62,
    /// Вода (источник). Дополнительные варианты `Water1..Water7` —
    /// текущая вода с уровнем 1..7 (чем больше число, тем дальше от источника).
    Water = 63,
    Water1 = 64,
    Water2 = 65,
    Water3 = 66,
    Water4 = 67,
    Water5 = 68,
    Water6 = 69,
    Water7 = 70,
    /// Падающий столб воды: вода течёт вниз по воздуху/траве.
    WaterFalling = 71,
    /// Пустое ведро: можно набрать воду из источника ПКМ.
    EmptyBucket = 72,
    /// Ведро с водой: можно поставить источник воды ПКМ.
    WaterBucket = 73,
    /// Железный шлем.
    IronHelmet = 74,
    /// Железный нагрудник.
    IronChestplate = 75,
    /// Железные поножи.
    IronLeggings = 76,
    /// Железные ботинки.
    IronBoots = 77,
    /// Берёзовое бревно: растёт в берёзовом лесу.
    BirchLog = 78,
    /// Берёзовые листья.
    BirchLeaves = 79,
    /// Берёзовые доски: крафтятся из берёзового бревна.
    BirchPlanks = 80,
    /// Берёзовые листья с яблоком (варианты наложения).
    BirchLeavesApple = 81,
    BirchLeavesApple2 = 82,
    BirchLeavesApple3 = 83,
    BirchLeavesApple4 = 84,
    BirchLeavesApple5 = 85,
    BirchLeavesApple6 = 86,
    /// Котёл: декоративный блок с полостью внутри.
    Cauldron = 87,
    /// Дубовые листья с тремя и четырьмя яблоками.
    LeavesAppleThree = 88,
    LeavesAppleFour = 89,
    /// Берёзовые листья с тремя и четырьмя яблоками.
    BirchLeavesAppleThree = 90,
    BirchLeavesAppleFour = 91,
    /// Ножницы: стригут овец (ПКМ), с овцы выпадает шерсть.
    Shears = 92,
    /// Белая шерсть: блок, который выпадает при стрижке овцы.
    WhiteWool = 93,
    /// Яйцо спавна овцы: ПКМ по блоку создаёт овцу.
    SheepSpawnEgg = 94,
    /// Яйцо спавна коровы.
    CowSpawnEgg = 95,
    /// Яйцо спавна курицы.
    ChickenSpawnEgg = 96,
    /// Еловое бревно: растёт в тайге.
    SpruceLog = 97,
    /// Еловые листья.
    SpruceLeaves = 98,
    /// Еловые доски: крафтятся из елового бревна.
    SprucePlanks = 99,
    /// Сырая говядина.
    Beef = 100,
    /// Жареная говядина (стейк).
    CookedBeef = 101,
    /// Сырая курица.
    RawChicken = 102,
    /// Жареная курица.
    CookedChicken = 103,
    /// Сырая треска.
    Cod = 104,
    /// Жареная треска.
    CookedCod = 105,
    /// Сырой лосось.
    Salmon = 106,
    /// Жареный лосось.
    CookedSalmon = 107,
    /// Сырая баранина.
    Mutton = 108,
    /// Жареная баранина.
    CookedMutton = 109,
    /// Сырая свинина.
    Porkchop = 110,
    /// Жареная свинина.
    CookedPorkchop = 111,
    /// Картофель.
    Potato = 112,
    /// Печёный картофель.
    BakedPotato = 113,
    /// Морковь.
    Carrot = 114,
    /// Свёкла.
    Beetroot = 115,
    /// Хлеб.
    Bread = 116,
    /// Печенье.
    Cookie = 117,
    /// Фонарь: носится в особом слоте инвентаря, светит в руке.
    Lantern = 118,
    /// Древесный уголь: получается в печи из брёвен, как в Minecraft.
    Charcoal = 119,
    /// Бедрок: неразрушим в выживании, но разрушается в творческом режиме.
    Bedrock = 120,
    /// Глубинный сланец: камень глубоких слоёв (ниже высоты 0).
    Deepslate = 121,
    /// Глубинные руды.
    DeepslateCoalOre = 122,
    DeepslateIronOre = 123,
    DeepslateGoldOre = 124,
    DeepslateDiamondOre = 125,
    DeepslateRedstoneOre = 126,
    /// Красная руда и блок красной пыли.
    RedstoneOre = 127,
    RedstoneBlock = 128,
    /// Двери (нижняя и верхняя половины, закрытые/открытые).
    OakDoorBottom = 129,
    OakDoorBottomOpen = 130,
    OakDoorTop = 131,
    OakDoorTopOpen = 132,
    BirchDoorBottom = 133,
    BirchDoorBottomOpen = 134,
    BirchDoorTop = 135,
    BirchDoorTopOpen = 136,
    SpruceDoorBottom = 137,
    SpruceDoorBottomOpen = 138,
    SpruceDoorTop = 139,
    SpruceDoorTopOpen = 140,
    /// Люки (закрытые/открытые).
    OakTrapdoor = 141,
    OakTrapdoorOpen = 142,
    BirchTrapdoor = 143,
    BirchTrapdoorOpen = 144,
    SpruceTrapdoor = 145,
    SpruceTrapdoorOpen = 146,
    /// Ступеньки.
    OakStairs = 147,
    BirchStairs = 148,
    SpruceStairs = 149,
    StoneStairs = 150,
    CobblestoneStairs = 151,
    /// Акация.
    AcaciaLog = 152,
    AcaciaLeaves = 153,
    AcaciaPlanks = 154,
    AcaciaDoorBottom = 155,
    AcaciaDoorBottomOpen = 156,
    AcaciaDoorTop = 157,
    AcaciaDoorTopOpen = 158,
    AcaciaTrapdoor = 159,
    AcaciaTrapdoorOpen = 160,
    AcaciaStairs = 161,
    /// Мечи.
    WoodenSword = 162,
    StoneSword = 163,
    IronSword = 164,
    GoldSword = 165,
    DiamondSword = 166,
}

/// Разделы творческого инвентаря, как вкладки в Minecraft.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CreativeCategory {
    Blocks,
    Natural,
    Functional,
    Tools,
    Materials,
    /// Вкладка рюкзака: показывает оставшиеся 27 слотов инвентаря (9..36).
    /// Это не раздел предметов, а доступ к хранилищу игрока.
    Storage,
}

mod registry;

mod defs;

pub mod state;
pub use state::*;

/// Поворот горизонтального направления на 90° по часовой стрелке (вид сверху).
pub const fn rotate_cw(dir: (i32, i32)) -> (i32, i32) {
    (-dir.1, dir.0)
}

/// Поворот горизонтального направления на 90° против часовой стрелки.
pub const fn rotate_ccw(dir: (i32, i32)) -> (i32, i32) {
    (dir.1, -dir.0)
}

impl BlockType {
    #[inline]
    pub const fn is_furnace(self) -> bool {
        matches!(
            self,
            Self::Furnace
                | Self::FurnaceNorth
                | Self::FurnaceEast
                | Self::FurnaceWest
                | Self::FurnaceLit
                | Self::FurnaceLitNorth
                | Self::FurnaceLitEast
                | Self::FurnaceLitWest
        )
    }

    #[inline]
    pub const fn is_chest(self) -> bool {
        matches!(
            self,
            Self::Chest | Self::ChestNorth | Self::ChestEast | Self::ChestWest
        )
    }

    #[inline]
    pub const fn is_cauldron(self) -> bool {
        matches!(self, Self::Cauldron)
    }

    #[inline]
    pub const fn is_shears(self) -> bool {
        matches!(self, Self::Shears)
    }

    /// Яйцо спавна моба (овца, корова, курица).
    #[inline]
    pub const fn is_spawn_egg(self) -> bool {
        matches!(
            self,
            Self::SheepSpawnEgg | Self::CowSpawnEgg | Self::ChickenSpawnEgg
        )
    }

    /// Бревно дерева (дуб, берёза или ель).
    #[inline]
    pub const fn is_log(self) -> bool {
        matches!(self, Self::OakLog | Self::BirchLog | Self::SpruceLog)
    }

    /// Рудный блок, который подсвечивается в режиме срубки.
    #[inline]
    pub const fn is_deepslate_ore(self) -> bool {
        matches!(
            self,
            Self::DeepslateCoalOre
                | Self::DeepslateIronOre
                | Self::DeepslateGoldOre
                | Self::DeepslateDiamondOre
                | Self::DeepslateRedstoneOre
        )
    }

    #[inline]
    pub const fn is_ore(self) -> bool {
        matches!(
            self,
            Self::CoalOre
                | Self::IronOre
                | Self::GoldOre
                | Self::DiamondOre
                | Self::RedstoneOre
                | Self::DeepslateCoalOre
                | Self::DeepslateIronOre
                | Self::DeepslateGoldOre
                | Self::DeepslateDiamondOre
                | Self::DeepslateRedstoneOre
        )
    }

    #[inline]
    pub const fn is_door(self) -> bool {
        matches!(
            self,
            Self::OakDoorBottom
                | Self::OakDoorBottomOpen
                | Self::OakDoorTop
                | Self::OakDoorTopOpen
                | Self::BirchDoorBottom
                | Self::BirchDoorBottomOpen
                | Self::BirchDoorTop
                | Self::BirchDoorTopOpen
                | Self::SpruceDoorBottom
                | Self::SpruceDoorBottomOpen
                | Self::SpruceDoorTop
                | Self::SpruceDoorTopOpen
                | Self::AcaciaDoorBottom
                | Self::AcaciaDoorBottomOpen
                | Self::AcaciaDoorTop
                | Self::AcaciaDoorTopOpen
        )
    }

    #[inline]
    pub const fn is_trapdoor(self) -> bool {
        matches!(
            self,
            Self::OakTrapdoor
                | Self::OakTrapdoorOpen
                | Self::BirchTrapdoor
                | Self::BirchTrapdoorOpen
                | Self::SpruceTrapdoor
                | Self::SpruceTrapdoorOpen
                | Self::AcaciaTrapdoor
                | Self::AcaciaTrapdoorOpen
        )
    }

    #[inline]
    pub const fn is_stairs(self) -> bool {
        matches!(
            self,
            Self::OakStairs
                | Self::BirchStairs
                | Self::SpruceStairs
                | Self::StoneStairs
                | Self::CobblestoneStairs
                | Self::AcaciaStairs
        )
    }

    #[inline]
    pub const fn is_door_open(self) -> bool {
        matches!(
            self,
            Self::OakDoorBottomOpen
                | Self::OakDoorTopOpen
                | Self::BirchDoorBottomOpen
                | Self::BirchDoorTopOpen
                | Self::SpruceDoorBottomOpen
                | Self::SpruceDoorTopOpen
                | Self::AcaciaDoorBottomOpen
                | Self::AcaciaDoorTopOpen
        )
    }

    #[inline]
    pub const fn is_trapdoor_open(self) -> bool {
        matches!(
            self,
            Self::OakTrapdoorOpen
                | Self::BirchTrapdoorOpen
                | Self::SpruceTrapdoorOpen
                | Self::AcaciaTrapdoorOpen
        )
    }

    /// Верхняя половина двери (в Minecraft — свойство `half = upper`).
    #[inline]
    pub const fn is_door_upper(self) -> bool {
        matches!(
            self,
            Self::OakDoorTop
                | Self::OakDoorTopOpen
                | Self::BirchDoorTop
                | Self::BirchDoorTopOpen
                | Self::SpruceDoorTop
                | Self::SpruceDoorTopOpen
                | Self::AcaciaDoorTop
                | Self::AcaciaDoorTopOpen
        )
    }

    /// Та же дверь с заданным состоянием открытости.
    pub const fn door_with_open(self, open: bool) -> Self {
        match (self, open) {
            (Self::OakDoorBottom, true) => Self::OakDoorBottomOpen,
            (Self::OakDoorBottomOpen, false) => Self::OakDoorBottom,
            (Self::OakDoorTop, true) => Self::OakDoorTopOpen,
            (Self::OakDoorTopOpen, false) => Self::OakDoorTop,
            (Self::BirchDoorBottom, true) => Self::BirchDoorBottomOpen,
            (Self::BirchDoorBottomOpen, false) => Self::BirchDoorBottom,
            (Self::BirchDoorTop, true) => Self::BirchDoorTopOpen,
            (Self::BirchDoorTopOpen, false) => Self::BirchDoorTop,
            (Self::SpruceDoorBottom, true) => Self::SpruceDoorBottomOpen,
            (Self::SpruceDoorBottomOpen, false) => Self::SpruceDoorBottom,
            (Self::SpruceDoorTop, true) => Self::SpruceDoorTopOpen,
            (Self::SpruceDoorTopOpen, false) => Self::SpruceDoorTop,
            (Self::AcaciaDoorBottom, true) => Self::AcaciaDoorBottomOpen,
            (Self::AcaciaDoorBottomOpen, false) => Self::AcaciaDoorBottom,
            (Self::AcaciaDoorTop, true) => Self::AcaciaDoorTopOpen,
            (Self::AcaciaDoorTopOpen, false) => Self::AcaciaDoorTop,
            (other, _) => other,
        }
    }

    /// Тот же люк с заданным состоянием открытости.
    pub const fn trapdoor_with_open(self, open: bool) -> Self {
        match (self, open) {
            (Self::OakTrapdoor, true) => Self::OakTrapdoorOpen,
            (Self::OakTrapdoorOpen, false) => Self::OakTrapdoor,
            (Self::BirchTrapdoor, true) => Self::BirchTrapdoorOpen,
            (Self::BirchTrapdoorOpen, false) => Self::BirchTrapdoor,
            (Self::SpruceTrapdoor, true) => Self::SpruceTrapdoorOpen,
            (Self::SpruceTrapdoorOpen, false) => Self::SpruceTrapdoor,
            (Self::AcaciaTrapdoor, true) => Self::AcaciaTrapdoorOpen,
            (Self::AcaciaTrapdoorOpen, false) => Self::AcaciaTrapdoor,
            (other, _) => other,
        }
    }

    /// Верхняя половина двери того же вида дерева.
    pub const fn door_upper(self) -> Self {
        match self.canonical_item() {
            Self::OakDoorBottom => Self::OakDoorTop,
            Self::BirchDoorBottom => Self::BirchDoorTop,
            Self::SpruceDoorBottom => Self::SpruceDoorTop,
            _ => Self::AcaciaDoorTop,
        }
    }

    /// Нижняя половина двери того же вида дерева.
    pub const fn door_lower(self) -> Self {
        match self.canonical_item() {
            Self::OakDoorBottom => Self::OakDoorBottom,
            Self::BirchDoorBottom => Self::BirchDoorBottom,
            Self::SpruceDoorBottom => Self::SpruceDoorBottom,
            _ => Self::AcaciaDoorBottom,
        }
    }

    /// Спрайт предмета «дверь» для показа в руке (`*_door.png`).
    /// Для еловой двери отдельной текстуры предмета нет — `None`.
    pub const fn door_item_texture(self) -> Option<TextureId> {
        match self.canonical_item() {
            Self::OakDoorBottom => Some(TextureId::OakDoorItem),
            Self::BirchDoorBottom => Some(TextureId::BirchDoorItem),
            Self::AcaciaDoorBottom => Some(TextureId::AcaciaDoorItem),
            _ => None,
        }
    }

    /// Текстура плоского спрайта для руки: у дверей — специальная
    /// `*_door.png`, у люков — текстура люка. У остальных блоков `None`.
    pub const fn held_item_texture(self) -> Option<TextureId> {
        if self.is_door() {
            self.door_item_texture()
        } else if self.is_trapdoor() {
            Some(self.icon_texture())
        } else {
            None
        }
    }

    /// Полный куб (используется для выбора петель двери, как
    /// `isCollisionShapeFullBlock` в Minecraft).
    #[inline]
    pub const fn is_full_cube(self) -> bool {
        self.is_collision_solid() && !self.is_door() && !self.is_trapdoor()
    }

    #[inline]
    pub const fn is_sword(self) -> bool {
        matches!(
            self,
            Self::WoodenSword
                | Self::StoneSword
                | Self::IronSword
                | Self::GoldSword
                | Self::DiamondSword
        )
    }

    #[inline]
    pub const fn is_axe(self) -> bool {
        matches!(
            self,
            Self::WoodenAxe | Self::StoneAxe | Self::IronAxe | Self::GoldAxe | Self::DiamondAxe
        )
    }

    /// Урон по мобам. Меч бьёт сильнее топора, топор — сильнее руки и
    /// остальных инструментов.
    pub const fn attack_damage(self) -> u8 {
        match self {
            Self::WoodenSword => 4,
            Self::StoneSword => 5,
            Self::IronSword => 6,
            Self::GoldSword => 4,
            Self::DiamondSword => 7,
            Self::WoodenAxe => 3,
            Self::StoneAxe => 4,
            Self::IronAxe => 5,
            Self::GoldAxe => 3,
            Self::DiamondAxe => 6,
            _ => 2,
        }
    }

    #[inline]
    pub const fn is_acacia_leaves(self) -> bool {
        matches!(self, Self::AcaciaLeaves)
    }

    #[inline]
    pub const fn is_acacia_log(self) -> bool {
        matches!(self, Self::AcaciaLog)
    }

    #[inline]
    pub const fn is_acacia_planks(self) -> bool {
        matches!(self, Self::AcaciaPlanks)
    }

    /// Направление, в которое смотрит передняя грань сундука.
    #[inline]
    pub const fn chest_facing(self) -> Option<(i32, i32)> {
        match self {
            Self::Chest => Some((0, 1)),
            Self::ChestNorth => Some((0, -1)),
            Self::ChestEast => Some((1, 0)),
            Self::ChestWest => Some((-1, 0)),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_ladder(self) -> bool {
        matches!(
            self,
            Self::Ladder | Self::LadderNorth | Self::LadderEast | Self::LadderWest
        )
    }

    /// Предметная форма блока: ориентированные варианты лестницы
    /// превращаются в обычную лестницу, чтобы предметы складывались в стак.
    #[inline]
    pub const fn canonical_item(self) -> Self {
        if self.is_ladder() {
            Self::Ladder
        } else if self.is_water() {
            Self::Water
        } else if self.is_door() {
            match self {
                Self::OakDoorBottom
                | Self::OakDoorBottomOpen
                | Self::OakDoorTop
                | Self::OakDoorTopOpen => Self::OakDoorBottom,
                Self::BirchDoorBottom
                | Self::BirchDoorBottomOpen
                | Self::BirchDoorTop
                | Self::BirchDoorTopOpen => Self::BirchDoorBottom,
                Self::SpruceDoorBottom
                | Self::SpruceDoorBottomOpen
                | Self::SpruceDoorTop
                | Self::SpruceDoorTopOpen => Self::SpruceDoorBottom,
                _ => Self::AcaciaDoorBottom,
            }
        } else if self.is_trapdoor() {
            match self {
                Self::OakTrapdoor | Self::OakTrapdoorOpen => Self::OakTrapdoor,
                Self::BirchTrapdoor | Self::BirchTrapdoorOpen => Self::BirchTrapdoor,
                Self::SpruceTrapdoor | Self::SpruceTrapdoorOpen => Self::SpruceTrapdoor,
                _ => Self::AcaciaTrapdoor,
            }
        } else {
            self
        }
    }

    /// Листва с яблоком (любой вид и визуальный вариант).
    #[inline]
    pub const fn is_apple_leaves(self) -> bool {
        self.is_oak_apple_leaves() || self.is_birch_apple_leaves()
    }

    /// Дубовая листва с яблоком.
    #[inline]
    pub const fn is_oak_apple_leaves(self) -> bool {
        matches!(
            self,
            Self::LeavesApple
                | Self::LeavesApple2
                | Self::LeavesApple3
                | Self::LeavesApple4
                | Self::LeavesApple5
                | Self::LeavesApple6
                | Self::LeavesAppleThree
                | Self::LeavesAppleFour
        )
    }

    /// Берёзовая листва с яблоком.
    #[inline]
    pub const fn is_birch_apple_leaves(self) -> bool {
        matches!(
            self,
            Self::BirchLeavesApple
                | Self::BirchLeavesApple2
                | Self::BirchLeavesApple3
                | Self::BirchLeavesApple4
                | Self::BirchLeavesApple5
                | Self::BirchLeavesApple6
                | Self::BirchLeavesAppleThree
                | Self::BirchLeavesAppleFour
        )
    }

    /// Дубовая листва (обычная или с яблоками).
    #[inline]
    pub const fn is_oak_leaves(self) -> bool {
        matches!(self, Self::Leaves) || self.is_oak_apple_leaves()
    }

    /// Берёзовая листва (обычная или с яблоками).
    #[inline]
    pub const fn is_birch_leaves(self) -> bool {
        matches!(self, Self::BirchLeaves) || self.is_birch_apple_leaves()
    }

    /// Еловая листва.
    #[inline]
    pub const fn is_spruce_leaves(self) -> bool {
        matches!(self, Self::SpruceLeaves)
    }

    /// Сколько яблок висит на листве (1..4), если это листва с яблоками.
    #[inline]
    pub const fn apple_count(self) -> Option<u8> {
        match self {
            Self::LeavesApple
            | Self::LeavesApple2
            | Self::LeavesApple3
            | Self::LeavesApple4
            | Self::LeavesApple5
            | Self::BirchLeavesApple
            | Self::BirchLeavesApple2
            | Self::BirchLeavesApple3
            | Self::BirchLeavesApple4
            | Self::BirchLeavesApple5 => Some(1),
            Self::LeavesApple6 | Self::BirchLeavesApple6 => Some(2),
            Self::LeavesAppleThree | Self::BirchLeavesAppleThree => Some(3),
            Self::LeavesAppleFour | Self::BirchLeavesAppleFour => Some(4),
            _ => None,
        }
    }

    /// Вариант дубовых листьев с заданным числом яблок (1..4).
    #[inline]
    pub const fn oak_apple_leaves_with_count(count: u8, seed: u32) -> Option<Self> {
        match count {
            1 => Some(Self::APPLE_LEAVES[(seed % 5) as usize]),
            2 => Some(Self::LeavesApple6),
            3 => Some(Self::LeavesAppleThree),
            4 => Some(Self::LeavesAppleFour),
            _ => None,
        }
    }

    /// Вариант берёзовых листьев с заданным числом яблок (1..4).
    #[inline]
    pub const fn birch_apple_leaves_with_count(count: u8, seed: u32) -> Option<Self> {
        match count {
            1 => Some(Self::BIRCH_APPLE_LEAVES[(seed % 5) as usize]),
            2 => Some(Self::BirchLeavesApple6),
            3 => Some(Self::BirchLeavesAppleThree),
            4 => Some(Self::BirchLeavesAppleFour),
            _ => None,
        }
    }

    /// Выбирает вариант наложения яблока на дубовую листву.
    #[inline]
    pub const fn apple_leaves_variant(seed: u32) -> Self {
        Self::APPLE_LEAVES[(seed % Self::APPLE_LEAVES.len() as u32) as usize]
    }

    /// Выбирает вариант наложения яблока на берёзовую листву.
    #[inline]
    pub const fn birch_apple_leaves_variant(seed: u32) -> Self {
        Self::BIRCH_APPLE_LEAVES[(seed % Self::BIRCH_APPLE_LEAVES.len() as u32) as usize]
    }

    /// Направление от опоры к лестнице (сторона, с которой на неё заходят).
    #[inline]
    pub const fn ladder_facing(self) -> Option<(i32, i32)> {
        match self {
            Self::Ladder => Some((0, 1)),
            Self::LadderNorth => Some((0, -1)),
            Self::LadderEast => Some((1, 0)),
            Self::LadderWest => Some((-1, 0)),
            _ => None,
        }
    }

    /// Вариант лестницы для установки на грань с нормалью `normal`.
    #[inline]
    pub const fn ladder_for_normal(normal: [i32; 3]) -> Option<Self> {
        match normal {
            [0, 0, 1] => Some(Self::Ladder),
            [0, 0, -1] => Some(Self::LadderNorth),
            [1, 0, 0] => Some(Self::LadderEast),
            [-1, 0, 0] => Some(Self::LadderWest),
            _ => None,
        }
    }

    #[inline]
    pub fn chest_facing_player(look_x: f32, look_z: f32) -> Self {
        if look_x.abs() > look_z.abs() {
            if look_x > 0.0 {
                Self::ChestWest
            } else {
                Self::ChestEast
            }
        } else if look_z > 0.0 {
            Self::ChestNorth
        } else {
            Self::Chest
        }
    }

    #[inline]
    pub const fn is_furnace_lit(self) -> bool {
        matches!(
            self,
            Self::FurnaceLit | Self::FurnaceLitNorth | Self::FurnaceLitEast | Self::FurnaceLitWest
        )
    }

    #[inline]
    pub const fn with_furnace_lit(self, lit: bool) -> Self {
        match (self, lit) {
            (Self::Furnace | Self::FurnaceLit, true) => Self::FurnaceLit,
            (Self::Furnace | Self::FurnaceLit, false) => Self::Furnace,
            (Self::FurnaceNorth | Self::FurnaceLitNorth, true) => Self::FurnaceLitNorth,
            (Self::FurnaceNorth | Self::FurnaceLitNorth, false) => Self::FurnaceNorth,
            (Self::FurnaceEast | Self::FurnaceLitEast, true) => Self::FurnaceLitEast,
            (Self::FurnaceEast | Self::FurnaceLitEast, false) => Self::FurnaceEast,
            (Self::FurnaceWest | Self::FurnaceLitWest, true) => Self::FurnaceLitWest,
            (Self::FurnaceWest | Self::FurnaceLitWest, false) => Self::FurnaceWest,
            (other, _) => other,
        }
    }

    #[inline]
    pub fn furnace_facing_player(look_x: f32, look_z: f32) -> Self {
        if look_x.abs() > look_z.abs() {
            if look_x > 0.0 {
                Self::FurnaceWest
            } else {
                Self::FurnaceEast
            }
        } else if look_z > 0.0 {
            Self::FurnaceNorth
        } else {
            Self::Furnace
        }
    }

    #[inline]
    pub const fn name_only(self) -> &'static str {
        self.def().name
    }

    /// Ищет предмет/блок для команды /give и автодополнения чата:
    /// понимает название из игры («Камень»), английское имя (`stone`,
    /// `oak_log`, `minecraft:stone`) и числовой id блока.
    pub fn from_command_name(name: &str) -> Option<Self> {
        let raw = name.trim().to_ascii_lowercase();
        let raw = raw.strip_prefix("minecraft:").unwrap_or(&raw).trim();
        if raw.is_empty() {
            return None;
        }
        if let Ok(id) = raw.parse::<u8>() {
            if let Some(block) = Self::from_u8(id) {
                if block != Self::Air {
                    return Some(block.canonical_item());
                }
            }
        }
        let squash = |s: &str| -> String {
            s.chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect()
        };
        let key = squash(raw);
        Self::ALL.iter().copied().find_map(|block| {
            if block == Self::Air {
                return None;
            }
            let english = squash(&format!("{block:?}"));
            let russian = squash(block.name_only());
            (english == key || russian == key).then(|| block.canonical_item())
        })
    }

    #[inline]
    pub const fn hardness(self) -> f32 {
        self.def().hardness
    }

    #[inline]
    pub const fn is_opaque(self) -> bool {
        self.def().is_opaque
    }

    #[inline]
    pub const fn in_creative(self) -> bool {
        self.def().in_creative
    }

    #[inline]
    pub const fn tool_info(self) -> Option<(ToolKind, ToolTier)> {
        self.def().tool_info
    }

    #[inline]
    pub const fn is_tool(self) -> bool {
        self.def().tool_info.is_some()
    }

    /// Пищевая ценность предмета. Значения сытости как в Minecraft;
    /// приготовленная еда сытнее сырой.
    #[inline]
    pub const fn food_info(self) -> Option<FoodInfo> {
        match self {
            Self::Apple => Some(FoodInfo { hunger: 4, heal: 2 }),
            // В Minecraft золотое яблоко даёт 4 сытости и эффект регенерации,
            // а не больше сытости, чем обычное яблоко.
            Self::GoldenApple => Some(FoodInfo { hunger: 4, heal: 8 }),
            Self::Beef | Self::Porkchop => Some(FoodInfo { hunger: 3, heal: 0 }),
            Self::CookedBeef | Self::CookedPorkchop => Some(FoodInfo { hunger: 8, heal: 0 }),
            Self::RawChicken | Self::Cod | Self::Salmon | Self::Mutton => {
                Some(FoodInfo { hunger: 2, heal: 0 })
            }
            Self::CookedChicken | Self::CookedSalmon | Self::CookedMutton => {
                Some(FoodInfo { hunger: 6, heal: 0 })
            }
            Self::CookedCod => Some(FoodInfo { hunger: 5, heal: 0 }),
            Self::Potato | Self::Beetroot => Some(FoodInfo { hunger: 1, heal: 0 }),
            Self::BakedPotato | Self::Bread => Some(FoodInfo { hunger: 5, heal: 0 }),
            Self::Carrot => Some(FoodInfo { hunger: 3, heal: 0 }),
            Self::Cookie => Some(FoodInfo { hunger: 2, heal: 0 }),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_flat_item(self) -> bool {
        matches!(self.def().visual, BlockVisual::FlatItem(_))
    }

    /// Является ли предмет частью брони (носится в слотах брони).
    #[inline]
    pub const fn is_armor(self) -> bool {
        matches!(
            self,
            Self::IronHelmet | Self::IronChestplate | Self::IronLeggings | Self::IronBoots
        )
    }

    /// Очки защиты брони, как в Minecraft: шлем 2, нагрудник 6,
    /// поножи 5, ботинки 2 (полный железный комплект — 15).
    #[inline]
    pub const fn armor_points(self) -> u8 {
        match self {
            Self::IronHelmet => 2,
            Self::IronChestplate => 6,
            Self::IronLeggings => 5,
            Self::IronBoots => 2,
            _ => 0,
        }
    }

    #[inline]
    pub const fn is_placeable_block(self) -> bool {
        !matches!(
            self.def().visual,
            BlockVisual::Empty | BlockVisual::FlatItem(_)
        )
    }

    /// Блок имеет физические столкновения (коллизия игрока/предметов).
    /// Вода любого уровня (источник или текущая).
    #[inline]
    pub const fn is_water(self) -> bool {
        matches!(
            self,
            Self::Water
                | Self::Water1
                | Self::Water2
                | Self::Water3
                | Self::Water4
                | Self::Water5
                | Self::Water6
                | Self::Water7
                | Self::WaterFalling
        )
    }

    /// Падающая вода (полный столб без горизонтального уровня).
    #[inline]
    pub const fn is_falling_water(self) -> bool {
        matches!(self, Self::WaterFalling)
    }

    #[inline]
    pub const fn is_sand(self) -> bool {
        matches!(self, Self::Sand)
    }

    /// Уровень воды: 0 — источник, 1..7 — расстояние от источника.
    #[inline]
    pub const fn water_level(self) -> Option<u8> {
        match self {
            Self::Water => Some(0),
            Self::Water1 => Some(1),
            Self::Water2 => Some(2),
            Self::Water3 => Some(3),
            Self::Water4 => Some(4),
            Self::Water5 => Some(5),
            Self::Water6 => Some(6),
            Self::Water7 => Some(7),
            Self::WaterFalling => Some(0),
            _ => None,
        }
    }

    /// Высота поверхности воды в блоке (как в Minecraft): источник — 8/9,
    /// уровень 1..7 — (8-level)/9, падающий столб — полная клетка.
    #[inline]
    pub fn water_surface_height(self) -> f32 {
        if self == Self::WaterFalling {
            1.0
        } else if let Some(level) = self.water_level() {
            (8 - level) as f32 / 9.0
        } else {
            0.0
        }
    }

    #[inline]
    pub const fn water_with_level(level: u8) -> Self {
        match level {
            0 => Self::Water,
            1 => Self::Water1,
            2 => Self::Water2,
            3 => Self::Water3,
            4 => Self::Water4,
            5 => Self::Water5,
            6 => Self::Water6,
            _ => Self::Water7,
        }
    }

    #[inline]
    pub const fn is_collision_solid(self) -> bool {
        if self.is_door_open() || self.is_trapdoor_open() {
            return false;
        }
        !matches!(
            self,
            Self::Air
                | Self::Torch
                | Self::ShortGrass
                | Self::Ladder
                | Self::LadderNorth
                | Self::LadderEast
                | Self::LadderWest
        ) && !self.is_water()
    }

    /// Блок выбирается прицелом/рейкастом (включая факел, но не воду).
    #[inline]
    pub const fn is_selectable(self) -> bool {
        !matches!(self, Self::Air) && !self.is_water()
    }

    #[inline]
    pub const fn is_torch(self) -> bool {
        matches!(self, Self::Torch)
    }

    #[inline]
    pub const fn is_cross_plant(self) -> bool {
        matches!(self, Self::ShortGrass)
    }

    #[inline]
    pub const fn max_stack_size(self) -> u8 {
        match self {
            // В Minecraft пустое ведро стакается по 16, полное — по 1.
            Self::EmptyBucket => 16,
            Self::WaterBucket => 1,
            _ if self.is_tool()
                || self.is_armor()
                || self.is_shears()
                || matches!(self, Self::Lantern) =>
            {
                1
            }
            _ => 64,
        }
    }

    #[inline]
    pub const fn max_durability(self) -> Option<u16> {
        match self.def().tool_info {
            Some((_, tier)) => Some(tier.max_durability()),
            // Ножницы в Minecraft выдерживают 238 использований.
            None if self.is_shears() => Some(238),
            None => None,
        }
    }

    #[inline]
    pub const fn icon_texture(self) -> TextureId {
        if self.is_furnace_lit() {
            return TextureId::FurnaceFrontOn;
        }
        if self.is_furnace() {
            return TextureId::FurnaceFront;
        }
        if self.is_chest() {
            return TextureId::ChestNormal;
        }
        if self.is_torch() {
            return TextureId::Torch;
        }
        if self.is_ladder() {
            return TextureId::Ladder;
        }
        if self.is_cross_plant() {
            return TextureId::ShortGrass;
        }
        if self.is_cauldron() {
            return TextureId::CauldronSide;
        }
        if self.is_door() && self.is_door_upper() {
            return match self.canonical_item() {
                Self::OakDoorBottom => TextureId::OakDoorTop,
                Self::BirchDoorBottom => TextureId::BirchDoorTop,
                Self::SpruceDoorBottom => TextureId::SpruceDoorTop,
                _ => TextureId::AcaciaDoorTop,
            };
        }
        match self.def().visual {
            BlockVisual::Empty => TextureId::GrassSide,
            BlockVisual::CubeAll(tex) => tex,
            BlockVisual::CubeTopBottom { side, .. } => side,
            BlockVisual::CubeDirectional { top, .. } => top,
            BlockVisual::FlatItem(tex) => tex,
            BlockVisual::Torch => TextureId::Torch,
            BlockVisual::CrossPlant(tex) => tex,
            BlockVisual::Ladder => TextureId::Ladder,
            BlockVisual::Cauldron => TextureId::CauldronSide,
        }
    }

    /// Может ли инструмент в руке добыть блок (учитывая тип и уровень, как в Minecraft)
    pub fn can_harvest_with(self, held: Option<BlockType>) -> bool {
        let def = self.def();
        match def.min_tier {
            None => true,
            Some(min_tier) => match (def.preferred_tool, held.and_then(|b| b.tool_info())) {
                (Some(req_kind), Some((held_kind, held_tier))) => {
                    req_kind == held_kind && held_tier.harvest_level() >= min_tier.harvest_level()
                }
                _ => false,
            },
        }
    }

    /// Время добычи в секундах, округлённое до игрового тика (1/20 с), как в Minecraft.
    pub fn break_time_with_tool(self, held: Option<BlockType>) -> f32 {
        // Бедрок нельзя сломать в выживании; в творческом режиме он
        // разрушается сразу, минуя расчёт времени добычи.
        if self == Self::Bedrock {
            return f32::INFINITY;
        }
        let hardness = self.hardness();
        if hardness <= 0.0 {
            return 0.05;
        }

        let def = self.def();
        let tool = held.and_then(|b| b.tool_info());

        let speed = match (def.preferred_tool, tool) {
            (Some(req_kind), Some((held_kind, tool_info))) if req_kind == held_kind => {
                tool_info.speed_multiplier()
            }
            _ => 1.0,
        };

        // 30 — правильный инструмент, 100 — без подходящего инструмента/уровня.
        let divisor = if self.can_harvest_with(held) {
            30.0
        } else {
            100.0
        };
        let ticks = (hardness * divisor / speed).ceil();
        ticks / 20.0
    }

    pub fn drop_item_with_tool(self, held: Option<BlockType>) -> Option<BlockType> {
        if !self.can_harvest_with(held) {
            return None;
        }

        self.def().drop
    }

    #[inline]
    pub const fn face_texture(self, face_idx: usize) -> (u32, [f32; 4]) {
        const EPS: f32 = 0.002;
        match self.def().visual {
            BlockVisual::Empty => (0, [0.0, 0.0, 1.0, 1.0]),
            BlockVisual::CubeAll(tex) => (tex.layer(), [EPS, EPS, 1.0 - EPS, 1.0 - EPS]),
            BlockVisual::CubeTopBottom { top, bottom, side } => match face_idx {
                0 => (top.layer(), [EPS, EPS, 1.0 - EPS, 1.0 - EPS]),
                1 => (bottom.layer(), [EPS, EPS, 1.0 - EPS, 1.0 - EPS]),
                _ => (side.layer(), [EPS, EPS, 1.0 - EPS, 1.0 - EPS]),
            },
            BlockVisual::CubeDirectional {
                top,
                bottom,
                front,
                side,
                front_face,
            } => {
                // Сундук использует единый атлас normal.png для всех граней.
                if self.is_chest() {
                    return (
                        TextureId::ChestNormal.layer(),
                        [EPS, EPS, 1.0 - EPS, 1.0 - EPS],
                    );
                }
                if face_idx == 0 {
                    (top.layer(), [EPS, EPS, 1.0 - EPS, 1.0 - EPS])
                } else if face_idx == 1 {
                    (bottom.layer(), [EPS, EPS, 1.0 - EPS, 1.0 - EPS])
                } else if face_idx == front_face {
                    (front.layer(), [EPS, EPS, 1.0 - EPS, 1.0 - EPS])
                } else {
                    (side.layer(), [EPS, EPS, 1.0 - EPS, 1.0 - EPS])
                }
            }
            BlockVisual::FlatItem(tex) => (tex.layer(), [0.001, 0.001, 0.999, 0.999]),
            // Медер строит факел отдельно (TorchStick/TorchFlame). Здесь —
            // плоский спрайт torch.png для руки/дропа.
            BlockVisual::Torch => (TextureId::Torch.layer(), [EPS, EPS, 1.0 - EPS, 1.0 - EPS]),
            BlockVisual::CrossPlant(tex) => (tex.layer(), [0.001, 0.001, 0.999, 0.999]),
            BlockVisual::Ladder => (TextureId::Ladder.layer(), [EPS, EPS, 1.0 - EPS, 1.0 - EPS]),
            BlockVisual::Cauldron => match face_idx {
                0 => (
                    TextureId::CauldronTop.layer(),
                    [EPS, EPS, 1.0 - EPS, 1.0 - EPS],
                ),
                1 => (
                    TextureId::CauldronBottom.layer(),
                    [EPS, EPS, 1.0 - EPS, 1.0 - EPS],
                ),
                _ => (
                    TextureId::CauldronSide.layer(),
                    [EPS, EPS, 1.0 - EPS, 1.0 - EPS],
                ),
            },
        }
    }
}

#[cfg(test)]
mod tests;
