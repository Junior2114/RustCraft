mod clicks;
mod crafting_drag;
mod storage;

pub(crate) use clicks::{
    apply_left_click as apply_left_click_pub, apply_right_click as apply_right_click_pub,
};

use crate::{block::BlockType, player::GameMode};

#[derive(Clone, Copy, Debug)]
pub struct ItemStack {
    pub block: BlockType,
    pub count: u8,
    pub durability: u16,
}

impl ItemStack {
    #[inline]
    pub fn new(block: BlockType, count: u8) -> Self {
        let block = block.canonical_item();
        Self {
            block,
            count,
            durability: block.max_durability().unwrap_or(0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotTarget {
    Inv(usize),   // 0..36
    Craft(usize), // 0..9
    Armor(usize), // 0..4 (0 = Шлем, 1 = Нагрудник, 2 = Поножи, 3 = Ботинки)
    Lantern,      // слот фонаря: светит в правой руке
}

#[derive(Clone, Debug)]
pub struct DragDistribute {
    pub initial_cursor: ItemStack,
    pub initial_counts: Vec<(SlotTarget, u8)>,
}

pub struct Inventory {
    pub slots: [Option<ItemStack>; 36],
    pub armor_slots: [Option<ItemStack>; 4],
    /// Фонарь в руке: отдельный слот, даёт свет вокруг игрока.
    pub lantern_slot: Option<ItemStack>,
    pub selected: usize,
    pub cursor_item: Option<ItemStack>,
    pub pickup_banner_timer: f32,
    /// Таймер заметного уведомления о выпадении предмета (например, яблока
    /// из листвы), чтобы игрок сразу увидел дроп.
    pub drop_notice_timer: f32,
    /// Текст уведомления о выпадении предмета.
    pub drop_notice_text: &'static str,
    /// Монотонный счётчик успешных подборов из мира (для звука подбора;
    /// в сохранение не пишется).
    pub pickups_total: u32,
    /// Монотонный счётчик успешных крафтов (для звука крафта; в сохранение
    /// не пишется).
    pub crafts_total: u32,
    pub craft_grid: [Option<ItemStack>; 9],
    pub drag_distribute: Option<DragDistribute>,
    /// Выбранная вкладка творческого инвентаря.
    pub creative_tab: usize,
}

pub type Hotbar = Inventory;

impl Default for Inventory {
    fn default() -> Self {
        Self {
            slots: [None; 36],
            selected: 0,
            cursor_item: None,
            pickup_banner_timer: 0.0,
            drop_notice_timer: 0.0,
            drop_notice_text: "",
            pickups_total: 0,
            crafts_total: 0,
            craft_grid: [None; 9],
            drag_distribute: None,
            armor_slots: [None; 4],
            lantern_slot: None,
            creative_tab: 0,
        }
    }
}

impl Inventory {
    pub fn select_slot(&mut self, index: usize) {
        if index < 9 {
            self.selected = index;
            self.pickup_banner_timer = 2.0;
        }
    }

    pub fn scroll(&mut self, delta_y: f32) {
        if delta_y > 0.0 {
            self.selected = (self.selected + 8) % 9;
            self.pickup_banner_timer = 2.0;
        } else if delta_y < 0.0 {
            self.selected = (self.selected + 1) % 9;
            self.pickup_banner_timer = 2.0;
        }
    }

    pub fn update_timer(&mut self, dt: f32) {
        if self.pickup_banner_timer > 0.0 {
            self.pickup_banner_timer = (self.pickup_banner_timer - dt).max(0.0);
        }
        if self.drop_notice_timer > 0.0 {
            self.drop_notice_timer = (self.drop_notice_timer - dt).max(0.0);
        }
    }

    /// Показывает заметное уведомление о выпавшем предмете.
    pub fn show_drop_notice(&mut self, text: &'static str) {
        self.drop_notice_text = text;
        self.drop_notice_timer = 3.2;
    }

    /// Выдаёт предметы в инвентарь (команда /give): сначала докладывает в
    /// подходящие стаки, затем занимает пустые слоты. Возвращает остаток,
    /// который не поместился.
    pub fn give(&mut self, block: BlockType, count: u8) -> u8 {
        let block = block.canonical_item();
        let max = block.max_stack_size().max(1);
        let mut left = count;
        for slot in self.slots.iter_mut() {
            if left == 0 {
                break;
            }
            if let Some(stack) = slot {
                if stack.block == block && stack.count < max {
                    let add = (max - stack.count).min(left);
                    stack.count += add;
                    left -= add;
                }
            }
        }
        for slot in self.slots.iter_mut() {
            if left == 0 {
                break;
            }
            if slot.is_none() {
                let add = max.min(left);
                *slot = Some(ItemStack::new(block, add));
                left -= add;
            }
        }
        left
    }

    pub fn active_block(&self, _mode: GameMode) -> Option<BlockType> {
        self.slots[self.selected].map(|s| s.block)
    }

    pub fn display_slot(&self, index: usize, _mode: GameMode) -> Option<ItemStack> {
        self.slots[index]
    }

    /// Каждая часть брони надевается только в свой слот:
    /// 0 — шлем, 1 — нагрудник, 2 — поножи, 3 — ботинки.
    #[inline]
    pub fn can_equip_armor(armor_idx: usize, block: BlockType) -> bool {
        matches!(
            (armor_idx, block),
            (0, BlockType::IronHelmet)
                | (1, BlockType::IronChestplate)
                | (2, BlockType::IronLeggings)
                | (3, BlockType::IronBoots)
        )
    }

    /// В слоте фонаря может лежать только фонарь.
    #[inline]
    pub fn can_store_lantern(block: BlockType) -> bool {
        block == BlockType::Lantern
    }

    /// Надет ли фонарь (в слоте фонаря).
    #[inline]
    pub fn has_lantern(&self) -> bool {
        matches!(self.lantern_slot, Some(s) if s.block == BlockType::Lantern)
    }

    pub fn total_armor_points(&self) -> u8 {
        self.armor_slots
            .iter()
            .filter_map(|slot| slot.as_ref())
            .map(|stack| stack.block.armor_points())
            .sum()
    }

    /// Какие части железной брони надеты: [шлем, нагрудник, поножи, ботинки].
    pub fn armor_mask(&self) -> [bool; 4] {
        let worn = |slot: usize, piece: BlockType| matches!(self.armor_slots[slot], Some(s) if s.block == piece);
        [
            worn(0, BlockType::IronHelmet),
            worn(1, BlockType::IronChestplate),
            worn(2, BlockType::IronLeggings),
            worn(3, BlockType::IronBoots),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lantern_only_fits_lantern_slot() {
        let mut inv = Inventory {
            cursor_item: Some(ItemStack::new(BlockType::Stone, 1)),
            ..Default::default()
        };
        inv.handle_lantern_slot_click(false);
        assert!(
            inv.lantern_slot.is_none(),
            "камень не должен влезать в слот фонаря"
        );
        assert!(inv.cursor_item.is_some());

        inv.cursor_item = Some(ItemStack::new(BlockType::Lantern, 1));
        inv.handle_lantern_slot_click(false);
        assert!(inv.has_lantern());
        assert!(inv.cursor_item.is_none());

        // Обратно на курсор.
        inv.handle_lantern_slot_click(false);
        assert!(!inv.has_lantern());
        assert_eq!(inv.cursor_item.map(|s| s.block), Some(BlockType::Lantern));
    }

    #[test]
    fn armor_pieces_only_fit_their_own_slot() {
        let pieces = [
            BlockType::IronHelmet,
            BlockType::IronChestplate,
            BlockType::IronLeggings,
            BlockType::IronBoots,
        ];
        for (i, &piece) in pieces.iter().enumerate() {
            for slot in 0..4 {
                assert_eq!(
                    Inventory::can_equip_armor(slot, piece),
                    slot == i,
                    "{piece:?} в слоте {slot}"
                );
            }
            assert!(!Inventory::can_equip_armor(i, BlockType::Stone));
        }

        let mut inv = Inventory {
            cursor_item: Some(ItemStack::new(BlockType::IronBoots, 1)),
            ..Default::default()
        };
        inv.handle_armor_slot_click(0, false);
        assert!(
            inv.armor_slots[0].is_none(),
            "ботинки не должны влезать в шлем"
        );
        assert!(
            inv.cursor_item.is_some(),
            "ботинки должны остаться на курсоре"
        );
        inv.handle_armor_slot_click(3, false);
        assert_eq!(
            inv.armor_slots[3].map(|s| s.block),
            Some(BlockType::IronBoots)
        );
        assert!(inv.cursor_item.is_none());
        assert_eq!(inv.total_armor_points(), 2, "ботинки дают 2 очка брони");
        assert_eq!(inv.armor_mask(), [false, false, false, true]);

        // Надетая броня попадает в маску ровно по своим слотам.
        let pieces = [
            BlockType::IronHelmet,
            BlockType::IronChestplate,
            BlockType::IronLeggings,
            BlockType::IronBoots,
        ];
        let mut full = Inventory::default();
        for (i, &piece) in pieces.iter().enumerate() {
            full.armor_slots[i] = Some(ItemStack::new(piece, 1));
            let mut expected = [false; 4];
            for e in expected.iter_mut().take(i + 1) {
                *e = true;
            }
            assert_eq!(full.armor_mask(), expected);
        }
    }
}
