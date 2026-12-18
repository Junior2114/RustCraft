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
}

#[derive(Clone, Debug)]
pub struct DragDistribute {
    pub initial_cursor: ItemStack,
    pub initial_counts: Vec<(SlotTarget, u8)>,
}

pub struct Inventory {
    pub slots: [Option<ItemStack>; 36],
    pub armor_slots: [Option<ItemStack>; 4],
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

    pub fn active_block(&self, _mode: GameMode) -> Option<BlockType> {
        self.slots[self.selected].map(|s| s.block)
    }

    pub fn display_slot(&self, index: usize, _mode: GameMode) -> Option<ItemStack> {
        self.slots[index]
    }

    #[inline]
    pub fn can_equip_armor(_armor_idx: usize, _block: BlockType) -> bool {
        false
    }

    pub fn total_armor_points(&self) -> u8 {
        0
    }
}
