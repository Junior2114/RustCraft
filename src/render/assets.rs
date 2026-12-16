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
    ChestTop = 43,
    ChestFront = 44,
    ChestSide = 45,
    Torch = 46,
    TorchStick = 47,
    TorchFlame = 48,
    GrassTop = 49,
    GrassSide = 50,
    ShortGrass = 51,
    /// Полный атлас `normal.png` (64×64): из него собирается объёмная
    /// модель сундука с отдельной крышкой и 3D-замком.
    ChestNormal = 52,
    /// Ванильная текстура лестницы 16×16 с прозрачными промежутками.
    Ladder = 53,
    /// Атласы половин большого сундука (`normal_left.png`/`normal_right.png`).
    ChestLeft = 54,
    ChestRight = 55,
}

impl TextureId {
    pub const ALL: [TextureId; 56] = [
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
        Self::ChestTop,
        Self::ChestFront,
        Self::ChestSide,
        Self::Torch,
        Self::TorchStick,
        Self::TorchFlame,
        Self::GrassTop,
        Self::GrassSide,
        Self::ShortGrass,
        Self::ChestNormal,
        Self::Ladder,
        Self::ChestLeft,
        Self::ChestRight,
    ];

    #[inline]
    pub const fn layer(self) -> u32 {
        self as u32
    }
}

pub struct Assets {
    pub gpu_layers: Vec<RgbaImage>,  // 256x256 для Texture2DArray
    pub small_icons: Vec<RgbaImage>, // 32x32 для UI и 3D-экструзии предметов
}

impl Assets {
    pub fn load() -> Self {
        let mut gpu_layers = Vec::with_capacity(TextureId::ALL.len());
        let mut small_icons = Vec::with_capacity(TextureId::ALL.len());

        for id in TextureId::ALL {
            small_icons.push(Self::build_small_icon(id));
            gpu_layers.push(Self::build_gpu_layer(id));
        }

        Self {
            gpu_layers,
            small_icons,
        }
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
            // Legacy-слой: раньше здесь был атлас grass.jpg, теперь это та же
            // боковая грань, что и GrassSide (оставлен для совместимости id).
            TextureId::Grass | TextureId::GrassSide => load_raw(
                include_bytes!("../../textures/grass_block_side.png"),
                false,
                false,
            ),
            TextureId::GrassTop => {
                let tile = Self::load_grass_top_tile();
                image::imageops::resize(&tile, 256, 256, FilterType::Nearest)
            }
            TextureId::ShortGrass => {
                let tile = Self::load_short_grass_tile();
                image::imageops::resize(&tile, 256, 256, FilterType::Nearest)
            }
            TextureId::Dirt => load_raw(include_bytes!("../../textures/dirt.png"), false, false),
            TextureId::Stone => load_raw(include_bytes!("../../textures/stone.png"), false, false),
            TextureId::OakLogSide => {
                load_raw(include_bytes!("../../textures/oak_log.jpg"), true, false)
            }
            TextureId::OakLogTop => load_raw(
                include_bytes!("../../textures/oak_log_top.jpeg"),
                false,
                false,
            ),
            TextureId::Leaves => {
                load_raw(include_bytes!("../../textures/leaves.webp"), false, true)
            }
            TextureId::Steve => image::load_from_memory(include_bytes!("../../textures/steve.png"))
                .expect("steve.png")
                .resize_exact(256, 256, FilterType::Nearest)
                .to_rgba8(),
            TextureId::CompactedDirt => load_raw(
                include_bytes!("../../textures/compacted_dirt.jpeg"),
                false,
                false,
            ),
            TextureId::OakPlanks => load_raw(
                include_bytes!("../../textures/oak_planks.png"),
                false,
                false,
            ),
            TextureId::CraftingTableTop => load_raw(
                include_bytes!("../../textures/crafting_table_top.png"),
                false,
                false,
            ),
            TextureId::CraftingTableFront => load_raw(
                include_bytes!("../../textures/crafting_table_front.png"),
                false,
                false,
            ),
            TextureId::CraftingTableSide => load_raw(
                include_bytes!("../../textures/crafting_table_side.png"),
                false,
                false,
            ),
            TextureId::Cobblestone => load_raw(
                include_bytes!("../../textures/cobblestone.png"),
                false,
                false,
            ),
            TextureId::CoalOre => {
                load_raw(include_bytes!("../../textures/coal_ore.png"), false, false)
            }
            TextureId::IronOre => {
                load_raw(include_bytes!("../../textures/iron_ore.png"), false, false)
            }
            TextureId::GoldOre => {
                load_raw(include_bytes!("../../textures/gold_ore.png"), false, false)
            }
            TextureId::DiamondOre => load_raw(
                include_bytes!("../../textures/diamond_ore.png"),
                false,
                false,
            ),
            TextureId::FurnaceTop => load_raw(
                include_bytes!("../../textures/furnace_top.png"),
                false,
                false,
            ),
            TextureId::FurnaceSide => load_raw(
                include_bytes!("../../textures/furnace_side.png"),
                false,
                false,
            ),
            TextureId::FurnaceFront => load_raw(
                include_bytes!("../../textures/furnace_front.png"),
                false,
                false,
            ),
            TextureId::FurnaceFrontOn => load_raw(
                include_bytes!("../../textures/furnace_front_on.png"),
                false,
                false,
            ),
            TextureId::ChestTop => {
                load_raw(include_bytes!("../../textures/chest_top.png"), false, false)
            }
            TextureId::ChestFront => load_raw(
                include_bytes!("../../textures/chest_front.png"),
                false,
                false,
            ),
            TextureId::ChestSide => load_raw(
                include_bytes!("../../textures/chest_side.png"),
                false,
                false,
            ),
            TextureId::ChestNormal => {
                let atlas = image::load_from_memory(include_bytes!("../../textures/normal.png"))
                    .expect("normal.png")
                    .to_rgba8();
                image::imageops::resize(&atlas, 256, 256, FilterType::Nearest)
            }
            TextureId::ChestLeft => {
                let atlas =
                    image::load_from_memory(include_bytes!("../../textures/normal_left.png"))
                        .expect("normal_left.png")
                        .to_rgba8();
                image::imageops::resize(&atlas, 256, 256, FilterType::Nearest)
            }
            TextureId::ChestRight => {
                let atlas =
                    image::load_from_memory(include_bytes!("../../textures/normal_right.png"))
                        .expect("normal_right.png")
                        .to_rgba8();
                image::imageops::resize(&atlas, 256, 256, FilterType::Nearest)
            }
            TextureId::Torch => load_raw(include_bytes!("../../textures/torch.png"), false, false),
            TextureId::TorchStick => load_raw(
                include_bytes!("../../textures/torch_stick.png"),
                false,
                false,
            ),
            TextureId::TorchFlame => load_raw(
                include_bytes!("../../textures/torch_flame.png"),
                false,
                false,
            ),
            TextureId::Ladder => {
                load_raw(include_bytes!("../../textures/ladder.png"), false, false)
            }
            other => {
                let small = Self::build_small_icon(other);
                image::imageops::resize(&small, 256, 256, FilterType::Nearest)
            }
        }
    }

    fn build_small_icon(id: TextureId) -> RgbaImage {
        match id {
            // Legacy-иконка: тот же куб, что у GrassSide.
            TextureId::Grass | TextureId::GrassSide => {
                let top = Self::load_grass_top_tile();
                let side = Self::load_tile(
                    include_bytes!("../../textures/grass_block_side.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &side, &side)
            }
            TextureId::GrassTop => {
                let top = Self::load_grass_top_tile();
                Self::render_iso_cube(&top, &top, &top)
            }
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
            TextureId::Dirt => {
                Self::iso_single(include_bytes!("../../textures/dirt.png"), false, false)
            }
            TextureId::Stone => {
                Self::iso_single(include_bytes!("../../textures/stone.png"), false, false)
            }
            TextureId::OakLogSide => {
                let top = Self::load_tile(
                    include_bytes!("../../textures/oak_log_top.jpeg"),
                    false,
                    false,
                );
                let side =
                    Self::load_tile(include_bytes!("../../textures/oak_log.jpg"), true, false);
                Self::render_iso_cube(&top, &side, &side)
            }
            TextureId::OakLogTop => Self::iso_single(
                include_bytes!("../../textures/oak_log_top.jpeg"),
                false,
                false,
            ),
            TextureId::Leaves => {
                Self::iso_single(include_bytes!("../../textures/leaves.webp"), false, true)
            }
            TextureId::Steve => RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0])),
            TextureId::CompactedDirt => Self::iso_single(
                include_bytes!("../../textures/compacted_dirt.jpeg"),
                false,
                false,
            ),
            TextureId::OakPlanks => Self::iso_single(
                include_bytes!("../../textures/oak_planks.png"),
                false,
                false,
            ),
            TextureId::CraftingTableTop => {
                let top = Self::load_tile(
                    include_bytes!("../../textures/crafting_table_top.png"),
                    false,
                    false,
                );
                let front = Self::load_tile(
                    include_bytes!("../../textures/crafting_table_front.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/crafting_table_side.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &front, &side)
            }
            TextureId::CraftingTableFront => Self::iso_single(
                include_bytes!("../../textures/crafting_table_front.png"),
                false,
                false,
            ),
            TextureId::CraftingTableSide => Self::iso_single(
                include_bytes!("../../textures/crafting_table_side.png"),
                false,
                false,
            ),
            TextureId::Stick => Self::load_clean_sprite(include_bytes!("../../textures/stick.png")),
            TextureId::WoodenShovel => {
                Self::load_clean_sprite(include_bytes!("../../textures/wooden_shovel.png"))
            }
            TextureId::WoodenPickaxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/wooden_pickaxe.png"))
            }
            TextureId::WoodenAxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/wooden_axe.png"))
            }
            TextureId::Cobblestone => Self::iso_single(
                include_bytes!("../../textures/cobblestone.png"),
                false,
                false,
            ),
            TextureId::CoalOre => {
                Self::iso_single(include_bytes!("../../textures/coal_ore.png"), false, false)
            }
            TextureId::IronOre => {
                Self::iso_single(include_bytes!("../../textures/iron_ore.png"), false, false)
            }
            TextureId::Coal => Self::load_clean_sprite(include_bytes!("../../textures/coal.png")),
            TextureId::RawIron => {
                Self::load_clean_sprite(include_bytes!("../../textures/raw_iron.png"))
            }
            TextureId::StoneShovel => {
                Self::load_clean_sprite(include_bytes!("../../textures/stone_shovel.png"))
            }
            TextureId::StonePickaxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/stone_pickaxe.png"))
            }
            TextureId::StoneAxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/stone_axe.png"))
            }
            TextureId::FurnaceTop => Self::iso_single(
                include_bytes!("../../textures/furnace_top.png"),
                false,
                false,
            ),
            TextureId::FurnaceSide => Self::iso_single(
                include_bytes!("../../textures/furnace_side.png"),
                false,
                false,
            ),
            TextureId::FurnaceFront => {
                let top = Self::load_tile(
                    include_bytes!("../../textures/furnace_top.png"),
                    false,
                    false,
                );
                let front = Self::load_tile(
                    include_bytes!("../../textures/furnace_front.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/furnace_side.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &front, &side)
            }
            TextureId::FurnaceFrontOn => {
                let top = Self::load_tile(
                    include_bytes!("../../textures/furnace_top.png"),
                    false,
                    false,
                );
                let front = Self::load_tile(
                    include_bytes!("../../textures/furnace_front_on.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/furnace_side.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &front, &side)
            }
            TextureId::IronIngot => {
                Self::load_clean_sprite(include_bytes!("../../textures/iron_ingot.png"))
            }
            TextureId::IronShovel => {
                Self::load_clean_sprite(include_bytes!("../../textures/iron_shovel.png"))
            }
            TextureId::IronPickaxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/iron_pickaxe.png"))
            }
            TextureId::IronAxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/iron_axe.png"))
            }
            TextureId::GoldOre => {
                Self::iso_single(include_bytes!("../../textures/gold_ore.png"), false, false)
            }
            TextureId::DiamondOre => Self::iso_single(
                include_bytes!("../../textures/diamond_ore.png"),
                false,
                false,
            ),
            TextureId::RawGold => {
                Self::load_clean_sprite(include_bytes!("../../textures/raw_gold.png"))
            }
            TextureId::GoldIngot => {
                Self::load_clean_sprite(include_bytes!("../../textures/gold_ingot.png"))
            }
            TextureId::Diamond => {
                Self::load_clean_sprite(include_bytes!("../../textures/diamond.png"))
            }
            TextureId::GoldShovel => {
                Self::load_clean_sprite(include_bytes!("../../textures/golden_shovel.png"))
            }
            TextureId::GoldPickaxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/golden_pickaxe.png"))
            }
            TextureId::GoldAxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/golden_axe.png"))
            }
            TextureId::DiamondShovel => {
                Self::load_clean_sprite(include_bytes!("../../textures/diamond_shovel.png"))
            }
            TextureId::DiamondPickaxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/diamond_pickaxe.png"))
            }
            TextureId::DiamondAxe => {
                Self::load_clean_sprite(include_bytes!("../../textures/diamond_axe.png"))
            }
            TextureId::ChestTop => {
                Self::iso_single(include_bytes!("../../textures/chest_top.png"), false, false)
            }
            TextureId::ChestFront => {
                let top =
                    Self::load_tile(include_bytes!("../../textures/chest_top.png"), false, false);
                let front = Self::load_tile(
                    include_bytes!("../../textures/chest_front.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/chest_side.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &front, &side)
            }
            TextureId::ChestSide => Self::iso_single(
                include_bytes!("../../textures/chest_side.png"),
                false,
                false,
            ),
            TextureId::ChestNormal => {
                let top =
                    Self::load_tile(include_bytes!("../../textures/chest_top.png"), false, false);
                let front = Self::load_tile(
                    include_bytes!("../../textures/chest_front.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/chest_side.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &front, &side)
            }
            TextureId::ChestLeft | TextureId::ChestRight => {
                let top =
                    Self::load_tile(include_bytes!("../../textures/chest_top.png"), false, false);
                let front = Self::load_tile(
                    include_bytes!("../../textures/chest_front.png"),
                    false,
                    false,
                );
                let side = Self::load_tile(
                    include_bytes!("../../textures/chest_side.png"),
                    false,
                    false,
                );
                Self::render_iso_cube(&top, &front, &side)
            }
            TextureId::Torch => Self::load_clean_sprite(include_bytes!("../../textures/torch.png")),
            TextureId::TorchStick => {
                Self::load_clean_sprite(include_bytes!("../../textures/torch_stick.png"))
            }
            TextureId::TorchFlame => {
                Self::load_clean_sprite(include_bytes!("../../textures/torch_flame.png"))
            }
            TextureId::Ladder => {
                Self::load_clean_sprite(include_bytes!("../../textures/ladder.png"))
            }
        }
    }

    /// Верх блока травы. Скачанный `grass_block_top.png` сохранён как
    /// grayscale (серый — только карта яркости), поэтому красим его в
    /// зелень, взятую с боковой грани, сохраняя исходную текстуру яркости.
    fn load_grass_top_tile() -> RgbaImage {
        let mut top = Self::load_tile(
            include_bytes!("../../textures/grass_block_top.png"),
            false,
            false,
        );
        Self::tint_grass_tile(&mut top);
        top
    }

    /// Короткая трава (растение без коллизии). В ванильном ресурспаке это
    /// серая текстура, которую игра окрашивает в цвет биомной травы.
    fn load_short_grass_tile() -> RgbaImage {
        let raw = image::load_from_memory(include_bytes!("../../textures/short_grass.png"))
            .expect("short_grass.png")
            .to_rgba8();
        let mut tile = image::imageops::resize(&raw, 16, 16, FilterType::Nearest);
        Self::tint_grass_tile(&mut tile);
        tile
    }

    fn tint_grass_tile(tile: &mut RgbaImage) {
        let side = Self::load_tile(
            include_bytes!("../../textures/grass_block_side.png"),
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
        let tint = if n > 0 {
            (
                (sr / n).clamp(80, 255) as f32 / 255.0,
                (sg / n).clamp(80, 255) as f32 / 255.0,
                (sb / n).clamp(60, 255) as f32 / 255.0,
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
