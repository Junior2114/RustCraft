use crate::items::{Inventory, ItemStack};

/// Количество слотов в сундуке, как в Minecraft (3 ряда по 9).
pub const CHEST_SLOTS: usize = 27;

#[derive(Clone, Debug, Default)]
pub struct ChestState {
    pub slots: [Option<ItemStack>; CHEST_SLOTS],
}

impl ChestState {
    pub fn is_empty(&self) -> bool {
        self.slots.iter().all(|s| s.is_none())
    }

    /// Клик по слоту сундука: idx 0..27.
    /// right_click — ПКМ (взять половину / положить один),
    /// shift — Shift+ЛКМ (быстро переложить в инвентарь игрока).
    pub fn handle_slot_click(
        &mut self,
        slot_idx: usize,
        right_click: bool,
        shift: bool,
        inv: &mut Inventory,
    ) {
        if slot_idx >= CHEST_SLOTS {
            return;
        }

        if shift {
            if let Some(stack) = self.slots[slot_idx] {
                if inv.add_item_with_durability(stack.block, stack.count, stack.durability) {
                    self.slots[slot_idx] = None;
                }
            }
            return;
        }

        if right_click {
            crate::items::apply_right_click_pub(&mut inv.cursor_item, &mut self.slots[slot_idx]);
        } else {
            crate::items::apply_left_click_pub(&mut inv.cursor_item, &mut self.slots[slot_idx]);
        }
    }

    /// Перекладывает все предметы из сундука в инвентарь (используется при поломке).
    pub fn drain_into(&mut self, inv: &mut Inventory) {
        for slot in self.slots.iter_mut() {
            if let Some(stack) = *slot {
                if inv.add_item_with_durability(stack.block, stack.count, stack.durability) {
                    *slot = None;
                }
            }
        }
    }
}
