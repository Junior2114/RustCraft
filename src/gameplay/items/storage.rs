use super::{Inventory, ItemStack};
use crate::{block::BlockType, player::GameMode};

impl Inventory {
    /// Подбор предмета в рюкзак со стандартной прочностью
    pub fn add_item(&mut self, block: BlockType, amount: u8) -> bool {
        let dur = block.max_durability().unwrap_or(0);
        self.add_item_with_durability(block, amount, dur)
    }

    /// Подбор предмета в рюкзак с сохранением конкретной прочности (для выброшенных инструментов)
    pub fn add_item_with_durability(
        &mut self,
        block: BlockType,
        amount: u8,
        durability: u16,
    ) -> bool {
        self.add_item_returning_remainder(block, amount, durability) == 0
    }

    pub fn consume_selected(&mut self, mode: GameMode) {
        if mode == GameMode::Creative {
            return;
        }
        if let Some(stack) = &mut self.slots[self.selected] {
            if stack.count > 1 {
                stack.count -= 1;
            } else {
                self.slots[self.selected] = None;
            }
        }
    }

    /// Уменьшает прочность инструмента в активном слоте на 1 при добыче блока.
    /// Возвращает true, если инструмент сломался.
    pub fn damage_selected_tool(&mut self, mode: GameMode) -> bool {
        if mode != GameMode::Survival {
            return false;
        }
        let Some(stack) = &mut self.slots[self.selected] else {
            return false;
        };
        if stack.block.max_durability().is_none() {
            return false;
        }
        if stack.durability > 1 {
            stack.durability -= 1;
            false
        } else {
            self.slots[self.selected] = None;
            true
        }
    }

    /// Забирает 1 единицу предмета для выброса (по Q) вместе с его текущей прочностью
    pub fn drop_selected(&mut self, mode: GameMode) -> Option<(BlockType, u16)> {
        if mode == GameMode::Spectator {
            return None;
        }
        if mode == GameMode::Creative {
            let b = self.active_block(mode)?;
            return Some((b, b.max_durability().unwrap_or(0)));
        }
        let stack = self.slots[self.selected].as_mut()?;
        let block = stack.block;
        let durability = stack.durability;
        if stack.count > 1 {
            stack.count -= 1;
        } else {
            self.slots[self.selected] = None;
        }
        Some((block, durability))
    }
    /// Добавляет предметы в рюкзак и возвращает количество НЕПОМЕСТИВШИХСЯ штук (0 = влезло всё).
    pub fn add_item_returning_remainder(
        &mut self,
        block: BlockType,
        mut amount: u8,
        durability: u16,
    ) -> u8 {
        if block == BlockType::Air || amount == 0 {
            return 0;
        }
        let block = block.canonical_item();
        let max_stack = block.max_stack_size();
        let initial = amount;

        if max_stack > 1 {
            for stack in self.slots.iter_mut().flatten() {
                if stack.block == block && stack.count < max_stack {
                    let add = (max_stack - stack.count).min(amount);
                    stack.count += add;
                    amount -= add;
                    if amount == 0 {
                        self.pickup_banner_timer = 2.0;
                        self.pickups_total = self.pickups_total.wrapping_add(1);
                        return 0;
                    }
                }
            }
        }

        for slot in &mut self.slots {
            if slot.is_none() {
                let add = amount.min(max_stack);
                *slot = Some(ItemStack {
                    block,
                    count: add,
                    durability,
                });
                amount -= add;
                if amount == 0 {
                    self.pickup_banner_timer = 2.0;
                    self.pickups_total = self.pickups_total.wrapping_add(1);
                    return 0;
                }
            }
        }

        if amount < initial {
            self.pickup_banner_timer = 2.0;
            self.pickups_total = self.pickups_total.wrapping_add(1);
        }
        amount
    }
}
