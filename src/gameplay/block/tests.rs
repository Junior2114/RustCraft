//! Юнит-тесты свойств блоков, инструментов и еды.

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
    for category in CreativeCategory::ITEM_CATEGORIES {
        assert!(
            BlockType::ALL
                .iter()
                .any(|b| { b.in_creative() && b.creative_category() == Some(category) }),
            "раздел {category:?} пуст"
        );
    }
    // «Хранилище» — вкладка слотов рюкзака, а не раздел предметов.
    assert_eq!(CreativeCategory::Storage.name(), "Хранилище");
}

#[test]
fn every_food_is_edible_and_cooked_food_is_more_filling() {
    let pairs = [
        (BlockType::Beef, BlockType::CookedBeef),
        (BlockType::RawChicken, BlockType::CookedChicken),
        (BlockType::Cod, BlockType::CookedCod),
        (BlockType::Salmon, BlockType::CookedSalmon),
        (BlockType::Mutton, BlockType::CookedMutton),
        (BlockType::Porkchop, BlockType::CookedPorkchop),
        (BlockType::Potato, BlockType::BakedPotato),
    ];
    for (raw, cooked) in pairs {
        let raw_food = raw.food_info().expect("сырая еда");
        let cooked_food = cooked.food_info().expect("готовая еда");
        assert!(
            cooked_food.hunger > raw_food.hunger,
            "{cooked:?} должно быть сытнее {raw:?}"
        );
        assert_eq!(
            crate::furnace::FurnaceState::smelting_result(raw),
            Some(cooked),
            "{raw:?} должно готовиться в печи"
        );
    }
    for block in BlockType::ALL {
        if block.food_info().is_some() {
            assert!(block.in_creative(), "{block:?} нет в творческом");
            assert!(block.is_flat_item(), "{block:?} должен быть предметом");
            assert!(!block.is_placeable_block());
        }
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
    assert_eq!(BlockType::from_u8(100), Some(BlockType::Beef));
    assert_eq!(BlockType::from_u8(101), Some(BlockType::CookedBeef));
    assert_eq!(BlockType::from_u8(102), Some(BlockType::RawChicken));
    assert_eq!(BlockType::from_u8(103), Some(BlockType::CookedChicken));
    assert_eq!(BlockType::from_u8(104), Some(BlockType::Cod));
    assert_eq!(BlockType::from_u8(105), Some(BlockType::CookedCod));
    assert_eq!(BlockType::from_u8(106), Some(BlockType::Salmon));
    assert_eq!(BlockType::from_u8(107), Some(BlockType::CookedSalmon));
    assert_eq!(BlockType::from_u8(108), Some(BlockType::Mutton));
    assert_eq!(BlockType::from_u8(109), Some(BlockType::CookedMutton));
    assert_eq!(BlockType::from_u8(110), Some(BlockType::Porkchop));
    assert_eq!(BlockType::from_u8(111), Some(BlockType::CookedPorkchop));
    assert_eq!(BlockType::from_u8(112), Some(BlockType::Potato));
    assert_eq!(BlockType::from_u8(113), Some(BlockType::BakedPotato));
    assert_eq!(BlockType::from_u8(114), Some(BlockType::Carrot));
    assert_eq!(BlockType::from_u8(115), Some(BlockType::Beetroot));
    assert_eq!(BlockType::from_u8(116), Some(BlockType::Bread));
    assert_eq!(BlockType::from_u8(117), Some(BlockType::Cookie));
    assert_eq!(BlockType::from_u8(118), Some(BlockType::Lantern));
    assert_eq!(BlockType::from_u8(119), Some(BlockType::Charcoal));
    // Стаки как в Minecraft: пустое ведро — 16, полное — 1.
    assert_eq!(BlockType::EmptyBucket.max_stack_size(), 16);
    assert_eq!(BlockType::WaterBucket.max_stack_size(), 1);
    assert_eq!(BlockType::Charcoal.max_stack_size(), 64);
    // Ножницы имеют ванильную прочность 238.
    assert_eq!(BlockType::Shears.max_durability(), Some(238));
    // Очки брони железа: 2 / 6 / 5 / 2.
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

#[test]
fn bedrock_is_unbreakable_in_survival_and_available_in_creative() {
    assert!(BlockType::Bedrock
        .break_time_with_tool(Some(BlockType::DiamondPickaxe))
        .is_infinite());
    assert!(BlockType::Bedrock.break_time_with_tool(None).is_infinite());
    assert!(BlockType::Bedrock.in_creative());
    assert_eq!(BlockType::from_u8(120), Some(BlockType::Bedrock));
    assert_eq!(BlockType::Bedrock.name_only(), "Бедрок");
}

#[test]
fn held_doors_and_trapdoors_use_their_item_textures() {
    use crate::assets::TextureId;
    assert_eq!(
        BlockType::OakDoorBottom.held_item_texture(),
        Some(TextureId::OakDoorItem)
    );
    assert_eq!(
        BlockType::OakDoorTopOpen.held_item_texture(),
        Some(TextureId::OakDoorItem)
    );
    assert_eq!(
        BlockType::BirchDoorBottom.held_item_texture(),
        Some(TextureId::BirchDoorItem)
    );
    assert_eq!(
        BlockType::AcaciaDoorTop.held_item_texture(),
        Some(TextureId::AcaciaDoorItem)
    );
    // Отдельного спрайта еловой двери в textures/blocks нет.
    assert_eq!(BlockType::SpruceDoorBottom.held_item_texture(), None);
    assert_eq!(
        BlockType::OakTrapdoor.held_item_texture(),
        Some(TextureId::OakTrapdoor)
    );
    assert_eq!(
        BlockType::AcaciaTrapdoorOpen.held_item_texture(),
        Some(TextureId::AcaciaTrapdoor)
    );
    assert_eq!(BlockType::Stone.held_item_texture(), None);
}
