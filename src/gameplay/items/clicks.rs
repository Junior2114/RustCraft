use super::{Inventory, ItemStack};

pub(crate) fn apply_left_click(cursor: &mut Option<ItemStack>, slot: &mut Option<ItemStack>) {
    match (*cursor, *slot) {
        (None, Some(slot_stack)) => {
            *cursor = Some(slot_stack);
            *slot = None;
        }
        (Some(cursor_stack), None) => {
            *slot = Some(cursor_stack);
            *cursor = None;
        }
        (Some(mut cursor_stack), Some(mut slot_stack)) => {
            let max_stack = cursor_stack.block.max_stack_size();
            if cursor_stack.block == slot_stack.block && max_stack > 1 {
                let add = (max_stack - slot_stack.count).min(cursor_stack.count);
                slot_stack.count += add;
                cursor_stack.count -= add;
                *slot = Some(slot_stack);
                *cursor = if cursor_stack.count > 0 {
                    Some(cursor_stack)
                } else {
                    None
                };
            } else {
                *slot = Some(cursor_stack);
                *cursor = Some(slot_stack);
            }
        }
        (None, None) => {}
    }
}

pub(crate) fn apply_right_click(cursor: &mut Option<ItemStack>, slot: &mut Option<ItemStack>) {
    match (*cursor, *slot) {
        (None, Some(mut slot_stack)) => {
            let take = slot_stack.count.div_ceil(2);
            slot_stack.count -= take;
            *cursor = Some(ItemStack {
                block: slot_stack.block,
                count: take,
                durability: slot_stack.durability,
            });
            *slot = if slot_stack.count > 0 {
                Some(slot_stack)
            } else {
                None
            };
        }
        (Some(mut cursor_stack), None) => {
            *slot = Some(ItemStack {
                block: cursor_stack.block,
                count: 1,
                durability: cursor_stack.durability,
            });
            cursor_stack.count -= 1;
            *cursor = if cursor_stack.count > 0 {
                Some(cursor_stack)
            } else {
                None
            };
        }
        (Some(mut cursor_stack), Some(mut slot_stack)) => {
            let max_stack = cursor_stack.block.max_stack_size();
            if cursor_stack.block == slot_stack.block && slot_stack.count < max_stack {
                slot_stack.count += 1;
                cursor_stack.count -= 1;
                *slot = Some(slot_stack);
                *cursor = if cursor_stack.count > 0 {
                    Some(cursor_stack)
                } else {
                    None
                };
            }
        }
        (None, None) => {}
    }
}

impl Inventory {
    /// Обработка клика ЛКМ по слоту инвентаря (с поддержкой Shift + ЛКМ)
    pub fn handle_left_click(&mut self, slot_idx: usize, shift: bool) {
        if slot_idx >= 36 {
            return;
        }

        if shift {
            let Some(moving) = self.slots[slot_idx] else {
                return;
            };

            let max_stack = moving.block.max_stack_size();
            let range = if slot_idx < 9 { 9..36 } else { 0..9 };
            let mut rem = moving.count;

            if max_stack > 1 {
                for i in range.clone() {
                    if let Some(target) = &mut self.slots[i] {
                        if target.block == moving.block && target.count < max_stack {
                            let add = (max_stack - target.count).min(rem);
                            target.count += add;
                            rem -= add;
                            if rem == 0 {
                                self.slots[slot_idx] = None;
                                return;
                            }
                        }
                    }
                }
            }

            for i in range {
                if self.slots[i].is_none() {
                    self.slots[i] = Some(ItemStack {
                        block: moving.block,
                        count: rem,
                        durability: moving.durability,
                    });
                    self.slots[slot_idx] = None;
                    return;
                }
            }

            self.slots[slot_idx] = Some(ItemStack {
                block: moving.block,
                count: rem,
                durability: moving.durability,
            });
            return;
        }

        apply_left_click(&mut self.cursor_item, &mut self.slots[slot_idx]);
    }

    /// Обработка клика ПКМ по слоту инвентаря
    pub fn handle_right_click(&mut self, slot_idx: usize) {
        if slot_idx >= 36 {
            return;
        }
        apply_right_click(&mut self.cursor_item, &mut self.slots[slot_idx]);
    }

    /// Клики ЛКМ и ПКМ по слотам сетки крафта (idx 0..9)
    pub fn handle_craft_slot_click(&mut self, craft_idx: usize, right_click: bool) {
        if craft_idx >= 9 {
            return;
        }
        if right_click {
            apply_right_click(&mut self.cursor_item, &mut self.craft_grid[craft_idx]);
        } else {
            apply_left_click(&mut self.cursor_item, &mut self.craft_grid[craft_idx]);
        }
    }

    /// Клики ЛКМ и ПКМ по слоту брони (0 = шлем, 1 = нагрудник, 2 = поножи, 3 = ботинки)
    pub fn handle_armor_slot_click(&mut self, armor_idx: usize, shift: bool) {
        if armor_idx >= 4 {
            return;
        }

        if shift {
            let Some(equipped) = self.armor_slots[armor_idx] else {
                return;
            };
            if self.add_item_with_durability(equipped.block, equipped.count, equipped.durability) {
                self.armor_slots[armor_idx] = None;
            }
            return;
        }

        match (self.cursor_item, self.armor_slots[armor_idx]) {
            (None, Some(equipped)) => {
                self.cursor_item = Some(equipped);
                self.armor_slots[armor_idx] = None;
            }
            (Some(cursor_stack), None) => {
                if Self::can_equip_armor(armor_idx, cursor_stack.block) {
                    self.armor_slots[armor_idx] = Some(cursor_stack);
                    self.cursor_item = None;
                }
            }
            (Some(cursor_stack), Some(equipped)) => {
                if Self::can_equip_armor(armor_idx, cursor_stack.block) {
                    self.armor_slots[armor_idx] = Some(cursor_stack);
                    self.cursor_item = Some(equipped);
                }
            }
            (None, None) => {}
        }
    }

    /// Клики ЛКМ и ПКМ по слоту фонаря: туда кладётся только фонарь.
    pub fn handle_lantern_slot_click(&mut self, shift: bool) {
        if shift {
            let Some(equipped) = self.lantern_slot else {
                return;
            };
            if self.add_item_with_durability(equipped.block, equipped.count, equipped.durability) {
                self.lantern_slot = None;
            }
            return;
        }

        match (self.cursor_item, self.lantern_slot) {
            (None, Some(equipped)) => {
                self.cursor_item = Some(equipped);
                self.lantern_slot = None;
            }
            (Some(cursor_stack), None) => {
                if Self::can_store_lantern(cursor_stack.block) {
                    self.lantern_slot = Some(cursor_stack);
                    self.cursor_item = None;
                }
            }
            (Some(cursor_stack), Some(equipped)) => {
                if Self::can_store_lantern(cursor_stack.block) {
                    self.lantern_slot = Some(cursor_stack);
                    self.cursor_item = Some(equipped);
                }
            }
            (None, None) => {}
        }
    }
}
