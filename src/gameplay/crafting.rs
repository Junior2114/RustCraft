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
];

const SHAPED_RECIPES: &[ShapedRecipe] = &[
    // Палки (2 доски вертикально в любом месте сетки 2x2 или 3x3)
    ShapedRecipe {
        pattern: &[
            "P",
            "P",
        ],
        keys: &[('P', BlockType::OakPlanks)],
        result: (BlockType::Stick, 4),
        mirror: false,
    },
    // Уплотнённая земля (квадрат 2x2 из земли)
    ShapedRecipe {
        pattern: &[
            "DD",
            "DD",
        ],
        keys: &[('D', BlockType::Dirt)],
        result: (BlockType::CompactedDirt, 1),
        mirror: false,
    },
    // Верстак (квадрат 2x2 из досок)
    ShapedRecipe {
        pattern: &[
            "PP",
            "PP",
        ],
        keys: &[('P', BlockType::OakPlanks)],
        result: (BlockType::CraftingTable, 1),
        mirror: false,
    },
    // Деревянная лопата
    ShapedRecipe {
        pattern: &[
            "P",
            "S",
            "S",
        ],
        keys: &[('P', BlockType::OakPlanks), ('S', BlockType::Stick)],
        result: (BlockType::WoodenShovel, 1),
        mirror: false,
    },
    // Деревянная кирка
    ShapedRecipe {
        pattern: &[
            "PPP",
            " S ",
            " S ",
        ],
        keys: &[('P', BlockType::OakPlanks), ('S', BlockType::Stick)],
        result: (BlockType::WoodenPickaxe, 1),
        mirror: false,
    },
    // Деревянный топор (работает и влево, и вправо)
    ShapedRecipe {
        pattern: &[
            "PP",
            "PS",
            " S",
        ],
        keys: &[('P', BlockType::OakPlanks), ('S', BlockType::Stick)],
        result: (BlockType::WoodenAxe, 1),
        mirror: true,
    },
    // Каменная лопата
    ShapedRecipe {
        pattern: &[
            "C",
            "S",
            "S",
        ],
        keys: &[('C', BlockType::Cobblestone), ('S', BlockType::Stick)],
        result: (BlockType::StoneShovel, 1),
        mirror: false,
    },
    // Каменная кирка
    ShapedRecipe {
        pattern: &[
            "CCC",
            " S ",
            " S ",
        ],
        keys: &[('C', BlockType::Cobblestone), ('S', BlockType::Stick)],
        result: (BlockType::StonePickaxe, 1),
        mirror: false,
    },
    // Каменный топор (работает и влево, и вправо)
    ShapedRecipe {
        pattern: &[
            "CC",
            "CS",
            " S",
        ],
        keys: &[('C', BlockType::Cobblestone), ('S', BlockType::Stick)],
        result: (BlockType::StoneAxe, 1),
        mirror: true,
    },
    // Железная лопата
    ShapedRecipe {
        pattern: &[
            "I",
            "S",
            "S",
        ],
        keys: &[('I', BlockType::IronIngot), ('S', BlockType::Stick)],
        result: (BlockType::IronShovel, 1),
        mirror: false,
    },
    // Железная кирка
    ShapedRecipe {
        pattern: &[
            "III",
            " S ",
            " S ",
        ],
        keys: &[('I', BlockType::IronIngot), ('S', BlockType::Stick)],
        result: (BlockType::IronPickaxe, 1),
        mirror: false,
    },
    // Железный топор (работает и влево, и вправо)
    ShapedRecipe {
        pattern: &[
            "II",
            "IS",
            " S",
        ],
        keys: &[('I', BlockType::IronIngot), ('S', BlockType::Stick)],
        result: (BlockType::IronAxe, 1),
        mirror: true,
    },
    // Печь (8 булыжников кольцом)
    ShapedRecipe {
        pattern: &[
            "CCC",
            "C C",
            "CCC",
        ],
        keys: &[('C', BlockType::Cobblestone)],
        result: (BlockType::Furnace, 1),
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
    let pat_w = recipe.pattern.first().map(|r| r.chars().count()).unwrap_or(0);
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
                    Some(stack) if stack.block == expected && stack.count >= 1 => {}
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
        if let Some(pos) = present.iter().position(|&b| b == req) {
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
        assert_eq!(result.map(|stack| stack.block), Some(BlockType::IronPickaxe));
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
    fn every_creative_block_has_valid_id() {
        for block in BlockType::ALL {
            assert_eq!(BlockType::from_u8(block as u8), Some(block));
        }
    }
}