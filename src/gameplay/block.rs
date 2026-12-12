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
    GrassAtlas,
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
}

impl BlockType {
    pub const ALL: [BlockType; 22] = [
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
        Self::Furnace,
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
            _ => None,
        }
    }

    pub const fn def(self) -> &'static BlockDef {
        match self {
            Self::Air => &BlockDef {
                name: "Воздух",
                hardness: 0.0,
                preferred_tool: None,
                min_tier: None,
                tool_info: None,
                visual: BlockVisual::Empty,
                is_opaque: false,
                in_creative: false,
                drop: None,
            },
            Self::Grass => &BlockDef {
                name: "Блок травы",
                hardness: 0.6,
                preferred_tool: Some(ToolKind::Shovel),
                min_tier: None,
                tool_info: None,
                visual: BlockVisual::GrassAtlas,
                is_opaque: true,
                in_creative: true,
                drop: Some(Self::Dirt),
            },
            Self::Dirt => &BlockDef {
                name: "Земля",
                hardness: 0.5,
                preferred_tool: Some(ToolKind::Shovel),
                min_tier: None,
                tool_info: None,
                visual: BlockVisual::CubeAll(TextureId::Dirt),
                is_opaque: true,
                in_creative: true,
                drop: Some(Self::Dirt),
            },
            Self::Stone => &BlockDef {
                name: "Камень",
                hardness: 1.5,
                preferred_tool: Some(ToolKind::Pickaxe),
                min_tier: Some(ToolTier::Wood),
                tool_info: None,
                visual: BlockVisual::CubeAll(TextureId::Stone),
                is_opaque: true,
                in_creative: true,
                drop: Some(Self::Cobblestone),
            },
            Self::OakLog => &BlockDef {
                name: "Дубовое бревно",
                hardness: 2.0,
                preferred_tool: Some(ToolKind::Axe),
                min_tier: None,
                tool_info: None,
                visual: BlockVisual::CubeTopBottom {
                    top: TextureId::OakLogTop,
                    bottom: TextureId::OakLogTop,
                    side: TextureId::OakLogSide,
                },
                is_opaque: true,
                in_creative: true,
                drop: Some(Self::OakLog),
            },
            Self::Leaves => &BlockDef {
                name: "Дубовые листья",
                hardness: 0.2,
                preferred_tool: None,
                min_tier: None,
                tool_info: None,
                visual: BlockVisual::CubeAll(TextureId::Leaves),
                is_opaque: false,
                in_creative: true,
                drop: None,
            },
            Self::CompactedDirt => &BlockDef {
                name: "Утрамбованная земля",
                hardness: 0.8,
                preferred_tool: Some(ToolKind::Shovel),
                min_tier: None,
                tool_info: None,
                visual: BlockVisual::CubeAll(TextureId::CompactedDirt),
                is_opaque: true,
                in_creative: true,
                drop: Some(Self::CompactedDirt),
            },
            Self::OakPlanks => &BlockDef {
                name: "Дубовые доски",
                hardness: 2.0,
                preferred_tool: Some(ToolKind::Axe),
                min_tier: None,
                tool_info: None,
                visual: BlockVisual::CubeAll(TextureId::OakPlanks),
                is_opaque: true,
                in_creative: true,
                drop: Some(Self::OakPlanks),
            },
            Self::CraftingTable => &BlockDef {
                name: "Верстак",
                hardness: 2.5,
                preferred_tool: Some(ToolKind::Axe),
                min_tier: None,
                tool_info: None,
                visual: BlockVisual::CubeDirectional {
                    top: TextureId::CraftingTableTop,
                    bottom: TextureId::OakPlanks,
                    front: TextureId::CraftingTableFront,
                    side: TextureId::CraftingTableSide,
                    front_face: 2,
                },
                is_opaque: true,
                in_creative: true,
                drop: Some(Self::CraftingTable),
            },
            Self::Stick => &BlockDef {
                name: "Палка",
                hardness: 0.0,
                preferred_tool: None,
                min_tier: None,
                tool_info: None,
                visual: BlockVisual::FlatItem(TextureId::Stick),
                is_opaque: false,
                in_creative: true,
                drop: Some(Self::Stick),
            },
            Self::WoodenShovel => &BlockDef {
                name: "Деревянная лопата",
                hardness: 0.0,
                preferred_tool: None,
                min_tier: None,
                tool_info: Some((ToolKind::Shovel, ToolTier::Wood)),
                visual: BlockVisual::FlatItem(TextureId::WoodenShovel),
                is_opaque: false,
                in_creative: true,
                drop: Some(Self::WoodenShovel),
            },
            Self::WoodenPickaxe => &BlockDef {
                name: "Деревянная кирка",
                hardness: 0.0,
                preferred_tool: None,
                min_tier: None,
                tool_info: Some((ToolKind::Pickaxe, ToolTier::Wood)),
                visual: BlockVisual::FlatItem(TextureId::WoodenPickaxe),
                is_opaque: false,
                in_creative: true,
                drop: Some(Self::WoodenPickaxe),
            },
            Self::WoodenAxe => &BlockDef {
                name: "Деревянный топор",
                hardness: 0.0,
                preferred_tool: None,
                min_tier: None,
                tool_info: Some((ToolKind::Axe, ToolTier::Wood)),
                visual: BlockVisual::FlatItem(TextureId::WoodenAxe),
                is_opaque: false,
                in_creative: true,
                drop: Some(Self::WoodenAxe),
            },
            Self::Cobblestone => &BlockDef {
                name: "Булыжник",
                hardness: 2.0,
                preferred_tool: Some(ToolKind::Pickaxe),
                min_tier: Some(ToolTier::Wood),
                tool_info: None,
                visual: BlockVisual::CubeAll(TextureId::Cobblestone),
                is_opaque: true,
                in_creative: true,
                drop: Some(Self::Cobblestone),
            },
            Self::CoalOre => &BlockDef {
                name: "Угольная руда",
                hardness: 3.0,
                preferred_tool: Some(ToolKind::Pickaxe),
                min_tier: Some(ToolTier::Wood),
                tool_info: None,
                visual: BlockVisual::CubeAll(TextureId::CoalOre),
                is_opaque: true,
                in_creative: true,
                drop: Some(Self::Coal),
            },
            Self::IronOre => &BlockDef {
                name: "Железная руда",
                hardness: 3.0,
                preferred_tool: Some(ToolKind::Pickaxe),
                min_tier: Some(ToolTier::Stone),
                tool_info: None,
                visual: BlockVisual::CubeAll(TextureId::IronOre),
                is_opaque: true,
                in_creative: true,
                drop: Some(Self::RawIron),
            },
            Self::Coal => &BlockDef {
                name: "Уголь",
                hardness: 0.0,
                preferred_tool: None,
                min_tier: None,
                tool_info: None,
                visual: BlockVisual::FlatItem(TextureId::Coal),
                is_opaque: false,
                in_creative: true,
                drop: Some(Self::Coal),
            },
            Self::RawIron => &BlockDef {
                name: "Необработанное железо",
                hardness: 0.0,
                preferred_tool: None,
                min_tier: None,
                tool_info: None,
                visual: BlockVisual::FlatItem(TextureId::RawIron),
                is_opaque: false,
                in_creative: true,
                drop: Some(Self::RawIron),
            },
            Self::StoneShovel => &BlockDef {
                name: "Каменная лопата",
                hardness: 0.0,
                preferred_tool: None,
                min_tier: None,
                tool_info: Some((ToolKind::Shovel, ToolTier::Stone)),
                visual: BlockVisual::FlatItem(TextureId::StoneShovel),
                is_opaque: false,
                in_creative: true,
                drop: Some(Self::StoneShovel),
            },
            Self::StonePickaxe => &BlockDef {
                name: "Каменная кирка",
                hardness: 0.0,
                preferred_tool: None,
                min_tier: None,
                tool_info: Some((ToolKind::Pickaxe, ToolTier::Stone)),
                visual: BlockVisual::FlatItem(TextureId::StonePickaxe),
                is_opaque: false,
                in_creative: true,
                drop: Some(Self::StonePickaxe),
            },
            Self::StoneAxe => &BlockDef {
                name: "Каменный топор",
                hardness: 0.0,
                preferred_tool: None,
                min_tier: None,
                tool_info: Some((ToolKind::Axe, ToolTier::Stone)),
                visual: BlockVisual::FlatItem(TextureId::StoneAxe),
                is_opaque: false,
                in_creative: true,
                drop: Some(Self::StoneAxe),
            },
            Self::IronIngot => &BlockDef {
                name: "Железный слиток",
                hardness: 0.0,
                preferred_tool: None,
                min_tier: None,
                tool_info: None,
                visual: BlockVisual::FlatItem(TextureId::IronIngot),
                is_opaque: false,
                in_creative: true,
                drop: Some(Self::IronIngot),
            },
            Self::Furnace => &BlockDef {
                name: "Печь",
                hardness: 3.5,
                preferred_tool: Some(ToolKind::Pickaxe),
                min_tier: Some(ToolTier::Wood),
                tool_info: None,
                visual: BlockVisual::CubeDirectional {
                    top: TextureId::FurnaceTop,
                    bottom: TextureId::FurnaceTop,
                    front: TextureId::FurnaceFront,
                    side: TextureId::FurnaceSide,
                    front_face: 2,
                },
                is_opaque: true,
                in_creative: true,
                drop: Some(Self::Furnace),
            },
            Self::FurnaceNorth => &BlockDef {
                name: "Печь",
                hardness: 3.5,
                preferred_tool: Some(ToolKind::Pickaxe),
                min_tier: Some(ToolTier::Wood),
                tool_info: None,
                visual: BlockVisual::CubeDirectional {
                    top: TextureId::FurnaceTop,
                    bottom: TextureId::FurnaceTop,
                    front: TextureId::FurnaceFront,
                    side: TextureId::FurnaceSide,
                    front_face: 3,
                },
                is_opaque: true,
                in_creative: false,
                drop: Some(Self::Furnace),
            },
            Self::FurnaceEast => &BlockDef {
                name: "Печь",
                hardness: 3.5,
                preferred_tool: Some(ToolKind::Pickaxe),
                min_tier: Some(ToolTier::Wood),
                tool_info: None,
                visual: BlockVisual::CubeDirectional {
                    top: TextureId::FurnaceTop,
                    bottom: TextureId::FurnaceTop,
                    front: TextureId::FurnaceFront,
                    side: TextureId::FurnaceSide,
                    front_face: 4,
                },
                is_opaque: true,
                in_creative: false,
                drop: Some(Self::Furnace),
            },
            Self::FurnaceWest => &BlockDef {
                name: "Печь",
                hardness: 3.5,
                preferred_tool: Some(ToolKind::Pickaxe),
                min_tier: Some(ToolTier::Wood),
                tool_info: None,
                visual: BlockVisual::CubeDirectional {
                    top: TextureId::FurnaceTop,
                    bottom: TextureId::FurnaceTop,
                    front: TextureId::FurnaceFront,
                    side: TextureId::FurnaceSide,
                    front_face: 5,
                },
                is_opaque: true,
                in_creative: false,
                drop: Some(Self::Furnace),
            },
            Self::FurnaceLit => &BlockDef {
                name: "Печь",
                hardness: 3.5,
                preferred_tool: Some(ToolKind::Pickaxe),
                min_tier: Some(ToolTier::Wood),
                tool_info: None,
                visual: BlockVisual::CubeDirectional {
                    top: TextureId::FurnaceTop,
                    bottom: TextureId::FurnaceTop,
                    front: TextureId::FurnaceFrontOn,
                    side: TextureId::FurnaceSide,
                    front_face: 2,
                },
                is_opaque: true,
                in_creative: false,
                drop: Some(Self::Furnace),
            },
            Self::FurnaceLitNorth => &BlockDef {
                name: "Печь",
                hardness: 3.5,
                preferred_tool: Some(ToolKind::Pickaxe),
                min_tier: Some(ToolTier::Wood),
                tool_info: None,
                visual: BlockVisual::CubeDirectional {
                    top: TextureId::FurnaceTop,
                    bottom: TextureId::FurnaceTop,
                    front: TextureId::FurnaceFrontOn,
                    side: TextureId::FurnaceSide,
                    front_face: 3,
                },
                is_opaque: true,
                in_creative: false,
                drop: Some(Self::Furnace),
            },
            Self::FurnaceLitEast => &BlockDef {
                name: "Печь",
                hardness: 3.5,
                preferred_tool: Some(ToolKind::Pickaxe),
                min_tier: Some(ToolTier::Wood),
                tool_info: None,
                visual: BlockVisual::CubeDirectional {
                    top: TextureId::FurnaceTop,
                    bottom: TextureId::FurnaceTop,
                    front: TextureId::FurnaceFrontOn,
                    side: TextureId::FurnaceSide,
                    front_face: 4,
                },
                is_opaque: true,
                in_creative: false,
                drop: Some(Self::Furnace),
            },
            Self::FurnaceLitWest => &BlockDef {
                name: "Печь",
                hardness: 3.5,
                preferred_tool: Some(ToolKind::Pickaxe),
                min_tier: Some(ToolTier::Wood),
                tool_info: None,
                visual: BlockVisual::CubeDirectional {
                    top: TextureId::FurnaceTop,
                    bottom: TextureId::FurnaceTop,
                    front: TextureId::FurnaceFrontOn,
                    side: TextureId::FurnaceSide,
                    front_face: 5,
                },
                is_opaque: true,
                in_creative: false,
                drop: Some(Self::Furnace),
            },
        }
    }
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
    pub const fn is_furnace_lit(self) -> bool {
        matches!(
            self,
            Self::FurnaceLit
                | Self::FurnaceLitNorth
                | Self::FurnaceLitEast
                | Self::FurnaceLitWest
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

    #[inline]
    pub const fn is_flat_item(self) -> bool {
        matches!(self.def().visual, BlockVisual::FlatItem(_))
    }

    #[inline]
    pub const fn is_placeable_block(self) -> bool {
        !matches!(
            self.def().visual,
            BlockVisual::Empty | BlockVisual::FlatItem(_)
        )
    }

    #[inline]
    pub const fn max_stack_size(self) -> u8 {
        if self.is_tool() {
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
        match self.def().visual {
            BlockVisual::Empty | BlockVisual::GrassAtlas => TextureId::Grass,
            BlockVisual::CubeAll(tex) => tex,
            BlockVisual::CubeTopBottom { side, .. } => side,
            BlockVisual::CubeDirectional { top, .. } => top,
            BlockVisual::FlatItem(tex) => tex,
        }
    }

    pub fn break_time_with_tool(self, held: Option<BlockType>) -> f32 {
        let base_hardness = self.hardness();
        if base_hardness <= 0.0 {
            return 0.05;
        }

        let def = self.def();
        let tool = held.and_then(|b| b.tool_info());

        let is_effective = match (def.preferred_tool, tool) {
            (Some(req_kind), Some((held_kind, _))) => req_kind == held_kind,
            _ => false,
        };

        let speed = if is_effective {
            tool.unwrap().1.speed_multiplier()
        } else {
            1.0
        };

        let can_harvest = match def.min_tier {
            None => true,
            Some(min_t) => match (def.preferred_tool, tool) {
                (Some(req_kind), Some((held_kind, held_tier))) => {
                    req_kind == held_kind && (held_tier as u8) >= (min_t as u8)
                }
                _ => false,
            },
        };

        let penalty = if can_harvest { 1.5 } else { 5.0 };
        (base_hardness * penalty) / speed
    }

    pub fn drop_item_with_tool(self, held: Option<BlockType>) -> Option<BlockType> {
        let def = self.def();
        let can_harvest = match def.min_tier {
            None => true,
            Some(min_t) => match (def.preferred_tool, held.and_then(|b| b.tool_info())) {
                (Some(req_kind), Some((held_kind, held_tier))) => {
                    req_kind == held_kind && (held_tier as u8) >= (min_t as u8)
                }
                _ => false,
            },
        };

        if !can_harvest {
            return None;
        }

        def.drop
    }

    #[inline]
    pub const fn face_texture(self, face_idx: usize) -> (u32, [f32; 4]) {
        const EPS: f32 = 0.002;
        match self.def().visual {
            BlockVisual::Empty => (0, [0.0, 0.0, 1.0, 1.0]),
            BlockVisual::GrassAtlas => {
                let u0 = 0.25 + EPS;
                let u1 = 0.50 - EPS;
                match face_idx {
                    0 => (TextureId::Grass.layer(), [u0, 0.0 + EPS, u1, 1.0 / 3.0 - EPS]),
                    1 => (TextureId::Grass.layer(), [u0, 2.0 / 3.0 + EPS, u1, 1.0 - EPS]),
                    _ => (TextureId::Grass.layer(), [u0, 1.0 / 3.0 + EPS, u1, 2.0 / 3.0 - EPS]),
                }
            }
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
        }
    }
}