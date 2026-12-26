use super::World;
use crate::{
    block::BlockType,
    chunk::{chunk_coord_xz, Chunk, CHUNK_HEIGHT, CHUNK_SIZE},
};
use glam::Vec3;

const HORIZONTAL_DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
/// Наибольшее расстояние (в блоках), на котором текущая вода ищет перепад
/// вниз, как `getDropOff = 4` у воды в Minecraft.
const WATER_SLOPE_DISTANCE: u8 = 4;
/// Семь клеток, которые перепроверяются после изменения блока: сама клетка
/// и шесть соседей.
const NEIGHBOR_OFFSETS: [(i32, i32, i32); 7] = [
    (0, 0, 0),
    (1, 0, 0),
    (-1, 0, 0),
    (0, 1, 0),
    (0, -1, 0),
    (0, 0, 1),
    (0, 0, -1),
];

impl World {
    pub fn tick_grass_growth(&mut self, seed_tick: u32, elapsed_dt: f32) {
        if self.chunks.is_empty() {
            return;
        }

        // 1. Обновляем таймеры травы, накрытой блоками сверху (превращается в землю за ~60 сек)
        let mut to_dirt = Vec::new();
        self.decaying_grass.retain(|&[wx, wy, wz], timer| {
            *timer += elapsed_dt;
            if *timer >= 60.0 {
                to_dirt.push((wx, wy, wz));
                false
            } else {
                true
            }
        });

        for (wx, wy, wz) in to_dirt {
            if self.get_block(wx, wy, wz) == BlockType::Grass && self.is_solid(wx, wy + 1, wz) {
                self.apply_single_block(wx, wy, wz, BlockType::Dirt);
            }
        }

        // 2. Постепенное зарастание открытой земли травой
        let chunk_keys: Vec<(i32, i32)> = self.chunks.keys().copied().collect();
        let mut to_grow = Vec::new();

        for i in 0..12u32 {
            let hash = seed_tick
                .wrapping_mul(1664525)
                .wrapping_add(i.wrapping_mul(1013904223));
            let (cx, cz) = chunk_keys[(hash as usize) % chunk_keys.len()];
            let lx = ((hash >> 8) & 15) as usize;
            let lz = ((hash >> 12) & 15) as usize;
            let ly = ((hash >> 16) % (CHUNK_HEIGHT as u32 - 1)) as usize;

            if let Some(loaded) = self.chunks.get(&(cx, cz)) {
                if loaded.chunk.get_block(lx, ly, lz) == BlockType::Dirt
                    && loaded.chunk.get_block(lx, ly + 1, lz) == BlockType::Air
                {
                    let wx = cx * CHUNK_SIZE as i32 + lx as i32;
                    let wz = cz * CHUNK_SIZE as i32 + lz as i32;
                    to_grow.push((wx, ly as i32, wz));
                }
            }
        }

        for (wx, wy, wz) in to_grow {
            self.apply_single_block(wx, wy, wz, BlockType::Grass);
        }
    }
}

impl World {
    /// Ставит в очередь клетку и шесть её соседей, если их чанки загружены.
    ///
    /// Это срочное обновление: блок изменил игрок или предыдущий тик. Такие
    /// клетки разбираются первыми — иначе поставленная вода ждала бы очереди
    /// позади фонового скана всех загруженных чанков (в большом мире это
    /// десятки тысяч клеток и десятки секунд ожидания).
    pub fn schedule_fluid_neighborhood(&mut self, wx: i32, wy: i32, wz: i32) {
        for (dx, dy, dz) in NEIGHBOR_OFFSETS {
            self.enqueue_fluid([wx + dx, wy + dy, wz + dz], true);
        }
    }

    /// Ставит в очередь клетки, которых коснулась правка рельефа в радиусе
    /// поиска перепада (`water_cells_to_recheck_after_edit`), вместе с их
    /// соседями. Срочно: реакция на действие игрока не должна ждать фонового
    /// скана чанков.
    pub(super) fn schedule_fluid_recheck(&mut self, cells: Vec<[i32; 3]>) {
        for p in cells {
            self.enqueue_fluid(p, true);
        }
    }

    /// Ставит клетку в конец очереди: фоновый скан при загрузке чанка.
    fn schedule_fluid_background(&mut self, p: [i32; 3]) {
        self.enqueue_fluid(p, false);
    }

    fn enqueue_fluid(&mut self, p: [i32; 3], urgent: bool) {
        if p[1] < 0 || p[1] >= CHUNK_HEIGHT as i32 {
            return;
        }
        let (cx, cz) = chunk_coord_xz(p[0], p[2]);
        if !self.chunks.contains_key(&(cx, cz)) {
            return;
        }
        if urgent {
            // Клетка могла уже ждать в фоновой очереди: срочная копия важнее,
            // фоновая будет пропущена при разборе.
            if self.fluid_update_urgent_set.insert(p) {
                self.fluid_updates_urgent.push_back(p);
            }
        } else if !self.fluid_update_urgent_set.contains(&p) && self.fluid_update_set.insert(p) {
            self.fluid_updates.push_back(p);
        }
    }

    /// Песок падает в воздух, траву и воду — как в Minecraft, где падающий
    /// блок проходит сквозь растительность и тонет в воде.
    #[inline]
    fn sand_can_fall_through(block: BlockType) -> bool {
        block == BlockType::Air || block == BlockType::ShortGrass || block.is_water()
    }

    /// Шаги падения песка из клетки `(x, y, z)`: колонна сдвигается вниз на
    /// один блок за тик целиком. Возвращает пары `(откуда, куда)` сверху вниз;
    /// применяет их вызывающий. Состояние мира при расчёте не меняется, поэтому
    /// ниже первой клетки проверяется только исходная опора — остальные клетки
    /// колонны после неё освобождаются самими шагами.
    fn sand_fall_moves<F>(get: &F, x: i32, y: i32, z: i32) -> Vec<([i32; 3], [i32; 3])>
    where
        F: Fn(i32, i32, i32) -> BlockType,
    {
        if y == 0
            || get(x, y, z) != BlockType::Sand
            || !Self::sand_can_fall_through(get(x, y - 1, z))
        {
            return Vec::new();
        }
        let mut moves = Vec::new();
        let mut cy = y;
        loop {
            moves.push(([x, cy, z], [x, cy - 1, z]));
            cy += 1;
            if cy >= CHUNK_HEIGHT as i32 || get(x, cy, z) != BlockType::Sand {
                break;
            }
        }
        moves
    }

    /// Клетки только что загруженного чанка, которым нужен тик жидкости:
    /// текущая вода, клетка под «висящим» источником (он питает водопад),
    /// песок без опоры и воздух, граничащий с водой по горизонтали.
    /// `global` читает мир за пределами чанка.
    fn collect_fluid_cells<F>(chunk: &Chunk, cx: i32, cz: i32, global: &F) -> Vec<[i32; 3]>
    where
        F: Fn(i32, i32, i32) -> BlockType,
    {
        let origin_x = cx * CHUNK_SIZE as i32;
        let origin_z = cz * CHUNK_SIZE as i32;
        // Внутри чанка соседи читаются напрямую из массива; глобальный запрос
        // нужен только клеткам на границе (за пределами чанка).
        let local = |lx: i32, ly: i32, lz: i32| -> BlockType {
            if (0..CHUNK_SIZE as i32).contains(&lx)
                && (0..CHUNK_SIZE as i32).contains(&lz)
                && (0..CHUNK_HEIGHT as i32).contains(&ly)
            {
                chunk.get_block(lx as usize, ly as usize, lz as usize)
            } else {
                global(origin_x + lx, ly, origin_z + lz)
            }
        };

        let mut cells = Vec::new();
        for lx in 0..CHUNK_SIZE as i32 {
            for lz in 0..CHUNK_SIZE as i32 {
                for ly in 0..CHUNK_HEIGHT as i32 {
                    let block = chunk.get_block(lx as usize, ly as usize, lz as usize);
                    let needed = match block {
                        // Песок без опоры должен упасть.
                        BlockType::Sand => {
                            ly > 0 && Self::sand_can_fall_through(local(lx, ly - 1, lz))
                        }
                        // Источник вечен, но он растекается: тик нужен, если
                        // рядом есть пустая или травяная клетка (сверху/сбоку/снизу).
                        BlockType::Water => {
                            (ly > 0 && is_water_replaceable(local(lx, ly - 1, lz)))
                                || HORIZONTAL_DIRS.iter().any(|&(dx, dz)| {
                                    is_water_replaceable(local(lx + dx, ly, lz + dz))
                                })
                        }
                        // Текущая вода продолжает течь/исчезать.
                        b if b.is_water() => true,
                        _ => false,
                    };
                    if needed {
                        cells.push([origin_x + lx, ly, origin_z + lz]);
                    }
                }
            }
        }
        cells
    }

    /// Ставит в очередь текучие клетки загруженного чанка. Без этого
    /// сохранённая вода не продолжила бы течь после загрузки мира, а поток
    /// на границе чанков замирал бы: пока соседний чанк не загружен, его
    /// клетки нельзя поставить в очередь.
    pub(super) fn schedule_loaded_chunk_fluids(&mut self, cx: i32, cz: i32) {
        let cells = {
            let global = |x: i32, y: i32, z: i32| self.get_block(x, y, z);
            match self.chunks.get(&(cx, cz)) {
                Some(loaded) => Self::collect_fluid_cells(&loaded.chunk, cx, cz, &global),
                None => Vec::new(),
            }
        };
        for [x, y, z] in cells {
            // Только сама клетка: соседи покрыты собственным сканом, а лишние
            // шесть копий на каждую клетку раздували очередь в десять раз.
            self.schedule_fluid_background([x, y, z]);
        }
    }

    /// Один шаг симуляции воды и падающего песка.
    ///
    /// Сначала разбирается срочная очередь (блок изменил игрок или прошлый
    /// тик) — поставленная вода растекает сразу и не ждёт фонового скана
    /// загруженных чанков. Ограничение `max_updates` не даёт большому
    /// водопаду подвесить кадр; клетки, поставленные в очередь во время
    /// этого шага, выполняются на следующем (как задержка тика жидкости
    /// в Minecraft — 5 тиков).
    pub fn tick_fluids(&mut self, max_updates: usize) {
        // Снимок очередей на начало тика: клетки, поставленные в очередь во
        // время этого шага, обновляются на следующем тике жидкости (раз в 5
        // игровых тиков, как в Minecraft). Иначе ручей протекал бы все 7
        // клеток за один тик и уровни не успевали бы проявиться.
        let mut batch: Vec<[i32; 3]> = Vec::with_capacity(max_updates.min(256));
        let urgent_count = self.fluid_updates_urgent.len().min(max_updates);
        for _ in 0..urgent_count {
            if let Some(pos) = self.fluid_updates_urgent.pop_front() {
                self.fluid_update_urgent_set.remove(&pos);
                batch.push(pos);
            }
        }
        let urgent_in_batch: std::collections::HashSet<[i32; 3]> = batch.iter().copied().collect();

        let background_budget = max_updates.saturating_sub(batch.len());
        let background_count = self.fluid_updates.len().min(background_budget);
        let mut popped = 0usize;
        while popped < background_count {
            let Some(pos) = self.fluid_updates.pop_front() else {
                break;
            };
            popped += 1;
            self.fluid_update_set.remove(&pos);
            // Клетка уже ждёт в срочной очереди или попала в снимок этого
            // тика — второй раз её не считаем.
            if self.fluid_update_urgent_set.contains(&pos) || urgent_in_batch.contains(&pos) {
                continue;
            }
            batch.push(pos);
        }

        for pos in batch {
            self.step_fluid_cell(pos);
        }
    }

    /// Шаг по одной клетке очереди: падение песка или тик воды.
    fn step_fluid_cell(&mut self, pos: [i32; 3]) {
        let [x, y, z] = pos;
        let (cx, cz) = chunk_coord_xz(x, z);
        if !self.chunks.contains_key(&(cx, cz)) {
            return;
        }

        let block = self.get_block(x, y, z);
        if block == BlockType::Sand {
            // Песок падает колонной целиком за один тик: в Minecraft все
            // блоки столба становятся падающими сущностями одновременно,
            // поэтому верхний блок не ждёт, пока нижний пройдёт свой шаг.
            let moves = {
                let get = |gx: i32, gy: i32, gz: i32| self.get_block(gx, gy, gz);
                Self::sand_fall_moves(&get, x, y, z)
            };
            for ([from_x, from_y, from_z], [to_x, to_y, to_z]) in moves {
                self.apply_single_block(from_x, from_y, from_z, BlockType::Air);
                self.apply_single_block(to_x, to_y, to_z, BlockType::Sand);
            }
            return;
        }

        if block.is_water() {
            self.tick_water_cell(x, y, z, block);
        }
    }

    /// Один тик клетки воды: для не-источника пересчитать состояние из
    /// соседей (как `FlowingFluid.tick`), затем растечься вниз/в стороны по
    /// ванильным правилам (`spread`/`getSpread`).
    fn tick_water_cell(&mut self, x: i32, y: i32, z: i32, block: BlockType) {
        let change = {
            let get = |wx: i32, wy: i32, wz: i32| self.get_block(wx, wy, wz);
            next_water_update(&get, x, y, z, block)
        };
        let current = match change {
            WaterChange::Keep => block,
            WaterChange::Remove => {
                self.apply_single_block(x, y, z, BlockType::Air);
                BlockType::Air
            }
            WaterChange::Set(target) => {
                if block != target {
                    self.apply_single_block(x, y, z, target);
                }
                target
            }
        };
        if !current.is_water() {
            return;
        }
        let changes = {
            let get = |wx: i32, wy: i32, wz: i32| self.get_block(wx, wy, wz);
            water_spread_changes(&get, x, y, z, current)
        };
        for (pos, new_block) in changes {
            if self.get_block(pos[0], pos[1], pos[2]) != new_block {
                self.apply_single_block(pos[0], pos[1], pos[2], new_block);
            }
        }
    }

    /// Вектор течения воды в точке (для толчка игрока и выпавших предметов).
    /// Направление — от более высокой поверхности к более низкой/перепаду.
    pub fn water_current_at(&self, pos: Vec3) -> Vec3 {
        let bx = pos.x.floor() as i32;
        let by = pos.y.floor() as i32;
        let bz = pos.z.floor() as i32;
        let block = self.get_block(bx, by, bz);
        if !block.is_water() {
            return Vec3::ZERO;
        }
        let below = self.get_block(bx, by - 1, bz);
        let falling = block == BlockType::WaterFalling;
        if falling && !below.is_collision_solid() {
            // В воздухе/воде падающий столб несёт вниз; на твёрдой опоре
            // он уже «приземлился» и растекается в стороны.
            return Vec3::new(0.0, -1.0, 0.0);
        }

        let own_height = block.water_surface_height();
        let mut flow = Vec3::ZERO;
        for (dx, dz) in HORIZONTAL_DIRS {
            let neighbor = self.get_block(bx + dx, by, bz + dz);
            let neighbor_height = if neighbor.is_water() {
                if neighbor == BlockType::WaterFalling {
                    0.0
                } else {
                    neighbor.water_surface_height()
                }
            } else if neighbor.is_opaque() || neighbor.is_collision_solid() {
                continue;
            } else {
                0.0
            };
            let diff = (own_height - neighbor_height).max(0.0);
            if diff > 1e-4 {
                flow += Vec3::new(dx as f32, 0.0, dz as f32) * diff * 9.0;
            }
        }

        if !falling && !below.is_water() && !below.is_collision_solid() {
            flow.y -= 1.0;
        }
        let horizontal = Vec3::new(flow.x, 0.0, flow.z);
        if horizontal.length_squared() > 1.0 {
            let normalized = horizontal.normalize();
            flow.x = normalized.x;
            flow.z = normalized.z;
        }
        flow
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum WaterChange {
    Keep,
    Remove,
    Set(BlockType),
}

#[inline]
fn is_water_replaceable(block: BlockType) -> bool {
    matches!(block, BlockType::Air | BlockType::ShortGrass)
}

/// Может ли клетка вообще держать воду (пустая/трава/уже вода).
#[inline]
fn can_hold_water(block: BlockType) -> bool {
    is_water_replaceable(block) || block.is_water()
}

/// Количество воды в блоке как в Minecraft: источник и падающий столб — 8,
/// уровень 1..7 — 7..1 (чем дальше от источника, тем меньше).
#[inline]
fn water_amount(block: BlockType) -> u8 {
    match block {
        BlockType::Water | BlockType::WaterFalling => 8,
        b => match b.water_level() {
            Some(level) => 8 - level.min(7),
            None => 0,
        },
    }
}

/// Состояние текущей воды по количеству и признаку падения.
/// `falling` — полный столб (`WaterFalling`), иначе количество 1..7
/// превращается в уровень 7..1; 0 — воздух.
#[inline]
fn flowing_state(amount: u8, falling: bool) -> BlockType {
    if falling {
        BlockType::WaterFalling
    } else if amount == 0 {
        BlockType::Air
    } else if amount >= 8 {
        BlockType::Water
    } else {
        BlockType::water_with_level(8 - amount)
    }
}

/// `canPassThroughWall` в упрощённом виде: клетка не твёрдая и может
/// содержать воду.
#[inline]
fn can_pass_through(block: BlockType) -> bool {
    can_hold_water(block)
}

/// Как клетка под водой влияет на поиск перепада (slope-find):
/// 0 — перепад (воздух/трава), 1 — можно искать путь дальше
/// (твёрдая опора или вода), 2 — путь закрыт.
#[inline]
fn slope_below_kind(block: BlockType) -> u8 {
    if is_water_replaceable(block) {
        0
    } else if block.is_collision_solid() || block.is_water() {
        1
    } else {
        2
    }
}

/// Клетки, которые нужно перепроверить после изменения блока
/// `(wx, wy, wz)` с `old` на `new`: вода в радиусе поиска перепада и
/// клетки вокруг неё.
pub(super) fn water_cells_to_recheck_after_edit<F>(
    get: &F,
    wx: i32,
    wy: i32,
    wz: i32,
    old: BlockType,
    new: BlockType,
) -> Vec<[i32; 3]>
where
    F: Fn(i32, i32, i32) -> BlockType,
{
    // Изменения самой воды (постановка/снятие источника, течение, водопад)
    // и так ставят в очередь свою клетку и соседей через apply_single_block.
    // Дополнительный широкий перепровод нужен только правкам рельефа:
    // камень/земля/песок меняют проходимость slope-поиска и опору для воды.
    if old.is_water() || new.is_water() {
        return Vec::new();
    }
    let path_changed = can_hold_water(old) != can_hold_water(new);
    let support_changed = slope_below_kind(old) != slope_below_kind(new);
    if !path_changed && !support_changed {
        return Vec::new();
    }

    let radius = WATER_SLOPE_DISTANCE as i32;
    let mut cells = Vec::new();
    for (dy, changed) in [(0, path_changed), (1, support_changed)] {
        if !changed {
            continue;
        }
        let y = wy + dy;
        if y < 0 || y >= CHUNK_HEIGHT as i32 {
            continue;
        }
        for dx in -radius..=radius {
            let remaining = radius - dx.abs();
            for dz in -remaining..=remaining {
                let x = wx + dx;
                let z = wz + dz;
                if !get(x, y, z).is_water() {
                    continue;
                }
                for (ox, oy, oz) in NEIGHBOR_OFFSETS {
                    cells.push([x + ox, y + oy, z + oz]);
                }
            }
        }
    }
    cells
}

/// `isWaterHole`: под клеткой можно провести воду вниз (там воздух/трава,
/// вода или другой проходимый блок; для воды — любая вода).
fn is_water_hole<F>(get: &F, x: i32, y: i32, z: i32) -> bool
where
    F: Fn(i32, i32, i32) -> BlockType,
{
    if y <= 0 {
        return false;
    }
    can_pass_through(get(x, y - 1, z))
}

/// Сколько горизонтальных соседей — источники воды (для бесконечного
/// источника и растекания источника у водопада).
fn source_neighbor_count<F>(get: &F, x: i32, y: i32, z: i32) -> u8
where
    F: Fn(i32, i32, i32) -> BlockType,
{
    let mut count = 0u8;
    for (dx, dz) in HORIZONTAL_DIRS {
        if get(x + dx, y, z + dz) == BlockType::Water {
            count += 1;
        }
    }
    count
}

/// `FlowingFluid.getNewLiquid`: каким должно стать состояние клетки по её
/// соседям. Источник остаётся источником (обрабатывается отдельно).
///
/// - 2+ соседних источника и твёрдая/источник опора снизу → новый источник;
/// - вода прямо сверху → падающий столб (`WaterFalling`);
/// - иначе уровень = максимальное количество воды у соседей минус 1
///   (0 → клетка пустеет).
fn new_liquid<F>(get: &F, x: i32, y: i32, z: i32) -> BlockType
where
    F: Fn(i32, i32, i32) -> BlockType,
{
    let mut max_amount = 0u8;
    let mut sources = 0u8;
    for (dx, dz) in HORIZONTAL_DIRS {
        let neighbor = get(x + dx, y, z + dz);
        if neighbor.is_water() {
            if neighbor == BlockType::Water {
                sources += 1;
            }
            max_amount = max_amount.max(water_amount(neighbor));
        }
    }
    if sources >= 2 {
        let below = if y > 0 {
            get(x, y - 1, z)
        } else {
            BlockType::Stone
        };
        if below.is_collision_solid() || below == BlockType::Water {
            return BlockType::Water;
        }
    }

    let above = if y + 1 < CHUNK_HEIGHT as i32 {
        get(x, y + 1, z)
    } else {
        BlockType::Air
    };
    if above.is_water() {
        return BlockType::WaterFalling;
    }

    let k = max_amount.saturating_sub(1);
    flowing_state(k, false)
}

/// `FlowingFluid.getSlopeDistance`: кратчайшее (в шагах) расстояние от
/// соседней клетки до «дыры» (клетки, под которой вода может уйти вниз),
/// не дальше 4 блоков. 1000 — перепад не найден.
fn slope_distance<F>(get: &F, x: i32, y: i32, z: i32, pass: u8, from_dir: usize) -> u16
where
    F: Fn(i32, i32, i32) -> BlockType,
{
    let mut lowest = 1000u16;
    for (idx, (dx, dz)) in HORIZONTAL_DIRS.into_iter().enumerate() {
        if idx == from_dir {
            continue;
        }
        let nx = x + dx;
        let nz = z + dz;
        let neighbor = get(nx, y, nz);
        // canPassThrough: не источник и клетка может держать воду.
        if neighbor == BlockType::Water || !can_pass_through(neighbor) {
            continue;
        }
        if is_water_hole(get, nx, y, nz) {
            return pass as u16;
        }
        if pass < WATER_SLOPE_DISTANCE {
            let j = slope_distance(get, nx, y, nz, pass + 1, idx ^ 1);
            if j < lowest {
                lowest = j;
            }
        }
    }
    lowest
}

/// `FlowingFluid.getSpread` + `spreadToSides`: куда и с каким уровнем
/// растекается вода из клетки по горизонтали. Возвращает изменения,
/// которые нужно применить к миру.
fn spread_to_sides_changes<F>(
    get: &F,
    x: i32,
    y: i32,
    z: i32,
    block: BlockType,
) -> Vec<([i32; 3], BlockType)>
where
    F: Fn(i32, i32, i32) -> BlockType,
{
    let amount = water_amount(block);
    let out_amount = if block == BlockType::WaterFalling {
        7
    } else {
        amount.saturating_sub(1)
    };
    if out_amount == 0 {
        return Vec::new();
    }

    let mut lowest = 1000u16;
    let mut chosen: [Option<BlockType>; 4] = [None; 4];
    for (idx, (dx, dz)) in HORIZONTAL_DIRS.into_iter().enumerate() {
        let nx = x + dx;
        let nz = z + dz;
        let neighbor = get(nx, y, nz);
        // canMaybePassThrough: не источник, клетка может держать воду.
        if neighbor == BlockType::Water || !can_pass_through(neighbor) {
            continue;
        }
        let new_state = new_liquid(get, nx, y, nz);
        if !new_state.is_water() {
            continue;
        }
        let score = if is_water_hole(get, nx, y, nz) {
            0
        } else {
            slope_distance(get, nx, y, nz, 1, idx ^ 1)
        };
        if score < lowest {
            chosen = [None; 4];
        }
        if score <= lowest {
            // canBeReplacedWith для воды по горизонтали: существующую воду
            // не заменяем (она обновится собственным тиком), воздух/траву — да.
            if !neighbor.is_water() {
                chosen[idx] = Some(new_state);
            }
            lowest = score;
        }
    }

    let mut out = Vec::new();
    for (idx, state) in chosen.into_iter().enumerate() {
        if let Some(state) = state {
            let (dx, dz) = HORIZONTAL_DIRS[idx];
            let pos = [x + dx, y, z + dz];
            if get(pos[0], pos[1], pos[2]) != state {
                out.push((pos, state));
            }
        }
    }
    out
}

/// `FlowingFluid.spread`: вода сначала пытается уйти вниз (становясь
/// падающим столбом), а если снизу опора — растекается в стороны.
/// Падающий столб в воздухе в стороны не растекается; источник у водопада
/// растекается, только если рядом 3+ источника (как в Minecraft).
fn water_spread_changes<F>(
    get: &F,
    x: i32,
    y: i32,
    z: i32,
    block: BlockType,
) -> Vec<([i32; 3], BlockType)>
where
    F: Fn(i32, i32, i32) -> BlockType,
{
    let mut out = Vec::new();
    let below = if y > 0 {
        get(x, y - 1, z)
    } else {
        BlockType::Stone
    };
    // canMaybePassThrough вниз: не источник, клетка проходима.
    if below != BlockType::Water && can_pass_through(below) {
        let new_below = new_liquid(get, x, y - 1, z);
        // canBeReplacedWith(DOWN) + canHoldSpecificFluid: вода заменяет
        // только не-воду (воздух/траву), но не существующую воду.
        if !below.is_water() && new_below.is_water() {
            out.push(([x, y - 1, z], new_below));
            if source_neighbor_count(get, x, y, z) >= 3 {
                out.extend(spread_to_sides_changes(get, x, y, z, block));
            }
            return out;
        }
    }

    if block == BlockType::Water || !is_water_hole(get, x, y, z) {
        out.extend(spread_to_sides_changes(get, x, y, z, block));
    }
    out
}

/// Вычисляет новое состояние клетки воды/воздуха/травы за один тик.
/// Источник остаётся источником всегда; остальные клетки получают
/// состояние из `new_liquid` (уровень от соседей, водопад от воды сверху,
/// бесконечный источник, исчезновение без питания).
fn next_water_update<F>(get: &F, x: i32, y: i32, z: i32, block: BlockType) -> WaterChange
where
    F: Fn(i32, i32, i32) -> BlockType,
{
    if block == BlockType::Water {
        return WaterChange::Keep;
    }
    if !block.is_water() && !is_water_replaceable(block) {
        return WaterChange::Keep;
    }
    let new = new_liquid(get, x, y, z);
    if new == block {
        WaterChange::Keep
    } else if new == BlockType::Air {
        WaterChange::Remove
    } else {
        WaterChange::Set(new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    struct TestFluid {
        blocks: HashMap<[i32; 3], BlockType>,
        queue: Vec<[i32; 3]>,
    }

    impl TestFluid {
        fn new() -> Self {
            Self {
                blocks: HashMap::new(),
                queue: Vec::new(),
            }
        }

        fn get(&self, x: i32, y: i32, z: i32) -> BlockType {
            if y < 0 || y >= CHUNK_HEIGHT as i32 {
                return BlockType::Air;
            }
            self.blocks
                .get(&[x, y, z])
                .copied()
                .unwrap_or(BlockType::Air)
        }

        fn set_raw(&mut self, x: i32, y: i32, z: i32, block: BlockType) {
            if block == BlockType::Air {
                self.blocks.remove(&[x, y, z]);
            } else {
                self.blocks.insert([x, y, z], block);
            }
        }

        fn activate(&mut self, x: i32, y: i32, z: i32) {
            for (dx, dy, dz) in NEIGHBOR_OFFSETS {
                let p = [x + dx, y + dy, z + dz];
                if !self.queue.contains(&p) {
                    self.queue.push(p);
                }
            }
        }

        /// Аналог `World::apply_single_block` для тестов: меняет блок и ставит
        /// в срочную очередь изменённую клетку с соседями и клетки, которые
        /// перепроверяет `water_cells_to_recheck_after_edit`.
        fn apply_edit(&mut self, x: i32, y: i32, z: i32, block: BlockType) {
            let old = self.get(x, y, z);
            if old == block {
                return;
            }
            self.set_raw(x, y, z, block);
            let cells = water_cells_to_recheck_after_edit(
                &|gx, gy, gz| self.get(gx, gy, gz),
                x,
                y,
                z,
                old,
                block,
            );
            self.activate(x, y, z);
            for p in cells {
                if !self.queue.contains(&p) {
                    self.queue.push(p);
                }
            }
        }

        fn tick(&mut self) -> usize {
            let current = std::mem::take(&mut self.queue);
            let mut changed = 0;
            for [x, y, z] in current {
                let block = self.get(x, y, z);
                if !block.is_water() {
                    continue;
                }
                let change = next_water_update(&|gx, gy, gz| self.get(gx, gy, gz), x, y, z, block);
                let current_block = match change {
                    WaterChange::Keep => block,
                    WaterChange::Remove => {
                        self.set_raw(x, y, z, BlockType::Air);
                        self.activate(x, y, z);
                        changed += 1;
                        BlockType::Air
                    }
                    WaterChange::Set(t) => {
                        if t != block {
                            self.set_raw(x, y, z, t);
                            self.activate(x, y, z);
                            changed += 1;
                        }
                        t
                    }
                };
                if !current_block.is_water() {
                    continue;
                }
                let changes = water_spread_changes(
                    &|gx, gy, gz| self.get(gx, gy, gz),
                    x,
                    y,
                    z,
                    current_block,
                );
                for (pos, new_block) in changes {
                    if self.get(pos[0], pos[1], pos[2]) != new_block {
                        self.set_raw(pos[0], pos[1], pos[2], new_block);
                        self.activate(pos[0], pos[1], pos[2]);
                        changed += 1;
                    }
                }
            }
            changed
        }

        fn settle(&mut self, max_ticks: usize) {
            for _ in 0..max_ticks {
                if self.tick() == 0 && self.queue.is_empty() {
                    break;
                }
            }
        }
    }

    fn floor(f: &mut TestFluid, y: i32) {
        for x in -10..=10 {
            for z in -10..=10 {
                f.set_raw(x, y, z, BlockType::Stone);
            }
        }
    }

    #[test]
    fn source_spreads_to_level_seven_and_stops() {
        let mut f = TestFluid::new();
        floor(&mut f, 0);
        f.set_raw(0, 1, 0, BlockType::Water);
        f.activate(0, 1, 0);
        f.settle(20);
        assert_eq!(f.get(0, 1, 0), BlockType::Water);
        for dist in 1..=7i32 {
            assert_eq!(
                f.get(dist, 1, 0),
                BlockType::water_with_level(dist as u8),
                "уровень на расстоянии {dist}"
            );
        }
        assert_eq!(f.get(8, 1, 0), BlockType::Air);
        // Вода растекается во все стороны.
        assert_eq!(f.get(0, 1, 7), BlockType::Water7);
        assert_eq!(f.get(-7, 1, 0), BlockType::Water7);
    }

    /// Точная геометрия из интеграционного теста: платформа с ямой, источник
    /// и первая клетка течения. Ловит место, где течение обрывается.
    #[test]
    fn flow_reaches_the_cell_next_to_the_first_level() {
        let mut f = TestFluid::new();
        for x in -4..=4 {
            for z in -4..=4 {
                f.set_raw(x, 81, z, BlockType::Stone);
            }
        }
        f.set_raw(4, 81, 0, BlockType::Air);
        f.set_raw(0, 82, 0, BlockType::Water);
        f.set_raw(1, 82, 0, BlockType::Water1);

        let get = |gx: i32, gy: i32, gz: i32| f.get(gx, gy, gz);
        let change = next_water_update(&get, 2, 82, 0, BlockType::Air);
        assert_eq!(change, WaterChange::Set(BlockType::Water2));
    }

    /// Пологий склон: поверхность падает на 1 блок каждые 3 блока вдоль +x.
    /// Вода с вершины должна сползти вниз, а не остаться лужей на месте.
    #[test]
    fn water_flows_down_a_gentle_slope() {
        let mut f = TestFluid::new();
        let height_at = |x: i32| 8 - ((x + 12) / 3);
        for x in -12..=12 {
            for z in -12..=12 {
                for y in 0..=height_at(x) {
                    f.set_raw(x, y, z, BlockType::Stone);
                }
            }
        }

        let source_y = height_at(0) + 1;
        f.set_raw(0, source_y, 0, BlockType::Water);
        f.activate(0, source_y, 0);
        f.settle(150);

        let mut lowest = source_y;
        let mut total = 0u32;
        for x in -12..=12 {
            for z in -12..=12 {
                for y in 1..=source_y {
                    if f.get(x, y, z).is_water() {
                        total += 1;
                        lowest = lowest.min(y);
                    }
                }
            }
        }
        assert!(total > 1, "вода не разлилась вообще: {total} блоков");
        assert!(
            lowest < source_y,
            "вода не стекла вниз по склону: самая низкая клетка y={lowest}, \
             источник y={source_y}, блоков воды {total}"
        );
    }

    #[test]
    fn water_prefers_drop_and_forms_falling_column() {
        // Платформа на высоте 5 с обрывом в x >= 3; источник на x = 0.
        // Вода должна течь к обрыву, падать столбом до пола и растекаться.
        let mut f = TestFluid::new();
        for x in -8..=8 {
            for z in -8..=8 {
                f.set_raw(x, 0, z, BlockType::Stone);
            }
        }
        for x in -8..=2 {
            for z in -8..=8 {
                f.set_raw(x, 5, z, BlockType::Stone);
            }
        }
        // Борта канала вдоль z=±1, чтобы поток шёл одной полосой по z=0.
        for x in -2..=2 {
            f.set_raw(x, 6, 1, BlockType::Stone);
            f.set_raw(x, 6, -1, BlockType::Stone);
        }
        f.set_raw(0, 6, 0, BlockType::Water);
        f.activate(0, 6, 0);
        f.settle(80);

        // На платформе вода течёт к обрыву: x=1 уровень 1, x=2 уровень 2.
        assert_eq!(f.get(1, 6, 0), BlockType::Water1);
        assert_eq!(f.get(2, 6, 0), BlockType::Water2);
        // Над самым обрывом вода ещё течёт уровнем 3 (как в Minecraft),
        // а падающий столб начинается на клетку ниже — до самого пола.
        assert_eq!(f.get(3, 6, 0), BlockType::Water3);
        for y in 1..=5 {
            assert_eq!(
                f.get(3, y, 0),
                BlockType::WaterFalling,
                "падающий столб на y={y}"
            );
        }
        // Нижняя клетка столба растекается уровнем 1 по полу (y=1).
        assert_eq!(f.get(2, 1, 0), BlockType::Water1);
        assert_eq!(f.get(4, 1, 0), BlockType::Water1);
        assert_eq!(f.get(3, 1, 1), BlockType::Water1);
        assert_eq!(f.get(3, 0, 0), BlockType::Stone);
    }

    #[test]
    fn terrain_edit_rechecks_water_within_slope_radius() {
        let mut f = TestFluid::new();
        for x in -6..=6 {
            for z in -6..=6 {
                f.set_raw(x, 1, z, BlockType::Stone);
            }
        }
        for x in -5..=5 {
            f.set_raw(x, 2, 0, BlockType::Water3);
        }
        // Вода далеко за пределами радиуса поиска перепада.
        f.set_raw(6, 2, 0, BlockType::Water3);
        let get = |gx: i32, gy: i32, gz: i32| f.get(gx, gy, gz);

        // Яма в опоре на 4 блока в стороне: вода на том же уровне в радиусе 4
        // должна попасть в перепровод, а на расстоянии 6 — нет.
        let cells =
            water_cells_to_recheck_after_edit(&get, 0, 1, 0, BlockType::Stone, BlockType::Air);
        assert!(cells.contains(&[4, 2, 0]), "вода в радиусе 4 пропущена");
        assert!(cells.contains(&[-4, 2, 0]), "вода в радиусе 4 пропущена");
        assert!(
            cells.contains(&[0, 3, 0]),
            "сосед клетки воды тоже должен перепроверяться"
        );
        assert!(
            !cells.contains(&[6, 2, 0]),
            "вода за пределами радиуса поиска перепада не нужна"
        );

        // Правки, не меняющие проходимость и опору, перепровод не запускают.
        assert!(water_cells_to_recheck_after_edit(
            &get,
            0,
            1,
            0,
            BlockType::Stone,
            BlockType::Dirt,
        )
        .is_empty());
        // Изменение самой воды обрабатывается обычной очередью соседей.
        assert!(water_cells_to_recheck_after_edit(
            &get,
            0,
            2,
            0,
            BlockType::Water3,
            BlockType::Air,
        )
        .is_empty());
    }

    #[test]
    fn digging_a_hole_in_a_side_branch_redirects_water_into_it() {
        let mut f = TestFluid::new();
        // Пол до x = 4; восточнее — обрыв, к которому вода уже течёт.
        for x in -2..=4 {
            for z in -2..=6 {
                f.set_raw(x, 0, z, BlockType::Stone);
            }
        }
        // Коридор вдоль +x: стены по z = -1 и z = 1 (кроме проёма в
        // боковой тупик при x = 2) и тупик сзади.
        for x in 0..=4 {
            for y in 1..=2 {
                f.set_raw(x, y, -1, BlockType::Stone);
            }
        }
        for x in [0, 1, 3, 4] {
            for y in 1..=2 {
                f.set_raw(x, y, 1, BlockType::Stone);
            }
        }
        f.set_raw(-1, 1, 0, BlockType::Stone);
        f.set_raw(-1, 2, 0, BlockType::Stone);
        // Боковой тупик с потолком: (2,1,1) и (2,1,2) — воздух, но под
        // ними пока твёрдый пол, поэтому вода сюда не заходит.
        for x in [1, 3] {
            for z in 1..=2 {
                f.set_raw(x, 1, z, BlockType::Stone);
                f.set_raw(x, 2, z, BlockType::Stone);
            }
        }
        f.set_raw(2, 2, 1, BlockType::Stone);
        f.set_raw(2, 2, 2, BlockType::Stone);
        f.set_raw(2, 1, 3, BlockType::Stone);
        f.set_raw(2, 2, 3, BlockType::Stone);

        f.set_raw(0, 1, 0, BlockType::Water);
        f.activate(0, 1, 0);
        f.settle(100);
        assert!(f.get(3, 1, 0).is_water(), "вода должна дойти до развилки");
        assert_eq!(f.get(2, 1, 1), BlockType::Air, "боковой тупик был сухим");
        assert_eq!(f.get(2, 1, 2), BlockType::Air, "боковой тупик был сухим");

        // Копаем яму в полу тупика: для развилки (2,1,0) перепад в тупике
        // оказывается ближе восточного обрыва, хотя сама правка в стороне.
        // Перепровод обязан поставить русло и тупик в очередь.
        f.apply_edit(2, 0, 2, BlockType::Air);
        assert!(
            f.queue.contains(&[2, 1, 1]),
            "перепровод не поставил клетку русла в очередь"
        );
        f.settle(160);

        assert!(
            f.get(2, 1, 1).is_water(),
            "вода не свернула в боковой тупик"
        );
        assert!(f.get(2, 1, 2).is_water(), "вода не дошла до ямы");
        assert!(
            f.get(2, 0, 2).is_water(),
            "вода не упала в вырытую яму: {:?}",
            f.get(2, 0, 2)
        );
        assert_eq!(f.get(0, 1, 0), BlockType::Water, "источник остаётся");

        // Яма должна оставаться заполненной: течение не может «погаснуть»
        // и заново наполнять её циклами.
        f.settle(60);
        assert_eq!(f.get(2, 0, 2), BlockType::WaterFalling);
        assert!(f.get(2, 1, 2).is_water());
        assert!(f.get(2, 1, 1).is_water());
    }

    #[test]
    fn digging_under_flow_makes_it_fall_into_the_hole() {
        let mut f = TestFluid::new();
        floor(&mut f, 0);
        f.set_raw(0, 1, 0, BlockType::Water);
        f.activate(0, 1, 0);
        f.settle(80);
        assert!(f.get(4, 1, 0).is_water());

        // Яма в опоре ровно под течением в 4 блоках от источника.
        f.apply_edit(4, 0, 0, BlockType::Air);
        f.settle(160);

        assert!(
            f.get(4, 0, 0).is_water(),
            "вода не упала в вырытую яму: {:?}",
            f.get(4, 0, 0)
        );
        assert_eq!(
            f.get(0, 1, 0),
            BlockType::Water,
            "источник не должен исчезнуть"
        );
    }

    #[test]
    fn falling_water_fills_shaft_and_spreads_at_bottom() {
        let mut f = TestFluid::new();
        for x in -6..=6 {
            for z in -6..=6 {
                f.set_raw(x, 0, z, BlockType::Stone);
            }
        }
        // Колодец со стенами до высоты 6, источник на самом верху.
        for y in 2..=6 {
            for x in -1..=1i32 {
                for z in -1..=1i32 {
                    if x == 0 && z == 0 {
                        continue;
                    }
                    // Оставляем стены кольцом x=±1 / z=±1.
                    if x.abs() == 1 || z.abs() == 1 {
                        f.set_raw(x, y, z, BlockType::Stone);
                    }
                }
            }
        }
        f.set_raw(0, 6, 0, BlockType::Water);
        f.activate(0, 6, 0);
        f.settle(80);
        for y in 1..=5 {
            assert_eq!(
                f.get(0, y, 0),
                BlockType::WaterFalling,
                "падающий столб на y={y}"
            );
        }
        // Посреди падения вода не растекается в стороны (стены на y>=2,
        // поэтому проверяем клетки над полом за пределами колодца).
        assert_eq!(f.get(2, 3, 0), BlockType::Air);
        // На полу (y=1) вода растекается из нижней клетки столба.
        assert_eq!(
            f.get(1, 1, 0).water_level(),
            Some(1),
            "дно водопада даёт соседям уровень 1"
        );
        assert_eq!(f.get(0, 1, 1).water_level(), Some(1));
        assert_eq!(f.get(1, 1, 1).water_level(), Some(2));
        assert_eq!(f.get(0, 0, 0), BlockType::Stone);
    }

    #[test]
    fn infinite_source_forms_between_two_sources_on_solid_ground() {
        let mut f = TestFluid::new();
        floor(&mut f, 0);
        f.set_raw(0, 1, 0, BlockType::Water);
        f.set_raw(2, 1, 0, BlockType::Water);
        f.activate(0, 1, 0);
        f.activate(2, 1, 0);
        f.settle(10);
        assert_eq!(f.get(1, 1, 0), BlockType::Water);
    }

    #[test]
    fn water_disappears_after_source_removed() {
        let mut f = TestFluid::new();
        floor(&mut f, 0);
        f.set_raw(0, 1, 0, BlockType::Water);
        f.activate(0, 1, 0);
        f.settle(20);
        assert!(f.get(3, 1, 0).is_water());
        // Убираем источник: вся текущая вода должна исчезнуть.
        f.set_raw(0, 1, 0, BlockType::Air);
        f.activate(0, 1, 0);
        f.settle(30);
        let remaining: Vec<_> = f
            .blocks
            .iter()
            .filter(|(_, b)| b.is_water())
            .map(|(p, b)| (*p, *b))
            .collect();
        assert!(
            remaining.is_empty(),
            "осталась вода без источника: {remaining:?}"
        );
        // Ни одна клетка не должна была бесконечно переставляться.
        assert!(f.tick() == 0);
        let _ = HashSet::<[i32; 3]>::new();
    }
    #[test]
    fn water_current_points_downstream_and_down_falling_column() {
        let mut blocks = HashMap::new();
        for x in -2..=6 {
            for z in -2..=2 {
                blocks.insert([x, 0, z], BlockType::Stone);
            }
        }
        for x in -2..=6 {
            for y in 1..=3 {
                blocks.insert([x, y, -1], BlockType::Stone);
                blocks.insert([x, y, 1], BlockType::Stone);
            }
        }
        blocks.insert([-1, 1, 0], BlockType::Stone);
        blocks.insert([0, 1, 0], BlockType::Water);
        blocks.insert([1, 1, 0], BlockType::Water1);
        blocks.insert([2, 1, 0], BlockType::Water2);
        // Явно очищаем клетку под падающим столбом от сгенерированного мира.
        blocks.insert([5, 2, 0], BlockType::Air);
        blocks.insert([5, 3, 0], BlockType::WaterFalling);
        let world = World::new(blocks);

        let current = world.water_current_at(Vec3::new(0.5, 1.5, 0.5));
        assert!(
            current.x > 0.9,
            "течение должно идти на восток: {current:?}"
        );
        assert!(
            current.z.abs() < 1e-4,
            "бокового течения быть не должно: {current:?}"
        );
        assert_eq!(current.y, 0.0);

        let falling = world.water_current_at(Vec3::new(5.5, 3.5, 0.5));
        assert_eq!(
            falling,
            Vec3::new(0.0, -1.0, 0.0),
            "падающий столб в воздухе тянет вниз"
        );
    }

    #[test]
    fn source_without_support_keeps_feeding_the_waterfall() {
        let mut f = TestFluid::new();
        floor(&mut f, 0);
        f.set_raw(0, 1, 0, BlockType::Water);
        // Убираем опору под источником: в Minecraft источник не иссякает —
        // он остаётся источником и питает водопад под собой.
        f.set_raw(0, 0, 0, BlockType::Air);
        f.activate(0, 1, 0);
        f.settle(10);
        assert_eq!(
            f.get(0, 1, 0),
            BlockType::Water,
            "источник без опоры должен остаться источником"
        );
        assert_eq!(
            f.get(0, 0, 0),
            BlockType::WaterFalling,
            "под источником должен начаться водопад"
        );
    }

    #[test]
    fn sand_column_falls_as_a_single_piece() {
        let mut blocks = HashMap::new();
        blocks.insert([0, 0, 0], BlockType::Stone);
        for y in 5..=7 {
            blocks.insert([0, y, 0], BlockType::Sand);
        }
        let get = |x: i32, y: i32, z: i32| -> BlockType {
            if y < 0 || y >= CHUNK_HEIGHT as i32 {
                return BlockType::Air;
            }
            blocks.get(&[x, y, z]).copied().unwrap_or(BlockType::Air)
        };

        // Вся колонна сдвигается вниз на один блок за один тик.
        assert_eq!(
            World::sand_fall_moves(&get, 0, 5, 0),
            vec![
                ([0, 5, 0], [0, 4, 0]),
                ([0, 6, 0], [0, 5, 0]),
                ([0, 7, 0], [0, 6, 0]),
            ],
            "колонна должна падать целиком, а не по блоку за тик"
        );
        // Песок, стоящий на опоре, не двигается.
        assert!(World::sand_fall_moves(&get, 0, 1, 0).is_empty());
        // Там, где песка нет, двигаться нечему.
        assert!(World::sand_fall_moves(&|_, _, _| BlockType::Air, 0, 5, 0).is_empty());
        // Колонна останавливается у чужого блока сверху.
        let capped = |x: i32, y: i32, z: i32| -> BlockType {
            if y == 7 {
                BlockType::Stone
            } else {
                get(x, y, z)
            }
        };
        assert_eq!(
            World::sand_fall_moves(&capped, 0, 5, 0),
            vec![([0, 5, 0], [0, 4, 0]), ([0, 6, 0], [0, 5, 0])],
            "чужой блок сверху обрывает колонну"
        );
    }

    #[test]
    fn loaded_chunk_schedules_flow_and_falling_sand() {
        let mut chunk = Chunk::generate(0, 0);
        // Текущая вода должна продолжить течь после загрузки.
        chunk.set_block(1, 10, 1, BlockType::Water3);
        // Источник на опоре стабилен и не требует тика.
        chunk.set_block(2, 10, 2, BlockType::Stone);
        chunk.set_block(2, 11, 2, BlockType::Water);
        // Источник без опоры утекает вниз.
        chunk.set_block(3, 10, 3, BlockType::Air);
        chunk.set_block(3, 11, 3, BlockType::Water);
        // Песок без опоры падает, песок на опоре — нет.
        chunk.set_block(4, 19, 4, BlockType::Air);
        chunk.set_block(4, 20, 4, BlockType::Sand);
        chunk.set_block(5, 19, 5, BlockType::Stone);
        chunk.set_block(5, 20, 5, BlockType::Sand);
        // Воздух, граничащий с водой, и воздух без воды рядом.
        chunk.set_block(1, 10, 2, BlockType::Air);
        chunk.set_block(8, CHUNK_HEIGHT - 2, 8, BlockType::Air);

        let air = |_x: i32, _y: i32, _z: i32| BlockType::Air;
        let cells: HashSet<[i32; 3]> = World::collect_fluid_cells(&chunk, 0, 0, &air)
            .into_iter()
            .collect();

        assert!(
            cells.contains(&[1, 10, 1]),
            "текущая вода должна получить тик"
        );
        assert!(
            !cells.contains(&[2, 11, 2]),
            "источник на опоре не должен тикать"
        );
        assert!(
            cells.contains(&[3, 11, 3]),
            "источник без опоры должен получить тик (водопад)"
        );
        assert!(
            !cells.contains(&[3, 10, 3]),
            "воздух под источником сам по себе не тикает: воду туда ставит течение"
        );
        assert!(cells.contains(&[4, 20, 4]), "песок без опоры должен упасть");
        assert!(
            !cells.contains(&[5, 20, 5]),
            "песок на опоре не должен падать"
        );
        assert!(
            !cells.contains(&[1, 10, 2]),
            "воздух рядом с водой не тикает: вода растекается из своей клетки"
        );
        assert!(
            !cells.contains(&[8, CHUNK_HEIGHT as i32 - 2, 8]),
            "воздух без воды рядом не должен тикать"
        );
    }
}
