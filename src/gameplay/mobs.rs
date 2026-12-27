use super::mob_models::{append_chicken, append_cow, append_sheep};
use crate::{block::BlockType, cube::Vertex, world::World};
use glam::Vec3;
use wgpu::util::DeviceExt;

const MAX_MOBS: usize = if cfg!(target_os = "android") { 32 } else { 64 };
/// Один моб — до 8–12 коробок по 6 граней (4 вершины на грань).
const MAX_MOB_QUADS: usize = MAX_MOBS * 96;
/// Сколько мобов стараемся держать рядом с игроком.
const NEARBY_MOBS_TARGET: usize = 16;
/// Гравитация в блоках/с² (как в Minecraft: 0.08 блока за тик²).
const GRAVITY: f32 = 32.0;
/// Скорость прыжка: хватает, чтобы запрыгнуть на 1 блок.
const JUMP_SPEED: f32 = 8.5;
/// Высота шага мобов, как в Minecraft (0.6 блока).
const STEP_HEIGHT: f32 = 0.6;
/// Падение курицы медленное, как в Minecraft.
const CHICKEN_FALL_SPEED: f32 = -3.0;

/// Виды мобов.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MobKind {
    Sheep,
    Cow,
    Chicken,
}

impl MobKind {
    pub const ALL: [Self; 3] = [Self::Sheep, Self::Cow, Self::Chicken];

    /// Моб, который создаётся яйцом спавна.
    pub const fn from_spawn_egg(block: BlockType) -> Option<Self> {
        match block {
            BlockType::SheepSpawnEgg => Some(Self::Sheep),
            BlockType::CowSpawnEgg => Some(Self::Cow),
            BlockType::ChickenSpawnEgg => Some(Self::Chicken),
            _ => None,
        }
    }

    /// Половина ширины хитбокса (ванильные размеры: овца и корова 0.9,
    /// курица 0.4).
    #[inline]
    const fn half_width(self) -> f32 {
        match self {
            Self::Sheep => 0.45,
            Self::Cow => 0.45,
            Self::Chicken => 0.2,
        }
    }

    /// Высота хитбокса (ванильные размеры: овца 1.3, корова 1.4, курица 0.7).
    #[inline]
    const fn height(self) -> f32 {
        match self {
            Self::Sheep => 1.3,
            Self::Cow => 1.4,
            Self::Chicken => 0.7,
        }
    }

    #[inline]
    const fn walk_speed(self) -> f32 {
        match self {
            Self::Sheep => 1.1,
            Self::Cow => 1.0,
            Self::Chicken => 1.25,
        }
    }

    /// Гравитация вида: курица падает медленнее.
    #[inline]
    const fn gravity(self) -> f32 {
        match self {
            Self::Chicken => 16.0,
            _ => GRAVITY,
        }
    }

    /// Начальная скорость прыжка: хватает ровно на 1 блок.
    #[inline]
    const fn jump_speed(self) -> f32 {
        match self {
            Self::Chicken => 6.2,
            _ => JUMP_SPEED,
        }
    }

    /// Максимальная скорость падения.
    #[inline]
    const fn terminal_fall(self) -> f32 {
        match self {
            Self::Chicken => CHICKEN_FALL_SPEED,
            _ => -40.0,
        }
    }

    /// Здоровье моба, как в Minecraft: овца 8, корова 10, курица 4.
    #[inline]
    const fn max_health(self) -> u8 {
        match self {
            Self::Sheep => 8,
            Self::Cow => 10,
            Self::Chicken => 4,
        }
    }

    /// Что выпадает при убийстве моба.
    #[inline]
    pub(crate) const fn drop_item(self) -> BlockType {
        match self {
            Self::Sheep => BlockType::Mutton,
            Self::Cow => BlockType::Beef,
            Self::Chicken => BlockType::RawChicken,
        }
    }
}

struct Mob {
    kind: MobKind,
    pos: Vec3,
    vel: Vec3,
    yaw: f32,
    target_yaw: f32,
    walk_phase: f32,
    walking: bool,
    wander_timer: f32,
    on_ground: bool,
    sheared: bool,
    wool_timer: f32,
    anim_time: f32,
    /// Здоровье моба; при нуле моб погибает.
    health: u8,
    /// Сколько секунд моб ещё убегает после удара.
    flee_timer: f32,
    /// Сколько секунд моб остаётся красным после удара (как в Minecraft).
    hurt_timer: f32,
    /// Время с начала предсмертной анимации; 0 — моб жив (или ещё не ранен насмерть).
    death_timer: f32,
}

/// Множитель скорости, пока моб убегает после удара.
const FLEE_SPEED_MULT: f32 = 2.5;
/// Длительность красной вспышки урона, секунд.
const HURT_FLASH_TIME: f32 = 0.5;
/// Цветовой множитель вспышки урона: гасим зелёный и синий, красный остаётся.
const HURT_TINT: [f32; 4] = [1.0, 0.25, 0.25, 1.0];
/// Сколько секунд длится предсмертная анимация (как 20 тиков в Minecraft).
const DEATH_TIME: f32 = 1.0;
/// Умирающий моб красный, как при вспышке урона в Minecraft.
const DEATH_TINT: [f32; 4] = [1.0, 0.12, 0.12, 1.0];

/// Угол заваливания моба на бок при смерти (радианы).
///
/// Как в Minecraft: тело поворачивается на 90° за первые ~0.6 с и
/// остаётся лежать, пока не исчезнет.
pub(super) fn death_roll_angle(death_timer: f32) -> f32 {
    if death_timer <= 0.0 {
        return 0.0;
    }
    let f = ((death_timer * 20.0 - 1.0) / 20.0 * 1.6).clamp(0.0, 1.0);
    f * std::f32::consts::FRAC_PI_2
}

/// Вертикальное движение моба (гравитация и приземление на твёрдый блок).
fn step_vertical(
    kind: MobKind,
    pos: &mut Vec3,
    vel: &mut Vec3,
    on_ground: &mut bool,
    dt: f32,
    world: &World,
) {
    vel.y = (vel.y - kind.gravity() * dt).max(kind.terminal_fall());
    let next_y = pos.y + vel.y * dt;
    if !MobSystem::collides(kind, Vec3::new(pos.x, next_y, pos.z), world) {
        pos.y = next_y;
        *on_ground = false;
    } else {
        if vel.y < 0.0 {
            let mut y = next_y;
            let old_y = pos.y;
            let mut tries = 0;
            while tries < 8
                && y < old_y
                && MobSystem::collides(kind, Vec3::new(pos.x, y, pos.z), world)
            {
                y = y.floor() + 1.0;
                tries += 1;
            }
            pos.y = y.min(old_y);
            *on_ground = true;
        }
        vel.y = 0.0;
    }
}

/// Стадо мобов: простая физика, блуждание, стрижка овец и спавн яйцами.
pub struct MobSystem {
    mobs: Vec<Mob>,
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub num_indices: u32,
    scratch_vertices: Vec<Vertex>,
    spawn_timer: f32,
    rng_state: u32,
}

#[inline]
fn next_rand(state: &mut u32) -> u32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    x
}

#[inline]
fn rand_f32(state: &mut u32) -> f32 {
    (next_rand(state) >> 8) as f32 / 16_777_216.0
}

/// Пересечение луча с AABB. Возвращает расстояние до входа (0, если начало внутри).
fn ray_aabb(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let mut t_min = 0.0_f32;
    let mut t_max = f32::INFINITY;
    for axis in 0..3 {
        let o = origin[axis];
        let d = dir[axis];
        let lo = min[axis];
        let hi = max[axis];
        if d.abs() < 1e-6 {
            if o < lo || o > hi {
                return None;
            }
        } else {
            let mut t0 = (lo - o) / d;
            let mut t1 = (hi - o) / d;
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
            }
            t_min = t_min.max(t0);
            t_max = t_max.min(t1);
            if t_min > t_max {
                return None;
            }
        }
    }
    Some(t_min)
}

impl MobSystem {
    pub fn new(device: &wgpu::Device) -> Self {
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Mobs Vertex Buffer"),
            size: (MAX_MOB_QUADS * 4 * std::mem::size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut indices = Vec::with_capacity(MAX_MOB_QUADS * 6);
        for quad_idx in 0..MAX_MOB_QUADS as u32 {
            let base = quad_idx * 4;
            indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
        }
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Mobs Index Buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            mobs: Vec::with_capacity(MAX_MOBS),
            vertex_buffer,
            index_buffer,
            num_indices: 0,
            scratch_vertices: Vec::with_capacity(MAX_MOBS * 48),
            spawn_timer: 1.0,
            rng_state: 0x9E37_79B9,
        }
    }

    /// Заселяет окрестности спавна овцами, коровами и курицами на траве.
    pub fn spawn_initial(&mut self, world: &World, center: Vec3) {
        let plans = [
            (MobKind::Sheep, 4),
            (MobKind::Cow, 3),
            (MobKind::Chicken, 3),
        ];
        for (kind, count) in plans {
            let mut placed = 0;
            for _ in 0..40 {
                if placed >= count {
                    break;
                }
                let seed = next_rand(&mut self.rng_state);
                if let Some(pos) = Self::find_spawn_pos(world, center, seed) {
                    let yaw = (seed % 628) as f32 / 100.0;
                    self.push_mob(kind, pos, yaw);
                    placed += 1;
                }
            }
        }
    }

    fn push_mob(&mut self, kind: MobKind, pos: Vec3, yaw: f32) -> usize {
        let mob = Mob {
            kind,
            pos,
            vel: Vec3::ZERO,
            yaw,
            target_yaw: yaw,
            walk_phase: 0.0,
            walking: false,
            wander_timer: 0.1 + (yaw.abs() % 1.0),
            on_ground: true,
            sheared: false,
            wool_timer: 0.0,
            anim_time: yaw,
            health: kind.max_health(),
            flee_timer: 0.0,
            hurt_timer: 0.0,
            death_timer: 0.0,
        };
        if self.mobs.len() >= MAX_MOBS {
            // Заменяем самого дальнего моба: новые рядом с игроком важнее.
            let oldest = self
                .mobs
                .iter()
                .enumerate()
                .max_by(|a, b| {
                    a.1.pos
                        .distance_squared(pos)
                        .total_cmp(&b.1.pos.distance_squared(pos))
                })
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.mobs[oldest] = mob;
            return oldest;
        }
        self.mobs.push(mob);
        self.mobs.len() - 1
    }

    /// Создаёт моба в заданной точке (например, яйцом спавна).
    pub fn spawn_at(&mut self, kind: MobKind, pos: Vec3, yaw: f32) -> usize {
        let index = self.push_mob(kind, pos, yaw);
        // Не даём новому мобу появиться внутри игрока.
        self.mobs[index].walking = false;
        self.mobs[index].wander_timer = 0.5;
        index
    }

    /// Ищет траву с двумя свободными клетками сверху в кольце вокруг игрока.
    fn find_spawn_pos(world: &World, center: Vec3, seed: u32) -> Option<Vec3> {
        let angle = (seed & 0xFFFF) as f32 / 65536.0 * std::f32::consts::TAU;
        let dist = 8.0 + ((seed >> 16) & 0x7FFF) as f32 / 32768.0 * 28.0;
        let x = (center.x + angle.cos() * dist).floor() as i32;
        let z = (center.z + angle.sin() * dist).floor() as i32;
        let top = (center.y as i32 + 10).min(crate::chunk::CHUNK_MAX_Y - 3);
        let bottom = (center.y as i32 - 18).max(crate::chunk::CHUNK_MIN_Y);
        for y in (bottom..=top).rev() {
            if world.get_block(x, y, z) == BlockType::Grass
                && world.get_block(x, y + 1, z) == BlockType::Air
                && world.get_block(x, y + 2, z) == BlockType::Air
            {
                return Some(Vec3::new(x as f32 + 0.5, y as f32 + 1.0, z as f32 + 0.5));
            }
        }
        None
    }

    fn collides(kind: MobKind, pos: Vec3, world: &World) -> bool {
        let eps = 0.001;
        let hw = kind.half_width();
        let h = kind.height();
        let min_x = (pos.x - hw + eps).floor() as i32;
        let max_x = (pos.x + hw - eps).floor() as i32;
        let min_y = (pos.y + eps).floor() as i32;
        let max_y = (pos.y + h - eps).floor() as i32;
        let min_z = (pos.z - hw + eps).floor() as i32;
        let max_z = (pos.z + hw - eps).floor() as i32;
        for bx in min_x..=max_x {
            for by in min_y..=max_y {
                for bz in min_z..=max_z {
                    if world.is_solid(bx, by, bz) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Ближайший моб под прицелом луча: индекс и расстояние до него.
    pub fn ray_hit(&self, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<(usize, f32)> {
        let dir = dir.normalize_or_zero();
        if dir == Vec3::ZERO {
            return None;
        }
        let mut best = None;
        let mut best_t = max_dist;
        for (i, mob) in self.mobs.iter().enumerate() {
            if mob.death_timer > 0.0 {
                continue;
            }
            let hw = mob.kind.half_width();
            let h = mob.kind.height();
            let min = mob.pos - Vec3::new(hw, 0.0, hw);
            let max = mob.pos + Vec3::new(hw, h, hw);
            if let Some(t) = ray_aabb(origin, dir, min, max) {
                if t <= best_t {
                    best_t = t;
                    best = Some((i, t));
                }
            }
        }
        best
    }

    /// Наносит мобу удар: урон, отбрасывание и временная паника (моб
    /// убегает от игрока). Возвращает позицию и вид моба, если он погиб.
    pub fn attack(&mut self, index: usize, from_pos: Vec3, damage: u8) -> Option<(Vec3, MobKind)> {
        if index >= self.mobs.len() || self.mobs[index].death_timer > 0.0 {
            return None;
        }
        {
            let mob = &mut self.mobs[index];
            mob.health = mob.health.saturating_sub(damage);
            // Отбрасывание от игрока.
            let dx = mob.pos.x - from_pos.x;
            let dz = mob.pos.z - from_pos.z;
            let len = (dx * dx + dz * dz).sqrt();
            if len > 0.001 {
                mob.vel.x = dx / len * 5.0;
                mob.vel.z = dz / len * 5.0;
            }
            if mob.on_ground {
                mob.vel.y = 3.2;
                mob.on_ground = false;
            }
            mob.flee_timer = 6.0;
            mob.hurt_timer = HURT_FLASH_TIME;
            mob.wander_timer = 0.0;
            mob.walking = true;
            if mob.health == 0 {
                // Моб не исчезает сразу: он краснеет, заваливается на бок и
                // лежит на земле, как в Minecraft, а через секунду пропадает.
                mob.death_timer = 0.0001;
                mob.flee_timer = 0.0;
            }
            (mob.health == 0).then_some((mob.pos, mob.kind))
        }
    }

    /// Стрижёт овцу: снимает шерсть и возвращает её позицию для дропа.
    pub fn shear(&mut self, index: usize) -> Option<Vec3> {
        let mob = self.mobs.get_mut(index)?;
        if mob.kind != MobKind::Sheep || mob.sheared {
            return None;
        }
        mob.sheared = true;
        mob.wool_timer = 60.0;
        Some(mob.pos)
    }

    /// Блок впереди обрывается вниз больше чем на 3 блока или там вода.
    /// Как в Minecraft, животные не идут в пропасть и в воду.
    fn cliff_ahead(feet: Vec3, world: &World) -> bool {
        let x = feet.x.floor() as i32;
        let z = feet.z.floor() as i32;
        let y0 = feet.y.floor() as i32;
        if world.get_block(x, y0, z).is_water() || world.get_block(x, y0 - 1, z).is_water() {
            return true;
        }
        for dy in 0..=3 {
            if world.is_solid(x, y0 - dy, z) {
                return false;
            }
        }
        true
    }

    /// Двигает моб по оси с учётом шага 0.6 блока.
    fn move_axis(
        kind: MobKind,
        pos: &mut Vec3,
        axis: usize,
        delta: f32,
        on_ground: bool,
        world: &World,
    ) -> bool {
        if delta == 0.0 {
            return false;
        }
        let mut next = *pos;
        next[axis] += delta;
        if !Self::collides(kind, next, world) {
            *pos = next;
            return false;
        }
        if on_ground {
            // Шаг вверх, как в Minecraft: невысокое препятствие (до 0.6)
            // моб переступает без прыжка.
            let stepped = Vec3::new(pos.x, pos.y + STEP_HEIGHT, pos.z);
            let mut target = stepped;
            target[axis] += delta;
            if !Self::collides(kind, stepped, world) && !Self::collides(kind, target, world) {
                *pos = target;
                return false;
            }
        }
        true
    }

    /// Раздвигает мобов, если они пересекаются, и возвращает толчок игроку.
    fn separate(mobs: &mut [Mob], player_pos: Vec3, world: &World) -> Vec3 {
        let n = mobs.len();
        let mut deltas = vec![Vec3::ZERO; n];
        for i in 0..n {
            let a = &mobs[i];
            if a.death_timer > 0.0 {
                continue;
            }
            let ahw = a.kind.half_width();
            let ah = a.kind.height();
            for j in (i + 1)..n {
                let b = &mobs[j];
                if b.death_timer > 0.0 {
                    continue;
                }
                let bhw = b.kind.half_width();
                let bh = b.kind.height();
                if a.pos.y >= b.pos.y + bh || b.pos.y >= a.pos.y + ah {
                    continue;
                }
                let dx = a.pos.x - b.pos.x;
                let dz = a.pos.z - b.pos.z;
                let overlap_x = ahw + bhw - dx.abs();
                let overlap_z = ahw + bhw - dz.abs();
                if overlap_x <= 0.0 || overlap_z <= 0.0 {
                    continue;
                }
                if overlap_x < overlap_z {
                    let push = overlap_x * 0.5 * dx.signum();
                    deltas[i].x += push;
                    deltas[j].x -= push;
                } else {
                    let push = overlap_z * 0.5 * dz.signum();
                    deltas[i].z += push;
                    deltas[j].z -= push;
                }
            }
        }

        // Толчок от игрока (как столкновение сущностей в Minecraft).
        const PLAYER_HW: f32 = 0.3;
        const PLAYER_H: f32 = 1.8;
        let mut player_push = Vec3::ZERO;
        for i in 0..n {
            let mob = &mobs[i];
            if mob.death_timer > 0.0 {
                continue;
            }
            let mhw = mob.kind.half_width();
            let mh = mob.kind.height();
            if mob.pos.y >= player_pos.y + PLAYER_H || player_pos.y >= mob.pos.y + mh {
                continue;
            }
            let dx = mob.pos.x - player_pos.x;
            let dz = mob.pos.z - player_pos.z;
            let overlap_x = mhw + PLAYER_HW - dx.abs();
            let overlap_z = mhw + PLAYER_HW - dz.abs();
            if overlap_x <= 0.0 || overlap_z <= 0.0 {
                continue;
            }
            if overlap_x < overlap_z {
                let push = overlap_x * 0.5 * dx.signum();
                deltas[i].x += push;
                player_push.x -= push;
            } else {
                let push = overlap_z * 0.5 * dz.signum();
                deltas[i].z += push;
                player_push.z -= push;
            }
        }
        for (i, delta) in deltas.into_iter().enumerate() {
            if delta == Vec3::ZERO {
                continue;
            }
            let next = mobs[i].pos + delta;
            if !Self::collides(mobs[i].kind, next, world) {
                mobs[i].pos = next;
            }
        }
        player_push
    }

    /// Обновляет мобов. Возвращает горизонтальный толчок для игрока.
    pub fn update(
        &mut self,
        queue: &wgpu::Queue,
        dt: f32,
        world: &World,
        player_pos: Vec3,
    ) -> Vec3 {
        let mut seed = self.rng_state;

        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            self.spawn_timer = 2.5;
            self.mobs.retain(|mob| mob.pos.distance(player_pos) < 128.0);
            if self.mobs.len() < NEARBY_MOBS_TARGET {
                let s = next_rand(&mut seed);
                let kind = MobKind::ALL[(s % MobKind::ALL.len() as u32) as usize];
                if let Some(pos) = Self::find_spawn_pos(world, player_pos, s) {
                    let yaw = (s % 628) as f32 / 100.0;
                    self.push_mob(kind, pos, yaw);
                }
            }
        }

        for mob in &mut self.mobs {
            if mob.death_timer > 0.0 {
                // Предсмертная анимация: моб не ходит и не убегает, только
                // падает на землю; через DEATH_TIME его уберём из мира.
                mob.death_timer += dt;
                mob.vel.x *= (1.0 - 6.0 * dt).clamp(0.0, 1.0);
                mob.vel.z *= (1.0 - 6.0 * dt).clamp(0.0, 1.0);
                step_vertical(
                    mob.kind,
                    &mut mob.pos,
                    &mut mob.vel,
                    &mut mob.on_ground,
                    dt,
                    world,
                );
                mob.anim_time += dt;
                continue;
            }

            if mob.sheared {
                mob.wool_timer -= dt;
                if mob.wool_timer <= 0.0 {
                    mob.sheared = false;
                }
            }

            let to_player = player_pos - mob.pos;
            let player_dist = Vec3::new(to_player.x, 0.0, to_player.z).length();
            let fleeing = mob.flee_timer > 0.0;
            if fleeing {
                mob.flee_timer = (mob.flee_timer - dt).max(0.0);
            }
            if mob.hurt_timer > 0.0 {
                mob.hurt_timer = (mob.hurt_timer - dt).max(0.0);
            }

            mob.wander_timer -= dt;
            if fleeing {
                // Раненый моб временно убегает от игрока, как пассивные
                // животные в Minecraft. Направление чуть меняется, чтобы
                // он не бежал по одной прямой.
                mob.walking = true;
                if mob.wander_timer <= 0.0 && player_dist > 0.01 {
                    mob.wander_timer = 0.45;
                    let away_yaw = to_player.x.atan2(to_player.z);
                    let jitter = (rand_f32(&mut seed) - 0.5) * 0.9;
                    mob.target_yaw = away_yaw + jitter;
                }
            } else if mob.wander_timer <= 0.0 {
                mob.wander_timer = 1.5 + rand_f32(&mut seed) * 3.5;
                mob.walking = rand_f32(&mut seed) < 0.65;
                if mob.walking {
                    mob.target_yaw = rand_f32(&mut seed) * std::f32::consts::TAU;
                }
            }
            // Спокойный моб рядом с игроком поворачивается к нему, как в Minecraft.
            if !fleeing && !mob.walking && player_dist < 8.0 && player_dist > 0.01 {
                mob.target_yaw = (mob.pos.x - player_pos.x).atan2(mob.pos.z - player_pos.z);
            }

            let mut dyaw = mob.target_yaw - mob.yaw;
            while dyaw > std::f32::consts::PI {
                dyaw -= std::f32::consts::TAU;
            }
            while dyaw < -std::f32::consts::PI {
                dyaw += std::f32::consts::TAU;
            }
            mob.yaw += dyaw * (6.0 * dt).min(1.0);

            let dir = Vec3::new(-mob.yaw.sin(), 0.0, -mob.yaw.cos());
            let speed = mob.kind.walk_speed() * if fleeing { FLEE_SPEED_MULT } else { 1.0 };
            let mut wish = if mob.walking { dir * speed } else { Vec3::ZERO };

            // Не идём в обрыв или воду: разворачиваемся. В панике моб
            // оббегает препятствие вбок, не останавливаясь.
            if mob.walking && mob.on_ground {
                let ahead = Vec3::new(
                    mob.pos.x + dir.x * 0.65,
                    mob.pos.y,
                    mob.pos.z + dir.z * 0.65,
                );
                if Self::cliff_ahead(ahead, world) {
                    if fleeing {
                        let side = if rand_f32(&mut seed) < 0.5 {
                            std::f32::consts::FRAC_PI_2
                        } else {
                            -std::f32::consts::FRAC_PI_2
                        };
                        mob.target_yaw += side;
                        mob.yaw = mob.target_yaw;
                        mob.wander_timer = 0.35;
                    } else {
                        mob.target_yaw += std::f32::consts::PI;
                        mob.walking = false;
                        mob.wander_timer = 0.3;
                    }
                    wish = Vec3::ZERO;
                }
            }

            let blend = (if mob.on_ground { 8.0 } else { 2.5 } * dt).min(1.0);
            mob.vel.x += (wish.x - mob.vel.x) * blend;
            mob.vel.z += (wish.z - mob.vel.z) * blend;

            let blocked_x = Self::move_axis(
                mob.kind,
                &mut mob.pos,
                0,
                mob.vel.x * dt,
                mob.on_ground,
                world,
            );
            let blocked_z = Self::move_axis(
                mob.kind,
                &mut mob.pos,
                2,
                mob.vel.z * dt,
                mob.on_ground,
                world,
            );
            let blocked = blocked_x || blocked_z;
            if blocked {
                // Автопрыжок на препятствие в 1 блок, если сверху свободно.
                let step_free = !Self::collides(
                    mob.kind,
                    Vec3::new(mob.pos.x, mob.pos.y + 1.05, mob.pos.z),
                    world,
                );
                let ahead_x = mob.pos.x + dir.x * 0.35;
                let ahead_z = mob.pos.z + dir.z * 0.35;
                let top_free = !Self::collides(
                    mob.kind,
                    Vec3::new(ahead_x, mob.pos.y + 1.05, ahead_z),
                    world,
                );
                if mob.on_ground && step_free && top_free {
                    mob.vel.y = mob.kind.jump_speed();
                    mob.on_ground = false;
                    // Сохраняем движение вперёд, чтобы перелететь блок.
                    mob.vel.x = dir.x * speed;
                    mob.vel.z = dir.z * speed;
                } else {
                    mob.vel.x = 0.0;
                    mob.vel.z = 0.0;
                    if !mob.on_ground && mob.vel.y <= 0.0 {
                        mob.walking = false;
                        mob.wander_timer = mob.wander_timer.min(1.0);
                    }
                }
            }

            step_vertical(
                mob.kind,
                &mut mob.pos,
                &mut mob.vel,
                &mut mob.on_ground,
                dt,
                world,
            );

            let horiz = (mob.vel.x * mob.vel.x + mob.vel.z * mob.vel.z).sqrt();
            mob.walk_phase += horiz * dt * 4.0;
            mob.anim_time += dt;
        }
        self.rng_state = seed;

        // Убираем мобов, чья предсмертная анимация закончилась.
        self.mobs.retain(|mob| mob.death_timer < DEATH_TIME);

        let player_push = Self::separate(&mut self.mobs, player_pos, world);

        if self.mobs.is_empty() {
            self.num_indices = 0;
            return player_push;
        }

        let mut vertices = std::mem::take(&mut self.scratch_vertices);
        vertices.clear();
        for mob in &self.mobs {
            let dying = mob.death_timer > 0.0;
            let death_roll = if dying {
                death_roll_angle(mob.death_timer)
            } else {
                0.0
            };
            let moving = if dying {
                0.0
            } else {
                ((mob.vel.x * mob.vel.x + mob.vel.z * mob.vel.z).sqrt() / mob.kind.walk_speed())
                    .clamp(0.0, 1.0)
            };
            let first_vertex = vertices.len();
            match mob.kind {
                MobKind::Sheep => append_sheep(
                    &mut vertices,
                    mob.pos,
                    mob.yaw,
                    mob.walk_phase,
                    moving,
                    mob.sheared,
                    death_roll,
                ),
                MobKind::Cow => append_cow(
                    &mut vertices,
                    mob.pos,
                    mob.yaw,
                    mob.walk_phase,
                    moving,
                    death_roll,
                ),
                MobKind::Chicken => append_chicken(
                    &mut vertices,
                    mob.pos,
                    mob.yaw,
                    mob.walk_phase,
                    moving,
                    mob.anim_time,
                    mob.on_ground,
                    death_roll,
                ),
            }
            if dying {
                for vertex in &mut vertices[first_vertex..] {
                    vertex.tint = DEATH_TINT;
                }
            } else if mob.hurt_timer > 0.0 {
                for vertex in &mut vertices[first_vertex..] {
                    vertex.tint = HURT_TINT;
                }
            }
        }

        let max_verts = MAX_MOB_QUADS * 4;
        if vertices.len() > max_verts {
            vertices.truncate(max_verts);
        }
        self.num_indices = (vertices.len() / 4 * 6) as u32;
        if !vertices.is_empty() {
            queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        }
        self.scratch_vertices = vertices;
        player_push
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_intersects_sheep_box() {
        let min = Vec3::new(-0.45, 0.0, -0.45);
        let max = Vec3::new(0.45, 1.35, 0.45);
        let hit = ray_aabb(Vec3::new(0.0, 0.7, -3.0), Vec3::Z, min, max);
        assert!(hit.is_some());
        assert!((hit.unwrap() - 2.55).abs() < 1e-4);
        assert!(ray_aabb(Vec3::new(2.0, 0.7, -3.0), Vec3::Z, min, max).is_none());
        assert_eq!(
            ray_aabb(Vec3::new(0.0, 0.7, 0.0), Vec3::Z, min, max),
            Some(0.0)
        );
    }

    #[test]
    fn death_animation_tips_mob_to_its_side() {
        use std::f32::consts::FRAC_PI_2;
        assert_eq!(death_roll_angle(0.0), 0.0);
        // Сразу после смерти моб ещё почти стоит.
        assert!(death_roll_angle(0.05) < 0.25);
        // К концу анимации моб лежит на боку (90°).
        assert!((death_roll_angle(DEATH_TIME) - FRAC_PI_2).abs() < 1e-4);
        // Дальше угол не растёт.
        assert!((death_roll_angle(DEATH_TIME + 0.5) - FRAC_PI_2).abs() < 1e-4);
    }

    #[test]
    fn spawn_eggs_map_to_mob_kinds() {
        assert_eq!(
            MobKind::from_spawn_egg(BlockType::SheepSpawnEgg),
            Some(MobKind::Sheep)
        );
        assert_eq!(
            MobKind::from_spawn_egg(BlockType::CowSpawnEgg),
            Some(MobKind::Cow)
        );
        assert_eq!(
            MobKind::from_spawn_egg(BlockType::ChickenSpawnEgg),
            Some(MobKind::Chicken)
        );
        assert_eq!(MobKind::from_spawn_egg(BlockType::Shears), None);
    }
}
