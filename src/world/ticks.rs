use super::World;
use crate::{
    block::BlockType,
    chunk::{CHUNK_HEIGHT, CHUNK_SIZE},
};
use glam::Vec3;

const HORIZONTAL_DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
/// Наибольшее расстояние (в блоках), на котором текущая вода ищет перепад
/// вниз, как `getDropOff = 4` у воды в Minecraft.
const WATER_SLOPE_DISTANCE: u8 = 4;

impl World {
    pub fn tick_grass_growth(&mut self, device: &wgpu::Device, seed_tick: u32, elapsed_dt: f32) {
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
                self.apply_single_block(device, wx, wy, wz, BlockType::Dirt);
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
            self.apply_single_block(device, wx, wy, wz, BlockType::Grass);
        }
    }
}

impl World {
    /// Ставит в очередь клетку и шесть её соседей, если их чанки загружены.
    pub(super) fn schedule_fluid_neighborhood(&mut self, wx: i32, wy: i32, wz: i32) {
        for (dx, dy, dz) in [
            (0, 0, 0),
            (1, 0, 0),
            (-1, 0, 0),
            (0, 1, 0),
            (0, -1, 0),
            (0, 0, 1),
            (0, 0, -1),
        ] {
            let p = [wx + dx, wy + dy, wz + dz];
            if p[1] < 0 || p[1] >= CHUNK_HEIGHT as i32 {
                continue;
            }
            let cx = p[0].div_euclid(CHUNK_SIZE as i32);
            let cz = p[2].div_euclid(CHUNK_SIZE as i32);
            if self.chunks.contains_key(&(cx, cz)) && self.fluid_update_set.insert(p) {
                self.fluid_updates.push_back(p);
            }
        }
    }

    /// Один шаг симуляции воды и падающего песка. Ограничение `max_updates`
    /// не даёт большому водопаду подвесить кадр. Обновления, поставленные в
    /// очередь во время этого шага, выполняются на следующем шаге (как
    /// задержка тика жидкости в Minecraft).
    pub fn tick_fluids(&mut self, device: &wgpu::Device, max_updates: usize) {
        let batch = self.fluid_updates.len().min(max_updates);
        let mut current = Vec::with_capacity(batch);
        for _ in 0..batch {
            if let Some(pos) = self.fluid_updates.pop_front() {
                self.fluid_update_set.remove(&pos);
                current.push(pos);
            }
        }

        for [x, y, z] in current {
            let cx = x.div_euclid(CHUNK_SIZE as i32);
            let cz = z.div_euclid(CHUNK_SIZE as i32);
            if !self.chunks.contains_key(&(cx, cz)) {
                continue;
            }

            let block = self.get_block(x, y, z);
            if block == BlockType::Sand {
                if y > 0 {
                    let below = self.get_block(x, y - 1, z);
                    if below == BlockType::Air || below == BlockType::ShortGrass || below.is_water()
                    {
                        self.apply_single_block(device, x, y, z, BlockType::Air);
                        self.apply_single_block(device, x, y - 1, z, BlockType::Sand);
                    }
                }
                continue;
            }

            if block.is_water() || block == BlockType::Air || block == BlockType::ShortGrass {
                self.tick_water_cell(device, x, y, z, block);
            }
        }
    }

    fn tick_water_cell(&mut self, device: &wgpu::Device, x: i32, y: i32, z: i32, block: BlockType) {
        let change = next_water_update(&|wx, wy, wz| self.get_block(wx, wy, wz), x, y, z, block);
        match change {
            WaterChange::Keep => {}
            WaterChange::Remove => {
                if block.is_water() {
                    self.apply_single_block(device, x, y, z, BlockType::Air);
                }
            }
            WaterChange::Set(target) => {
                if block != target {
                    self.apply_single_block(device, x, y, z, target);
                }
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

#[inline]
fn can_hold_water(block: BlockType) -> bool {
    is_water_replaceable(block) || block.is_water()
}

/// Минимальное число горизонтальных шагов от клетки до края перепада
/// (клетки, под которой воздух/трава), не дальше `max_depth`.
fn distance_to_drop<F>(get: &F, x: i32, y: i32, z: i32, max_depth: u8) -> Option<u8>
where
    F: Fn(i32, i32, i32) -> BlockType,
{
    if is_water_replaceable(get(x, y - 1, z)) {
        return Some(0);
    }
    if max_depth == 0 {
        return None;
    }
    // Радиус поиска ограничен 4 блоками, поэтому посещённые клетки
    // помещаются в 9×9 битовую маску без аллокаций и O(n)-поиска.
    const R: i32 = 4;
    const W: i32 = 2 * R + 1;
    let bit = |gx: i32, gz: i32| -> u128 {
        let rx = gx - x + R;
        let rz = gz - z + R;
        if (0..W).contains(&rx) && (0..W).contains(&rz) {
            1u128 << (rx * W + rz)
        } else {
            0
        }
    };
    let mut frontier: [(i32, i32, u8); 81] = [(0, 0, 0); 81];
    let mut head = 0usize;
    let mut tail = 0usize;
    frontier[tail] = (x, z, 0);
    tail += 1;
    let mut visited = bit(x, z);

    while head < tail {
        let (cx, cz, depth) = frontier[head];
        head += 1;
        if depth >= max_depth {
            continue;
        }
        for (dx, dz) in HORIZONTAL_DIRS {
            let nx = cx + dx;
            let nz = cz + dz;
            let b = bit(nx, nz);
            if b == 0 || visited & b != 0 {
                continue;
            }
            visited |= b;
            let cell = get(nx, y, nz);
            if !can_hold_water(cell) {
                continue;
            }
            let below = get(nx, y - 1, nz);
            if is_water_replaceable(below) {
                return Some(depth + 1);
            }
            if !below.is_collision_solid() && !below.is_water() {
                continue;
            }
            if tail < frontier.len() {
                frontier[tail] = (nx, nz, depth + 1);
                tail += 1;
            }
        }
    }
    None
}

/// Битовая маска направлений от клетки к ближайшему перепаду в радиусе 4
/// блоков. Если перепада нет — вода растекается во все четыре стороны.
fn slope_flow_mask<F>(get: &F, x: i32, y: i32, z: i32) -> u8
where
    F: Fn(i32, i32, i32) -> BlockType,
{
    let mut best = u8::MAX;
    let mut mask = 0u8;
    for (idx, (dx, dz)) in HORIZONTAL_DIRS.into_iter().enumerate() {
        let nx = x + dx;
        let nz = z + dz;
        if !can_hold_water(get(nx, y, nz)) {
            continue;
        }
        let Some(dist) = distance_to_drop(get, nx, y, nz, WATER_SLOPE_DISTANCE.saturating_sub(1))
        else {
            continue;
        };
        if dist < best {
            best = dist;
            mask = 1 << idx;
        } else if dist == best {
            mask |= 1 << idx;
        }
    }
    if mask == 0 {
        0b1111
    } else {
        mask
    }
}

/// Может ли текущая вода из соседа `(nx, ny, nz)` растекаться в направлении
/// `dir_from_neighbor` (индекс в `HORIZONTAL_DIRS`).
fn neighbor_flows_along<F>(get: &F, nx: i32, ny: i32, nz: i32, dir_from_neighbor: usize) -> bool
where
    F: Fn(i32, i32, i32) -> BlockType,
{
    let neighbor = get(nx, ny, nz);
    if neighbor == BlockType::Water {
        return true;
    }
    if neighbor == BlockType::WaterFalling || !neighbor.is_water() {
        return false;
    }
    if is_water_replaceable(get(nx, ny - 1, nz)) {
        return false;
    }
    slope_flow_mask(get, nx, ny, nz) & (1 << dir_from_neighbor) != 0
}

/// Вычисляет новое состояние клетки воды/воздуха/травы за один тик.
/// Источник остаётся источником; текущая вода ищет ближайший путь к
/// перепаду, образует падающий столб, поддерживает бесконечные источники
/// (два соседних источника на опоре) и исчезает без питания.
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

    let below = if y > 0 {
        get(x, y - 1, z)
    } else {
        BlockType::Stone
    };
    let above = if y + 1 < CHUNK_HEIGHT as i32 {
        get(x, y + 1, z)
    } else {
        BlockType::Air
    };

    // Бесконечный источник: не менее двух горизонтальных источников и опора.
    let mut adjacent_sources = 0u8;
    for (dx, dz) in HORIZONTAL_DIRS {
        if get(x + dx, y, z + dz) == BlockType::Water {
            adjacent_sources += 1;
        }
    }
    let supported = below.is_collision_solid() || below.is_water();
    if adjacent_sources >= 2 && supported {
        return WaterChange::Set(BlockType::Water);
    }

    // Вода может течь вниз, если под клеткой нет коллизии (воздух, трава,
    // уже находящаяся там вода). Если снизу твёрдая опора — клетка держит
    // горизонтальный уровень или остаётся дном водопада.
    let below_open = !below.is_collision_solid();
    let above_is_water = above.is_water();

    // Горизонтальное питание: источник и упавший столб дают уровень 1,
    // текущая вода — уровень+1, если её slope-поиск ведёт в нашу сторону.
    let mut desired_level: Option<u8> = None;
    for (idx, (dx, dz)) in HORIZONTAL_DIRS.into_iter().enumerate() {
        let nx = x + dx;
        let nz = z + dz;
        let neighbor = get(nx, y, nz);
        let candidate = if neighbor == BlockType::Water {
            1
        } else if neighbor == BlockType::WaterFalling {
            // Падающий столб не растекается в воздухе, только коснувшись
            // твёрдой опоры или войдя в обычную воду (не в другой падающий
            // столб). Иначе середина водопада «приземлялась» бы на столб
            // под собой и давала уровень 1 соседям наверху.
            let nb_below = get(nx, y - 1, nz);
            let landed = nb_below.is_collision_solid()
                || (nb_below.is_water() && nb_below != BlockType::WaterFalling);
            if !landed {
                continue;
            }
            1
        } else if neighbor.is_water() {
            let level = neighbor.water_level().unwrap_or(7);
            let nb_below = get(nx, y - 1, nz);
            let neighbor_supported = nb_below.is_collision_solid() || nb_below.is_water();
            if !neighbor_supported || level >= 7 {
                continue;
            }
            // Противоположное направление от соседа к текущей клетке.
            let dir_from_neighbor = idx ^ 1;
            if !neighbor_flows_along(get, nx, y, nz, dir_from_neighbor) {
                continue;
            }
            level + 1
        } else {
            continue;
        };
        desired_level = Some(desired_level.map_or(candidate, |cur| cur.min(candidate)));
    }

    if below_open {
        if above_is_water || desired_level.is_some() {
            return WaterChange::Set(BlockType::WaterFalling);
        }
        return if block.is_water() {
            WaterChange::Remove
        } else {
            WaterChange::Keep
        };
    }

    // Снизу твёрдая опора. Вода сверху образует нижнюю клетку падающего
    // столба (она же растекается в стороны уровнем 1). Иначе клетка просто
    // получает минимальный горизонтальный уровень.
    if above_is_water {
        return WaterChange::Set(BlockType::WaterFalling);
    }

    match desired_level {
        Some(level) => WaterChange::Set(BlockType::water_with_level(level.min(7))),
        None if block.is_water() => WaterChange::Remove,
        None => WaterChange::Keep,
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
            for (dx, dy, dz) in [
                (0, 0, 0),
                (1, 0, 0),
                (-1, 0, 0),
                (0, 1, 0),
                (0, -1, 0),
                (0, 0, 1),
                (0, 0, -1),
            ] {
                let p = [x + dx, y + dy, z + dz];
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
                if !(block.is_water() || block == BlockType::Air || block == BlockType::ShortGrass)
                {
                    continue;
                }
                let change = next_water_update(&|gx, gy, gz| self.get(gx, gy, gz), x, y, z, block);
                let target = match change {
                    WaterChange::Keep => continue,
                    WaterChange::Remove => BlockType::Air,
                    WaterChange::Set(t) => t,
                };
                if target != block {
                    self.set_raw(x, y, z, target);
                    self.activate(x, y, z);
                    changed += 1;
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
        // За обрывом — падающий столб до самого пола.
        for y in 1..=6 {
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
}
