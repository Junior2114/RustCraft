/// Экран интерфейса, открытый поверх игрового мира.
///
/// Раньше состояние хранилось четырьмя отдельными полями
/// (`inventory_open`, `crafting_table_open`, `open_furnace`, `open_chest`),
/// которые синхронизировались вручную: открытие одного экрана должно было
/// закрывать остальные, а порядок закрытия по Escape приходилось повторять
/// в трёх местах. Единое перечисление делает это правило структурным —
/// двух открытых экранов одновременно просто не существует.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Overlay {
    /// Ни один экран не открыт: идёт обычный игровой процесс.
    #[default]
    None,
    /// Инвентарь игрока (клавиша E).
    Inventory,
    /// Сетка крафта верстака.
    CraftingTable,
    /// Печь по координатам блока.
    Furnace([i32; 3]),
    /// Сундук по координатам блока.
    Chest([i32; 3]),
    /// Меню выбора времени суток (F3+T): восход, день, вечер, ночь.
    TimeMenu,
}

impl Overlay {
    /// Открыт ли хоть какой-нибудь экран (курсор при этом освобождён).
    #[inline]
    pub fn is_open(self) -> bool {
        self != Overlay::None
    }

    /// Экран, связанный с блоком-контейнером (печь/сундук).
    #[inline]
    pub fn is_container(self) -> bool {
        matches!(self, Overlay::Furnace(_) | Overlay::Chest(_))
    }

    /// Координаты открытой печи.
    #[inline]
    pub fn furnace_coord(self) -> Option<[i32; 3]> {
        match self {
            Overlay::Furnace(coord) => Some(coord),
            _ => None,
        }
    }

    /// Координаты открытого сундука.
    #[inline]
    pub fn chest_coord(self) -> Option<[i32; 3]> {
        match self {
            Overlay::Chest(coord) => Some(coord),
            _ => None,
        }
    }

    /// Подпись экрана для заголовка окна.
    pub fn title_suffix(self) -> &'static str {
        match self {
            Overlay::None => "",
            Overlay::Inventory => " [ИНВЕНТАРЬ]",
            Overlay::CraftingTable => " [ВЕРСТАК]",
            Overlay::Furnace(_) => " [ПЕЧЬ]",
            Overlay::Chest(_) => " [СУНДУК]",
            Overlay::TimeMenu => " [ВРЕМЯ]",
        }
    }
}
