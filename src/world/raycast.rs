use super::World;
use glam::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct RaycastHit {
    pub block: [i32; 3],
    pub normal: [i32; 3],
}

impl World {
    pub fn raycast(&self, origin: Vec3, direction: Vec3, max_dist: f32) -> Option<RaycastHit> {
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
            if self.get_block(x, y, z).is_selectable() {
                return Some(RaycastHit {
                    block: [x, y, z],
                    normal,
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
