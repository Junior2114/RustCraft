use crate::{block::BlockType, items::ItemStack};

struct ShapedRecipe {
    pattern: &'static [&'static str],
    keys: &'static [(char, BlockType)],
    result: (BlockType, u8),
    mirror: bool,
}

struct ShapelessRecipe {
    ingredients: &'static [BlockType],
    result: (BlockType, u8),
}

const SHAPELESS_RECIPES: &[ShapelessRecipe] = &[
    ShapelessRecipe {
        ingredients: &[BlockType::OakLog],
        result: (BlockType::OakPlanks, 4),
    },
    ShapelessRecipe {
        ingredients: &[BlockType::BirchLog],
        result: (BlockType::BirchPlanks, 4),
    },
    ShapelessRecipe {
        ingredients: &[BlockType::SpruceLog],
        result: (BlockType::SprucePlanks, 4),
    },
];

/// Доски любой породы и оба вида угля взаимозаменяемы в рецептах
/// (как теги `#planks` и `#coals` в Minecraft).
#[inline]
fn same_ingredient(a: BlockType, b: BlockType) -> bool {
    let is_planks = |b: BlockType| {
        matches!(
            b,
            BlockType::OakPlanks | BlockType::BirchPlanks | BlockType::SprucePlanks
        )
    };
    let is_coal = |b: BlockType| matches!(b, BlockType::Coal | BlockType::Charcoal);
    a == b || (is_planks(a) && is_planks(b)) || (is_coal(a) && is_coal(b))
}

const SHAPED_RECIPES: &[ShapedRecipe] = &[
    // Палки (2 доски вертикально в любом месте сетки 2x2 или 3x3)
    ShapedRecipe {
        pattern: &["P", "P"],
        keys: &[('P', BlockType::OakPlanks)],
        result: (BlockType::Stick, 4),
        mirror: false,
    },
    // Уплотнённая земля (квадрат 2x2 из земли)
    ShapedRecipe {
        pattern: &["DD", "DD"],
        keys: &[('D', BlockType::Dirt)],
        result: (BlockType::CompactedDirt, 1),
        mirror: false,
    },
    // Верстак (квадрат 2x2 из досок)
    ShapedRecipe {
        pattern: &["PP", "PP"],
        keys: &[('P', BlockType::OakPlanks)],
        result: (BlockType::CraftingTable, 1),
        mirror: false,
    },
    // Деревянная лопата
    ShapedRecipe {
        pattern: &["P", "S", "S"],
        keys: &[('P', BlockType::OakPlanks), ('S', BlockType::Stick)],
        result: (BlockType::WoodenShovel, 1),
        mirror: false,
    },
    // Деревянная кирка
    ShapedRecipe {
        pattern: &["PPP", " S ", " S "],
        keys: &[('P', BlockType::OakPlanks), ('S', BlockType::Stick)],
        result: (BlockType::WoodenPickaxe, 1),
        mirror: false,
    },
    // Деревянный топор (работает и влево, и вправо)
    ShapedRecipe {
        pattern: &["PP", "PS", " S"],
        keys: &[('P', BlockType::OakPlanks), ('S', BlockType::Stick)],
        result: (BlockType::WoodenAxe, 1),
        mirror: true,
    },
    // Каменная лопата
    ShapedRecipe {
        pattern: &["C", "S", "S"],
        keys: &[('C', BlockType::Cobblestone), ('S', BlockType::Stick)],
        result: (BlockType::StoneShovel, 1),
        mirror: false,
    },
    // Каменная кирка
    ShapedRecipe {
        pattern: &["CCC", " S ", " S "],
        keys: &[('C', BlockType::Cobblestone), ('S', BlockType::Stick)],
        result: (BlockType::StonePickaxe, 1),
        mirror: false,
    },
    // Каменный топор (работает и влево, и вправо)
    ShapedRecipe {
        pattern: &["CC", "CS", " S"],
        keys: &[('C', BlockType::Cobblestone), ('S', BlockType::Stick)],
        result: (BlockType::StoneAxe, 1),
        mirror: true,
    },
    // Ножницы: два железных слитка по диагонали.
    ShapedRecipe {
        pattern: &["I ", " I"],
        keys: &[('I', BlockType::IronIngot)],
        result: (BlockType::Shears, 1),
        mirror: true,
    },
    // Железная лопата
    ShapedRecipe {
        pattern: &["I", "S", "S"],
        keys: &[('I', BlockType::IronIngot), ('S', BlockType::Stick)],
        result: (BlockType::IronShovel, 1),
        mirror: false,
    },
    // Железная кирка
    ShapedRecipe {
        pattern: &["III", " S ", " S "],
        keys: &[('I', BlockType::IronIngot), ('S', BlockType::Stick)],
        result: (BlockType::IronPickaxe, 1),
        mirror: false,
    },
    // Железный топор (работает и влево, и вправо)
    ShapedRecipe {
        pattern: &["II", "IS", " S"],
        keys: &[('I', BlockType::IronIngot), ('S', BlockType::Stick)],
        result: (BlockType::IronAxe, 1),
        mirror: true,
    },
    // Золотая лопата
    ShapedRecipe {
        pattern: &["G", "S", "S"],
        keys: &[('G', BlockType::GoldIngot), ('S', BlockType::Stick)],
        result: (BlockType::GoldShovel, 1),
        mirror: false,
    },
    // Золотая кирка
    ShapedRecipe {
        pattern: &["GGG", " S ", " S "],
        keys: &[('G', BlockType::GoldIngot), ('S', BlockType::Stick)],
        result: (BlockType::GoldPickaxe, 1),
        mirror: false,
    },
    // Золотой топор (работает и влево, и вправо)
    ShapedRecipe {
        pattern: &["GG", "GS", " S"],
        keys: &[('G', BlockType::GoldIngot), ('S', BlockType::Stick)],
        result: (BlockType::GoldAxe, 1),
        mirror: true,
    },
    // Алмазная лопата
    ShapedRecipe {
        pattern: &["D", "S", "S"],
        keys: &[('D', BlockType::Diamond), ('S', BlockType::Stick)],
        result: (BlockType::DiamondShovel, 1),
        mirror: false,
    },
    // Алмазная кирка
    ShapedRecipe {
        pattern: &["DDD", " S ", " S "],
        keys: &[('D', BlockType::Diamond), ('S', BlockType::Stick)],
        result: (BlockType::DiamondPickaxe, 1),
        mirror: false,
    },
    // Алмазный топор (работает и влево, и вправо)
    ShapedRecipe {
        pattern: &["DD", "DS", " S"],
        keys: &[('D', BlockType::Diamond), ('S', BlockType::Stick)],
        result: (BlockType::DiamondAxe, 1),
        mirror: true,
    },
    // Печь (8 булыжников кольцом)
    ShapedRecipe {
        pattern: &["CCC", "C C", "CCC"],
        keys: &[('C', BlockType::Cobblestone)],
        result: (BlockType::Furnace, 1),
        mirror: false,
    },
    // Сундук (8 досок кольцом)
    ShapedRecipe {
        pattern: &["PPP", "P P", "PPP"],
        keys: &[('P', BlockType::OakPlanks)],
        result: (BlockType::Chest, 1),
        mirror: false,
    },
    // Факел: уголь поверх палки -> 4 факела
    ShapedRecipe {
        pattern: &["C", "S"],
        keys: &[('C', BlockType::Coal), ('S', BlockType::Stick)],
        result: (BlockType::Torch, 4),
        mirror: false,
    },
    // Лестница: 7 палок (как в ванильном Minecraft) -> 3 лестницы
    ShapedRecipe {
        pattern: &["S S", "SSS", "S S"],
        keys: &[('S', BlockType::Stick)],
        result: (BlockType::Ladder, 3),
        mirror: true,
    },
    // Золотое яблоко: яблоко в центре, 8 золотых слитков по кругу
    ShapedRecipe {
        pattern: &["GGG", "GAG", "GGG"],
        keys: &[('G', BlockType::GoldIngot), ('A', BlockType::Apple)],
        result: (BlockType::GoldenApple, 1),
        mirror: false,
    },
    // Ведро: 3 железных слитка (V-образно) -> 1 ведро
    ShapedRecipe {
        pattern: &["I I", " I "],
        keys: &[('I', BlockType::IronIngot)],
        result: (BlockType::EmptyBucket, 1),
        mirror: false,
    },
    // Железный шлем: 5 слитков (верхняя строка + по бокам)
    ShapedRecipe {
        pattern: &["III", "I I"],
        keys: &[('I', BlockType::IronIngot)],
        result: (BlockType::IronHelmet, 1),
        mirror: false,
    },
    // Железный нагрудник: 8 слитков кольцом
    ShapedRecipe {
        pattern: &["III", "I I", "III"],
        keys: &[('I', BlockType::IronIngot)],
        result: (BlockType::IronChestplate, 1),
        mirror: false,
    },
    // Железные поножи: 7 слитков
    ShapedRecipe {
        pattern: &["III", "I I", "I I"],
        keys: &[('I', BlockType::IronIngot)],
        result: (BlockType::IronLeggings, 1),
        mirror: false,
    },
    // Железные ботинки: 4 слитка (2x2)
    ShapedRecipe {
        pattern: &["I I", "I I"],
        keys: &[('I', BlockType::IronIngot)],
        result: (BlockType::IronBoots, 1),
        mirror: false,
    },
];

fn lookup_key(keys: &[(char, BlockType)], ch: char) -> Option<BlockType> {
    keys.iter().find(|&&(k, _)| k == ch).map(|&(_, b)| b)
}

fn matches_shaped(
    grid: &[Option<ItemStack>; 9],
    min_x: usize,
    min_y: usize,
    width: usize,
    height: usize,
    recipe: &ShapedRecipe,
    mirrored: bool,
) -> bool {
    let pat_h = recipe.pattern.len();
    let pat_w = recipe
        .pattern
        .first()
        .map(|r| r.chars().count())
        .unwrap_or(0);
    if pat_w != width || pat_h != height {
        return false;
    }

    for (py, row_str) in recipe.pattern.iter().enumerate() {
        for (px, ch) in row_str.chars().enumerate() {
            let gx = min_x + if mirrored { width - 1 - px } else { px };
            let gy = min_y + py;
            let cell = grid[gy * 3 + gx];

            match lookup_key(recipe.keys, ch) {
                Some(expected) => match cell {
                    Some(stack) if same_ingredient(stack.block, expected) && stack.count >= 1 => {}
                    _ => return false,
                },
                None => {
                    if cell.is_some() {
                        return false;
                    }
                }
            }
        }
    }

    true
}

fn matches_shapeless(grid: &[Option<ItemStack>; 9], recipe: &ShapelessRecipe) -> bool {
    let mut present: Vec<BlockType> = grid
        .iter()
        .filter_map(|s| s.filter(|st| st.count >= 1).map(|st| st.block))
        .collect();

    if present.len() != recipe.ingredients.len() {
        return false;
    }

    for &req in recipe.ingredients {
        if let Some(pos) = present.iter().position(|&b| same_ingredient(b, req)) {
            present.swap_remove(pos);
        } else {
            return false;
        }
    }

    true
}

/// Вычисляет результат рецепта для сетки крафта 3x3 (для инвентаря 2x2 используются индексы 0, 1, 3, 4)
pub fn find_recipe_output(grid: &[Option<ItemStack>; 9]) -> Option<ItemStack> {
    // 1. Проверяем бесформенные рецепты
    for recipe in SHAPELESS_RECIPES {
        if matches_shapeless(grid, recipe) {
            return Some(ItemStack::new(recipe.result.0, recipe.result.1));
        }
    }

    // 2. Находим минимальный прямоугольник (bounding box) выложенных предметов
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (3usize, 3usize, 0usize, 0usize);
    let mut has_any = false;

    for y in 0..3 {
        for x in 0..3 {
            if grid[y * 3 + x].is_some() {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
                has_any = true;
            }
        }
    }

    if !has_any {
        return None;
    }

    let width = max_x - min_x + 1;
    let height = max_y - min_y + 1;

    // 3. Проверяем форменные рецепты (обычный и при необходимости зеркальный)
    for recipe in SHAPED_RECIPES {
        if matches_shaped(grid, min_x, min_y, width, height, recipe, false)
            || (recipe.mirror && matches_shaped(grid, min_x, min_y, width, height, recipe, true))
        {
            return Some(ItemStack::new(recipe.result.0, recipe.result.1));
        }
    }

    None
}

/// Списывает по 1 ингредиенту из каждой занятой ячейки сетки после крафта
pub fn consume_recipe_ingredients(grid: &mut [Option<ItemStack>; 9]) {
    for slot in grid.iter_mut() {
        if let Some(stack) = slot {
            if stack.count > 1 {
                stack.count -= 1;
            } else {
                *slot = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(items: &[(usize, BlockType)]) -> [Option<ItemStack>; 9] {
        let mut grid = [None; 9];
        for &(index, block) in items {
            grid[index] = Some(ItemStack::new(block, 1));
        }
        grid
    }

    #[test]
    fn crafts_iron_pickaxe() {
        let result = find_recipe_output(&grid(&[
            (0, BlockType::IronIngot),
            (1, BlockType::IronIngot),
            (2, BlockType::IronIngot),
            (4, BlockType::Stick),
            (7, BlockType::Stick),
        ]));
        assert_eq!(
            result.map(|stack| stack.block),
            Some(BlockType::IronPickaxe)
        );
    }

    #[test]
    fn crafts_iron_shovel() {
        let result = find_recipe_output(&grid(&[
            (0, BlockType::IronIngot),
            (3, BlockType::Stick),
            (6, BlockType::Stick),
        ]));
        assert_eq!(result.map(|stack| stack.block), Some(BlockType::IronShovel));
    }

    #[test]
    fn crafts_iron_axe_in_both_orientations() {
        let left = find_recipe_output(&grid(&[
            (0, BlockType::IronIngot),
            (1, BlockType::IronIngot),
            (3, BlockType::IronIngot),
            (4, BlockType::Stick),
            (7, BlockType::Stick),
        ]));
        assert_eq!(left.map(|stack| stack.block), Some(BlockType::IronAxe));

        let right = find_recipe_output(&grid(&[
            (0, BlockType::IronIngot),
            (1, BlockType::IronIngot),
            (4, BlockType::IronIngot),
            (3, BlockType::Stick),
            (6, BlockType::Stick),
        ]));
        assert_eq!(right.map(|stack| stack.block), Some(BlockType::IronAxe));
    }

    #[test]
    fn crafts_gold_and_diamond_tools() {
        let gold_pickaxe = find_recipe_output(&grid(&[
            (0, BlockType::GoldIngot),
            (1, BlockType::GoldIngot),
            (2, BlockType::GoldIngot),
            (4, BlockType::Stick),
            (7, BlockType::Stick),
        ]));
        assert_eq!(
            gold_pickaxe.map(|stack| stack.block),
            Some(BlockType::GoldPickaxe)
        );

        let diamond_axe = find_recipe_output(&grid(&[
            (0, BlockType::Diamond),
            (1, BlockType::Diamond),
            (4, BlockType::Diamond),
            (3, BlockType::Stick),
            (6, BlockType::Stick),
        ]));
        assert_eq!(
            diamond_axe.map(|stack| stack.block),
            Some(BlockType::DiamondAxe)
        );

        let diamond_shovel = find_recipe_output(&grid(&[
            (0, BlockType::Diamond),
            (3, BlockType::Stick),
            (6, BlockType::Stick),
        ]));
        assert_eq!(
            diamond_shovel.map(|stack| stack.block),
            Some(BlockType::DiamondShovel)
        );
    }

    #[test]
    fn crafts_chest_from_planks() {
        let result = find_recipe_output(&grid(&[
            (0, BlockType::OakPlanks),
            (1, BlockType::OakPlanks),
            (2, BlockType::OakPlanks),
            (3, BlockType::OakPlanks),
            (5, BlockType::OakPlanks),
            (6, BlockType::OakPlanks),
            (7, BlockType::OakPlanks),
            (8, BlockType::OakPlanks),
        ]));
        assert_eq!(result.map(|stack| stack.block), Some(BlockType::Chest));
    }

    #[test]
    fn crafts_torch_from_coal_and_stick() {
        for coal_idx in [0usize, 4, 1] {
            let stick_idx = coal_idx + 3;
            let result = find_recipe_output(&grid(&[
                (coal_idx, BlockType::Coal),
                (stick_idx, BlockType::Stick),
            ]));
            assert_eq!(
                result.map(|s| (s.block, s.count)),
                Some((BlockType::Torch, 4)),
                "уголь на {coal_idx}"
            );
        }
    }

    #[test]
    fn crafts_torch_from_charcoal_and_stick() {
        // Тег `#coals`: древесный уголь заменяет каменный, как в Minecraft.
        let result = find_recipe_output(&grid(&[(4, BlockType::Charcoal), (7, BlockType::Stick)]));
        assert_eq!(
            result.map(|s| (s.block, s.count)),
            Some((BlockType::Torch, 4))
        );
    }

    #[test]
    fn crafts_golden_apple_from_apple_and_gold() {
        let mut grid = [None; 9];
        for (idx, slot) in grid.iter_mut().enumerate() {
            let block = if idx == 4 {
                BlockType::Apple
            } else {
                BlockType::GoldIngot
            };
            *slot = Some(ItemStack::new(block, 1));
        }
        let result = find_recipe_output(&grid);
        assert_eq!(
            result.map(|s| (s.block, s.count)),
            Some((BlockType::GoldenApple, 1))
        );
    }

    #[test]
    fn birch_log_makes_planks_and_planks_are_interchangeable() {
        // Берёзовое бревно -> 4 берёзовых доски.
        let log = grid(&[(0, BlockType::BirchLog)]);
        assert_eq!(
            find_recipe_output(&log).map(|s| (s.block, s.count)),
            Some((BlockType::BirchPlanks, 4))
        );

        // Палки собираются из берёзовых досок так же, как из дубовых.
        let sticks = grid(&[(0, BlockType::BirchPlanks), (3, BlockType::BirchPlanks)]);
        assert_eq!(
            find_recipe_output(&sticks).map(|s| (s.block, s.count)),
            Some((BlockType::Stick, 4))
        );

        // Доски разных пород можно смешивать (как тег #planks в Minecraft).
        let mixed = grid(&[(0, BlockType::OakPlanks), (3, BlockType::BirchPlanks)]);
        assert_eq!(
            find_recipe_output(&mixed).map(|s| (s.block, s.count)),
            Some((BlockType::Stick, 4))
        );
    }

    #[test]
    fn every_creative_block_has_valid_id() {
        for block in BlockType::ALL {
            assert_eq!(BlockType::from_u8(block as u8), Some(block));
        }
    }

    /// Ведро и железная броня: сверяем геометрию каждой раскладки, иначе
    /// рецепт собирается «не той формой» и игрок не может его повторить.
    #[test]
    fn crafts_bucket_and_every_iron_armor_piece() {
        let craft = |positions: &[usize]| {
            let items: Vec<(usize, BlockType)> = positions
                .iter()
                .map(|&index| (index, BlockType::IronIngot))
                .collect();
            find_recipe_output(&grid(&items)).map(|stack| (stack.block, stack.count))
        };

        assert_eq!(
            craft(&[0, 2, 4]),
            Some((BlockType::EmptyBucket, 1)),
            "ведро: «I I» / « I »"
        );
        assert_eq!(
            craft(&[0, 1, 2, 3, 5]),
            Some((BlockType::IronHelmet, 1)),
            "шлем: «III» / «I I»"
        );
        assert_eq!(
            craft(&[0, 1, 2, 3, 5, 6, 7, 8]),
            Some((BlockType::IronChestplate, 1)),
            "нагрудник: «III» / «I I» / «III»"
        );
        assert_eq!(
            craft(&[0, 1, 2, 3, 5, 6, 8]),
            Some((BlockType::IronLeggings, 1)),
            "поножи: «III» / «I I» / «I I»"
        );
        assert_eq!(
            craft(&[0, 2, 3, 5]),
            Some((BlockType::IronBoots, 1)),
            "ботинки: «I I» / «I I»"
        );
    }
}

#[cfg(test)]
mod ladder_tests {
    use super::*;

    #[test]
    fn crafts_ladder_from_seven_sticks() {
        // Сетка 3x3: "S S", "SSS", "S S".
        let mut grid = [None; 9];
        for idx in [0, 2, 3, 4, 5, 6, 8] {
            grid[idx] = Some(ItemStack::new(BlockType::Stick, 1));
        }
        let result = find_recipe_output(&grid);
        assert_eq!(
            result.map(|s| (s.block, s.count)),
            Some((BlockType::Ladder, 3))
        );
    }
}
