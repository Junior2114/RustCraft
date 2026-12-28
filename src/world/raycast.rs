use super::World;
use glam::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct RaycastHit {
    pub block: [i32; 3],
    pub normal: [i32; 3],
    /// Расстояние от начала луча до точки входа в блок.
    pub dist: f32,
    /// Точка попадания в мировых координатах (нужна для петель двери
    /// и половины люка при установке).
    pub point: Vec3,
}

/// Пересечение луча с параллелепипедом. Возвращает расстояние до входа
/// и нормаль грани, через которую луч вошёл.
fn ray_box(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<(f32, [i32; 3])> {
    let mut t_near = 0.0_f32;
    let mut t_far = f32::INFINITY;
    let mut normal = [0_i32; 3];
    for axis in 0..3 {
        if dir[axis].abs() < 1e-8 {
            if origin[axis] < min[axis] || origin[axis] > max[axis] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / dir[axis];
        let mut t1 = (min[axis] - origin[axis]) * inv;
        let mut t2 = (max[axis] - origin[axis]) * inv;
        let mut sign = -1_i32;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
            sign = 1;
        }
        if t1 > t_near {
            t_near = t1;
            normal = [0; 3];
            normal[axis] = sign;
        }
        if t2 < t_far {
            t_far = t2;
        }
        if t_near > t_far {
            return None;
        }
    }
    Some((t_near, normal))
}

impl World {
    /// Обычный прицельный луч: останавливается на первом блоке, по которому
    /// можно целиться. Воду он пропускает — по ней нельзя бить и ставить блоки.
    pub fn raycast(&self, origin: Vec3, direction: Vec3, max_dist: f32) -> Option<RaycastHit> {
        self.raycast_where(origin, direction, max_dist, false)
    }

    /// Луч, останавливающийся и на воде. Нужен ведру: пустое ведро должно
    /// попасть в источник воды, пока прицел смотрит сквозь неё на дно.
    pub fn raycast_touching_water(
        &self,
        origin: Vec3,
        direction: Vec3,
        max_dist: f32,
    ) -> Option<RaycastHit> {
        self.raycast_where(origin, direction, max_dist, true)
    }

    fn raycast_where(
        &self,
        origin: Vec3,
        direction: Vec3,
        max_dist: f32,
        stop_on_water: bool,
    ) -> Option<RaycastHit> {
        let dir = direction.normalize_or_zero();
        if dir == Vec3::ZERO {
            return None;
        }

        let mut x = origin.x.floor() as i32;
        let mut y = origin.y.floor() as i32;
        let mut z = origin.z.floor() as i32;

        let step_x = if dir.x > 0.0 {
            1
        } else if dir.x < 0.0 {
            -1
        } else {
            0
        };
        let step_y = if dir.y > 0.0 {
            1
        } else if dir.y < 0.0 {
            -1
        } else {
            0
        };
        let step_z = if dir.z > 0.0 {
            1
        } else if dir.z < 0.0 {
            -1
        } else {
            0
        };

        let t_delta_x = if dir.x != 0.0 {
            (1.0 / dir.x).abs()
        } else {
            f32::INFINITY
        };
        let t_delta_y = if dir.y != 0.0 {
            (1.0 / dir.y).abs()
        } else {
            f32::INFINITY
        };
        let t_delta_z = if dir.z != 0.0 {
            (1.0 / dir.z).abs()
        } else {
            f32::INFINITY
        };

        let mut t_max_x = if dir.x > 0.0 {
            ((x as f32 + 1.0) - origin.x) * t_delta_x
        } else if dir.x < 0.0 {
            (origin.x - x as f32) * t_delta_x
        } else {
            f32::INFINITY
        };

        let mut t_max_y = if dir.y > 0.0 {
            ((y as f32 + 1.0) - origin.y) * t_delta_y
        } else if dir.y < 0.0 {
            (origin.y - y as f32) * t_delta_y
        } else {
            f32::INFINITY
        };

        let mut t_max_z = if dir.z > 0.0 {
            ((z as f32 + 1.0) - origin.z) * t_delta_z
        } else if dir.z < 0.0 {
            (origin.z - z as f32) * t_delta_z
        } else {
            f32::INFINITY
        };

        let mut normal = [0_i32, 0_i32, 0_i32];
        let mut dist = 0.0;

        while dist <= max_dist {
            let block = self.get_block(x, y, z);
            if block.is_door() || block.is_trapdoor() {
                // Дверь и люк — тонкие панели: луч должен попадать в само
                // полотно, а не в пустую часть клетки (как в Minecraft).
                let state = self.get_state(x, y, z);
                let b = if block.is_door() {
                    crate::block::door_box(block.is_door_open(), state)
                } else {
                    crate::block::trapdoor_box(block.is_trapdoor_open(), state)
                };
                let min = Vec3::new(
                    x as f32 + b.min[0],
                    y as f32 + b.min[1],
                    z as f32 + b.min[2],
                );
                let max = Vec3::new(
                    x as f32 + b.max[0],
                    y as f32 + b.max[1],
                    z as f32 + b.max[2],
                );
                if let Some((t, hit_normal)) = ray_box(origin, dir, min, max) {
                    if t <= max_dist {
                        return Some(RaycastHit {
                            block: [x, y, z],
                            normal: hit_normal,
                            dist: t,
                            point: origin + dir * t,
                        });
                    }
                }
            } else if block.is_selectable() || (stop_on_water && block.is_water()) {
                return Some(RaycastHit {
                    block: [x, y, z],
                    normal,
                    dist,
                    point: origin + dir * dist,
                });
            }

            if t_max_x < t_max_y {
                if t_max_x < t_max_z {
                    x += step_x;
                    dist = t_max_x;
                    t_max_x += t_delta_x;
                    normal = [-step_x, 0, 0];
                } else {
                    z += step_z;
                    dist = t_max_z;
                    t_max_z += t_delta_z;
                    normal = [0, 0, -step_z];
                }
            } else if t_max_y < t_max_z {
                y += step_y;
                dist = t_max_y;
                t_max_y += t_delta_y;
                normal = [0, -step_y, 0];
            } else {
                z += step_z;
                dist = t_max_z;
                t_max_z += t_delta_z;
                normal = [0, 0, -step_z];
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::BlockType;
    use std::collections::HashMap;

    /// Вода не должна мешать обычному прицелу, но ведро обязано в неё попадать:
    /// иначе пустое ведро не находит источник, лежащий под водой.
    #[test]
    fn water_ray_stops_on_water_while_normal_ray_passes_through() {
        let mut world = World::new(HashMap::new());
        // Правится только `modified_blocks`: `get_block` читает его раньше
        // чанков, поэтому тесту не нужны GPU и загруженный мир.
        for z in -3..=4 {
            world.modified_blocks.insert([0, 64, z], BlockType::Air);
            world.modified_blocks.insert([0, 63, z], BlockType::Stone);
        }
        world.modified_blocks.insert([0, 64, 0], BlockType::Water);
        world.modified_blocks.insert([0, 64, 1], BlockType::Stone);

        let origin = Vec3::new(0.5, 64.5, -2.5);
        let direction = Vec3::new(0.0, 0.0, 1.0);

        assert_eq!(
            world
                .raycast_touching_water(origin, direction, 10.0)
                .map(|hit| hit.block),
            Some([0, 64, 0]),
            "ведро должно целиться в источник воды"
        );
        assert_eq!(
            world.raycast(origin, direction, 10.0).map(|hit| hit.block),
            Some([0, 64, 1]),
            "обычный прицел пропускает воду и берёт блок за ней"
        );
        // Расстояние до первой преграды — 2.5 блока (z от -2.5 до 0.0).
        let hit = world
            .raycast_touching_water(origin, direction, 10.0)
            .expect("луч должен попасть в воду");
        assert!(
            (hit.dist - 2.5).abs() < 1e-3,
            "расстояние до блока воды: {}",
            hit.dist
        );
    }
}
