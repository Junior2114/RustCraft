use super::{
    CameraPerspective, GameMode, Player, EYE_HEIGHT_NORMAL, EYE_HEIGHT_SNEAK, GRAVITY, JUMP_SPEED,
    PLAYER_HALF_WIDTH, PLAYER_HEIGHT, SNEAK_SPEED, SPRINT_SPEED, WALK_SPEED,
};
use crate::world::World;
use glam::Vec3;

impl Player {
    fn collides_with_world(pos: Vec3, world: &World) -> bool {
        let eps = 0.001;
        let min_x = (pos.x - PLAYER_HALF_WIDTH + eps).floor() as i32;
        let max_x = (pos.x + PLAYER_HALF_WIDTH - eps).floor() as i32;
        let min_y = (pos.y + eps).floor() as i32;
        let max_y = (pos.y + PLAYER_HEIGHT - eps).floor() as i32;
        let min_z = (pos.z - PLAYER_HALF_WIDTH + eps).floor() as i32;
        let max_z = (pos.z + PLAYER_HALF_WIDTH - eps).floor() as i32;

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

    /// Блок лестницы, в который упирается игрок (с запасом ниже ног,
    /// чтобы можно было удержаться у верхнего края и перелезть на стену).
    fn ladder_at(pos: Vec3, world: &World) -> Option<crate::block::BlockType> {
        let eps = 0.001;
        let min_x = (pos.x - PLAYER_HALF_WIDTH + eps).floor() as i32;
        let max_x = (pos.x + PLAYER_HALF_WIDTH - eps).floor() as i32;
        let min_y = (pos.y - 0.25 + eps).floor() as i32;
        let max_y = (pos.y + PLAYER_HEIGHT - eps).floor() as i32;
        let min_z = (pos.z - PLAYER_HALF_WIDTH + eps).floor() as i32;
        let max_z = (pos.z + PLAYER_HALF_WIDTH - eps).floor() as i32;

        for bx in min_x..=max_x {
            for by in min_y..=max_y {
                for bz in min_z..=max_z {
                    let block = world.get_block(bx, by, bz);
                    if block.is_ladder() {
                        return Some(block);
                    }
                }
            }
        }
        None
    }

    // Проверка опоры под ногами (защита от падения с края на Shift)
    fn has_ground_support(pos: Vec3, world: &World) -> bool {
        let eps = 0.001;
        let check_y = (pos.y - 0.05).floor() as i32;
        let min_x = (pos.x - PLAYER_HALF_WIDTH + eps).floor() as i32;
        let max_x = (pos.x + PLAYER_HALF_WIDTH - eps).floor() as i32;
        let min_z = (pos.z - PLAYER_HALF_WIDTH + eps).floor() as i32;
        let max_z = (pos.z + PLAYER_HALF_WIDTH - eps).floor() as i32;

        for bx in min_x..=max_x {
            for bz in min_z..=max_z {
                if world.is_solid(bx, check_y, bz) {
                    return true;
                }
            }
        }
        false
    }

    /// Находится ли объём игрока в воде (хотя бы одна клетка в воде).
    fn touches_water(pos: Vec3, world: &World) -> bool {
        let eps = 0.001;
        let min_x = (pos.x - PLAYER_HALF_WIDTH + eps).floor() as i32;
        let max_x = (pos.x + PLAYER_HALF_WIDTH - eps).floor() as i32;
        let min_y = (pos.y + eps).floor() as i32;
        let max_y = (pos.y + PLAYER_HEIGHT - eps).floor() as i32;
        let min_z = (pos.z - PLAYER_HALF_WIDTH + eps).floor() as i32;
        let max_z = (pos.z + PLAYER_HALF_WIDTH - eps).floor() as i32;
        for bx in min_x..=max_x {
            for by in min_y..=max_y {
                for bz in min_z..=max_z {
                    if world.get_block(bx, by, bz).is_water() {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn update(
        &mut self,
        dt: f32,
        world: &World,
        base_fov_deg: f32,
        view_bobbing: bool,
        game_mode: GameMode,
    ) {
        if self.hurt_timer > 0.0 {
            self.hurt_timer = (self.hurt_timer - dt).max(0.0);
        }
        if self.eat_timer > 0.0 {
            self.eat_timer = (self.eat_timer - dt).max(0.0);
        }
        if self.eating && self.health == 0 {
            self.stop_eating();
        }
        self.fall_impact = None;
        self.update_hurt_camera(game_mode);

        if game_mode == GameMode::Survival && self.health > 0 {
            // Голод медленно тратится, пока игрок жив.
            if self.hunger > 0 {
                self.hunger_timer += dt;
                if self.hunger_timer >= super::HUNGER_DRAIN_SECONDS {
                    self.hunger_timer = 0.0;
                    self.hunger = self.hunger.saturating_sub(1);
                }
            } else {
                self.hunger_timer = 0.0;
                self.starvation_timer += dt;
                if self.starvation_timer >= super::STARVATION_DAMAGE_SECONDS {
                    self.starvation_timer = 0.0;
                    // Голод в Minecraft не снижается бронёй.
                    self.damage_ignoring_armor(1, game_mode);
                }
            }

            // Регенерация только при сытости, как в Minecraft.
            if self.health < self.max_health && self.hunger >= super::REGEN_MIN_HUNGER {
                self.regen_timer += dt;
                if self.regen_timer >= super::REGEN_SECONDS {
                    self.regen_timer = 0.0;
                    self.health += 1;
                }
            } else {
                self.regen_timer = 0.0;
            }
        } else {
            self.regen_timer = 0.0;
            self.hunger_timer = 0.0;
            self.starvation_timer = 0.0;
        }

        let mut forward_input = 0.0f32;
        if self.forward_pressed {
            forward_input += 1.0;
        }
        if self.backward_pressed {
            forward_input -= 1.0;
        }

        let mut strafe_input = 0.0f32;
        if self.right_pressed {
            strafe_input += 1.0;
        }
        if self.left_pressed {
            strafe_input -= 1.0;
        }

        // Сенсорная крестовина работает как аналоговый стик
        forward_input = (forward_input + self.touch_move[1]).clamp(-1.0, 1.0);
        strafe_input = (strafe_input + self.touch_move[0]).clamp(-1.0, 1.0);
        let jump_held = self.jump_pressed || self.touch_jump;
        let in_water = game_mode != GameMode::Spectator
            && !self.is_flying
            && Self::touches_water(self.position, world);
        self.in_water = in_water;
        self.head_in_water = in_water
            && world
                .get_block(
                    self.position.x.floor() as i32,
                    (self.position.y + self.current_eye_height).floor() as i32,
                    self.position.z.floor() as i32,
                )
                .is_water();

        let forward = self.camera.forward_flat();
        let right = self.camera.right();
        let mut move_dir = forward * forward_input + right * strafe_input;
        if move_dir.length_squared() > 0.0001 {
            move_dir = move_dir.normalize();
        }

        if game_mode == GameMode::Spectator {
            self.is_flying = true;
            self.fall_distance = 0.0;
            let mult = self.spectator_speed.clamp(0.25, 4.0);
            let sprinting = self.is_sprinting || self.touch_sprint;
            let spec_speed = if sprinting { 22.0 } else { 12.0 } * mult;

            let mut vertical_input = 0.0f32;
            if jump_held {
                vertical_input += 1.0;
            }
            if self.is_sneaking {
                vertical_input -= 1.0;
            }

            let target_vel = move_dir * spec_speed;
            let blend = (10.0 * dt).min(1.0);
            self.velocity.x += (target_vel.x - self.velocity.x) * blend;
            self.velocity.z += (target_vel.z - self.velocity.z) * blend;
            self.velocity.y += ((vertical_input * 10.0 * mult) - self.velocity.y) * blend;

            self.position += self.velocity * dt;
            self.on_ground = false;
            self.limb_swing = 0.0;

            let target_fov = if sprinting {
                base_fov_deg + 10.0
            } else {
                base_fov_deg
            };
            self.camera.fovy += (target_fov.to_radians() - self.camera.fovy) * (12.0 * dt).min(1.0);
            self.camera.invert_view = self.perspective == CameraPerspective::ThirdPersonFront;

            let eye = self.position + Vec3::new(0.0, EYE_HEIGHT_NORMAL, 0.0);
            self.camera.position = match self.perspective {
                CameraPerspective::FirstPerson => eye,
                CameraPerspective::ThirdPersonBack => {
                    eye - self.camera.forward() * 4.0 + Vec3::new(0.0, 0.35, 0.0)
                }
                CameraPerspective::ThirdPersonFront => {
                    eye + self.camera.forward() * 4.0 + Vec3::new(0.0, 0.35, 0.0)
                }
            };
            return;
        }

        if game_mode != GameMode::Creative {
            self.is_flying = false;
        }
        if self.is_flying {
            self.fall_distance = 0.0;
        }

        if (self.sprint_key_pressed || self.touch_sprint)
            && forward_input > 0.0
            && (!self.is_sneaking || self.is_flying)
        {
            self.is_sprinting = true;
        }
        if forward_input <= 0.0 || (self.is_sneaking && !self.is_flying) {
            self.is_sprinting = false;
        }

        let ground_block = if self.on_ground && !self.is_flying {
            world.get_block(
                self.position.x.floor() as i32,
                (self.position.y - 0.05).floor() as i32,
                self.position.z.floor() as i32,
            )
        } else {
            crate::block::BlockType::Air
        };

        let path_speed_mult = if ground_block == crate::block::BlockType::CompactedDirt {
            1.35
        } else {
            1.0
        };

        let mut target_speed = if self.is_flying {
            // Скорости полёта в креативе как в Minecraft: 10.92 и 21.78 блока/с.
            if self.is_sprinting {
                21.78
            } else {
                10.92
            }
        } else if self.is_sneaking {
            SNEAK_SPEED * path_speed_mult
        } else if self.is_sprinting {
            SPRINT_SPEED * path_speed_mult
        } else {
            WALK_SPEED * path_speed_mult
        };
        // В воде движение заметно медленнее, как в Minecraft.
        if in_water {
            target_speed *= 0.52;
        }
        let target_vel = move_dir * target_speed;

        let accel = if self.is_flying {
            10.0
        } else if in_water {
            7.0
        } else if self.on_ground {
            18.0
        } else {
            5.5
        };
        let blend = (accel * dt).min(1.0);
        self.velocity.x += (target_vel.x - self.velocity.x) * blend;
        self.velocity.z += (target_vel.z - self.velocity.z) * blend;

        if self.is_flying {
            let mut vertical_input = 0.0f32;
            if jump_held {
                vertical_input += 1.0;
            }
            if self.is_sneaking {
                vertical_input -= 1.0;
            }
            let target_vy = vertical_input * 8.2;
            self.velocity.y += (target_vy - self.velocity.y) * (10.0 * dt).min(1.0);
        } else if in_water {
            // Плавание: удержание прыжка поднимает вверх, без ввода игрок
            // медленно погружается; падение гасится водой.
            self.fall_distance = 0.0;
            if jump_held {
                self.velocity.y += 24.0 * dt;
                if self.velocity.y > 3.2 {
                    self.velocity.y = 3.2;
                }
            } else {
                self.velocity.y -= GRAVITY * 0.28 * dt;
                if self.velocity.y < -2.2 {
                    self.velocity.y = -2.2;
                }
            }
            self.velocity.y *= 1.0 - (2.2 * dt).min(1.0);
        } else {
            if jump_held && self.on_ground {
                self.velocity.y = JUMP_SPEED;
                self.on_ground = false;
                if self.is_sprinting {
                    self.velocity.x += forward.x * 1.1;
                    self.velocity.z += forward.z * 1.1;
                }
            }
            self.velocity.y -= GRAVITY * dt;
        }

        // Течение воды подталкивает игрока (к перепаду/вдоль потока, а в
        // падающем столбе — вниз). В стоячей воде вектор течения нулевой.
        if in_water {
            let current = world.water_current_at(self.position + Vec3::new(0.0, 0.5, 0.0));
            if current != Vec3::ZERO {
                self.velocity += current * 4.5 * dt;
                if self.velocity.y < -3.5 {
                    self.velocity.y = -3.5;
                }
            }
        }

        // Лазание по лестнице: прыжок или движение в стену поднимают игрока,
        // без ввода он медленно соскальзывает вниз.
        if !self.is_flying {
            if let Some(ladder) = Self::ladder_at(self.position, world) {
                self.fall_distance = 0.0;
                let facing = ladder.ladder_facing().unwrap_or((0, 1));
                let wall = Vec3::new(-facing.0 as f32, 0.0, -facing.1 as f32);
                let pressing_into_wall = move_dir.dot(wall) > 0.35;
                if jump_held || (forward_input > 0.0 && pressing_into_wall) {
                    self.velocity.y = 2.6;
                    self.on_ground = false;
                } else if self.velocity.y < -1.8 {
                    self.velocity.y = -1.8;
                }
            }
        }

        // 1. Ось X
        let next_x = Vec3::new(
            self.position.x + self.velocity.x * dt,
            self.position.y,
            self.position.z,
        );
        if !Self::collides_with_world(next_x, world) {
            if !self.is_flying
                && self.is_sneaking
                && self.on_ground
                && !Self::has_ground_support(next_x, world)
            {
                self.velocity.x = 0.0;
            } else {
                self.position.x = next_x.x;
            }
        } else {
            self.velocity.x = 0.0;
            self.is_sprinting = false;
        }

        // 2. Ось Z
        let next_z = Vec3::new(
            self.position.x,
            self.position.y,
            self.position.z + self.velocity.z * dt,
        );
        if !Self::collides_with_world(next_z, world) {
            if !self.is_flying
                && self.is_sneaking
                && self.on_ground
                && !Self::has_ground_support(next_z, world)
            {
                self.velocity.z = 0.0;
            } else {
                self.position.z = next_z.z;
            }
        } else {
            self.velocity.z = 0.0;
            self.is_sprinting = false;
        }

        // 3. Ось Y
        let prev_y = self.position.y;
        let was_on_ground = self.on_ground;
        let next_y = Vec3::new(
            self.position.x,
            self.position.y + self.velocity.y * dt,
            self.position.z,
        );
        if !Self::collides_with_world(next_y, world) {
            self.position.y = next_y.y;
            self.on_ground = false;
            if !self.is_flying && !in_water && self.position.y < prev_y {
                self.fall_distance += prev_y - self.position.y;
            }
        } else {
            if self.velocity.y < 0.0 {
                let fall = self.fall_distance;
                self.on_ground = true;
                if !was_on_ground && !self.is_flying && !in_water && fall > 0.0 {
                    self.fall_impact = Some(fall);
                }
                if !was_on_ground && !self.is_flying && !in_water && fall > 3.0 {
                    // В Minecraft урон от падения — ceil(расстояние - 3),
                    // и броня его не уменьшает.
                    let dmg = (fall - 3.0).ceil() as u8;
                    if self.damage_ignoring_armor(dmg, game_mode) {
                        self.update_hurt_camera(game_mode);
                    }
                }
                self.fall_distance = 0.0;
                if self.is_flying {
                    self.is_flying = false;
                    self.is_sneaking = false;
                }
            }
            self.velocity.y = 0.0;
        }

        let target_fov = if self.is_sprinting {
            base_fov_deg + 10.0
        } else {
            base_fov_deg
        };
        let fov_blend = (12.0 * dt).min(1.0);
        self.camera.fovy += (target_fov.to_radians() - self.camera.fovy) * fov_blend;

        let target_eye = if self.is_sneaking && !self.is_flying {
            EYE_HEIGHT_SNEAK
        } else {
            EYE_HEIGHT_NORMAL
        };
        self.current_eye_height += (target_eye - self.current_eye_height) * (16.0 * dt).min(1.0);

        let horiz_speed = Vec3::new(self.velocity.x, 0.0, self.velocity.z).length();
        if horiz_speed > 0.05 && !self.is_flying {
            let target_body_yaw = self.velocity.z.atan2(self.velocity.x);
            let diff = Self::angle_diff(self.body_yaw, target_body_yaw);
            self.body_yaw += diff * (12.0 * dt).min(1.0);
        }
        let head_body_diff = Self::angle_diff(self.body_yaw, self.camera.yaw);
        let max_head_turn = 50.0_f32.to_radians();
        if head_body_diff.abs() > max_head_turn {
            self.body_yaw = self.camera.yaw - head_body_diff.signum() * max_head_turn;
        }

        if horiz_speed > 0.05 && !self.is_flying {
            self.walk_phase += horiz_speed * dt * 2.1;
            let target_swing = (horiz_speed / SPRINT_SPEED).clamp(0.3, 1.0);
            self.limb_swing += (target_swing - self.limb_swing) * (12.0 * dt).min(1.0);
        } else {
            self.limb_swing *= (1.0 - 12.0 * dt).max(0.0);
        }

        if self.punch_timer > 0.0 {
            self.punch_timer = (self.punch_timer - dt * 3.8).max(0.0);
        }

        let away_blend = (14.0 * dt).min(1.0);
        self.hand_away *= 1.0 - away_blend;

        self.camera.invert_view = self.perspective == CameraPerspective::ThirdPersonFront;

        let eye = self.position + Vec3::new(0.0, self.current_eye_height, 0.0);
        self.camera.position = match self.perspective {
            CameraPerspective::FirstPerson => {
                if view_bobbing && self.limb_swing > 0.01 {
                    let bob_y = (self.walk_phase * 2.0).sin().abs() * self.limb_swing * 0.055;
                    let bob_x = self.walk_phase.cos() * self.limb_swing * 0.035;
                    eye + Vec3::new(0.0, -bob_y, 0.0) + right * bob_x
                } else {
                    eye
                }
            }
            CameraPerspective::ThirdPersonBack => {
                self.compute_third_person_camera(eye, -self.camera.forward(), world)
            }
            CameraPerspective::ThirdPersonFront => {
                self.compute_third_person_camera(eye, self.camera.forward(), world)
            }
        };
    }

    #[inline]
    fn angle_diff(from: f32, to: f32) -> f32 {
        let mut d = (to - from) % std::f32::consts::TAU;
        if d > std::f32::consts::PI {
            d -= std::f32::consts::TAU;
        } else if d < -std::f32::consts::PI {
            d += std::f32::consts::TAU;
        }
        d
    }

    fn compute_third_person_camera(&self, eye: Vec3, dir: Vec3, world: &World) -> Vec3 {
        let max_dist = 4.0f32;
        if let Some(hit) = world.raycast(eye, dir, max_dist + 0.3) {
            // Камера должна остановиться перед самой гранью блока, а не
            // отсчитывать расстояние до его центра: иначе она залезала внутрь
            // стены или подходила слишком близко.
            let dist = (hit.dist - 0.25).clamp(0.4, max_dist);
            eye + dir * dist
        } else {
            eye + dir * max_dist
        }
    }

    pub fn collides_at(&self, pos: Vec3, world: &World) -> bool {
        Self::collides_with_world(pos, world)
    }
}
