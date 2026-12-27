use super::{DragDistribute, Inventory, ItemStack, SlotTarget};

impl Inventory {
    pub fn crafting_output(&self) -> Option<ItemStack> {
        crate::crafting::find_recipe_output(&self.craft_grid)
    }

    /// Забирает результат крафта на курсор или сразу в инвентарь по Shift+ЛКМ
    pub fn take_craft_result(&mut self, shift_click: bool) {
        self.drag_distribute = None;
        let Some(output) = self.crafting_output() else {
            return;
        };

        if shift_click {
            while let Some(cur_out) = self.crafting_output() {
                if !self.can_fit_all(cur_out) {
                    break;
                }
                self.add_item_with_durability(cur_out.block, cur_out.count, cur_out.durability);
                crate::crafting::consume_recipe_ingredients(&mut self.craft_grid);
                self.crafts_total = self.crafts_total.wrapping_add(1);
            }
        } else {
            match self.cursor_item {
                None => {
                    self.cursor_item = Some(output);
                    crate::crafting::consume_recipe_ingredients(&mut self.craft_grid);
                    self.crafts_total = self.crafts_total.wrapping_add(1);
                }
                Some(ref mut cur)
                    if cur.block == output.block
                        && cur.count + output.count <= output.block.max_stack_size() =>
                {
                    cur.count += output.count;
                    crate::crafting::consume_recipe_ingredients(&mut self.craft_grid);
                    self.crafts_total = self.crafts_total.wrapping_add(1);
                }
                _ => {}
            }
        }
    }

    fn can_fit_all(&self, stack: ItemStack) -> bool {
        let max_stack = stack.block.max_stack_size();
        let mut remaining = stack.count;
        for slot in &self.slots {
            match slot {
                None => {
                    if max_stack >= remaining {
                        return true;
                    }
                    remaining -= max_stack;
                }
                Some(s) if s.block == stack.block && s.count < max_stack => {
                    let space = max_stack - s.count;
                    if space >= remaining {
                        return true;
                    }
                    remaining -= space;
                }
                _ => {}
            }
        }
        false
    }

    fn get_target_slot(&self, target: SlotTarget) -> Option<ItemStack> {
        match target {
            SlotTarget::Inv(i) => self.slots[i],
            SlotTarget::Craft(i) => self.craft_grid[i],
            SlotTarget::Armor(i) => self.armor_slots[i],
            SlotTarget::Lantern => self.lantern_slot,
        }
    }

    fn set_target_slot(&mut self, target: SlotTarget, val: Option<ItemStack>) {
        match target {
            SlotTarget::Inv(i) => self.slots[i] = val,
            SlotTarget::Craft(i) => self.craft_grid[i] = val,
            SlotTarget::Armor(i) => self.armor_slots[i] = val,
            SlotTarget::Lantern => self.lantern_slot = val,
        }
    }

    pub fn update_drag_distribute(&mut self, target: SlotTarget) {
        let active_cursor = if let Some(ref drag) = self.drag_distribute {
            drag.initial_cursor
        } else if let Some(c) = self.cursor_item {
            c
        } else {
            return;
        };

        let max_stack = active_cursor.block.max_stack_size();
        let current_slot = self.get_target_slot(target);
        if let Some(s) = current_slot {
            if s.block != active_cursor.block || s.count >= max_stack {
                return;
            }
        }

        if self.drag_distribute.is_none() {
            let init_count = current_slot.map(|s| s.count).unwrap_or(0);
            self.drag_distribute = Some(DragDistribute {
                initial_cursor: active_cursor,
                initial_counts: vec![(target, init_count)],
            });
        } else if let Some(drag) = &mut self.drag_distribute {
            if drag.initial_counts.iter().any(|(t, _)| *t == target) {
                return;
            }
            if drag.initial_counts.len() >= drag.initial_cursor.count as usize {
                return;
            }
            let init_count = current_slot.map(|s| s.count).unwrap_or(0);
            drag.initial_counts.push((target, init_count));
        }

        if let Some(drag) = self.drag_distribute.clone() {
            let n = drag.initial_counts.len() as u8;
            if n == 0 {
                return;
            }
            let per_slot = drag.initial_cursor.count / n;
            let mut total_used = 0u8;

            for &(t, base_count) in &drag.initial_counts {
                let can_add = (max_stack - base_count).min(per_slot);
                let final_count = base_count + can_add;
                total_used += can_add;
                self.set_target_slot(
                    t,
                    Some(ItemStack {
                        block: drag.initial_cursor.block,
                        count: final_count,
                        durability: drag.initial_cursor.durability,
                    }),
                );
            }

            let rem = drag.initial_cursor.count - total_used;
            self.cursor_item = if rem > 0 {
                Some(ItemStack {
                    block: drag.initial_cursor.block,
                    count: rem,
                    durability: drag.initial_cursor.durability,
                })
            } else {
                None
            };
        }
    }

    pub fn end_drag_distribute(&mut self) {
        self.drag_distribute = None;
    }

    pub fn return_cursor_item(&mut self) -> Vec<ItemStack> {
        self.drag_distribute = None;
        let mut overflow = Vec::new();

        if let Some(stack) = self.cursor_item.take() {
            let rem = self.add_item_returning_remainder(stack.block, stack.count, stack.durability);
            if rem > 0 {
                overflow.push(ItemStack {
                    block: stack.block,
                    count: rem,
                    durability: stack.durability,
                });
            }
        }
        for i in 0..9 {
            if let Some(stack) = self.craft_grid[i].take() {
                let rem =
                    self.add_item_returning_remainder(stack.block, stack.count, stack.durability);
                if rem > 0 {
                    overflow.push(ItemStack {
                        block: stack.block,
                        count: rem,
                        durability: stack.durability,
                    });
                }
            }
        }

        overflow
    }
}
