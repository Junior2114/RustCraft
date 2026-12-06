#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ArmorSlot {
    Helmet = 0,
    Chestplate = 1,
    Leggings = 2,
    Boots = 3,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ToolKind {
    Pickaxe,
    Axe,
    Shovel,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ToolTier {
    Wood,
    Stone,
    Iron,
    Gold,
    Diamond,
}

impl ToolTier {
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
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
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
}

impl BlockType {
    #[inline]
    pub const fn icon_texture(self) -> crate::assets::TextureId {
        use crate::assets::TextureId;
        match self {
            Self::Air | Self::Grass => TextureId::Grass,
            Self::Dirt => TextureId::Dirt,
            Self::Stone => TextureId::Stone,
            Self::OakLog => TextureId::OakLogSide,
            Self::Leaves => TextureId::Leaves,
            Self::CompactedDirt => TextureId::CompactedDirt,
            Self::OakPlanks => TextureId::OakPlanks,
            Self::CraftingTable => TextureId::CraftingTableTop,
            Self::Stick => TextureId::Stick,
            Self::WoodenShovel => TextureId::WoodenShovel,
            Self::WoodenPickaxe => TextureId::WoodenPickaxe,
            Self::WoodenAxe => TextureId::WoodenAxe,
            Self::Cobblestone => TextureId::Cobblestone,
            Self::CoalOre => TextureId::CoalOre,
            Self::IronOre => TextureId::IronOre,
            Self::Coal => TextureId::Coal,
            Self::RawIron => TextureId::RawIron,
            Self::StoneShovel => TextureId::StoneShovel,
            Self::StonePickaxe => TextureId::StonePickaxe,
            Self::StoneAxe => TextureId::StoneAxe,
        }
    }
    pub fn from_u8(id: u8) -> Option<Self> {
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
            _ => None,
        }
    }

    #[inline]
    pub const fn tool_info(self) -> Option<(ToolKind, ToolTier)> {
        match self {
            Self::WoodenShovel => Some((ToolKind::Shovel, ToolTier::Wood)),
            Self::WoodenPickaxe => Some((ToolKind::Pickaxe, ToolTier::Wood)),
            Self::WoodenAxe => Some((ToolKind::Axe, ToolTier::Wood)),
            Self::StoneShovel => Some((ToolKind::Shovel, ToolTier::Stone)),
            Self::StonePickaxe => Some((ToolKind::Pickaxe, ToolTier::Stone)),
            Self::StoneAxe => Some((ToolKind::Axe, ToolTier::Stone)),
            _ => None,
        }
    }

    #[inline]
    pub const fn preferred_tool(self) -> Option<ToolKind> {
        match self {
            Self::Stone | Self::Cobblestone | Self::CoalOre | Self::IronOre => {
                Some(ToolKind::Pickaxe)
            }
            Self::OakLog | Self::OakPlanks | Self::CraftingTable => Some(ToolKind::Axe),
            Self::Grass | Self::Dirt | Self::CompactedDirt => Some(ToolKind::Shovel),
            _ => None,
        }
    }

    #[inline]
    pub const fn min_harvest_tier(self) -> Option<(ToolKind, ToolTier)> {
        match self {
            Self::Stone | Self::Cobblestone | Self::CoalOre => {
                Some((ToolKind::Pickaxe, ToolTier::Wood))
            }
            Self::IronOre => Some((ToolKind::Pickaxe, ToolTier::Stone)),
            _ => None,
        }
    }

    #[inline]
    pub const fn is_opaque(self) -> bool {
        !matches!(self, Self::Air | Self::Leaves)
    }

    #[inline]
    pub const fn is_placeable_block(self) -> bool {
        !matches!(
            self,
            Self::Air
                | Self::Stick
                | Self::WoodenShovel
                | Self::WoodenPickaxe
                | Self::WoodenAxe
                | Self::Coal
                | Self::RawIron
                | Self::StoneShovel
                | Self::StonePickaxe
                | Self::StoneAxe
        )
    }

    #[inline]
    pub const fn is_flat_item(self) -> bool {
        matches!(
            self,
            Self::Stick
                | Self::WoodenShovel
                | Self::WoodenPickaxe
                | Self::WoodenAxe
                | Self::Coal
                | Self::RawIron
                | Self::StoneShovel
                | Self::StonePickaxe
                | Self::StoneAxe
        )
    }

    #[inline]
    pub const fn max_stack_size(self) -> u8 {
        if self.tool_info().is_some() {
            1
        } else {
            64
        }
    }

    #[inline]
    pub const fn max_durability(self) -> Option<u16> {
        match self.tool_info() {
            Some((_, tier)) => Some(tier.max_durability()),
            None => None,
        }
    }

    pub const fn name_only(self) -> &'static str {
        match self {
            Self::Air => "Пусто",
            Self::Grass => "Трава",
            Self::Dirt => "Земля",
            Self::Stone => "Камень",
            Self::OakLog => "Дубовое бревно",
            Self::Leaves => "Листва",
            Self::CompactedDirt => "Уплотнённая земля",
            Self::OakPlanks => "Дубовые доски",
            Self::CraftingTable => "Верстак",
            Self::Stick => "Палка",
            Self::WoodenShovel => "Деревянная лопата",
            Self::WoodenPickaxe => "Деревянная кирка",
            Self::WoodenAxe => "Деревянный топор",
            Self::Cobblestone => "Булыжник",
            Self::CoalOre => "Угольная руда",
            Self::IronOre => "Железная руда",
            Self::Coal => "Уголь",
            Self::RawIron => "Необработанное железо",
            Self::StoneShovel => "Каменная лопата",
            Self::StonePickaxe => "Каменная кирка",
            Self::StoneAxe => "Каменный топор",
        }
    }

    #[inline]
    pub const fn hardness(self) -> f32 {
        match self {
            Self::Air
            | Self::Stick
            | Self::WoodenShovel
            | Self::WoodenPickaxe
            | Self::WoodenAxe
            | Self::Coal
            | Self::RawIron
            | Self::StoneShovel
            | Self::StonePickaxe
            | Self::StoneAxe => 0.0,
            Self::Leaves => 0.2,
            Self::Dirt => 0.5,
            Self::Grass => 0.6,
            Self::CompactedDirt => 1.0,
            Self::OakPlanks => 2.0,
            Self::OakLog => 2.0,
            Self::CraftingTable => 2.5,
            Self::Stone => 1.5,
            Self::Cobblestone => 2.0,
            Self::CoalOre | Self::IronOre => 3.0,
        }
    }

    pub fn break_time_with_tool(self, tool: Option<BlockType>) -> f32 {
        let hardness = self.hardness();
        if hardness <= 0.0 {
            return 0.0;
        }

        let tool_data = tool.and_then(|t| t.tool_info());
        let is_effective = match (self.preferred_tool(), tool_data) {
            (Some(req_kind), Some((held_kind, _))) => req_kind == held_kind,
            _ => false,
        };

        let speed_mult = if is_effective {
            tool_data.unwrap().1.speed_multiplier()
        } else {
            1.0
        };

        let penalty = match self.min_harvest_tier() {
            Some((req_kind, req_tier)) => match tool_data {
                Some((held_kind, held_tier)) if held_kind == req_kind && held_tier >= req_tier => {
                    1.5
                }
                _ => 5.0,
            },
            None => 1.5,
        };

        (hardness * penalty) / speed_mult
    }

    pub fn drop_item_with_tool(self, tool: Option<BlockType>) -> Option<Self> {
        if let Some((req_kind, req_tier)) = self.min_harvest_tier() {
            let can_harvest = match tool.and_then(|t| t.tool_info()) {
                Some((held_kind, held_tier)) => held_kind == req_kind && held_tier >= req_tier,
                None => false,
            };
            if !can_harvest {
                return None;
            }
        }

        match self {
            Self::Air | Self::Leaves => None,
            Self::Grass => Some(Self::Dirt),
            Self::Stone => Some(Self::Cobblestone),
            Self::CoalOre => Some(Self::Coal),
            Self::IronOre => Some(Self::RawIron),
            other => Some(other),
        }

    }

    #[inline]
    pub fn face_texture(self, face_idx: usize) -> (u32, [f32; 4]) {
        const EPS: f32 = 0.002;
        match self {
            Self::Dirt => (1, [EPS, EPS, 1.0 - EPS, 1.0 - EPS]),
            Self::Stone => (2, [EPS, EPS, 1.0 - EPS, 1.0 - EPS]),
            Self::OakLog => {
                if face_idx <= 1 {
                    (4, [EPS, EPS, 1.0 - EPS, 1.0 - EPS])
                } else {
                    (3, [EPS, EPS, 1.0 - EPS, 1.0 - EPS])
                }
            }
            Self::Leaves => (5, [EPS, EPS, 1.0 - EPS, 1.0 - EPS]),
            Self::CompactedDirt => (7, [EPS, EPS, 1.0 - EPS, 1.0 - EPS]),
            Self::OakPlanks => (8, [EPS, EPS, 1.0 - EPS, 1.0 - EPS]),
            Self::CraftingTable => {
                let layer = match face_idx {
                    0 => 9,
                    1 => 8,
                    2 | 3 => 10,
                    _ => 11,
                };
                (layer, [EPS, EPS, 1.0 - EPS, 1.0 - EPS])
            }
            Self::Stick => (12, [0.001, 0.001, 0.999, 0.999]),
            Self::WoodenShovel => (13, [0.001, 0.001, 0.999, 0.999]),
            Self::WoodenPickaxe => (14, [0.001, 0.001, 0.999, 0.999]),
            Self::WoodenAxe => (15, [0.001, 0.001, 0.999, 0.999]),
            Self::Cobblestone => (16, [EPS, EPS, 1.0 - EPS, 1.0 - EPS]),
            Self::CoalOre => (17, [EPS, EPS, 1.0 - EPS, 1.0 - EPS]),
            Self::IronOre => (18, [EPS, EPS, 1.0 - EPS, 1.0 - EPS]),
            Self::Coal => (19, [0.001, 0.001, 0.999, 0.999]),
            Self::RawIron => (20, [0.001, 0.001, 0.999, 0.999]),
            Self::StoneShovel => (21, [0.001, 0.001, 0.999, 0.999]),
            Self::StonePickaxe => (22, [0.001, 0.001, 0.999, 0.999]),
            Self::StoneAxe => (23, [0.001, 0.001, 0.999, 0.999]),
            _ => {
                let rect = match face_idx {
                    0 => [0.25 + EPS, EPS, 0.50 - EPS, 1.0 / 3.0 - EPS],
                    1 => [0.25 + EPS, 2.0 / 3.0 + EPS, 0.50 - EPS, 1.0 - EPS],
                    2 => [0.25 + EPS, 1.0 / 3.0 + EPS, 0.50 - EPS, 2.0 / 3.0 - EPS],
                    3 => [0.75 + EPS, 1.0 / 3.0 + EPS, 1.00 - EPS, 2.0 / 3.0 - EPS],
                    4 => [0.50 + EPS, 1.0 / 3.0 + EPS, 0.75 - EPS, 2.0 / 3.0 - EPS],
                    _ => [0.00 + EPS, 1.0 / 3.0 + EPS, 0.25 - EPS, 2.0 / 3.0 - EPS],
                };
                (0, rect)
            }
        }
    }
}