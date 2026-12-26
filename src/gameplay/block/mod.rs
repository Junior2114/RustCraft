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
}

/// Разделы творческого инвентаря, как вкладки в Minecraft.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CreativeCategory {
    Blocks,
    Natural,
    Functional,
    Tools,
    Materials,
}

impl CreativeCategory {
    pub const ALL: [Self; 5] = [
        Self::Blocks,
        Self::Natural,
        Self::Functional,
        Self::Tools,
        Self::Materials,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Blocks => "Блоки",
            Self::Natural => "Природа",
            Self::Functional => "Функции",
            Self::Tools => "Инструменты",
            Self::Materials => "Материалы",
        }
    }

    /// Короткие подписи для узких вкладок на телефоне.
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::Blocks => "Блоки",
            Self::Natural => "Природа",
            Self::Functional => "Функции",
            Self::Tools => "Инструм.",
            Self::Materials => "Матер.",
        }
    }
}

impl BlockType {
    pub const ALL: [BlockType; 62] = [
        Self::Grass,
        Self::Dirt,
        Self::Stone,
        Self::Cobblestone,
        Self::OakLog,
        Self::Leaves,
        Self::CompactedDirt,
        Self::OakPlanks,
        Self::CraftingTable,
        Self::Stick,
        Self::WoodenShovel,
        Self::WoodenPickaxe,
        Self::WoodenAxe,
        Self::CoalOre,
        Self::IronOre,
        Self::Coal,
        Self::RawIron,
        Self::IronIngot,
        Self::StoneShovel,
        Self::StonePickaxe,
        Self::StoneAxe,
        Self::IronShovel,
        Self::IronPickaxe,
        Self::IronAxe,
        Self::GoldOre,
        Self::DiamondOre,
        Self::RawGold,
        Self::GoldIngot,
        Self::Diamond,
        Self::GoldShovel,
        Self::GoldPickaxe,
        Self::GoldAxe,
        Self::DiamondShovel,
        Self::DiamondPickaxe,
        Self::DiamondAxe,
        Self::Furnace,
        Self::Chest,
        Self::Torch,
        Self::ShortGrass,
        Self::Ladder,
        Self::Apple,
        Self::GoldenApple,
        Self::Sand,
        Self::Water,
        Self::EmptyBucket,
        Self::WaterBucket,
        Self::IronHelmet,
        Self::IronChestplate,
        Self::IronLeggings,
        Self::IronBoots,
        Self::BirchLog,
        Self::BirchLeaves,
        Self::BirchPlanks,
        Self::Cauldron,
        Self::Shears,
        Self::WhiteWool,
        Self::SheepSpawnEgg,
        Self::CowSpawnEgg,
        Self::ChickenSpawnEgg,
        Self::SpruceLog,
        Self::SpruceLeaves,
        Self::SprucePlanks,
    ];

    /// Течущие варианты воды по уровню 1..7.
    pub const WATER_LEVELS: [Self; 7] = [
        Self::Water1,
        Self::Water2,
        Self::Water3,
        Self::Water4,
        Self::Water5,
        Self::Water6,
        Self::Water7,
    ];

    /// Все визуальные варианты дубовой листвы с яблоком.
    pub const APPLE_LEAVES: [Self; 6] = [
        Self::LeavesApple,
        Self::LeavesApple2,
        Self::LeavesApple3,
        Self::LeavesApple4,
        Self::LeavesApple5,
        Self::LeavesApple6,
    ];
    /// Все визуальные варианты берёзовой листвы с яблоком.
    pub const BIRCH_APPLE_LEAVES: [Self; 6] = [
        Self::BirchLeavesApple,
        Self::BirchLeavesApple2,
        Self::BirchLeavesApple3,
        Self::BirchLeavesApple4,
        Self::BirchLeavesApple5,
        Self::BirchLeavesApple6,
    ];
    pub const fn from_u8(id: u8) -> Option<Self> {
        match id {
            0 => Some(Self::Air),
            1 => Some(Self::Grass),
            2 => Some(Self::Dirt),
            3 => Some(Self::Stone),
            4 => Some(Self::OakLog),
            5 => Some(Self::Leaves),
            6 => Some(Self::CompactedDirt),
            7 => Some(Self::OakPlanks),
            8 => Some(Self::CraftingTable),
            9 => Some(Self::Stick),
            10 => Some(Self::WoodenShovel),
            11 => Some(Self::WoodenPickaxe),
            12 => Some(Self::WoodenAxe),
            13 => Some(Self::Cobblestone),
            14 => Some(Self::CoalOre),
            15 => Some(Self::IronOre),
            16 => Some(Self::Coal),
            17 => Some(Self::RawIron),
            18 => Some(Self::StoneShovel),
            19 => Some(Self::StonePickaxe),
            20 => Some(Self::StoneAxe),
            21 => Some(Self::Furnace),
            22 => Some(Self::IronIngot),
            23 => Some(Self::FurnaceLit),
            24 => Some(Self::FurnaceNorth),
            25 => Some(Self::FurnaceEast),
            26 => Some(Self::FurnaceWest),
            27 => Some(Self::FurnaceLitNorth),
            28 => Some(Self::FurnaceLitEast),
            29 => Some(Self::FurnaceLitWest),
            30 => Some(Self::IronShovel),
            31 => Some(Self::IronPickaxe),
            32 => Some(Self::IronAxe),
            33 => Some(Self::GoldOre),
            34 => Some(Self::DiamondOre),
            35 => Some(Self::RawGold),
            36 => Some(Self::GoldIngot),
            37 => Some(Self::Diamond),
            38 => Some(Self::GoldShovel),
            39 => Some(Self::GoldPickaxe),
            40 => Some(Self::GoldAxe),
            41 => Some(Self::DiamondShovel),
            42 => Some(Self::DiamondPickaxe),
            43 => Some(Self::DiamondAxe),
            44 => Some(Self::Chest),
            45 => Some(Self::ChestNorth),
            46 => Some(Self::ChestEast),
            47 => Some(Self::ChestWest),
            48 => Some(Self::Torch),
            49 => Some(Self::ShortGrass),
            50 => Some(Self::Ladder),
            51 => Some(Self::LadderNorth),
            52 => Some(Self::LadderEast),
            53 => Some(Self::LadderWest),
            54 => Some(Self::Apple),
            55..=60 => Some(Self::APPLE_LEAVES[(id - 55) as usize]),
            61 => Some(Self::GoldenApple),
            62 => Some(Self::Sand),
            63 => Some(Self::Water),
            64..=70 => Some(Self::WATER_LEVELS[(id - 64) as usize]),
            71 => Some(Self::WaterFalling),
            72 => Some(Self::EmptyBucket),
            73 => Some(Self::WaterBucket),
            74 => Some(Self::IronHelmet),
            75 => Some(Self::IronChestplate),
            76 => Some(Self::IronLeggings),
            77 => Some(Self::IronBoots),
            78 => Some(Self::BirchLog),
            79 => Some(Self::BirchLeaves),
            80 => Some(Self::BirchPlanks),
            81..=86 => Some(Self::BIRCH_APPLE_LEAVES[(id - 81) as usize]),
            87 => Some(Self::Cauldron),
            88 => Some(Self::LeavesAppleThree),
            89 => Some(Self::LeavesAppleFour),
            90 => Some(Self::BirchLeavesAppleThree),
            91 => Some(Self::BirchLeavesAppleFour),
            92 => Some(Self::Shears),
            93 => Some(Self::WhiteWool),
            94 => Some(Self::SheepSpawnEgg),
            95 => Some(Self::CowSpawnEgg),
            96 => Some(Self::ChickenSpawnEgg),
            97 => Some(Self::SpruceLog),
            98 => Some(Self::SpruceLeaves),
            99 => Some(Self::SprucePlanks),
            _ => None,
        }
    }

    /// Раздел творческого инвентаря для предмета/блока.
    pub const fn creative_category(self) -> Option<CreativeCategory> {
        match self {
            Self::Grass
            | Self::Dirt
            | Self::Stone
            | Self::Cobblestone
            | Self::CompactedDirt
            | Self::OakPlanks
            | Self::OakLog
            | Self::Leaves
            | Self::BirchPlanks
            | Self::BirchLog
            | Self::BirchLeaves
            | Self::SprucePlanks
            | Self::SpruceLog
            | Self::SpruceLeaves => Some(CreativeCategory::Blocks),
            Self::CoalOre
            | Self::IronOre
            | Self::GoldOre
            | Self::DiamondOre
            | Self::ShortGrass
            | Self::Apple
            | Self::GoldenApple
            | Self::Sand
            | Self::Water => Some(CreativeCategory::Natural),
            Self::CraftingTable
            | Self::Furnace
            | Self::Chest
            | Self::Torch
            | Self::Ladder
            | Self::Cauldron => Some(CreativeCategory::Functional),
            Self::WoodenShovel
            | Self::WoodenPickaxe
            | Self::WoodenAxe
            | Self::StoneShovel
            | Self::StonePickaxe
            | Self::StoneAxe
            | Self::IronShovel
            | Self::IronPickaxe
            | Self::IronAxe
            | Self::GoldShovel
            | Self::GoldPickaxe
            | Self::GoldAxe
            | Self::DiamondShovel
            | Self::DiamondPickaxe
            | Self::DiamondAxe => Some(CreativeCategory::Tools),
            Self::Stick
            | Self::Coal
            | Self::RawIron
            | Self::IronIngot
            | Self::RawGold
            | Self::GoldIngot
            | Self::Diamond => Some(CreativeCategory::Materials),
            Self::EmptyBucket | Self::WaterBucket => Some(CreativeCategory::Materials),
            Self::IronHelmet | Self::IronChestplate | Self::IronLeggings | Self::IronBoots => {
                Some(CreativeCategory::Tools)
            }
            Self::Shears => Some(CreativeCategory::Tools),
            Self::WhiteWool => Some(CreativeCategory::Blocks),
            Self::SheepSpawnEgg | Self::CowSpawnEgg | Self::ChickenSpawnEgg => {
                Some(CreativeCategory::Natural)
            }
            _ => None,
        }
    }
}

mod defs;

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
    pub const fn is_ore(self) -> bool {
        matches!(
            self,
            Self::CoalOre | Self::IronOre | Self::GoldOre | Self::DiamondOre
        )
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

    /// Пищевая ценность предмета (яблоко, золотое яблоко).
    #[inline]
    pub const fn food_info(self) -> Option<FoodInfo> {
        match self {
            Self::Apple => Some(FoodInfo { hunger: 4, heal: 2 }),
            Self::GoldenApple => Some(FoodInfo { hunger: 8, heal: 8 }),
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

    /// Очки защиты брони (как в Minecraft: шлем 1, нагрудник 3, поножи 2, ботинки 1).
    #[inline]
    pub const fn armor_points(self) -> u8 {
        match self {
            Self::IronHelmet => 1,
            Self::IronChestplate => 3,
            Self::IronLeggings => 2,
            Self::IronBoots => 1,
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
        if self.is_tool() || self.is_armor() || self.is_shears() {
            1
        } else {
            64
        }
    }

    #[inline]
    pub const fn max_durability(self) -> Option<u16> {
        match self.def().tool_info {
            Some((_, tier)) => Some(tier.max_durability()),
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
mod tests {
    use super::*;

    fn assert_time(block: BlockType, tool: Option<BlockType>, expected: f32) {
        let actual = block.break_time_with_tool(tool);
        assert!(
            (actual - expected).abs() < 1e-4,
            "{block:?} with {tool:?}: expected {expected}, got {actual}"
        );
    }

    #[test]
    fn creative_categories_cover_every_item() {
        for block in BlockType::ALL {
            if block.in_creative() {
                assert!(
                    block.creative_category().is_some(),
                    "{block:?} отсутствует в разделах творческого инвентаря"
                );
            }
        }
        for category in CreativeCategory::ALL {
            assert!(
                BlockType::ALL
                    .iter()
                    .any(|b| { b.in_creative() && b.creative_category() == Some(category) }),
                "раздел {category:?} пуст"
            );
        }
    }

    #[test]
    fn chest_uses_chest_textures() {
        assert_eq!(BlockType::Chest.icon_texture(), TextureId::ChestNormal);
        assert_eq!(BlockType::ChestNorth.icon_texture(), TextureId::ChestNormal);
        for face in 2..=5 {
            let (layer, _) = BlockType::Chest.face_texture(face);
            assert_eq!(layer, TextureId::ChestNormal.layer());
        }
    }

    #[test]
    fn short_grass_is_cross_plant_without_collision() {
        assert_eq!(BlockType::from_u8(49), Some(BlockType::ShortGrass));
        assert_eq!(BlockType::from_u8(54), Some(BlockType::Apple));
        assert!(BlockType::Apple.is_flat_item());
        assert!(!BlockType::Apple.is_placeable_block());
        assert_eq!(BlockType::Apple.icon_texture(), TextureId::Apple);
        assert_eq!(
            BlockType::Apple.creative_category(),
            Some(CreativeCategory::Natural)
        );
        assert_eq!(BlockType::from_u8(55), Some(BlockType::LeavesApple));
        assert_eq!(BlockType::from_u8(61), Some(BlockType::GoldenApple));
        for (idx, variant) in BlockType::APPLE_LEAVES.iter().enumerate() {
            assert_eq!(BlockType::from_u8(55 + idx as u8), Some(*variant));
            assert_eq!(BlockType::apple_leaves_variant(idx as u32), *variant);
            assert!(variant.is_apple_leaves());
            assert!(!variant.in_creative());
            assert!(!variant.is_opaque());
            assert_eq!(variant.drop_item_with_tool(None), Some(BlockType::Apple));
            assert_ne!(variant.icon_texture(), TextureId::Grass);
        }
        assert_eq!(
            BlockType::LeavesApple.icon_texture(),
            TextureId::LeavesApple
        );
        assert!(BlockType::GoldenApple.is_flat_item());
        assert!(!BlockType::GoldenApple.is_placeable_block());
        assert_eq!(
            BlockType::GoldenApple.icon_texture(),
            TextureId::GoldenApple
        );
        assert_eq!(
            BlockType::GoldenApple.creative_category(),
            Some(CreativeCategory::Natural)
        );
        assert_eq!(
            BlockType::GoldenApple.drop_item_with_tool(None),
            Some(BlockType::GoldenApple)
        );
        assert!(!BlockType::Leaves.is_apple_leaves());
        assert_eq!(BlockType::LadderNorth.canonical_item(), BlockType::Ladder);
        assert_eq!(BlockType::LadderWest.canonical_item(), BlockType::Ladder);
        assert!(BlockType::ShortGrass.is_cross_plant());
        assert!(BlockType::ShortGrass.is_selectable());
        assert!(BlockType::ShortGrass.is_placeable_block());
        assert!(!BlockType::ShortGrass.is_collision_solid());
        assert!(!BlockType::ShortGrass.is_opaque());
        assert_eq!(BlockType::ShortGrass.icon_texture(), TextureId::ShortGrass);
        assert_eq!(
            BlockType::ShortGrass.face_texture(2).0,
            TextureId::ShortGrass.layer()
        );
    }

    #[test]
    fn torch_is_selectable_not_collision_solid() {
        assert!(BlockType::Torch.is_selectable());
        assert!(!BlockType::Torch.is_collision_solid());
        assert!(!BlockType::Torch.is_opaque());
        assert!(BlockType::Torch.is_placeable_block());
        assert_eq!(BlockType::Torch.icon_texture(), TextureId::Torch);
        assert_eq!(BlockType::Torch.face_texture(2).0, TextureId::Torch.layer());
    }

    #[test]
    fn tool_tier_values_match_minecraft() {
        assert_eq!(ToolTier::Wood.speed_multiplier(), 2.0);
        assert_eq!(ToolTier::Stone.speed_multiplier(), 4.0);
        assert_eq!(ToolTier::Iron.speed_multiplier(), 6.0);
        assert_eq!(ToolTier::Gold.speed_multiplier(), 12.0);
        assert_eq!(ToolTier::Diamond.speed_multiplier(), 8.0);

        assert_eq!(ToolTier::Wood.max_durability(), 59);
        assert_eq!(ToolTier::Stone.max_durability(), 131);
        assert_eq!(ToolTier::Iron.max_durability(), 250);
        assert_eq!(ToolTier::Gold.max_durability(), 32);
        assert_eq!(ToolTier::Diamond.max_durability(), 1561);

        // Золото по уровню добычи равно дереву, а не железу.
        assert_eq!(
            ToolTier::Gold.harvest_level(),
            ToolTier::Wood.harvest_level()
        );
        assert_eq!(ToolTier::Stone.harvest_level(), 1);
        assert_eq!(ToolTier::Iron.harvest_level(), 2);
        assert_eq!(ToolTier::Diamond.harvest_level(), 3);
    }

    #[test]
    fn stone_break_times_match_minecraft() {
        assert_time(BlockType::Stone, None, 7.5);
        assert_time(BlockType::Stone, Some(BlockType::WoodenPickaxe), 1.15);
        assert_time(BlockType::Stone, Some(BlockType::StonePickaxe), 0.6);
        assert_time(BlockType::Stone, Some(BlockType::IronPickaxe), 0.4);
        assert_time(BlockType::Stone, Some(BlockType::GoldPickaxe), 0.2);
        assert_time(BlockType::Stone, Some(BlockType::DiamondPickaxe), 0.3);
    }

    #[test]
    fn shovel_and_axe_break_times_match_minecraft() {
        assert_time(BlockType::Dirt, None, 0.75);
        assert_time(BlockType::Dirt, Some(BlockType::WoodenShovel), 0.4);
        assert_time(BlockType::Dirt, Some(BlockType::StoneShovel), 0.2);
        assert_time(BlockType::Dirt, Some(BlockType::IronShovel), 0.15);
        assert_time(BlockType::Dirt, Some(BlockType::GoldShovel), 0.1);
        assert_time(BlockType::Dirt, Some(BlockType::DiamondShovel), 0.1);

        assert_time(BlockType::Grass, None, 0.9);
        assert_time(BlockType::Grass, Some(BlockType::WoodenShovel), 0.45);
        assert_time(BlockType::Grass, Some(BlockType::IronShovel), 0.15);

        assert_time(BlockType::OakLog, None, 3.0);
        assert_time(BlockType::OakLog, Some(BlockType::WoodenAxe), 1.5);
        assert_time(BlockType::OakLog, Some(BlockType::StoneAxe), 0.75);
        assert_time(BlockType::OakLog, Some(BlockType::IronAxe), 0.5);
        assert_time(BlockType::OakLog, Some(BlockType::GoldAxe), 0.25);
        assert_time(BlockType::OakLog, Some(BlockType::DiamondAxe), 0.4);
    }

    #[test]
    fn ore_break_times_match_minecraft() {
        assert_time(BlockType::IronOre, None, 15.0);
        // Деревянная кирка ускоряет, но руду не добывает.
        assert_time(BlockType::IronOre, Some(BlockType::WoodenPickaxe), 7.5);
        assert_time(BlockType::IronOre, Some(BlockType::StonePickaxe), 1.15);
        assert_time(BlockType::IronOre, Some(BlockType::IronPickaxe), 0.75);
        assert_time(BlockType::IronOre, Some(BlockType::DiamondPickaxe), 0.6);

        assert_time(BlockType::GoldOre, Some(BlockType::StonePickaxe), 3.75);
        assert_time(BlockType::GoldOre, Some(BlockType::IronPickaxe), 0.75);
        assert_time(BlockType::GoldOre, Some(BlockType::DiamondPickaxe), 0.6);
        // Золотая кирка быстрая, но золотую руду не берёт.
        assert_time(BlockType::GoldOre, Some(BlockType::GoldPickaxe), 1.25);

        assert_time(BlockType::DiamondOre, Some(BlockType::StonePickaxe), 3.75);
        assert_time(BlockType::DiamondOre, Some(BlockType::IronPickaxe), 0.75);
        assert_time(BlockType::DiamondOre, Some(BlockType::DiamondPickaxe), 0.6);
    }

    #[test]
    fn water_levels_map_to_vanilla_surface_heights() {
        assert_eq!(BlockType::Water.water_level(), Some(0));
        assert_eq!(BlockType::Water.water_surface_height(), 8.0 / 9.0);
        for level in 1..=7u8 {
            let block = BlockType::water_with_level(level);
            assert_eq!(block.water_level(), Some(level));
            assert_eq!(block.water_surface_height(), (8 - level) as f32 / 9.0);
            assert!(block.is_water());
            assert_ne!(block, BlockType::Water);
        }
        assert_eq!(BlockType::WaterFalling.water_level(), Some(0));
        assert_eq!(BlockType::WaterFalling.water_surface_height(), 1.0);
        assert!(BlockType::WaterFalling.is_water());
        assert!(BlockType::WaterFalling.is_falling_water());
        assert_eq!(BlockType::from_u8(71), Some(BlockType::WaterFalling));
        assert_eq!(BlockType::from_u8(72), Some(BlockType::EmptyBucket));
        assert_eq!(BlockType::from_u8(73), Some(BlockType::WaterBucket));
        assert_eq!(BlockType::from_u8(74), Some(BlockType::IronHelmet));
        assert_eq!(BlockType::from_u8(75), Some(BlockType::IronChestplate));
        assert_eq!(BlockType::from_u8(76), Some(BlockType::IronLeggings));
        assert_eq!(BlockType::from_u8(77), Some(BlockType::IronBoots));
        assert_eq!(BlockType::from_u8(78), Some(BlockType::BirchLog));
        assert_eq!(BlockType::from_u8(79), Some(BlockType::BirchLeaves));
        assert_eq!(BlockType::from_u8(80), Some(BlockType::BirchPlanks));
        assert_eq!(BlockType::from_u8(81), Some(BlockType::BirchLeavesApple));
        assert_eq!(BlockType::from_u8(86), Some(BlockType::BirchLeavesApple6));
        assert_eq!(BlockType::from_u8(87), Some(BlockType::Cauldron));
        assert_eq!(BlockType::from_u8(92), Some(BlockType::Shears));
        assert_eq!(BlockType::from_u8(93), Some(BlockType::WhiteWool));
        assert_eq!(BlockType::from_u8(94), Some(BlockType::SheepSpawnEgg));
        assert_eq!(BlockType::from_u8(95), Some(BlockType::CowSpawnEgg));
        assert_eq!(BlockType::from_u8(96), Some(BlockType::ChickenSpawnEgg));
        assert_eq!(BlockType::from_u8(97), Some(BlockType::SpruceLog));
        assert_eq!(BlockType::from_u8(98), Some(BlockType::SpruceLeaves));
        assert_eq!(BlockType::from_u8(99), Some(BlockType::SprucePlanks));
        assert_eq!(BlockType::from_u8(100), None);
        assert!(BlockType::SheepSpawnEgg.is_spawn_egg());
        assert!(BlockType::CowSpawnEgg.is_spawn_egg());
        assert!(BlockType::ChickenSpawnEgg.is_spawn_egg());
        assert!(!BlockType::Shears.is_spawn_egg());
        for (idx, variant) in BlockType::BIRCH_APPLE_LEAVES.iter().enumerate() {
            assert_eq!(BlockType::from_u8(81 + idx as u8), Some(*variant));
            assert_eq!(BlockType::birch_apple_leaves_variant(idx as u32), *variant);
            assert!(variant.is_apple_leaves());
            assert!(variant.is_birch_apple_leaves());
            assert!(!variant.is_oak_apple_leaves());
            assert!(!variant.in_creative());
            assert!(!variant.is_opaque());
            assert_eq!(variant.drop_item_with_tool(None), Some(BlockType::Apple));
        }
    }

    #[test]
    fn ore_drops_require_correct_tier() {
        assert_eq!(
            BlockType::IronOre.drop_item_with_tool(Some(BlockType::StonePickaxe)),
            Some(BlockType::RawIron)
        );
        assert_eq!(
            BlockType::IronOre.drop_item_with_tool(Some(BlockType::WoodenPickaxe)),
            None
        );
        assert_eq!(
            BlockType::GoldOre.drop_item_with_tool(Some(BlockType::IronPickaxe)),
            Some(BlockType::RawGold)
        );
        assert_eq!(
            BlockType::GoldOre.drop_item_with_tool(Some(BlockType::StonePickaxe)),
            None
        );
        assert_eq!(
            BlockType::DiamondOre.drop_item_with_tool(Some(BlockType::IronPickaxe)),
            Some(BlockType::Diamond)
        );
        assert_eq!(
            BlockType::DiamondOre.drop_item_with_tool(Some(BlockType::GoldPickaxe)),
            None
        );
    }
}
