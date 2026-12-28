use image::{imageops::FilterType, Rgba, RgbaImage};

#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum TextureId {
    Grass = 0,
    Dirt = 1,
    Stone = 2,
    OakLogSide = 3,
    OakLogTop = 4,
    Leaves = 5,
    Steve = 6,
    CompactedDirt = 7,
    OakPlanks = 8,
    CraftingTableTop = 9,
    CraftingTableFront = 10,
    CraftingTableSide = 11,
    Stick = 12,
    WoodenShovel = 13,
    WoodenPickaxe = 14,
    WoodenAxe = 15,
    Cobblestone = 16,
    CoalOre = 17,
    IronOre = 18,
    Coal = 19,
    RawIron = 20,
    StoneShovel = 21,
    StonePickaxe = 22,
    StoneAxe = 23,
    FurnaceTop = 24,
    FurnaceSide = 25,
    FurnaceFront = 26,
    FurnaceFrontOn = 27,
    IronIngot = 28,
    IronShovel = 29,
    IronPickaxe = 30,
    IronAxe = 31,
    GoldOre = 32,
    DiamondOre = 33,
    RawGold = 34,
    GoldIngot = 35,
    Diamond = 36,
    GoldShovel = 37,
    GoldPickaxe = 38,
    GoldAxe = 39,
    DiamondShovel = 40,
    DiamondPickaxe = 41,
    DiamondAxe = 42,
    /// Полный атлас `normal.png` (64×64): из него собирается объёмная
    /// модель сундука с отдельной крышкой и 3D-замком. Также используется
    /// для иконки сундука в руке и в инвентаре.
    ChestNormal = 43,
    /// Ванильная текстура лестницы 16×16 с прозрачными промежутками.
    Ladder = 44,
    /// Атлас левой половины большого сундука (`normal_left.png`).
    ChestLeft = 45,
    /// Атлас правой половины большого сундука (`normal_right.png`).
    ChestRight = 46,
    /// Текстура факела.
    Torch = 47,
    /// Палица факела (для 3D-модели факела в мире).
    TorchStick = 48,
    /// Пламя факела (для 3D-модели факела в мире).
    TorchFlame = 49,
    /// Верхняя грань блока травы.
    GrassTop = 50,
    /// Боковая грань блока травы.
    GrassSide = 51,
    /// Короткая трава (растение без коллизии).
    ShortGrass = 52,
    /// Яблоко — плоский предмет, падает с дубовых листьев.
    Apple = 53,
    /// Дубовые листья с яблоком (визуал блока, полученного ПКМ яблоком по листве).
    LeavesApple = 54,
    /// Варианты наложения яблока на листву: другое место и пара яблок.
    LeavesApple2 = 55,
    LeavesApple3 = 56,
    LeavesApple4 = 57,
    LeavesApple5 = 58,
    LeavesApple6 = 59,
    /// Золотое яблоко — новый крафтовый предмет.
    GoldenApple = 60,
    /// Ванильная текстура песка.
    Sand = 61,
    /// Ванильная текстура стоячей воды (первый кадр water_still.png, синий).
    Water = 62,
    /// Текущая/падающая вода (первый кадр water_flow.png, синий).
    WaterFlow = 63,
    /// Подводный оверлей (water_overlay.png, синий).
    WaterOverlay = 64,
    /// Пустое ведро (серое ведро, сгенерировано программно).
    EmptyBucket = 65,
    /// Ведро с водой (синее ведро, сгенерировано программно).
    WaterBucket = 66,
    /// Железный шлем (серый шлем, сгенерировано программно).
    IronHelmet = 67,
    /// Железный нагрудник (серая кираса, сгенерировано программно).
    IronChestplate = 68,
    /// Железные поножи (серые поножи, сгенерировано программно).
    IronLeggings = 69,
    /// Железные ботинки (серые ботинки, сгенерировано программно).
    IronBoots = 70,
    /// Боковая грань берёзового бревна.
    BirchLogSide = 71,
    /// Верх/низ берёзового бревна.
    BirchLogTop = 72,
    /// Берёзовые листья.
    BirchLeaves = 73,
    /// Берёзовые доски.
    BirchPlanks = 74,
    /// Берёзовые листья с яблоком (текстуры генерируются процедурно).
    BirchLeavesApple = 75,
    BirchLeavesApple2 = 76,
    BirchLeavesApple3 = 77,
    BirchLeavesApple4 = 78,
    BirchLeavesApple5 = 79,
    BirchLeavesApple6 = 80,
    /// Текстуры котла.
    CauldronTop = 81,
    CauldronSide = 82,
    CauldronBottom = 83,
    CauldronInner = 84,
    /// Дубовые листья с тремя и четырьмя яблоками.
    LeavesAppleThree = 85,
    LeavesAppleFour = 86,
    /// Берёзовые листья с тремя и четырьмя яблоками.
    BirchLeavesAppleThree = 87,
    BirchLeavesAppleFour = 88,
    /// Текстура тела овцы (64×32, ванильная).
    Sheep = 89,
    /// Текстура шерстяного слоя овцы (64×32, ванильная).
    SheepWool = 90,
    /// Ножницы — плоский предмет для стрижки овец.
    Shears = 91,
    /// Белая шерсть — блок, выпадает при стрижке овцы.
    WhiteWool = 92,
    /// Текстура коровы (64×64, ванильная).
    Cow = 93,
    /// Текстура курицы (64×32, ванильная).
    Chicken = 94,
    /// Яйцо спавна овцы.
    SheepSpawnEgg = 95,
    /// Яйцо спавна коровы.
    CowSpawnEgg = 96,
    /// Яйцо спавна курицы.
    ChickenSpawnEgg = 97,
    /// Боковая грань елового бревна.
    SpruceLogSide = 98,
    /// Верх/низ елового бревна.
    SpruceLogTop = 99,
    /// Еловые листья.
    SpruceLeaves = 100,
    /// Еловые доски.
    SprucePlanks = 101,
    /// Текстуры еды.
    Beef = 102,
    CookedBeef = 103,
    RawChicken = 104,
    CookedChicken = 105,
    Cod = 106,
    CookedCod = 107,
    Salmon = 108,
    CookedSalmon = 109,
    Mutton = 110,
    CookedMutton = 111,
    Porkchop = 112,
    CookedPorkchop = 113,
    Potato = 114,
    BakedPotato = 115,
    Carrot = 116,
    Beetroot = 117,
    Bread = 118,
    Cookie = 119,
    /// Слой железной брони №1 (шлем, нагрудник с наплечниками и ботинки):
    /// ванильная развёртка 64×32 `iron_3d.png` для модели игрока.
    IronArmorLayer1 = 120,
    /// Слой железной брони №2 (поножи и пояс): ванильная развёртка 64×32
    /// `iron_leggings_3d.png` для модели игрока.
    IronArmorLayer2 = 121,
    /// Фонарь — предмет для слота фонаря и модели в руке.
    Lantern = 122,
    /// Древесный уголь — результат переплавки брёвен.
    Charcoal = 123,
    /// Зелёная полоса на боковой грани травы (`grass_block_side_overlay.png`).
    GrassOverlay = 124,
    /// Бедрок — дно мира.
    Bedrock = 125,
    /// Боковая грань глубинного сланца.
    Deepslate = 126,
    /// Верх/низ глубинного сланца.
    DeepslateTop = 127,
    /// Глубинные руды.
    DeepslateCoalOre = 128,
    DeepslateIronOre = 129,
    DeepslateGoldOre = 130,
    DeepslateDiamondOre = 131,
    DeepslateRedstoneOre = 132,
    /// Обычная красная руда и блок красной пыли.
    RedstoneOre = 133,
    RedstoneBlock = 134,
    /// Двери (верх/низ).
    OakDoorBottom = 135,
    OakDoorTop = 136,
    BirchDoorBottom = 137,
    BirchDoorTop = 138,
    SpruceDoorBottom = 139,
    SpruceDoorTop = 140,
    /// Люки.
    OakTrapdoor = 141,
    BirchTrapdoor = 142,
    SpruceTrapdoor = 143,
    /// Акация.
    AcaciaLog = 144,
    AcaciaLogTop = 145,
    AcaciaLeaves = 146,
    AcaciaPlanks = 147,
    AcaciaDoorBottom = 148,
    AcaciaDoorTop = 149,
    AcaciaTrapdoor = 150,
    /// Мечи.
    WoodenSword = 151,
    StoneSword = 152,
    IronSword = 153,
    GoldSword = 154,
    DiamondSword = 155,
    /// Спрайты дверей для показа в руке (`*_door.png`, 16×16).
    OakDoorItem = 156,
    BirchDoorItem = 157,
    AcaciaDoorItem = 158,
}

/// Как слой должен светиться в шейдере. Режимы передаются в `CameraUniform`,
/// чтобы шейдер не знал конкретных номеров слоёв.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EmissiveMode {
    /// Вся текстура не темнее `tex_color * strength`.
    Constant,
    /// Светятся только яркие пиксели пламени (`smoothstep` по зелёному).
    Flame,
}

impl TextureId {
    /// Параметры самосвечения слоя: сила и режим. `None` — обычный слой.
    pub const fn emissive(self) -> Option<(f32, EmissiveMode)> {
        match self {
            Self::FurnaceFrontOn => Some((0.9, EmissiveMode::Constant)),
            Self::TorchFlame => Some((1.35, EmissiveMode::Constant)),
            Self::Torch => Some((1.6, EmissiveMode::Flame)),
            Self::Lantern => Some((1.5, EmissiveMode::Flame)),
            _ => None,
        }
    }

    pub const ALL: [TextureId; 159] = [
        Self::Grass,
        Self::Dirt,
        Self::Stone,
        Self::OakLogSide,
        Self::OakLogTop,
        Self::Leaves,
        Self::Steve,
        Self::CompactedDirt,
        Self::OakPlanks,
        Self::CraftingTableTop,
        Self::CraftingTableFront,
        Self::CraftingTableSide,
        Self::Stick,
        Self::WoodenShovel,
        Self::WoodenPickaxe,
        Self::WoodenAxe,
        Self::Cobblestone,
        Self::CoalOre,
        Self::IronOre,
        Self::Coal,
        Self::RawIron,
        Self::StoneShovel,
        Self::StonePickaxe,
        Self::StoneAxe,
        Self::FurnaceTop,
        Self::FurnaceSide,
        Self::FurnaceFront,
        Self::FurnaceFrontOn,
        Self::IronIngot,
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
        Self::ChestNormal,
        Self::Ladder,
        Self::ChestLeft,
        Self::ChestRight,
        Self::Torch,
        Self::TorchStick,
        Self::TorchFlame,
        Self::GrassTop,
        Self::GrassSide,
        Self::ShortGrass,
        Self::Apple,
        Self::LeavesApple,
        Self::LeavesApple2,
        Self::LeavesApple3,
        Self::LeavesApple4,
        Self::LeavesApple5,
        Self::LeavesApple6,
        Self::GoldenApple,
        Self::Sand,
        Self::Water,
        Self::WaterFlow,
        Self::WaterOverlay,
        Self::EmptyBucket,
        Self::WaterBucket,
        Self::IronHelmet,
        Self::IronChestplate,
        Self::IronLeggings,
        Self::IronBoots,
        Self::BirchLogSide,
        Self::BirchLogTop,
        Self::BirchLeaves,
        Self::BirchPlanks,
        Self::BirchLeavesApple,
        Self::BirchLeavesApple2,
        Self::BirchLeavesApple3,
        Self::BirchLeavesApple4,
        Self::BirchLeavesApple5,
        Self::BirchLeavesApple6,
        Self::CauldronTop,
        Self::CauldronSide,
        Self::CauldronBottom,
        Self::CauldronInner,
        Self::LeavesAppleThree,
        Self::LeavesAppleFour,
        Self::BirchLeavesAppleThree,
        Self::BirchLeavesAppleFour,
        Self::Sheep,
        Self::SheepWool,
        Self::Shears,
        Self::WhiteWool,
        Self::Cow,
        Self::Chicken,
        Self::SheepSpawnEgg,
        Self::CowSpawnEgg,
        Self::ChickenSpawnEgg,
        Self::SpruceLogSide,
        Self::SpruceLogTop,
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
        Self::IronArmorLayer1,
        Self::IronArmorLayer2,
        Self::Lantern,
        Self::Charcoal,
        Self::GrassOverlay,
        Self::Bedrock,
        Self::Deepslate,
        Self::DeepslateTop,
        Self::DeepslateCoalOre,
        Self::DeepslateIronOre,
        Self::DeepslateGoldOre,
        Self::DeepslateDiamondOre,
        Self::DeepslateRedstoneOre,
        Self::RedstoneOre,
        Self::RedstoneBlock,
        Self::OakDoorBottom,
        Self::OakDoorTop,
        Self::BirchDoorBottom,
        Self::BirchDoorTop,
        Self::SpruceDoorBottom,
        Self::SpruceDoorTop,
        Self::OakTrapdoor,
        Self::BirchTrapdoor,
        Self::SpruceTrapdoor,
        Self::AcaciaLog,
        Self::AcaciaLogTop,
        Self::AcaciaLeaves,
        Self::AcaciaPlanks,
        Self::AcaciaDoorBottom,
        Self::AcaciaDoorTop,
        Self::AcaciaTrapdoor,
        Self::WoodenSword,
        Self::StoneSword,
        Self::IronSword,
        Self::GoldSword,
        Self::DiamondSword,
        Self::OakDoorItem,
        Self::BirchDoorItem,
        Self::AcaciaDoorItem,
    ];

    #[inline]
    pub const fn layer(self) -> u32 {
        self as u32
    }
}

pub struct HeartIcons {
    pub container: RgbaImage,
    pub full: RgbaImage,
    pub half: RgbaImage,
}

/// Прозрачные подсказки для пустых слотов брони: шлем, нагрудник, поножи,
/// ботинки. Порядок совпадает с индексами слотов брони.
pub struct ArmorHintIcons {
    pub helmet: RgbaImage,
    pub chestplate: RgbaImage,
    pub leggings: RgbaImage,
    pub boots: RgbaImage,
}

pub struct Assets {
    pub gpu_layers: Vec<RgbaImage>,  // 256x256 для Texture2DArray
    pub small_icons: Vec<RgbaImage>, // 32x32 для UI и 3D-экструзии предметов
    pub hearts: HeartIcons,
    pub food: HeartIcons,
    pub armor_hints: ArmorHintIcons,
    /// Анимационные полосы воды: 32 кадра по вертикали (16×16 и 32×32).
    pub water_still: RgbaImage,
    pub water_flow: RgbaImage,
    /// Подводный оверлей 16×16.
    pub water_overlay: RgbaImage,
}

/// Байты всех вариантов листвы с яблоком — одна таблица вместо шести ветвей
/// match в загрузчике GPU-слоёв и генераторе изометрических иконок.
const APPLE_LEAVES_BYTES: [(TextureId, &[u8]); 6] = [
    (
        TextureId::LeavesApple,
        include_bytes!("../../textures/leaves/leaves_apple.png"),
    ),
    (
        TextureId::LeavesApple2,
        include_bytes!("../../textures/leaves/leaves_apple2.png"),
    ),
    (
        TextureId::LeavesApple3,
        include_bytes!("../../textures/leaves/leaves_apple3.png"),
    ),
    (
        TextureId::LeavesApple4,
        include_bytes!("../../textures/leaves/leaves_apple4.png"),
    ),
    (
        TextureId::LeavesApple5,
        include_bytes!("../../textures/leaves/leaves_apple5.png"),
    ),
    (
        TextureId::LeavesApple6,
        include_bytes!("../../textures/leaves/leaves_apple6.png"),
    ),
];

impl Assets {
    pub fn load() -> Self {
        // Текстуры независимы: собираем их параллельно, сохраняя порядок
        // `TextureId::ALL`, чтобы индексы слоёв остались прежними.
        let len = TextureId::ALL.len();
        let workers = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
            .clamp(1, len);
        let parts = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..workers)
                .map(|worker| {
                    let start = len * worker / workers;
                    let end = len * (worker + 1) / workers;
                    scope.spawn(move || {
                        let mut small = Vec::with_capacity(end - start);
                        let mut gpu = Vec::with_capacity(end - start);
                        for &id in &TextureId::ALL[start..end] {
                            small.push(Self::build_small_icon(id));
                            gpu.push(Self::build_gpu_layer(id));
                        }
                        (small, gpu)
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().expect("загрузка текстур"))
                .collect::<Vec<_>>()
        });

        let mut gpu_layers = Vec::with_capacity(len);
        let mut small_icons = Vec::with_capacity(len);
        for (mut small, mut gpu) in parts {
            small_icons.append(&mut small);
            gpu_layers.append(&mut gpu);
        }

        let load_heart_sprite = |bytes: &[u8]| -> RgbaImage {
            image::load_from_memory(bytes)
                .expect("Ошибка загрузки текстуры сердца")
                .resize_exact(18, 18, FilterType::Nearest)
                .to_rgba8()
        };

        let hearts = HeartIcons {
            container: load_heart_sprite(include_bytes!("../../textures/ui/heart_container.png")),
            full: load_heart_sprite(include_bytes!("../../textures/ui/heart_full.png")),
            half: load_heart_sprite(include_bytes!("../../textures/ui/heart_half.png")),
        };
        let food = HeartIcons {
            container: load_heart_sprite(include_bytes!("../../textures/ui/food_empty.png")),
            full: load_heart_sprite(include_bytes!("../../textures/ui/food_full.png")),
            half: load_heart_sprite(include_bytes!("../../textures/ui/food_half.png")),
        };

        let load_hint = |bytes: &[u8]| -> RgbaImage {
            image::load_from_memory(bytes)
                .expect("Ошибка загрузки подсказки слота брони")
                .to_rgba8()
        };
        let armor_hints = ArmorHintIcons {
            helmet: load_hint(include_bytes!("../../textures/armor/helmet.png")),
            chestplate: load_hint(include_bytes!("../../textures/armor/chestplate.png")),
            leggings: load_hint(include_bytes!("../../textures/armor/leggings.png")),
            boots: load_hint(include_bytes!("../../textures/armor/boots.png")),
        };

        let water_still = Self::load_water_still_strip();
        let water_flow = Self::load_water_flow_strip();
        let water_overlay = Self::load_water_overlay_tile();

        Self {
            gpu_layers,
            small_icons,
            hearts,
            food,
            armor_hints,
            water_still,
            water_flow,
            water_overlay,
        }
    }

    fn apple_leaves_bytes(id: TextureId) -> Option<&'static [u8]> {
        APPLE_LEAVES_BYTES
            .iter()
            .find_map(|(texture, bytes)| (*texture == id).then_some(*bytes))
    }

    #[inline]
    pub fn icon(&self, id: TextureId) -> &RgbaImage {
        &self.small_icons[id.layer() as usize]
    }

    fn build_gpu_layer(id: TextureId) -> RgbaImage {
        let load_raw = |bytes: &[u8], crop_oak: bool, remove_white: bool| -> RgbaImage {
            let tile = Self::load_tile(bytes, crop_oak, remove_white);
            image::imageops::resize(&tile, 256, 256, FilterType::Nearest)
        };

        match id {
            TextureId::LeavesApple
            | TextureId::LeavesApple2
            | TextureId::LeavesApple3
            | TextureId::LeavesApple4
            | TextureId::LeavesApple5
            | TextureId::LeavesApple6 => {
                let bytes = Self::apple_leaves_bytes(id).unwrap_or(&[]);
                load_raw(bytes, false, false)
            }
            TextureId::LeavesAppleThree | TextureId::LeavesAppleFour => {
                let tile = Self::load_oak_multi_apple_tile(id == TextureId::LeavesAppleFour);
                image::imageops::resize(&tile, 256, 256, FilterType::Nearest)
            }
            TextureId::BirchLeavesApple
            | TextureId::BirchLeavesApple2
            | TextureId::BirchLeavesApple3
            | TextureId::BirchLeavesApple4
            | TextureId::BirchLeavesApple5
            | TextureId::BirchLeavesApple6
            | TextureId::BirchLeavesAppleThree
            | TextureId::BirchLeavesAppleFour => {
                let variant = Self::birch_apple_variant_index(id);
                let tile = Self::load_birch_apple_leaves_tile(variant);
                image::imageops::resize(&tile, 256, 256, FilterType::Nearest)
            }
            TextureId::CauldronTop => load_raw(
                include_bytes!("../../textures/blocks/cauldron_top.png"),
                false,
                false,
            ),
            TextureId::CauldronSide => load_raw(
                include_bytes!("../../textures/blocks/cauldron_side.png"),
                false,
                false,
            ),
            TextureId::CauldronBottom => load_raw(
                include_bytes!("../../textures/blocks/cauldron_bottom.png"),
                false,
                false,
            ),
            TextureId::CauldronInner => load_raw(
                include_bytes!("../../textures/blocks/cauldron_inner.png"),
                false,
                false,
            ),
            TextureId::Sheep => {
                image::load_from_memory(include_bytes!("../../textures/entities/sheep.png"))
                    .expect("sheep.png")
                    .resize_exact(256, 256, FilterType::Nearest)
                    .to_rgba8()
            }
            TextureId::SheepWool => {
                image::load_from_memory(include_bytes!("../../textures/entities/sheep_wool.png"))
                    .expect("sheep_wool.png")
                    .resize_exact(256, 256, FilterType::Nearest)
                    .to_rgba8()
            }
            TextureId::WhiteWool => load_raw(
                include_bytes!("../../textures/blocks/white_wool.png"),
                false,
                false,
            ),
            TextureId::Cow => {
                image::load_from_memory(include_bytes!("../../textures/entities/cow_temperate.png"))
                    .expect("cow_temperate.png")
                    .resize_exact(256, 256, FilterType::Nearest)
                    .to_rgba8()
            }
            TextureId::Chicken => image::load_from_memory(include_bytes!(
                "../../textures/entities/chicken_temperate.png"
            ))
            .expect("chicken_temperate.png")
            .resize_exact(256, 256, FilterType::Nearest)
            .to_rgba8(),
            // Legacy-слой: раньше здесь был атлас grass.jpg, теперь это та же
            // боковая грань, что и GrassSide (оставлен для совместимости id).
            TextureId::Grass | TextureId::GrassSide => load_raw(
                include_bytes!("../../textures/blocks/grass_block_side.png"),
                false,
                false,
            ),
            TextureId::GrassTop => {
                let tile = Self::load_grass_top_tile();
                image::imageops::resize(&tile, 256, 256, FilterType::Nearest)
            }
            TextureId::GrassOverlay => {
                let tile = Self::load_grass_overlay_tile();
                image::imageops::resize(&tile, 256, 256, FilterType::Nearest)
            }
            TextureId::ShortGrass => {
                let tile = Self::load_short_grass_tile();
                image::imageops::resize(&tile, 256, 256, FilterType::Nearest)
            }
            TextureId::Dirt => load_raw(
                include_bytes!("../../textures/blocks/dirt.png"),
                false,
                false,
            ),
            TextureId::Stone => load_raw(
                include_bytes!("../../textures/blocks/stone.png"),
                false,
                false,
            ),
            TextureId::OakLogSide => load_raw(
                include_bytes!("../../textures/blocks/oak_log.png"),
                false,
                false,
            ),
            TextureId::OakLogTop => load_raw(
                include_bytes!("../../textures/blocks/oak_log_top.png"),
                false,
                false,
            ),
            TextureId::Leaves => load_raw(
                include_bytes!("../../textures/leaves/leaves.webp"),
                false,
                true,
            ),
            TextureId::Steve => {
                image::load_from_memory(include_bytes!("../../textures/entities/steve.png"))
                    .expect("steve.png")
                    .resize_exact(256, 256, FilterType::Nearest)
                    .to_rgba8()
            }
            TextureId::CompactedDirt => load_raw(
                include_bytes!("../../textures/blocks/compacted_dirt.jpeg"),
                false,
                false,
            ),
            TextureId::OakPlanks => load_raw(
                include_bytes!("../../textures/blocks/oak_planks.png"),
                false,
                false,
            ),
            TextureId::CraftingTableTop => load_raw(
                include_bytes!("../../textures/blocks/crafting_table_top.png"),
                false,
                false,
            ),
            TextureId::CraftingTableFront => load_raw(
                include_bytes!("../../textures/blocks/crafting_table_front.png"),
                false,
                false,
            ),
            TextureId::CraftingTableSide => load_raw(
                include_bytes!("../../textures/blocks/crafting_table_side.png"),
                false,
                false,
            ),
            TextureId::Cobblestone => load_raw(
                include_bytes!("../../textures/blocks/cobblestone.png"),
                false,
                false,
            ),
            TextureId::CoalOre => load_raw(
                include_bytes!("../../textures/blocks/coal_ore.png"),
                false,
                false,
            ),
            TextureId::IronOre => load_raw(
                include_bytes!("../../textures/blocks/iron_ore.png"),
                false,
                false,
            ),
            TextureId::GoldOre => load_raw(
                include_bytes!("../../textures/blocks/gold_ore.png"),
                false,
                false,
            ),
            TextureId::DiamondOre => load_raw(
                include_bytes!("../../textures/blocks/diamond_ore.png"),
                false,
                false,
            ),
            TextureId::FurnaceTop => load_raw(
                include_bytes!("../../textures/blocks/furnace_top.png"),
                false,
                false,
            ),
            TextureId::FurnaceSide => load_raw(
                include_bytes!("../../textures/blocks/furnace_side.png"),
                false,
                false,
            ),
            TextureId::FurnaceFront => load_raw(
                include_bytes!("../../textures/blocks/furnace_front.png"),
                false,
                false,
            ),
            TextureId::FurnaceFrontOn => load_raw(
                include_bytes!("../../textures/blocks/furnace_front_on.png"),
                false,
                false,
            ),
            TextureId::ChestNormal => {
                let atlas = image::load_from_memory(include_bytes!("../../textures/ui/normal.png"))
                    .expect("normal.png")
                    .to_rgba8();
                image::imageops::resize(&atlas, 256, 256, FilterType::Nearest)
            }
            TextureId::ChestLeft => {
                let atlas =
                    image::load_from_memory(include_bytes!("../../textures/ui/normal_left.png"))
                        .expect("normal_left.png")
                        .to_rgba8();
                image::imageops::resize(&atlas, 256, 256, FilterType::Nearest)
            }
            TextureId::ChestRight => {
                let atlas =
                    image::load_from_memory(include_bytes!("../../textures/ui/normal_right.png"))
                        .expect("normal_right.png")
                        .to_rgba8();
                image::imageops::resize(&atlas, 256, 256, FilterType::Nearest)
            }
            TextureId::Torch => load_raw(
                include_bytes!("../../textures/items/torch.png"),
                false,
                false,
            ),
            TextureId::TorchStick => load_raw(
                include_bytes!("../../textures/items/torch_stick.png"),
                false,
                false,
            ),
            TextureId::TorchFlame => load_raw(
                include_bytes!("../../textures/items/torch_flame.png"),
                false,
                false,
            ),
            TextureId::Ladder => load_raw(
                include_bytes!("../../textures/blocks/ladder.png"),
                false,
                false,
            ),
            TextureId::Sand => load_raw(
                include_bytes!("../../textures/blocks/sand.png"),
                false,
                false,
            ),
            TextureId::Water => {
                let tile = Self::load_water_tile();
                image::imageops::resize(&tile, 256, 256, FilterType::Nearest)
            }
            TextureId::WaterFlow => {
                let tile = Self::load_water_flow_tile();
                image::imageops::resize(&tile, 256, 256, FilterType::Nearest)
            }
            TextureId::WaterOverlay => {
                let tile = Self::load_water_overlay_tile();
                image::imageops::resize(&tile, 256, 256, FilterType::Nearest)
            }
            TextureId::BirchLogSide => load_raw(
                include_bytes!("../../textures/blocks/birch_log.png"),
                false,
                false,
            ),
            TextureId::BirchLogTop => load_raw(
                include_bytes!("../../textures/blocks/birch_log_top.png"),
                false,
                false,
            ),
            TextureId::BirchLeaves => {
                let tile = Self::load_birch_leaves_tile();
                image::imageops::resize(&tile, 256, 256, FilterType::Nearest)
            }
            TextureId::BirchPlanks => load_raw(
                include_bytes!("../../textures/blocks/birch_planks.png"),
                false,
                false,
            ),
            TextureId::SpruceLogSide => load_raw(
                include_bytes!("../../textures/blocks/spruce_log.png"),
                false,
                false,
            ),
            TextureId::SpruceLogTop => load_raw(
                include_bytes!("../../textures/blocks/spruce_log_top.png"),
                false,
                false,
            ),
            TextureId::SpruceLeaves => {
                let tile = Self::load_spruce_leaves_tile();
                image::imageops::resize(&tile, 256, 256, FilterType::Nearest)
            }
            TextureId::SprucePlanks => load_raw(
                include_bytes!("../../textures/blocks/spruce_planks.png"),
                false,
                false,
            ),
            TextureId::Bedrock => load_raw(
                include_bytes!("../../textures/blocks/bedrock.png"),
                false,
                false,
            ),
            TextureId::Deepslate => load_raw(
                include_bytes!("../../textures/blocks/deepslate.png"),
                false,
                false,
            ),
            TextureId::DeepslateTop => load_raw(
                include_bytes!("../../textures/blocks/deepslate_top.png"),
                false,
                false,
            ),
            TextureId::DeepslateCoalOre => load_raw(
                include_bytes!("../../textures/blocks/deepslate_coal_ore.png"),
                false,
                false,
            ),
            TextureId::DeepslateIronOre => load_raw(
                include_bytes!("../../textures/blocks/deepslate_iron_ore.png"),
                false,
                false,
            ),
            TextureId::DeepslateGoldOre => load_raw(
                include_bytes!("../../textures/blocks/deepslate_gold_ore.png"),
                false,
                false,
            ),
            TextureId::DeepslateDiamondOre => load_raw(
                include_bytes!("../../textures/blocks/deepslate_diamond_ore.png"),
                false,
                false,
            ),
            TextureId::DeepslateRedstoneOre => load_raw(
                include_bytes!("../../textures/blocks/deepslate_redstone_ore.png"),
                false,
                false,
            ),
            TextureId::RedstoneOre => load_raw(
                include_bytes!("../../textures/blocks/redstone_ore.png"),
                false,
                false,
            ),
            TextureId::RedstoneBlock => load_raw(
                include_bytes!("../../textures/blocks/redstone_block.png"),
                false,
                false,
            ),
            TextureId::OakDoorBottom => load_raw(
                include_bytes!("../../textures/blocks/oak_door_bottom.png"),
                false,
                false,
            ),
            TextureId::OakDoorTop => load_raw(
                include_bytes!("../../textures/blocks/oak_door_top.png"),
                false,
                false,
            ),
            TextureId::BirchDoorBottom => load_raw(
                include_bytes!("../../textures/blocks/birch_door_bottom.png"),
                false,
                false,
            ),
            TextureId::BirchDoorTop => load_raw(
                include_bytes!("../../textures/blocks/birch_door_top.png"),
                false,
                false,
            ),
            TextureId::SpruceDoorBottom => load_raw(
                include_bytes!("../../textures/blocks/spruce_door_bottom.png"),
                false,
                false,
            ),
            TextureId::SpruceDoorTop => load_raw(
                include_bytes!("../../textures/blocks/spruce_door_top.png"),
                false,
                false,
            ),
            TextureId::OakTrapdoor => load_raw(
                include_bytes!("../../textures/blocks/oak_trapdoor.png"),
                false,
                false,
            ),
            TextureId::BirchTrapdoor => load_raw(
                include_bytes!("../../textures/blocks/birch_trapdoor.png"),
                false,
                false,
            ),
            TextureId::SpruceTrapdoor => load_raw(
                include_bytes!("../../textures/blocks/spruce_trapdoor.png"),
                false,
                false,
            ),
            TextureId::AcaciaLog => load_raw(
                include_bytes!("../../textures/blocks/acacia_log.png"),
                false,
                false,
            ),
            TextureId::AcaciaLogTop => load_raw(
                include_bytes!("../../textures/blocks/acacia_log_top.png"),
                false,
                false,
            ),
            TextureId::AcaciaLeaves => {
                let tile = Self::load_acacia_leaves_tile();
                image::imageops::resize(&tile, 256, 256, FilterType::Nearest)
            }
            TextureId::AcaciaPlanks => load_raw(
                include_bytes!("../../textures/blocks/acacia_planks.png"),
                false,
                false,
            ),
            TextureId::AcaciaDoorBottom => load_raw(
                include_bytes!("../../textures/blocks/acacia_door_bottom.png"),
                false,
                false,
            ),
            TextureId::AcaciaDoorTop => load_raw(
                include_bytes!("../../textures/blocks/acacia_door_top.png"),
                false,
                false,
            ),
            TextureId::AcaciaTrapdoor => load_raw(
                include_bytes!("../../textures/blocks/acacia_trapdoor.png"),
                false,
                false,
            ),
            TextureId::WoodenSword => image::imageops::resize(
                &Self::load_clean_sprite(include_bytes!("../../textures/items/wooden_sword.png")),
                256,
                256,
                FilterType::Nearest,
            ),
            TextureId::StoneSword => image::imageops::resize(
                &Self::load_clean_sprite(include_bytes!("../../textures/items/stone_sword.png")),
                256,
                256,
                FilterType::Nearest,
            ),
            TextureId::IronSword => image::imageops::resize(
                &Self::load_clean_sprite(include_bytes!("../../textures/items/iron_sword.png")),
                256,
                256,
                FilterType::Nearest,
            ),
            TextureId::GoldSword => image::imageops::resize(
                &Self::load_clean_sprite(include_bytes!("../../textures/items/golden_sword.png")),
                256,
                256,
                FilterType::Nearest,
            ),
            TextureId::DiamondSword => image::imageops::resize(
                &Self::load_clean_sprite(include_bytes!("../../textures/items/diamond_sword.png")),
                256,
                256,
                FilterType::Nearest,
            ),
            TextureId::IronArmorLayer1 => {
                Self::load_armor_layer(include_bytes!("../../textures/armor/iron_3d.png"))
            }
            TextureId::IronArmorLayer2 => {
                Self::load_armor_layer(include_bytes!("../../textures/armor/iron_leggings_3d.png"))
            }
            other => {
                let small = Self::build_small_icon(other);
                image::imageops::resize(&small, 256, 256, FilterType::Nearest)
            }
        }
    }

    fn build_small_icon(id: TextureId) -> RgbaImage {
        match id {
            TextureId::LeavesApple
            | TextureId::LeavesApple2
            | TextureId::LeavesApple3
            | TextureId::LeavesApple4
            | TextureId::LeavesApple5
            | TextureId::LeavesApple6 => {
                let bytes = Self::apple_leaves_bytes(id).unwrap_or(&[]);
                Self::iso_single(bytes, false, false)
            }
            TextureId::LeavesAppleThree | TextureId::LeavesAppleFour => {
                let tile = Self::load_oak_multi_apple_tile(id == TextureId::LeavesAppleFour);
                Self::render_iso_cube(&tile, &tile, &tile)
            }
            TextureId::BirchLeavesApple
            | TextureId::BirchLeavesApple2
            | TextureId::BirchLeavesApple3
            | TextureId::BirchLeavesApple4
            | TextureId::BirchLeavesApple5
            | TextureId::BirchLeavesApple6
            | TextureId::BirchLeavesAppleThree
            | TextureId::BirchLeavesAppleFour => {
                let variant = Self::birch_apple_variant_index(id);
                let tile = Self::load_birch_apple_leaves_tile(variant);
                Self::render_iso_cube(&tile, &tile, &tile)
            }
            TextureId::CauldronTop => Self::iso_single(
                include_bytes!("../../textures/blocks/cauldron_top.png"),
                false,
                false,
            ),
            TextureId::CauldronSide => {
                let top = Self::load_tile(
                    include_bytes!("../../textures/blocks/cauldron_top.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/blocks/cauldron_side.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &side, &side)
            }
            TextureId::CauldronBottom => Self::iso_single(
                include_bytes!("../../textures/blocks/cauldron_bottom.png"),
                false,
                false,
            ),
            TextureId::CauldronInner => Self::iso_single(
                include_bytes!("../../textures/blocks/cauldron_inner.png"),
                false,
                false,
            ),
            // Legacy-иконка: тот же куб, что у GrassSide.
            TextureId::Grass | TextureId::GrassSide => {
                let top = Self::load_grass_top_tile();
                let side = Self::load_tile(
                    include_bytes!("../../textures/blocks/grass_block_side.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &side, &side)
            }
            TextureId::GrassTop => {
                let top = Self::load_grass_top_tile();
                Self::render_iso_cube(&top, &top, &top)
            }
            TextureId::GrassOverlay => Self::load_grass_overlay_tile(),
            TextureId::ShortGrass => {
                let tile = Self::load_short_grass_tile();
                let mut out = RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]));
                for y in 0..16u32 {
                    for x in 0..16u32 {
                        let p = *tile.get_pixel(x, y);
                        if p[3] == 0 {
                            continue;
                        }
                        for dy in 0..2 {
                            for dx in 0..2 {
                                out.put_pixel(x * 2 + dx, y * 2 + dy, p);
                            }
                        }
                    }
                }
                out
            }
            TextureId::Dirt => Self::iso_single(
                include_bytes!("../../textures/blocks/dirt.png"),
                false,
                false,
            ),
            TextureId::Stone => Self::iso_single(
                include_bytes!("../../textures/blocks/stone.png"),
                false,
                false,
            ),
            TextureId::OakLogSide => {
                let top = Self::load_tile(
                    include_bytes!("../../textures/blocks/oak_log_top.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/blocks/oak_log.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &side, &side)
            }
            TextureId::OakLogTop => Self::iso_single(
                include_bytes!("../../textures/blocks/oak_log_top.png"),
                false,
                false,
            ),
            TextureId::Leaves => Self::iso_single(
                include_bytes!("../../textures/leaves/leaves.webp"),
                false,
                true,
            ),
            TextureId::Steve => RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0])),
            TextureId::CompactedDirt => Self::iso_single(
                include_bytes!("../../textures/blocks/compacted_dirt.jpeg"),
                false,
                false,
            ),
            TextureId::OakPlanks => Self::iso_single(
                include_bytes!("../../textures/blocks/oak_planks.png"),
                false,
                false,
            ),
            TextureId::CraftingTableTop => {
                let top = Self::load_tile(
                    include_bytes!("../../textures/blocks/crafting_table_top.png"),
                    false,
                    false,
                );
                let front = Self::load_tile(
                    include_bytes!("../../textures/blocks/crafting_table_front.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/blocks/crafting_table_side.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &front, &side)
            }
            TextureId::CraftingTableFront => Self::iso_single(
                include_bytes!("../../textures/blocks/crafting_table_front.png"),
                false,
                false,
            ),
            TextureId::CraftingTableSide => Self::iso_single(
                include_bytes!("../../textures/blocks/crafting_table_side.png"),
                false,
                false,
            ),
            TextureId::Stick => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/stick.png"))
            }
            TextureId::WoodenShovel => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/wooden_shovel.png"))
            }
            TextureId::WoodenPickaxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/wooden_pickaxe.png"))
            }
            TextureId::WoodenAxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/wooden_axe.png"))
            }
            TextureId::Cobblestone => Self::iso_single(
                include_bytes!("../../textures/blocks/cobblestone.png"),
                false,
                false,
            ),
            TextureId::CoalOre => Self::iso_single(
                include_bytes!("../../textures/blocks/coal_ore.png"),
                false,
                false,
            ),
            TextureId::IronOre => Self::iso_single(
                include_bytes!("../../textures/blocks/iron_ore.png"),
                false,
                false,
            ),
            TextureId::Coal => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/coal.png"))
            }
            TextureId::RawIron => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/raw_iron.png"))
            }
            TextureId::StoneShovel => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/stone_shovel.png"))
            }
            TextureId::StonePickaxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/stone_pickaxe.png"))
            }
            TextureId::StoneAxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/stone_axe.png"))
            }
            TextureId::FurnaceTop => Self::iso_single(
                include_bytes!("../../textures/blocks/furnace_top.png"),
                false,
                false,
            ),
            TextureId::FurnaceSide => Self::iso_single(
                include_bytes!("../../textures/blocks/furnace_side.png"),
                false,
                false,
            ),
            TextureId::FurnaceFront => {
                let top = Self::load_tile(
                    include_bytes!("../../textures/blocks/furnace_top.png"),
                    false,
                    false,
                );
                let front = Self::load_tile(
                    include_bytes!("../../textures/blocks/furnace_front.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/blocks/furnace_side.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &front, &side)
            }
            TextureId::FurnaceFrontOn => {
                let top = Self::load_tile(
                    include_bytes!("../../textures/blocks/furnace_top.png"),
                    false,
                    false,
                );
                let front = Self::load_tile(
                    include_bytes!("../../textures/blocks/furnace_front_on.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/blocks/furnace_side.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &front, &side)
            }
            TextureId::IronIngot => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/iron_ingot.png"))
            }
            TextureId::IronShovel => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/iron_shovel.png"))
            }
            TextureId::IronPickaxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/iron_pickaxe.png"))
            }
            TextureId::IronAxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/iron_axe.png"))
            }
            TextureId::GoldOre => Self::iso_single(
                include_bytes!("../../textures/blocks/gold_ore.png"),
                false,
                false,
            ),
            TextureId::DiamondOre => Self::iso_single(
                include_bytes!("../../textures/blocks/diamond_ore.png"),
                false,
                false,
            ),
            TextureId::RawGold => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/raw_gold.png"))
            }
            TextureId::GoldIngot => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/gold_ingot.png"))
            }
            TextureId::Diamond => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/diamond.png"))
            }
            TextureId::GoldShovel => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/golden_shovel.png"))
            }
            TextureId::GoldPickaxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/golden_pickaxe.png"))
            }
            TextureId::GoldAxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/golden_axe.png"))
            }
            TextureId::DiamondShovel => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/diamond_shovel.png"))
            }
            TextureId::DiamondPickaxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/diamond_pickaxe.png"))
            }
            TextureId::DiamondAxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/diamond_axe.png"))
            }
            TextureId::ChestNormal => Self::render_chest_icon(),
            TextureId::ChestLeft => {
                let atlas =
                    image::load_from_memory(include_bytes!("../../textures/ui/normal_left.png"))
                        .expect("normal_left.png")
                        .to_rgba8();
                let front = image::imageops::crop_imm(&atlas, 43, 33, 15, 10).to_image();
                image::imageops::resize(&front, 32, 32, FilterType::Nearest)
            }
            TextureId::ChestRight => {
                let atlas =
                    image::load_from_memory(include_bytes!("../../textures/ui/normal_right.png"))
                        .expect("normal_right.png")
                        .to_rgba8();
                let front = image::imageops::crop_imm(&atlas, 43, 33, 15, 10).to_image();
                image::imageops::resize(&front, 32, 32, FilterType::Nearest)
            }
            TextureId::Torch => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/torch.png"))
            }
            TextureId::TorchStick => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/torch_stick.png"))
            }
            TextureId::TorchFlame => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/torch_flame.png"))
            }
            TextureId::Ladder => {
                Self::load_clean_sprite(include_bytes!("../../textures/blocks/ladder.png"))
            }
            TextureId::Apple => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/apple.png"))
            }
            TextureId::GoldenApple => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/golden_apple.png"))
            }
            TextureId::Sand => Self::iso_single(
                include_bytes!("../../textures/blocks/sand.png"),
                false,
                false,
            ),
            TextureId::Water => {
                let tile = Self::load_water_tile();
                Self::render_iso_cube(&tile, &tile, &tile)
            }
            TextureId::WaterFlow => {
                let tile = Self::load_water_flow_tile();
                Self::render_iso_cube(&tile, &tile, &tile)
            }
            TextureId::WaterOverlay => {
                let tile = Self::load_water_overlay_tile();
                image::imageops::resize(&tile, 32, 32, FilterType::Nearest)
            }
            TextureId::EmptyBucket => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/bucket.png"))
            }
            TextureId::WaterBucket => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/water_bucket.png"))
            }
            TextureId::IronHelmet => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/iron_helmet.png"))
            }
            TextureId::IronChestplate => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/iron_chestplate.png"))
            }
            TextureId::IronLeggings => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/iron_leggings.png"))
            }
            TextureId::IronBoots => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/iron_boots.png"))
            }
            TextureId::BirchLogSide => {
                let top = Self::load_tile(
                    include_bytes!("../../textures/blocks/birch_log_top.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/blocks/birch_log.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &side, &side)
            }
            TextureId::BirchLogTop => Self::iso_single(
                include_bytes!("../../textures/blocks/birch_log_top.png"),
                false,
                false,
            ),
            TextureId::BirchLeaves => {
                let tile = Self::load_birch_leaves_tile();
                Self::render_iso_cube(&tile, &tile, &tile)
            }
            TextureId::BirchPlanks => Self::iso_single(
                include_bytes!("../../textures/blocks/birch_planks.png"),
                false,
                false,
            ),
            TextureId::SpruceLogSide => {
                let top = Self::load_tile(
                    include_bytes!("../../textures/blocks/spruce_log_top.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/blocks/spruce_log.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &side, &side)
            }
            TextureId::SpruceLogTop => Self::iso_single(
                include_bytes!("../../textures/blocks/spruce_log_top.png"),
                false,
                false,
            ),
            TextureId::SpruceLeaves => {
                let tile = Self::load_spruce_leaves_tile();
                Self::render_iso_cube(&tile, &tile, &tile)
            }
            TextureId::Beef => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/beef.png"))
            }
            TextureId::CookedBeef => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/cooked_beef.png"))
            }
            TextureId::RawChicken => {
                Self::load_clean_sprite(include_bytes!("../../textures/entities/chicken.png"))
            }
            TextureId::CookedChicken => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/cooked_chicken.png"))
            }
            TextureId::Cod => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/cod.png"))
            }
            TextureId::CookedCod => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/cooked_cod.png"))
            }
            TextureId::Salmon => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/salmon.png"))
            }
            TextureId::CookedSalmon => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/cooked_salmon.png"))
            }
            TextureId::Mutton => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/mutton.png"))
            }
            TextureId::CookedMutton => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/cooked_mutton.png"))
            }
            TextureId::Porkchop => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/porkchop.png"))
            }
            TextureId::CookedPorkchop => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/cooked_porkchop.png"))
            }
            TextureId::Potato => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/potato.png"))
            }
            TextureId::BakedPotato => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/baked_potato.png"))
            }
            TextureId::Carrot => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/carrot.png"))
            }
            TextureId::Beetroot => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/beetroot.png"))
            }
            TextureId::Bread => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/bread.png"))
            }
            TextureId::Cookie => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/cookie.png"))
            }
            TextureId::SprucePlanks => Self::iso_single(
                include_bytes!("../../textures/blocks/spruce_planks.png"),
                false,
                false,
            ),
            TextureId::Sheep | TextureId::SheepWool => {
                RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]))
            }
            TextureId::Shears => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/shears.png"))
            }
            TextureId::WhiteWool => Self::iso_single(
                include_bytes!("../../textures/blocks/white_wool.png"),
                false,
                false,
            ),
            TextureId::Cow | TextureId::Chicken => {
                RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]))
            }
            TextureId::SheepSpawnEgg => Self::load_clean_sprite(include_bytes!(
                "../../textures/entities/sheep_spawn_egg.png"
            )),
            TextureId::CowSpawnEgg => {
                Self::load_clean_sprite(include_bytes!("../../textures/entities/cow_spawn_egg.png"))
            }
            TextureId::ChickenSpawnEgg => Self::load_clean_sprite(include_bytes!(
                "../../textures/entities/chicken_spawn_egg.png"
            )),
            // Слои брони — части модели игрока, а не иконки предметов.
            TextureId::IronArmorLayer1 | TextureId::IronArmorLayer2 => {
                RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]))
            }
            TextureId::Lantern => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/lantern.png"))
            }
            TextureId::Charcoal => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/charcoal.png"))
            }
            TextureId::Bedrock => Self::iso_single(
                include_bytes!("../../textures/blocks/bedrock.png"),
                false,
                false,
            ),
            TextureId::Deepslate => {
                let top = Self::load_tile(
                    include_bytes!("../../textures/blocks/deepslate_top.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/blocks/deepslate.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &side, &side)
            }
            TextureId::DeepslateTop => Self::iso_single(
                include_bytes!("../../textures/blocks/deepslate_top.png"),
                false,
                false,
            ),
            TextureId::DeepslateCoalOre => Self::iso_single(
                include_bytes!("../../textures/blocks/deepslate_coal_ore.png"),
                false,
                false,
            ),
            TextureId::DeepslateIronOre => Self::iso_single(
                include_bytes!("../../textures/blocks/deepslate_iron_ore.png"),
                false,
                false,
            ),
            TextureId::DeepslateGoldOre => Self::iso_single(
                include_bytes!("../../textures/blocks/deepslate_gold_ore.png"),
                false,
                false,
            ),
            TextureId::DeepslateDiamondOre => Self::iso_single(
                include_bytes!("../../textures/blocks/deepslate_diamond_ore.png"),
                false,
                false,
            ),
            TextureId::DeepslateRedstoneOre => Self::iso_single(
                include_bytes!("../../textures/blocks/deepslate_redstone_ore.png"),
                false,
                false,
            ),
            TextureId::RedstoneOre => Self::iso_single(
                include_bytes!("../../textures/blocks/redstone_ore.png"),
                false,
                false,
            ),
            TextureId::RedstoneBlock => Self::iso_single(
                include_bytes!("../../textures/blocks/redstone_block.png"),
                false,
                false,
            ),
            TextureId::OakDoorBottom => Self::iso_single(
                include_bytes!("../../textures/blocks/oak_door_bottom.png"),
                false,
                false,
            ),
            TextureId::OakDoorTop => Self::iso_single(
                include_bytes!("../../textures/blocks/oak_door_top.png"),
                false,
                false,
            ),
            TextureId::BirchDoorBottom => Self::iso_single(
                include_bytes!("../../textures/blocks/birch_door_bottom.png"),
                false,
                false,
            ),
            TextureId::BirchDoorTop => Self::iso_single(
                include_bytes!("../../textures/blocks/birch_door_top.png"),
                false,
                false,
            ),
            TextureId::SpruceDoorBottom => Self::iso_single(
                include_bytes!("../../textures/blocks/spruce_door_bottom.png"),
                false,
                false,
            ),
            TextureId::SpruceDoorTop => Self::iso_single(
                include_bytes!("../../textures/blocks/spruce_door_top.png"),
                false,
                false,
            ),
            TextureId::OakTrapdoor => {
                Self::load_clean_sprite(include_bytes!("../../textures/blocks/oak_trapdoor.png"))
            }
            TextureId::BirchTrapdoor => {
                Self::load_clean_sprite(include_bytes!("../../textures/blocks/birch_trapdoor.png"))
            }
            TextureId::SpruceTrapdoor => {
                Self::load_clean_sprite(include_bytes!("../../textures/blocks/spruce_trapdoor.png"))
            }
            TextureId::AcaciaLog => {
                let top = Self::load_tile(
                    include_bytes!("../../textures/blocks/acacia_log_top.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/blocks/acacia_log.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &side, &side)
            }
            TextureId::AcaciaLogTop => Self::iso_single(
                include_bytes!("../../textures/blocks/acacia_log_top.png"),
                false,
                false,
            ),
            TextureId::AcaciaLeaves => {
                let tile = Self::load_acacia_leaves_tile();
                Self::render_iso_cube(&tile, &tile, &tile)
            }
            TextureId::AcaciaPlanks => Self::iso_single(
                include_bytes!("../../textures/blocks/acacia_planks.png"),
                false,
                false,
            ),
            TextureId::AcaciaDoorBottom => Self::iso_single(
                include_bytes!("../../textures/blocks/acacia_door_bottom.png"),
                false,
                false,
            ),
            TextureId::AcaciaDoorTop => Self::iso_single(
                include_bytes!("../../textures/blocks/acacia_door_top.png"),
                false,
                false,
            ),
            TextureId::AcaciaTrapdoor => {
                Self::load_clean_sprite(include_bytes!("../../textures/blocks/acacia_trapdoor.png"))
            }
            TextureId::OakDoorItem => {
                Self::load_clean_sprite(include_bytes!("../../textures/blocks/oak_door.png"))
            }
            TextureId::BirchDoorItem => {
                Self::load_clean_sprite(include_bytes!("../../textures/blocks/birch_door.png"))
            }
            TextureId::AcaciaDoorItem => {
                Self::load_clean_sprite(include_bytes!("../../textures/blocks/acacia_door.png"))
            }
            TextureId::WoodenSword => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/wooden_sword.png"))
            }
            TextureId::StoneSword => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/stone_sword.png"))
            }
            TextureId::IronSword => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/iron_sword.png"))
            }
            TextureId::GoldSword => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/golden_sword.png"))
            }
            TextureId::DiamondSword => {
                Self::load_clean_sprite(include_bytes!("../../textures/items/diamond_sword.png"))
            }
        }
    }

    /// Слой брони 64×32 (ванильная развёртка старого формата скина):
    /// раскладываем в квадрат 64×64 (нижняя половина прозрачная), чтобы
    /// текстура поместилась в квадратный слой атласа, и увеличиваем до 256×256.
    fn load_armor_layer(bytes: &[u8]) -> RgbaImage {
        let raw = image::load_from_memory(bytes)
            .expect("Ошибка загрузки текстуры брони")
            .to_rgba8();
        let mut canvas = RgbaImage::from_pixel(64, 64, Rgba([0, 0, 0, 0]));
        for (x, y, p) in raw.enumerate_pixels() {
            if x < 64 && y < 64 {
                canvas.put_pixel(x, y, *p);
            }
        }
        image::imageops::resize(&canvas, 256, 256, FilterType::Nearest)
    }

    /// Верх блока травы. Скачанный `grass_block_top.png` сохранён как
    /// grayscale (серый — только карта яркости), поэтому красим его в
    /// зелень, взятую с боковой грани, сохраняя исходную текстуру яркости.
    /// Изометрическая иконка сундука 32×32: ванильная 3D-модель
    /// (корпус, крышка, замок) из атласа `normal.png`, отрендеренная
    /// программным растеризатором с z-буфером.
    fn render_chest_icon() -> RgbaImage {
        let atlas = image::load_from_memory(include_bytes!("../../textures/ui/normal.png"))
            .expect("normal.png")
            .to_rgba8();
        let (aw, ah) = atlas.dimensions();
        let (_layer, quads) = super::chest_model::local_quads(0.0, None);

        let mut out = RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]));
        let mut zbuf = [f32::NEG_INFINITY; 32 * 32];

        // Диметрическая проекция как у render_iso_cube: +X вправо-вниз,
        // +Z влево-вниз, +Y вверх; глубина — по направлению к камере (1,1,1).
        let project = |p: glam::Vec3| -> (f32, f32, f32) {
            let x = p.x * 16.0;
            let y = p.y * 16.0;
            let z = p.z * 16.0;
            (
                16.0 + (x - z) * 0.88,
                22.3 + (x + z) * 0.42 - y * 0.88,
                x + y + z,
            )
        };
        let shade = |face_id: u32| -> f32 {
            match face_id {
                0 => 1.0,  // верх
                1 => 0.45, // низ
                2 => 0.82, // перед (+Z)
                3 => 0.6,  // зад (-Z)
                4 => 0.65, // право (+X)
                _ => 0.6,  // лево (-X)
            }
        };
        for quad in &quads {
            let p: [(f32, f32, f32); 4] = std::array::from_fn(|i| project(quad.corners[i]));
            let factor = shade(quad.face_id);
            let rect = quad.uv_rect;
            let corner_uv = quad.tex_coords;
            for &(a, b, c) in &[(0usize, 1usize, 2usize), (0, 2, 3)] {
                let (p0, p1, p2) = (p[a], p[b], p[c]);
                let area = (p1.0 - p0.0) * (p2.1 - p0.1) - (p1.1 - p0.1) * (p2.0 - p0.0);
                if area.abs() < 1e-6 {
                    continue;
                }
                let min_x = p0.0.min(p1.0).min(p2.0).floor().max(0.0) as i32;
                let max_x = p0.0.max(p1.0).max(p2.0).ceil().min(31.0) as i32;
                let min_y = p0.1.min(p1.1).min(p2.1).floor().max(0.0) as i32;
                let max_y = p0.1.max(p1.1).max(p2.1).ceil().min(31.0) as i32;
                for py in min_y..=max_y {
                    for px in min_x..=max_x {
                        let fx = px as f32 + 0.5;
                        let fy = py as f32 + 0.5;
                        let w0 = ((p1.0 - fx) * (p2.1 - fy) - (p1.1 - fy) * (p2.0 - fx)) / area;
                        let w1 = ((p2.0 - fx) * (p0.1 - fy) - (p2.1 - fy) * (p0.0 - fx)) / area;
                        let w2 = 1.0 - w0 - w1;
                        if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                            continue;
                        }
                        let depth = w0 * p0.2 + w1 * p1.2 + w2 * p2.2;
                        let idx = (py * 32 + px) as usize;
                        if depth <= zbuf[idx] {
                            continue;
                        }
                        let ul = w0 * corner_uv[a][0] + w1 * corner_uv[b][0] + w2 * corner_uv[c][0];
                        let vl = w0 * corner_uv[a][1] + w1 * corner_uv[b][1] + w2 * corner_uv[c][1];
                        let u = rect[0] + ul * (rect[2] - rect[0]);
                        let v = rect[1] + vl * (rect[3] - rect[1]);
                        let tx = ((u * aw as f32).floor() as i32).clamp(0, aw as i32 - 1);
                        let ty = ((v * ah as f32).floor() as i32).clamp(0, ah as i32 - 1);
                        let tex = *atlas.get_pixel(tx as u32, ty as u32);
                        if tex[3] < 128 {
                            continue;
                        }
                        zbuf[idx] = depth;
                        out.put_pixel(
                            px as u32,
                            py as u32,
                            Rgba([
                                (tex[0] as f32 * factor).min(255.0) as u8,
                                (tex[1] as f32 * factor).min(255.0) as u8,
                                (tex[2] as f32 * factor).min(255.0) as u8,
                                255,
                            ]),
                        );
                    }
                }
            }
        }
        out
    }

    /// Тонирует серую ванильную текстуру воды в синий цвет, сохраняя альфу.
    fn tint_water_image(mut img: RgbaImage) -> RgbaImage {
        for p in img.pixels_mut() {
            if p[3] == 0 {
                continue;
            }
            p[0] = (p[0] as f32 * 0.27).min(255.0) as u8;
            p[1] = (p[1] as f32 * 0.48).min(255.0) as u8;
            p[2] = (p[2] as f32 * 0.94).min(255.0) as u8;
        }
        img
    }

    /// Полная вертикальная полоса `water_still.png` (16×512, 32 кадра 16×16).
    pub fn load_water_still_strip() -> RgbaImage {
        let raw = image::load_from_memory(include_bytes!("../../textures/blocks/water_still.png"))
            .expect("water_still.png")
            .to_rgba8();
        Self::tint_water_image(raw)
    }

    /// Полная вертикальная полоса `water_flow.png` (32×1024, 32 кадра 32×32).
    pub fn load_water_flow_strip() -> RgbaImage {
        let raw = image::load_from_memory(include_bytes!("../../textures/blocks/water_flow.png"))
            .expect("water_flow.png")
            .to_rgba8();
        Self::tint_water_image(raw)
    }

    /// Первый кадр `water_still.png` (16×16), тонированный в синий.
    fn load_water_tile() -> RgbaImage {
        let strip = Self::load_water_still_strip();
        if strip.width() >= 16 && strip.height() >= 16 {
            image::imageops::crop_imm(&strip, 0, 0, 16, 16).to_image()
        } else {
            image::imageops::resize(&strip, 16, 16, FilterType::Nearest)
        }
    }

    /// Первый кадр `water_flow.png`, уменьшенный до тайла 16×16 для иконки.
    fn load_water_flow_tile() -> RgbaImage {
        let strip = Self::load_water_flow_strip();
        let frame = if strip.width() >= 32 && strip.height() >= 32 {
            image::imageops::crop_imm(&strip, 0, 0, 32, 32).to_image()
        } else {
            strip
        };
        image::imageops::resize(&frame, 16, 16, FilterType::Nearest)
    }

    /// Подводный оверлей `water_overlay.png` (16×16), тонированный в синий.
    pub fn load_water_overlay_tile() -> RgbaImage {
        let raw =
            image::load_from_memory(include_bytes!("../../textures/blocks/water_overlay.png"))
                .expect("water_overlay.png")
                .to_rgba8();
        Self::tint_water_image(raw)
    }

    pub(crate) fn load_grass_top_tile() -> RgbaImage {
        let mut top = Self::load_tile(
            include_bytes!("../../textures/blocks/grass_block_top.png"),
            false,
            false,
        );
        Self::tint_grass_tile(&mut top);
        top
    }

    /// Короткая трава (растение без коллизии). В ванильном ресурспаке это
    /// серая текстура, которую игра окрашивает в цвет биомной травы.
    fn load_short_grass_tile() -> RgbaImage {
        let raw = image::load_from_memory(include_bytes!("../../textures/blocks/short_grass.png"))
            .expect("short_grass.png")
            .to_rgba8();
        let mut tile = image::imageops::resize(&raw, 16, 16, FilterType::Nearest);
        Self::tint_grass_tile(&mut tile);
        tile
    }

    /// Зелёная полоса на боковой грани травы (`grass_block_side_overlay.png`):
    /// серая маска с прозрачностью, окрашенная в тот же базовый цвет, что и
    /// верхняя грань. В тайге шейдер умножает её на биомный оттенок.
    fn load_grass_overlay_tile() -> RgbaImage {
        let mut tile = image::load_from_memory(include_bytes!(
            "../../textures/blocks/grass_block_side_overlay.png"
        ))
        .expect("grass_block_side_overlay.png")
        .resize_exact(16, 16, FilterType::Nearest)
        .to_rgba8();
        Self::tint_grass_tile(&mut tile);
        tile
    }

    fn tint_grass_tile(tile: &mut RgbaImage) {
        let side = Self::load_tile(
            include_bytes!("../../textures/blocks/grass_block_side.png"),
            false,
            false,
        );
        // Средний «грязно-зелёный» цвет боковой полосы (строки 1..3).
        let (mut sr, mut sg, mut sb, mut n) = (0u32, 0u32, 0u32, 0u32);
        for y in 1..4u32 {
            for x in 0..16u32 {
                let p = *side.get_pixel(x, y);
                // Берём только явно зелёные пиксели средней яркости.
                if p[1] as i32 > p[0] as i32 + 25 && (80..=210).contains(&(p[1] as i32)) {
                    sr += p[0] as u32;
                    sg += p[1] as u32;
                    sb += p[2] as u32;
                    n += 1;
                }
            }
        }
        let safe_n = n.max(1);
        let tint = if n > 0 {
            (
                (sr / safe_n).clamp(80, 255) as f32 / 255.0,
                (sg / safe_n).clamp(80, 255) as f32 / 255.0,
                (sb / safe_n).clamp(60, 255) as f32 / 255.0,
            )
        } else {
            (0.62, 0.85, 0.38)
        };
        // Разброс яркости исходной серой текстуры.
        let (mut lo, mut hi) = (255u32, 0u32);
        for p in tile.pixels() {
            if p[3] < 128 {
                continue;
            }
            let l = p[0] as u32;
            lo = lo.min(l);
            hi = hi.max(l);
        }
        if hi < lo {
            return;
        }
        let span = (hi.saturating_sub(lo)).max(1) as f32;
        let tint_lum = (tint.0 * 0.299 + tint.1 * 0.587 + tint.2 * 0.114).clamp(0.01, 1.0);
        for p in tile.pixels_mut() {
            if p[3] < 128 {
                *p = Rgba([0, 0, 0, 0]);
                continue;
            }
            let t = (p[0] as f32 - lo as f32) / span; // 0..1
            let lum = (0.45 + 0.55 * t) * tint_lum * 2.4;
            p[0] = (tint.0 * lum * 255.0).min(255.0) as u8;
            p[1] = (tint.1 * lum * 255.0).min(255.0) as u8;
            p[2] = (tint.2 * lum * 255.0).min(255.0) as u8;
            p[3] = 255;
        }
    }

    fn birch_apple_variant_index(id: TextureId) -> usize {
        match id {
            TextureId::BirchLeavesAppleThree => 6,
            TextureId::BirchLeavesAppleFour => 7,
            _ => (id as u32 - TextureId::BirchLeavesApple as u32) as usize,
        }
    }

    /// Процедурная текстура берёзовых листьев с яблоком: берём окрашенную
    /// листву и рисуем поверх пиксельное яблоко (или до четырёх) в разных местах.
    fn load_birch_apple_leaves_tile(variant: usize) -> RgbaImage {
        let mut tile = Self::load_birch_leaves_tile();
        let apples: &[(u32, u32)] = match variant % 8 {
            0 => &[(2, 2)],
            1 => &[(9, 2)],
            2 => &[(2, 9)],
            3 => &[(9, 9)],
            4 => &[(5, 6)],
            5 => &[(2, 3), (9, 8)],
            6 => &[(2, 2), (9, 2), (5, 8)],
            _ => &[(2, 2), (9, 2), (2, 9), (9, 9)],
        };
        for &(ox, oy) in apples {
            Self::draw_pixel_apple(&mut tile, ox, oy);
        }
        tile
    }

    /// Дубовые листья с тремя или четырьмя яблоками: берём готовую текстуру с
    /// двумя яблоками и дорисовываем недостающие в свободных углах.
    fn load_oak_multi_apple_tile(four: bool) -> RgbaImage {
        let mut tile =
            image::load_from_memory(include_bytes!("../../textures/leaves/leaves_apple6.png"))
                .expect("leaves_apple6.png")
                .resize_exact(16, 16, FilterType::Nearest)
                .to_rgba8();
        Self::draw_pixel_apple(&mut tile, 9, 2);
        if four {
            Self::draw_pixel_apple(&mut tile, 1, 9);
        }
        tile
    }

    /// Рисует маленькое яблоко 5×5 (с черенком и листиком) в точке (ox, oy).
    fn draw_pixel_apple(tile: &mut RgbaImage, ox: u32, oy: u32) {
        const RED: Rgba<u8> = Rgba([196, 36, 30, 255]);
        const BRIGHT: Rgba<u8> = Rgba([236, 92, 76, 255]);
        const DARK: Rgba<u8> = Rgba([146, 24, 22, 255]);
        const STEM: Rgba<u8> = Rgba([92, 62, 24, 255]);
        const LEAF: Rgba<u8> = Rgba([56, 122, 32, 255]);
        let (w, h) = tile.dimensions();
        let mut put = |dx: u32, dy: u32, color: Rgba<u8>| {
            let x = ox + dx;
            let y = oy + dy;
            if x < w && y < h {
                tile.put_pixel(x, y, color);
            }
        };
        put(2, 0, STEM);
        put(3, 0, LEAF);
        for dx in 1..=3 {
            put(dx, 1, RED);
        }
        put(1, 2, BRIGHT);
        put(2, 2, BRIGHT);
        put(3, 2, RED);
        put(4, 2, RED);
        for dx in 0..=4 {
            put(dx, 3, RED);
        }
        put(0, 3, DARK);
        put(4, 3, DARK);
        put(1, 4, RED);
        put(2, 4, DARK);
        put(3, 4, RED);
    }

    /// Текстура еловых листьев приходит серой (картой яркости), поэтому
    /// окрашиваем её в холодный тёмно-зелёный цвет — чуть темнее дуба.
    fn load_spruce_leaves_tile() -> RgbaImage {
        let raw =
            image::load_from_memory(include_bytes!("../../textures/leaves/spruce_leaves.png"))
                .expect("spruce_leaves.png")
                .to_rgba8();
        let mut tile = image::imageops::resize(&raw, 16, 16, FilterType::Nearest);
        for p in tile.pixels_mut() {
            if p[3] < 128 {
                *p = Rgba([0, 0, 0, 0]);
                continue;
            }
            let lum = (p[0] as f32 + p[1] as f32 + p[2] as f32) / (3.0 * 255.0);
            p[0] = (lum * 72.0).min(255.0) as u8;
            p[1] = (lum * 148.0).min(255.0) as u8;
            p[2] = (lum * 78.0).min(255.0) as u8;
            p[3] = 255;
        }
        tile
    }

    /// Текстура берёзовых листьев приходит серой (как в ванильном ресурспаке),
    /// поэтому её нужно окрасить: берёза светлее и чуть желтее дуба.
    fn load_birch_leaves_tile() -> RgbaImage {
        let raw = image::load_from_memory(include_bytes!("../../textures/leaves/birch_leaves.png"))
            .expect("birch_leaves.png")
            .to_rgba8();
        let mut tile = image::imageops::resize(&raw, 16, 16, FilterType::Nearest);
        for p in tile.pixels_mut() {
            if p[3] < 128 {
                *p = Rgba([0, 0, 0, 0]);
                continue;
            }
            let lum = (p[0] as f32 + p[1] as f32 + p[2] as f32) / (3.0 * 255.0);
            p[0] = (lum * 117.0).min(255.0) as u8;
            p[1] = (lum * 237.0).min(255.0) as u8;
            p[2] = (lum * 68.0).min(255.0) as u8;
            p[3] = 255;
        }
        tile
    }

    /// Текстура акациевых листьев приходит серой, поэтому окрашиваем её в
    /// желтовато-зелёный цвет саванны (больше красного, меньше синего).
    fn load_acacia_leaves_tile() -> RgbaImage {
        let raw =
            image::load_from_memory(include_bytes!("../../textures/blocks/acacia_leaves.png"))
                .expect("acacia_leaves.png")
                .to_rgba8();
        let mut tile = image::imageops::resize(&raw, 16, 16, FilterType::Nearest);
        for p in tile.pixels_mut() {
            if p[3] < 128 {
                *p = Rgba([0, 0, 0, 0]);
                continue;
            }
            let lum = (p[0] as f32 + p[1] as f32 + p[2] as f32) / (3.0 * 255.0);
            p[0] = (lum * 160.0).min(255.0) as u8;
            p[1] = (lum * 185.0).min(255.0) as u8;
            p[2] = (lum * 60.0).min(255.0) as u8;
            p[3] = 255;
        }
        tile
    }

    fn iso_single(bytes: &[u8], crop_oak: bool, remove_white: bool) -> RgbaImage {
        let tile = Self::load_tile(bytes, crop_oak, remove_white);
        Self::render_iso_cube(&tile, &tile, &tile)
    }

    pub fn load_tile(bytes: &[u8], crop_oak_log: bool, remove_white_bg: bool) -> RgbaImage {
        let mut img = image::load_from_memory(bytes).expect("Ошибка загрузки текстуры");
        if crop_oak_log {
            let raw = img.to_rgba8();
            let (w, h) = raw.dimensions();
            let (mut min_x, mut min_y, mut max_x, mut max_y) = (w, h, 0, 0);
            for (x, y, p) in raw.enumerate_pixels() {
                if p[0] < 180 && p[1] < 180 && p[2] < 180 {
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
            if max_x > min_x + 4 && max_y > min_y + 4 {
                img = img.crop_imm(
                    min_x + 2,
                    min_y + 2,
                    (max_x - min_x).saturating_sub(3),
                    (max_y - min_y).saturating_sub(3),
                );
            }
        }
        let mut rgba = img.resize_exact(16, 16, FilterType::Nearest).to_rgba8();
        if remove_white_bg {
            for p in rgba.pixels_mut() {
                if p[0] > 215 && p[1] > 215 && p[2] > 215 {
                    p[3] = 0;
                }
            }
        }
        rgba
    }

    pub fn load_clean_sprite(bytes: &[u8]) -> RgbaImage {
        let img = image::load_from_memory(bytes).expect("Ошибка загрузки текстуры предмета");
        let small = img.resize_exact(16, 16, FilterType::Nearest).to_rgba8();

        let is_light_bg = |x: u32, y: u32| -> bool {
            let p = *small.get_pixel(x, y);
            p[3] < 128 || (p[0] > 205 && p[1] > 205 && p[2] > 205)
        };

        let mut bg_mask = [[false; 16]; 16];
        let mut stack = Vec::with_capacity(64);

        for i in 0..16u32 {
            for (x, y) in [(i, 0), (i, 15), (0, i), (15, i)] {
                if is_light_bg(x, y) && !bg_mask[y as usize][x as usize] {
                    bg_mask[y as usize][x as usize] = true;
                    stack.push((x, y));
                }
            }
        }

        while let Some((x, y)) = stack.pop() {
            let neighbors = [
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ];
            for (nx, ny) in neighbors {
                if nx < 16 && ny < 16 && !bg_mask[ny as usize][nx as usize] && is_light_bg(nx, ny) {
                    bg_mask[ny as usize][nx as usize] = true;
                    stack.push((nx, ny));
                }
            }
        }

        let mut out = RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]));
        for y in 0..16u32 {
            for x in 0..16u32 {
                let col = if bg_mask[y as usize][x as usize] {
                    Rgba([0, 0, 0, 0])
                } else {
                    *small.get_pixel(x, y)
                };
                for dy in 0..2 {
                    for dx in 0..2 {
                        out.put_pixel(x * 2 + dx, y * 2 + dy, col);
                    }
                }
            }
        }
        out
    }

    pub fn render_iso_cube(top: &RgbaImage, left: &RgbaImage, right: &RgbaImage) -> RgbaImage {
        let mut out = RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]));

        let shade = |p: &Rgba<u8>, factor: f32| -> Rgba<u8> {
            Rgba([
                ((p[0] as f32 * factor).min(255.0)) as u8,
                ((p[1] as f32 * factor).min(255.0)) as u8,
                ((p[2] as f32 * factor).min(255.0)) as u8,
                p[3],
            ])
        };

        for v in 0..16i32 {
            for u in 0..16i32 {
                let tp = top.get_pixel(u as u32, v as u32);
                if tp[3] > 20 {
                    let sx = 16 + (u - v);
                    let sy = 1 + ((u + v) / 2);
                    for dy in 0..=1 {
                        if (0..32).contains(&sx) && (0..32).contains(&(sy + dy)) {
                            out.put_pixel(sx as u32, (sy + dy) as u32, shade(tp, 1.0));
                        }
                    }
                }

                let lp = left.get_pixel(u as u32, v as u32);
                if lp[3] > 20 {
                    let sx = 2 + u;
                    let sy = 9 + (u / 2) + v;
                    if (0..32).contains(&sx) && (0..32).contains(&sy) {
                        out.put_pixel(sx as u32, sy as u32, shade(lp, 0.82));
                    }
                }

                let rp = right.get_pixel(u as u32, v as u32);
                if rp[3] > 20 {
                    let sx = 16 + u;
                    let sy = 16 - (u / 2) + v;
                    if (0..32).contains(&sx) && (0..32).contains(&sy) {
                        out.put_pixel(sx as u32, sy as u32, shade(rp, 0.65));
                    }
                }
            }
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texture_layers_match_shader_constants() {
        // Числовые ID слоёв остаются частью формата ассетов; связь с
        // самосвечением передаётся в шейдер через uniform, без номеров в WGSL.
        assert_eq!(TextureId::Steve.layer(), 6);
        assert_eq!(TextureId::FurnaceFrontOn.layer(), 27);
        assert_eq!(TextureId::Torch.layer(), 47);
        assert_eq!(TextureId::TorchFlame.layer(), 49);
        assert_eq!(TextureId::Water.layer(), 62);
        assert_eq!(TextureId::WaterFlow.layer(), 63);
        for (idx, id) in TextureId::ALL.iter().enumerate() {
            assert_eq!(*id as u32, idx as u32, "{id:?} вне порядка ALL");
        }
        let shader = include_str!("shaders/shader.wgsl");
        assert!(!shader.contains("in.tex_layer == 27u"));
        assert!(!shader.contains("in.tex_layer == 47u"));
        assert!(!shader.contains("in.tex_layer == 49u"));
        assert!(shader.contains("uniforms.emissive_layers"));
        assert!(shader.contains("const WATER_STILL_LAYER: u32 = 62u"));
        assert!(shader.contains("const WATER_FLOW_LAYER: u32 = 63u"));
        let (layers, count) = *crate::camera::emissive_uniform_data();
        assert_eq!(count, 4.0);
        assert_eq!(layers[0][0], 27.0);
        assert_eq!(layers[1][0], 47.0);
        assert_eq!(layers[1][2], 1.0, "Torch должен использовать Flame-режим");
        assert_eq!(layers[2][0], 49.0);
        assert_eq!(layers[3][0], 122.0, "Lantern должен светиться");
    }

    #[test]
    fn door_item_icons_keep_transparent_background() {
        for id in [
            TextureId::OakDoorItem,
            TextureId::BirchDoorItem,
            TextureId::AcaciaDoorItem,
        ] {
            let icon = Assets::build_small_icon(id);
            assert_eq!(icon.dimensions(), (32, 32));
            assert_eq!(
                icon.get_pixel(0, 0)[3],
                0,
                "{id:?}: фон должен быть прозрачным"
            );
            assert!(
                icon.pixels().any(|p| p[3] > 128),
                "{id:?}: спрайт двери пуст"
            );
        }
    }

    #[test]
    fn shader_compiles_and_validates() {
        let shader = include_str!("shaders/shader.wgsl");
        let module = wgpu::naga::front::wgsl::parse_str(shader).expect("WGSL-шейдер не парсится");
        let mut validator = wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::all(),
        );
        validator
            .validate(&module)
            .expect("WGSL-шейдер не проходит валидацию");
    }

    #[test]
    fn leaves_with_apple_icon_is_a_nonempty_iso_block() {
        let icon = Assets::build_small_icon(TextureId::LeavesApple);
        assert_eq!(icon.dimensions(), (32, 32));
        let opaque = icon.pixels().filter(|p| p[3] > 0).count();
        assert!(
            opaque > 300,
            "иконка листьев с яблоком почти пустая: {opaque} px"
        );
    }

    #[test]
    fn apple_icon_is_a_nonempty_flat_sprite() {
        let icon = Assets::build_small_icon(TextureId::Apple);
        assert_eq!(icon.dimensions(), (32, 32));
        let opaque = icon.pixels().filter(|p| p[3] > 128).count();
        assert!(opaque > 200, "иконка яблока почти пустая: {opaque} px");
        assert!(opaque < 32 * 32);
    }

    #[test]
    fn golden_apple_icon_is_a_nonempty_flat_sprite() {
        let icon = Assets::build_small_icon(TextureId::GoldenApple);
        assert_eq!(icon.dimensions(), (32, 32));
        let opaque = icon.pixels().filter(|p| p[3] > 128).count();
        assert!(
            opaque > 200,
            "иконка золотого яблока почти пустая: {opaque} px"
        );
        assert!(opaque < 32 * 32);
        // Золотое яблоко должно заметно отличаться от обычного.
        let normal = Assets::build_small_icon(TextureId::Apple);
        assert_ne!(icon.as_raw(), normal.as_raw());
    }

    #[test]
    fn every_apple_leaves_variant_has_a_nonempty_icon() {
        for id in [
            TextureId::LeavesApple,
            TextureId::LeavesApple2,
            TextureId::LeavesApple3,
            TextureId::LeavesApple4,
            TextureId::LeavesApple5,
            TextureId::LeavesApple6,
        ] {
            let icon = Assets::build_small_icon(id);
            assert_eq!(icon.dimensions(), (32, 32));
            let opaque = icon.pixels().filter(|p| p[3] > 0).count();
            assert!(opaque > 300, "{id:?}: иконка почти пустая ({opaque} px)");
        }
    }

    #[test]
    fn birch_apple_leaves_textures_are_procedural_and_varied() {
        let base = Assets::load_birch_leaves_tile();
        let mut seen = std::collections::HashSet::new();
        for variant in 0..6 {
            let tile = Assets::load_birch_apple_leaves_tile(variant);
            assert_eq!(tile.dimensions(), (16, 16));
            let red = tile
                .pixels()
                .filter(|p| p[3] == 255 && p[0] > 150 && p[0] > p[1] + 80)
                .count();
            assert!(
                red >= 8,
                "вариант {variant}: мало красных пикселей яблока: {red}"
            );
            assert_ne!(tile.as_raw(), base.as_raw());
            assert!(
                seen.insert(tile.as_raw().clone()),
                "варианты не должны повторяться"
            );
        }
        let icon = Assets::build_small_icon(TextureId::BirchLeavesApple);
        assert_eq!(icon.dimensions(), (32, 32));
        assert!(icon.pixels().filter(|p| p[3] > 0).count() > 300);
        assert_eq!(
            Assets::build_gpu_layer(TextureId::BirchLeavesApple).dimensions(),
            (256, 256)
        );
    }

    #[test]
    fn chest_icon_is_rendered_as_iso_model() {
        let icon = Assets::render_chest_icon();
        assert_eq!(icon.dimensions(), (32, 32));
        let opaque = icon.pixels().filter(|p| p[3] > 0).count();
        assert!(opaque > 300, "иконка сундука почти пустая: {opaque} px");
        // Сундук 14×14 пикселей не должен занимать всю иконку целиком.
        assert!(opaque < 32 * 32);
    }
    #[test]
    fn birch_leaves_are_tinted_green_and_differ_from_oak() {
        let avg = |img: &RgbaImage| -> (f32, f32, f32) {
            let (mut r, mut g, mut b, mut n) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for p in img.pixels() {
                if p[3] > 128 {
                    r += p[0] as f32;
                    g += p[1] as f32;
                    b += p[2] as f32;
                    n += 1.0;
                }
            }
            let n = n.max(1.0);
            (r / n, g / n, b / n)
        };
        let birch_img = Assets::load_birch_leaves_tile();
        let oak_img = Assets::load_tile(
            include_bytes!("../../textures/leaves/leaves.webp"),
            false,
            true,
        );
        let (br, bg, bb) = avg(&birch_img);
        let (or, og, ob) = avg(&oak_img);
        assert!(
            bg > br + 20.0 && bg > bb + 20.0,
            "берёзовые листья должны быть зелёными: ({br:.0}, {bg:.0}, {bb:.0})"
        );
        assert!(
            (br - or).abs() + (bg - og).abs() + (bb - ob).abs() > 5.0,
            "берёза должна чуть отличаться от дуба"
        );
        assert!(
            (br - or).abs() + (bg - og).abs() + (bb - ob).abs() < 120.0,
            "берёза должна быть близка по цвету к дубу"
        );
        assert!(br > or, "берёза должна быть чуть светлее дуба");
    }

    #[test]
    fn spruce_leaves_are_darker_than_oak() {
        let avg = |img: &RgbaImage| -> (f32, f32, f32) {
            let (mut r, mut g, mut b, mut n) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for p in img.pixels() {
                if p[3] > 128 {
                    r += p[0] as f32;
                    g += p[1] as f32;
                    b += p[2] as f32;
                    n += 1.0;
                }
            }
            let n = n.max(1.0);
            (r / n, g / n, b / n)
        };
        let spruce_img = Assets::load_spruce_leaves_tile();
        let oak_img = Assets::load_tile(
            include_bytes!("../../textures/leaves/leaves.webp"),
            false,
            true,
        );
        let (sr, sg, sb) = avg(&spruce_img);
        let (or, og, ob) = avg(&oak_img);
        assert!(
            sr < or && sg < og,
            "ель должна быть темнее дуба: ({sr:.0}, {sg:.0}, {sb:.0}) vs ({or:.0}, {og:.0}, {ob:.0})"
        );
        let spruce_lum = sr * 0.299 + sg * 0.587 + sb * 0.114;
        let oak_lum = or * 0.299 + og * 0.587 + ob * 0.114;
        assert!(
            spruce_lum < oak_lum && spruce_lum > oak_lum * 0.55,
            "ель должна быть чуть темнее дуба: {spruce_lum:.0} vs {oak_lum:.0}"
        );
        let icon = Assets::build_small_icon(TextureId::SpruceLeaves);
        assert_eq!(icon.dimensions(), (32, 32));
        assert!(icon.pixels().filter(|p| p[3] > 0).count() > 300);
        let tile = Assets::load_spruce_leaves_tile();
        let (tr, tg, tb) = avg(&tile);
        assert!(tr > 10.0 && tg > tr && tb > 10.0, "ель должна быть зелёной");
    }

    #[test]
    fn water_texture_strips_and_overlay_are_valid() {
        let still = Assets::load_water_still_strip();
        assert_eq!(still.dimensions(), (16, 512), "water_still: 32 кадра 16×16");
        let flow = Assets::load_water_flow_strip();
        assert_eq!(flow.dimensions(), (32, 1024), "water_flow: 32 кадра 32×32");
        let overlay = Assets::load_water_overlay_tile();
        assert_eq!(overlay.dimensions(), (16, 16));
        for (name, img) in [("still", &still), ("flow", &flow), ("overlay", &overlay)] {
            assert!(
                img.pixels().any(|p| p[3] > 0),
                "{name}: текстура не должна быть пустой"
            );
            let blue_tinted = img.pixels().any(|p| p[3] > 0 && p[2] > p[0] + 20);
            assert!(
                blue_tinted,
                "{name}: текстура должна быть тонирована в синий"
            );
        }
        // Кадры анимации действительно различаются, а не повторяют один кадр.
        let frame = |img: &RgbaImage, idx: u32, size: u32| -> Vec<u8> {
            let mut out = Vec::with_capacity((size * size * 4) as usize);
            for y in 0..size {
                let start = (((idx * size + y) * img.width()) * 4) as usize;
                out.extend_from_slice(&img.as_raw()[start..start + (size * 4) as usize]);
            }
            out
        };
        assert_ne!(frame(&still, 0, 16), frame(&still, 1, 16));
        assert_ne!(frame(&flow, 0, 32), frame(&flow, 1, 32));
        let overlay_shader = include_str!("shaders/water_overlay.wgsl");
        let module = wgpu::naga::front::wgsl::parse_str(overlay_shader)
            .expect("water_overlay.wgsl не парсится");
        let mut validator = wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::all(),
        );
        validator
            .validate(&module)
            .expect("water_overlay.wgsl не проходит валидацию");
    }
    #[test]
    fn iron_armor_layers_have_opaque_regions_in_player_layout() {
        let layer1 = Assets::load_armor_layer(include_bytes!("../../textures/armor/iron_3d.png"));
        let layer2 =
            Assets::load_armor_layer(include_bytes!("../../textures/armor/iron_leggings_3d.png"));
        assert_eq!(layer1.dimensions(), (256, 256));
        assert_eq!(layer2.dimensions(), (256, 256));
        // Слой №1: шлем (верх головы), нагрудник (грудь) и ботинки (низ ноги).
        assert!(layer1.get_pixel(50, 18)[3] > 128, "шлем должен быть виден");
        assert!(
            layer1.get_pixel(90, 90)[3] > 128,
            "нагрудник должен быть виден"
        );
        assert!(
            layer1.get_pixel(30, 116)[3] > 128,
            "ботинки должны быть видны"
        );
        // Слой №2: поножи на ногах.
        assert!(
            layer2.get_pixel(30, 90)[3] > 128,
            "поножи должны быть видны"
        );
        // Нижняя половина квадратного холста 64×64 пустая.
        assert!(layer1.pixels().skip(256 * 128).all(|p| p[3] == 0));
        assert!(layer2.pixels().skip(256 * 128).all(|p| p[3] == 0));
    }
}
