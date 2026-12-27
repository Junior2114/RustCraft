//! Реестр ID блоков и предметов: числовые ID — часть формата сохранения.
//! Новые значения добавляются только в конец.

use super::*;

impl CreativeCategory {
    pub const ALL: [Self; 6] = [
        Self::Blocks,
        Self::Natural,
        Self::Functional,
        Self::Tools,
        Self::Materials,
        Self::Storage,
    ];

    /// Разделы предметов (без вкладки хранилища).
    pub const ITEM_CATEGORIES: [Self; 5] = [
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
            Self::Storage => "Хранилище",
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
            Self::Storage => "Хранилище",
        }
    }
}

impl BlockType {
    pub const ALL: [BlockType; 113] = [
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
        Self::Beef,
        Self::CookedBeef,
        Self::RawChicken,
        Self::CookedChicken,
        Self::Cod,
        Self::CookedCod,
        Self::Salmon,
        Self::CookedSalmon,
        Self::Mutton,
        Self::CookedMutton,
        Self::Porkchop,
        Self::CookedPorkchop,
        Self::Potato,
        Self::BakedPotato,
        Self::Carrot,
        Self::Beetroot,
        Self::Bread,
        Self::Cookie,
        Self::Lantern,
        Self::Charcoal,
        Self::Bedrock,
        Self::Deepslate,
        Self::DeepslateCoalOre,
        Self::DeepslateIronOre,
        Self::DeepslateGoldOre,
        Self::DeepslateDiamondOre,
        Self::DeepslateRedstoneOre,
        Self::RedstoneOre,
        Self::RedstoneBlock,
        Self::OakDoorBottom,
        Self::OakTrapdoor,
        Self::BirchDoorBottom,
        Self::BirchTrapdoor,
        Self::SpruceDoorBottom,
        Self::SpruceTrapdoor,
        Self::OakStairs,
        Self::BirchStairs,
        Self::SpruceStairs,
        Self::StoneStairs,
        Self::CobblestoneStairs,
        Self::AcaciaLog,
        Self::AcaciaLeaves,
        Self::AcaciaPlanks,
        Self::AcaciaDoorBottom,
        Self::AcaciaTrapdoor,
        Self::AcaciaStairs,
        Self::WoodenSword,
        Self::StoneSword,
        Self::IronSword,
        Self::GoldSword,
        Self::DiamondSword,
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
            100 => Some(Self::Beef),
            101 => Some(Self::CookedBeef),
            102 => Some(Self::RawChicken),
            103 => Some(Self::CookedChicken),
            104 => Some(Self::Cod),
            105 => Some(Self::CookedCod),
            106 => Some(Self::Salmon),
            107 => Some(Self::CookedSalmon),
            108 => Some(Self::Mutton),
            109 => Some(Self::CookedMutton),
            110 => Some(Self::Porkchop),
            111 => Some(Self::CookedPorkchop),
            112 => Some(Self::Potato),
            113 => Some(Self::BakedPotato),
            114 => Some(Self::Carrot),
            115 => Some(Self::Beetroot),
            116 => Some(Self::Bread),
            117 => Some(Self::Cookie),
            118 => Some(Self::Lantern),
            119 => Some(Self::Charcoal),
            120 => Some(Self::Bedrock),
            121 => Some(Self::Deepslate),
            122 => Some(Self::DeepslateCoalOre),
            123 => Some(Self::DeepslateIronOre),
            124 => Some(Self::DeepslateGoldOre),
            125 => Some(Self::DeepslateDiamondOre),
            126 => Some(Self::DeepslateRedstoneOre),
            127 => Some(Self::RedstoneOre),
            128 => Some(Self::RedstoneBlock),
            129 => Some(Self::OakDoorBottom),
            130 => Some(Self::OakDoorBottomOpen),
            131 => Some(Self::OakDoorTop),
            132 => Some(Self::OakDoorTopOpen),
            133 => Some(Self::BirchDoorBottom),
            134 => Some(Self::BirchDoorBottomOpen),
            135 => Some(Self::BirchDoorTop),
            136 => Some(Self::BirchDoorTopOpen),
            137 => Some(Self::SpruceDoorBottom),
            138 => Some(Self::SpruceDoorBottomOpen),
            139 => Some(Self::SpruceDoorTop),
            140 => Some(Self::SpruceDoorTopOpen),
            141 => Some(Self::OakTrapdoor),
            142 => Some(Self::OakTrapdoorOpen),
            143 => Some(Self::BirchTrapdoor),
            144 => Some(Self::BirchTrapdoorOpen),
            145 => Some(Self::SpruceTrapdoor),
            146 => Some(Self::SpruceTrapdoorOpen),
            147 => Some(Self::OakStairs),
            148 => Some(Self::BirchStairs),
            149 => Some(Self::SpruceStairs),
            150 => Some(Self::StoneStairs),
            151 => Some(Self::CobblestoneStairs),
            152 => Some(Self::AcaciaLog),
            153 => Some(Self::AcaciaLeaves),
            154 => Some(Self::AcaciaPlanks),
            155 => Some(Self::AcaciaDoorBottom),
            156 => Some(Self::AcaciaDoorBottomOpen),
            157 => Some(Self::AcaciaDoorTop),
            158 => Some(Self::AcaciaDoorTopOpen),
            159 => Some(Self::AcaciaTrapdoor),
            160 => Some(Self::AcaciaTrapdoorOpen),
            161 => Some(Self::AcaciaStairs),
            162 => Some(Self::WoodenSword),
            163 => Some(Self::StoneSword),
            164 => Some(Self::IronSword),
            165 => Some(Self::GoldSword),
            166 => Some(Self::DiamondSword),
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
            | Self::SpruceLeaves
            | Self::Bedrock
            | Self::Deepslate
            | Self::RedstoneBlock
            | Self::OakDoorBottom
            | Self::OakDoorTop
            | Self::BirchDoorBottom
            | Self::BirchDoorTop
            | Self::SpruceDoorBottom
            | Self::SpruceDoorTop
            | Self::OakTrapdoor
            | Self::BirchTrapdoor
            | Self::SpruceTrapdoor
            | Self::OakStairs
            | Self::BirchStairs
            | Self::SpruceStairs
            | Self::StoneStairs
            | Self::CobblestoneStairs
            | Self::AcaciaLog
            | Self::AcaciaLeaves
            | Self::AcaciaPlanks
            | Self::AcaciaDoorBottom
            | Self::AcaciaDoorTop
            | Self::AcaciaTrapdoor
            | Self::AcaciaStairs => Some(CreativeCategory::Blocks),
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
            | Self::ShortGrass
            | Self::Apple
            | Self::GoldenApple
            | Self::Sand
            | Self::Water
            | Self::Beef
            | Self::CookedBeef
            | Self::RawChicken
            | Self::CookedChicken
            | Self::Cod
            | Self::CookedCod
            | Self::Salmon
            | Self::CookedSalmon
            | Self::Mutton
            | Self::CookedMutton
            | Self::Porkchop
            | Self::CookedPorkchop
            | Self::Potato
            | Self::BakedPotato
            | Self::Carrot
            | Self::Beetroot
            | Self::Bread
            | Self::Cookie => Some(CreativeCategory::Natural),
            Self::CraftingTable
            | Self::Furnace
            | Self::Chest
            | Self::Torch
            | Self::Ladder
            | Self::Cauldron
            | Self::Lantern => Some(CreativeCategory::Functional),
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
            | Self::DiamondAxe
            | Self::WoodenSword
            | Self::StoneSword
            | Self::IronSword
            | Self::GoldSword
            | Self::DiamondSword => Some(CreativeCategory::Tools),
            Self::Stick
            | Self::Coal
            | Self::RawIron
            | Self::IronIngot
            | Self::RawGold
            | Self::GoldIngot
            | Self::Diamond
            | Self::Charcoal => Some(CreativeCategory::Materials),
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
