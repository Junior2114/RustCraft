use super::GameState;
use crate::chest::{ChestState, ChestView};

/// Интерфейс открытого сундука: слотовое представление плюс координаты
/// половин, в которые нужно вернуть изменения после отрисовки.
///
/// Сундук из двух половин показывается как один контейнер на 54 слота:
/// половины копируются в `view`, а [`GameState::store_chest`] пишет слоты
/// обратно. Вся эта логика живёт в `gameplay`, а не в рендере — слой `render`
/// только рисует готовое представление.
pub struct OpenChest {
    pub view: ChestView,
    /// Основная половина (правая), в которую пишется результат.
    pub primary: [i32; 3],
    /// Вторая половина пары для двойного сундука, если она есть.
    pub secondary: Option<[i32; 3]>,
}

impl GameState {
    /// Собирает единое представление открытого сундука.
    ///
    /// Возвращает `None`, если блок по координатам уже не сундук (например,
    /// его разрушили, пока интерфейс был открыт).
    pub fn open_chest_view(&self, coord: [i32; 3]) -> Option<OpenChest> {
        let block = self.world.get_block(coord[0], coord[1], coord[2]);
        if !block.is_chest() {
            return None;
        }
        let own = self.chests.get(&coord).cloned().unwrap_or_default();
        Some(match self.world.chest_pair(coord, block) {
            // Парная половина стоит левее: она становится основной.
            Some(pair) if pair.self_is_left => {
                let primary = self.chests.get(&pair.partner).cloned().unwrap_or_default();
                OpenChest {
                    view: ChestView::double(&primary, &own),
                    primary: pair.partner,
                    secondary: Some(coord),
                }
            }
            Some(pair) => {
                let secondary = self.chests.get(&pair.partner).cloned().unwrap_or_default();
                OpenChest {
                    view: ChestView::double(&own, &secondary),
                    primary: coord,
                    secondary: Some(pair.partner),
                }
            }
            None => OpenChest {
                view: ChestView::single(&own),
                primary: coord,
                secondary: None,
            },
        })
    }

    /// Записывает изменения из представления обратно в половины сундука.
    ///
    /// Если какая-то половина уже разрушена, её состояние не восстанавливается.
    pub fn store_chest(&mut self, chest: OpenChest) {
        let OpenChest {
            view,
            primary,
            secondary,
        } = chest;

        let mut primary_state = ChestState::default();
        let mut secondary_state = ChestState::default();
        match secondary {
            Some(second) => {
                view.write_double(&mut primary_state, &mut secondary_state);
                self.insert_chest_if_present(primary, primary_state);
                self.insert_chest_if_present(second, secondary_state);
            }
            None => {
                view.write_single(&mut primary_state);
                self.insert_chest_if_present(primary, primary_state);
            }
        }
    }

    fn insert_chest_if_present(&mut self, coord: [i32; 3], state: ChestState) {
        if self
            .world
            .get_block(coord[0], coord[1], coord[2])
            .is_chest()
        {
            self.chests.insert(coord, state);
        }
    }
}
