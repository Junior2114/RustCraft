use crate::{
    block::BlockType,
    items::{Inventory, ItemStack},
};

/// Время переплавки одного предмета в Minecraft (10 секунд)
pub const SMELT_DURATION: f32 = 10.0;

#[derive(Clone, Debug, Default)]
pub struct FurnaceState {
    pub input: Option<ItemStack>,  // 0: сырьё (сверху)
    pub fuel: Option<ItemStack>,   // 1: топливо (снизу)
    pub output: Option<ItemStack>, // 2: результат (справа)
    pub burn_time: f32,            // оставшееся время горения текущего топлива (сек)
    pub max_burn_time: f32,        // длительность сгоревшего топлива (для анимации огня)
    pub cook_time: f32,            // прогресс плавки текущего предмета (0 .. 10 сек)
}

impl FurnaceState {
    pub fn is_burning(&self) -> bool {
        self.burn_time > 0.0
    }

    /// Длительность горения 1 единицы топлива в секундах (как в Minecraft)
    pub fn fuel_duration(block: BlockType) -> Option<f32> {
        match block {
            BlockType::Coal => Some(80.0),          // 8 предметов
            BlockType::OakPlanks => Some(15.0),     // 1.5 предмета
            BlockType::OakLog => Some(15.0),        // 1.5 предмета
            BlockType::BirchPlanks => Some(15.0),   // 1.5 предмета
            BlockType::BirchLog => Some(15.0),      // 1.5 предмета
            BlockType::SprucePlanks => Some(15.0),  // 1.5 предмета
            BlockType::SpruceLog => Some(15.0),     // 1.5 предмета
            BlockType::CraftingTable => Some(15.0), // 1.5 предмета
            BlockType::Stick => Some(5.0),          // 0.5 предмета
            BlockType::WoodenPickaxe | BlockType::WoodenAxe | BlockType::WoodenShovel => Some(10.0), // 1 предмет
            _ => None,
        }
    }

    /// Рецепт переплавки (сырьё -> готовый предмет)
    pub fn smelting_result(block: BlockType) -> Option<BlockType> {
        match block {
            BlockType::RawIron | BlockType::IronOre => Some(BlockType::IronIngot),
            BlockType::RawGold | BlockType::GoldOre => Some(BlockType::GoldIngot),
            BlockType::Cobblestone => Some(BlockType::Stone),
            BlockType::OakLog => Some(BlockType::Coal), // древесный уголь
            BlockType::BirchLog => Some(BlockType::Coal), // древесный уголь
            BlockType::SpruceLog => Some(BlockType::Coal), // древесный уголь
            _ => None,
        }
    }

    pub fn can_smelt(&self) -> bool {
        let Some(inp) = self.input else {
            return false;
        };
        let Some(res_block) = Self::smelting_result(inp.block) else {
            return false;
        };
        match self.output {
            None => true,
            Some(out) => out.block == res_block && out.count < res_block.max_stack_size(),
        }
    }

    /// Обновляет тик печи. Возвращает true, если изменилось состояние горения (вкл/выкл).
    pub fn tick(&mut self, dt: f32) -> bool {
        let was_burning = self.is_burning();

        if self.burn_time > 0.0 {
            self.burn_time = (self.burn_time - dt).max(0.0);
        }

        if self.can_smelt() {
            if self.burn_time <= 0.0 {
                if let Some(fuel_stack) = &mut self.fuel {
                    if let Some(dur) = Self::fuel_duration(fuel_stack.block) {
                        self.burn_time = dur;
                        self.max_burn_time = dur;
                        if fuel_stack.count > 1 {
                            fuel_stack.count -= 1;
                        } else {
                            self.fuel = None;
                        }
                    }
                }
            }

            if self.burn_time > 0.0 {
                self.cook_time += dt;
                if self.cook_time >= SMELT_DURATION {
                    self.cook_time = 0.0;
                    self.smelt_one();
                }
            } else {
                self.cook_time = (self.cook_time - dt * 2.0).max(0.0);
            }
        } else {
            self.cook_time = 0.0;
        }

        was_burning != self.is_burning()
    }

    fn smelt_one(&mut self) {
        let Some(inp) = &mut self.input else {
            return;
        };
        let Some(res_block) = Self::smelting_result(inp.block) else {
            return;
        };

        if inp.count > 1 {
            inp.count -= 1;
        } else {
            self.input = None;
        }

        match &mut self.output {
            Some(out) if out.block == res_block => out.count += 1,
            None => self.output = Some(ItemStack::new(res_block, 1)),
            _ => {}
        }
    }

    /// Клик по слоту печи: slot_idx 0 = сырьё, 1 = топливо, 2 = результат
    pub fn handle_slot_click(
        &mut self,
        slot_idx: usize,
        right_click: bool,
        shift: bool,
        inv: &mut Inventory,
    ) {
        if shift {
            let slot = match slot_idx {
                0 => &mut self.input,
                1 => &mut self.fuel,
                2 => &mut self.output,
                _ => return,
            };
            if let Some(st) = *slot {
                if inv.add_item_with_durability(st.block, st.count, st.durability) {
                    *slot = None;
                }
            }
            return;
        }

        if slot_idx == 2 {
            // Из слота результата можно только забирать на курсор
            let Some(out) = self.output else {
                return;
            };
            match inv.cursor_item {
                None => {
                    inv.cursor_item = Some(out);
                    self.output = None;
                }
                Some(ref mut cur)
                    if cur.block == out.block && cur.count < cur.block.max_stack_size() =>
                {
                    let add = (cur.block.max_stack_size() - cur.count).min(out.count);
                    cur.count += add;
                    if out.count > add {
                        self.output = Some(ItemStack::new(out.block, out.count - add));
                    } else {
                        self.output = None;
                    }
                }
                _ => {}
            }
            return;
        }

        let target = if slot_idx == 0 {
            &mut self.input
        } else {
            &mut self.fuel
        };

        // В слот топлива разрешаем класть только топливо (как в Minecraft)
        if slot_idx == 1 {
            if let Some(cur) = inv.cursor_item {
                if Self::fuel_duration(cur.block).is_none() {
                    return;
                }
            }
        }

        if right_click {
            crate::items::apply_right_click_pub(&mut inv.cursor_item, target);
        } else {
            crate::items::apply_left_click_pub(&mut inv.cursor_item, target);
        }
    }
}
