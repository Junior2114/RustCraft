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
}

impl TextureId {
    pub const ALL: [TextureId; 32] = [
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
            TextureId::Grass => image::load_from_memory(include_bytes!("../../textures/grass.jpg"))
                .expect("grass.jpg")
                .resize_exact(256, 256, FilterType::Nearest)
                .to_rgba8(),
            TextureId::Dirt => load_raw(include_bytes!("../../textures/dirt.webp"), false, false),
            TextureId::Stone => load_raw(include_bytes!("../../textures/stone.png"), false, false),
            TextureId::OakLogSide => load_raw(include_bytes!("../../textures/oak_log.jpg"), true, false),
            TextureId::OakLogTop => load_raw(include_bytes!("../../textures/oak_log_top.jpeg"), false, false),
            TextureId::Leaves => load_raw(include_bytes!("../../textures/leaves.webp"), false, true),
            TextureId::Steve => image::load_from_memory(include_bytes!("../../textures/steve.png"))
                .expect("steve.png")
                .resize_exact(256, 256, FilterType::Nearest)
                .to_rgba8(),
            TextureId::CompactedDirt => load_raw(include_bytes!("../../textures/compacted_dirt.jpeg"), false, false),
            TextureId::OakPlanks => load_raw(include_bytes!("../../textures/oak_planks.png"), false, false),
            TextureId::CraftingTableTop => load_raw(include_bytes!("../../textures/crafting_table_top.png"), false, false),
            TextureId::CraftingTableFront => load_raw(include_bytes!("../../textures/crafting_table_front.png"), false, false),
            TextureId::CraftingTableSide => load_raw(include_bytes!("../../textures/crafting_table_side.png"), false, false),
            TextureId::Cobblestone => load_raw(include_bytes!("../../textures/cobblestone.png"), false, false),
            TextureId::CoalOre => load_raw(include_bytes!("../../textures/coal_ore.png"), false, false),
            TextureId::IronOre => load_raw(include_bytes!("../../textures/iron_ore.png"), false, false),
            TextureId::FurnaceTop => load_raw(include_bytes!("../../textures/furnace_top.png"), false, false),
            TextureId::FurnaceSide => load_raw(include_bytes!("../../textures/furnace_side.png"), false, false),
            TextureId::FurnaceFront => load_raw(include_bytes!("../../textures/furnace_front.png"), false, false),
            TextureId::FurnaceFrontOn => load_raw(include_bytes!("../../textures/furnace_front_on.png"), false, false),
            other => {
                let small = Self::build_small_icon(other);
                image::imageops::resize(&small, 256, 256, FilterType::Nearest)
            }
        }
    }

    fn build_small_icon(id: TextureId) -> RgbaImage {
        match id {
            TextureId::Grass => {
                let img = image::load_from_memory(include_bytes!("../../textures/grass.jpg"))
                    .expect("Ошибка загрузки grass.jpg");
                let (w, h) = (img.width(), img.height());
                let top = img
                    .crop_imm(w / 4, 0, w / 4, h / 3)
                    .resize_exact(16, 16, FilterType::Nearest)
                    .to_rgba8();
                let side = img
                    .crop_imm(w / 4, h / 3, w / 4, h / 3)
                    .resize_exact(16, 16, FilterType::Nearest)
                    .to_rgba8();
                Self::render_iso_cube(&top, &side, &side)
            }
            TextureId::Dirt => Self::iso_single(include_bytes!("../../textures/dirt.webp"), false, false),
            TextureId::Stone => Self::iso_single(include_bytes!("../../textures/stone.png"), false, false),
            TextureId::OakLogSide => {
                let top = Self::load_tile(include_bytes!("../../textures/oak_log_top.jpeg"), false, false);
                let side = Self::load_tile(include_bytes!("../../textures/oak_log.jpg"), true, false);
                Self::render_iso_cube(&top, &side, &side)
            }
            TextureId::OakLogTop => Self::iso_single(include_bytes!("../../textures/oak_log_top.jpeg"), false, false),
            TextureId::Leaves => Self::iso_single(include_bytes!("../../textures/leaves.webp"), false, true),
            TextureId::Steve => RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0])),
            TextureId::CompactedDirt => Self::iso_single(include_bytes!("../../textures/compacted_dirt.jpeg"), false, false),
            TextureId::OakPlanks => Self::iso_single(include_bytes!("../../textures/oak_planks.png"), false, false),
            TextureId::CraftingTableTop => {
                let top = Self::load_tile(include_bytes!("../../textures/crafting_table_top.png"), false, false);
                let front = Self::load_tile(include_bytes!("../../textures/crafting_table_front.png"), false, false);
                let side = Self::load_tile(include_bytes!("../../textures/crafting_table_side.png"), false, false);
                Self::render_iso_cube(&top, &front, &side)
            }
            TextureId::CraftingTableFront => Self::iso_single(include_bytes!("../../textures/crafting_table_front.png"), false, false),
            TextureId::CraftingTableSide => Self::iso_single(include_bytes!("../../textures/crafting_table_side.png"), false, false),
            TextureId::Stick => Self::render_stick_icon(),
            TextureId::WoodenShovel => Self::load_clean_sprite(include_bytes!("../../textures/wooden_shovel.png")),
            TextureId::WoodenPickaxe => Self::load_clean_sprite(include_bytes!("../../textures/wooden_pickaxe.png")),
            TextureId::WoodenAxe => Self::load_clean_sprite(include_bytes!("../../textures/wooden_axe.png")),
            TextureId::Cobblestone => Self::iso_single(include_bytes!("../../textures/cobblestone.png"), false, false),
            TextureId::CoalOre => Self::iso_single(include_bytes!("../../textures/coal_ore.png"), false, false),
            TextureId::IronOre => Self::iso_single(include_bytes!("../../textures/iron_ore.png"), false, false),
            TextureId::Coal => Self::load_clean_sprite(include_bytes!("../../textures/coal.png")),
            TextureId::RawIron => Self::load_clean_sprite(include_bytes!("../../textures/raw_iron.png")),
            TextureId::StoneShovel => Self::load_clean_sprite(include_bytes!("../../textures/stone_shovel.png")),
            TextureId::StonePickaxe => Self::load_clean_sprite(include_bytes!("../../textures/stone_pickaxe.png")),
            TextureId::StoneAxe => Self::load_clean_sprite(include_bytes!("../../textures/stone_axe.png")),
            TextureId::FurnaceTop => Self::iso_single(include_bytes!("../../textures/furnace_top.png"), false, false),
            TextureId::FurnaceSide => Self::iso_single(include_bytes!("../../textures/furnace_side.png"), false, false),
            TextureId::FurnaceFront => {
                let top = Self::load_tile(include_bytes!("../../textures/furnace_top.png"), false, false);
                let front = Self::load_tile(include_bytes!("../../textures/furnace_front.png"), false, false);
                let side = Self::load_tile(include_bytes!("../../textures/furnace_side.png"), false, false);
                Self::render_iso_cube(&top, &front, &side)
            }
            TextureId::FurnaceFrontOn => {
                let top = Self::load_tile(include_bytes!("../../textures/furnace_top.png"), false, false);
                let front = Self::load_tile(include_bytes!("../../textures/furnace_front_on.png"), false, false);
                let side = Self::load_tile(include_bytes!("../../textures/furnace_side.png"), false, false);
                Self::render_iso_cube(&top, &front, &side)
            }
            TextureId::IronIngot => Self::load_clean_sprite(include_bytes!("../../textures/iron_ingot.png")),
            TextureId::IronShovel => Self::load_clean_sprite(include_bytes!("../../textures/iron_shovel.png")),
            TextureId::IronPickaxe => Self::load_clean_sprite(include_bytes!("../../textures/iron_pickaxe.png")),
            TextureId::IronAxe => Self::load_clean_sprite(include_bytes!("../../textures/iron_axe.png")),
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

    pub fn render_stick_icon() -> RgbaImage {
        let mut out = RgbaImage::from_pixel(32, 32, Rgba([0, 0, 0, 0]));
        let outline = Rgba([40, 29, 12, 255]);
        let light = Rgba([137, 103, 39, 255]);
        let dark = Rgba([104, 78, 30, 255]);

        for i in 2..14i32 {
            let x = i;
            let y = 15 - i;
            let put2x2 = |img: &mut RgbaImage, px: i32, py: i32, col: Rgba<u8>| {
                if px >= 0 && px < 16 && py >= 0 && py < 16 {
                    for dy in 0..2 {
                        for dx in 0..2 {
                            img.put_pixel((px * 2 + dx) as u32, (py * 2 + dy) as u32, col);
                        }
                    }
                }
            };
            put2x2(&mut out, x, y, if i % 2 == 0 { light } else { dark });
            put2x2(&mut out, x - 1, y, outline);
            put2x2(&mut out, x + 1, y, outline);
            put2x2(&mut out, x, y - 1, outline);
            put2x2(&mut out, x, y + 1, outline);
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
                        if sx >= 0 && sx < 32 && sy + dy >= 0 && sy + dy < 32 {
                            out.put_pixel(sx as u32, (sy + dy) as u32, shade(tp, 1.0));
                        }
                    }
                }

                let lp = left.get_pixel(u as u32, v as u32);
                if lp[3] > 20 {
                    let sx = 2 + u;
                    let sy = 9 + (u / 2) + v;
                    if sx >= 0 && sx < 32 && sy >= 0 && sy < 32 {
                        out.put_pixel(sx as u32, sy as u32, shade(lp, 0.82));
                    }
                }

                let rp = right.get_pixel(u as u32, v as u32);
                if rp[3] > 20 {
                    let sx = 16 + u;
                    let sy = 16 - (u / 2) + v;
                    if sx >= 0 && sx < 32 && sy >= 0 && sy < 32 {
                        out.put_pixel(sx as u32, sy as u32, shade(rp, 0.65));
                    }
                }
            }
        }

        out
    }
}