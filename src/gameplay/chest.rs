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

/// Слотов в большом (двойном) сундуке.
pub const LARGE_CHEST_SLOTS: usize = CHEST_SLOTS * 2;

/// Временное представление открытого сундука для UI: 3 или 6 рядов.
///
/// Сундуки хранятся по половинам (по 27 слотов), а большой сундук в
/// интерфейсе — единый контейнер на 54 слота, как в ванильном Minecraft:
/// сначала слоты правой половины, затем левой.
#[derive(Clone, Debug)]
pub struct ChestView {
    pub slots: [Option<ItemStack>; LARGE_CHEST_SLOTS],
    pub rows: usize,
}

impl ChestView {
    fn empty(rows: usize) -> Self {
        Self {
            slots: [None; LARGE_CHEST_SLOTS],
            rows,
        }
    }

    /// Одиночный сундук (3 ряда).
    pub fn single(chest: &ChestState) -> Self {
        let mut view = Self::empty(3);
        view.slots[..CHEST_SLOTS].copy_from_slice(&chest.slots);
        view
    }

    /// Большой сундук: `primary` — правая половина, `secondary` — левая.
    pub fn double(primary: &ChestState, secondary: &ChestState) -> Self {
        let mut view = Self::empty(6);
        view.slots[..CHEST_SLOTS].copy_from_slice(&primary.slots);
        view.slots[CHEST_SLOTS..].copy_from_slice(&secondary.slots);
        view
    }

    /// Записывает слоты обратно в одиночный сундук.
    pub fn write_single(&self, chest: &mut ChestState) {
        chest.slots.copy_from_slice(&self.slots[..CHEST_SLOTS]);
    }

    /// Записывает слоты обратно в половины большого сундука.
    pub fn write_double(&self, primary: &mut ChestState, secondary: &mut ChestState) {
        primary.slots.copy_from_slice(&self.slots[..CHEST_SLOTS]);
        secondary.slots.copy_from_slice(&self.slots[CHEST_SLOTS..]);
    }

    /// Shift+ЛКМ по слоту инвентаря: переносит стак в открытый сундук
    /// (сначала добирает неполные стаки, затем кладёт в пустой слот).
    /// Возвращает `true`, если из слота инвентаря что-то перенесено.
    pub fn insert_from_inventory(&mut self, inv: &mut Inventory, inv_slot: usize) -> bool {
        let Some(original) = inv.slots.get(inv_slot).copied().flatten() else {
            return false;
        };
        let mut stack = original;
        let max_stack = stack.block.max_stack_size();
        let capacity = self.rows * 9;

        if max_stack > 1 {
            for slot in self.slots[..capacity].iter_mut().flatten() {
                if slot.block == stack.block && slot.count < max_stack {
                    let add = (max_stack - slot.count).min(stack.count);
                    slot.count += add;
                    stack.count -= add;
                    if stack.count == 0 {
                        inv.slots[inv_slot] = None;
                        return true;
                    }
                }
            }
        }

        for slot in self.slots[..capacity].iter_mut() {
            if slot.is_none() {
                *slot = Some(stack);
                inv.slots[inv_slot] = None;
                return true;
            }
        }

        let moved = stack.count < original.count;
        inv.slots[inv_slot] = Some(stack);
        moved
    }

    /// Клик по слоту открытого сундука: idx 0..rows*9.
    pub fn handle_slot_click(
        &mut self,
        slot_idx: usize,
        right_click: bool,
        shift: bool,
        inv: &mut Inventory,
    ) {
        if slot_idx >= self.rows * 9 {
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::BlockType;

    fn state(v: Vec<ItemStack>) -> ChestState {
        let mut slots = [None; CHEST_SLOTS];
        for (i, stack) in v.into_iter().enumerate() {
            slots[i] = Some(stack);
        }
        ChestState { slots }
    }

    fn stack(block: BlockType) -> ItemStack {
        ItemStack::new(block, 3)
    }

    #[test]
    fn single_view_and_write_back_roundtrip() {
        let chest = state(vec![stack(BlockType::Stick), stack(BlockType::Coal)]);
        let view = ChestView::single(&chest);
        assert_eq!(view.rows, 3);
        assert!(view.slots[0].is_some());
        assert!(view.slots[1].is_some());
        assert!(view.slots[2].is_none());

        let mut copy = chest.clone();
        view.write_single(&mut copy);
        assert!(copy.slots[0].is_some());
        assert!(copy.slots[1].is_some());
        assert!(copy.slots[2].is_none());
    }

    #[test]
    fn double_view_orders_right_then_left() {
        let right = state(vec![stack(BlockType::Stick)]);
        let left = state(Vec::new());
        let view = ChestView::double(&right, &left);
        assert_eq!(view.rows, 6);
        assert!(view.slots[0].is_some());
        assert!(view.slots[27].is_none());

        // Запись обратно разбивает контейнер на половины.
        let mut right_copy = right.clone();
        let mut left_copy = left.clone();
        view.write_double(&mut right_copy, &mut left_copy);
        assert!(right_copy.slots[0].is_some());
        assert!(left_copy.slots[0].is_none());
    }

    #[test]
    fn shift_insert_moves_stack_from_inventory_into_chest() {
        let mut view = ChestView::empty(3);
        view.slots[0] = Some(ItemStack::new(BlockType::Stick, 60));
        let mut inv = Inventory::default();
        inv.slots[0] = Some(ItemStack::new(BlockType::Stick, 10));
        inv.slots[1] = Some(ItemStack::new(BlockType::DiamondPickaxe, 1));

        // Сначала добирает неполный стак.
        assert!(view.insert_from_inventory(&mut inv, 0));
        assert!(inv.slots[0].is_none());
        assert_eq!(view.slots[0].map(|s| s.count), Some(64));
        assert_eq!(view.slots[1].map(|s| s.count), Some(6));

        // Инструмент уходит в первый пустой слот.
        assert!(view.insert_from_inventory(&mut inv, 1));
        assert!(inv.slots[1].is_none());
        assert_eq!(
            view.slots[2].map(|s| s.block),
            Some(BlockType::DiamondPickaxe)
        );

        // Пустой слот инвентаря ничего не делает.
        assert!(!view.insert_from_inventory(&mut inv, 0));
    }

    #[test]
    fn view_click_rejects_out_of_range_slot() {
        let mut view = ChestView::empty(6);
        let mut inv = Inventory::default();
        view.handle_slot_click(54, false, false, &mut inv);
    }
}
