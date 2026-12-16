pub struct TerrainNoise {
    perm: [u8; 512],
}

impl TerrainNoise {
    pub const fn new(seed: u32) -> Self {
        let mut p = [0u8; 256];
        let mut i = 0;
        while i < 256 {
            p[i] = i as u8;
            i += 1;
        }
        let mut state = seed.wrapping_add(0x9E37_79B9);
        let mut j = 255usize;
        while j > 0 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let k = (state as usize) % (j + 1);
            let tmp = p[j];
            p[j] = p[k];
            p[k] = tmp;
            j -= 1;
        }
        let mut perm = [0u8; 512];
        let mut idx = 0;
        while idx < 512 {
            perm[idx] = p[idx & 255];
            idx += 1;
        }
        Self { perm }
    }

    #[inline]
    fn fade(t: f32) -> f32 {
        t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
    }

    #[inline]
    fn lerp(a: f32, b: f32, t: f32) -> f32 {
        a + t * (b - a)
    }

    #[inline]
    fn grad2(hash: u8, x: f32, z: f32) -> f32 {
        match hash & 7 {
            0 => x + z,
            1 => -x + z,
            2 => x - z,
            3 => -x - z,
            4 => x,
            5 => -x,
            6 => z,
            _ => -z,
        }
    }

    #[inline]
    fn grad3(hash: u8, x: f32, y: f32, z: f32) -> f32 {
        let h = hash & 15;
        let u = if h < 8 { x } else { y };
        let v = if h < 4 {
            y
        } else if h == 12 || h == 14 {
            x
        } else {
            z
        };
        (if (h & 1) == 0 { u } else { -u }) + (if (h & 2) == 0 { v } else { -v })
    }

    /// Настоящий 2D Gradient Perlin Noise (как в Minecraft ImprovedNoise)
    pub fn perlin2d(&self, x: f32, z: f32) -> f32 {
        let xi = x.floor() as i32;
        let zi = z.floor() as i32;
        let xf = x - xi as f32;
        let zf = z - zi as f32;

        let u = Self::fade(xf);
        let v = Self::fade(zf);

        let aa = self.perm[(self.perm[(xi & 255) as usize] as usize + (zi & 255) as usize) & 255];
        let ab =
            self.perm[(self.perm[(xi & 255) as usize] as usize + ((zi + 1) & 255) as usize) & 255];
        let ba =
            self.perm[(self.perm[((xi + 1) & 255) as usize] as usize + (zi & 255) as usize) & 255];
        let bb = self.perm
            [(self.perm[((xi + 1) & 255) as usize] as usize + ((zi + 1) & 255) as usize) & 255];

        let x1 = Self::lerp(Self::grad2(aa, xf, zf), Self::grad2(ba, xf - 1.0, zf), u);
        let x2 = Self::lerp(
            Self::grad2(ab, xf, zf - 1.0),
            Self::grad2(bb, xf - 1.0, zf - 1.0),
            u,
        );
        Self::lerp(x1, x2, v)
    }

    /// Настоящий 3D Gradient Perlin Noise (как в Minecraft DensityFunction)
    pub fn perlin3d(&self, x: f32, y: f32, z: f32) -> f32 {
        let xi = x.floor() as i32;
        let yi = y.floor() as i32;
        let zi = z.floor() as i32;
        let xf = x - xi as f32;
        let yf = y - yi as f32;
        let zf = z - zi as f32;

        let u = Self::fade(xf);
        let v = Self::fade(yf);
        let w = Self::fade(zf);

        let a = (self.perm[(xi & 255) as usize] as usize + (yi & 255) as usize) & 255;
        let aa = (self.perm[a] as usize + (zi & 255) as usize) & 255;
        let ab = (self.perm[a] as usize + ((zi + 1) & 255) as usize) & 255;
        let b = (self.perm[((xi + 1) & 255) as usize] as usize + (yi & 255) as usize) & 255;
        let ba = (self.perm[b] as usize + (zi & 255) as usize) & 255;
        let bb = (self.perm[b] as usize + ((zi + 1) & 255) as usize) & 255;

        let x1 = Self::lerp(
            Self::grad3(self.perm[aa], xf, yf, zf),
            Self::grad3(self.perm[ba], xf - 1.0, yf, zf),
            u,
        );
        let x2 = Self::lerp(
            Self::grad3(self.perm[ab], xf, yf - 1.0, zf),
            Self::grad3(self.perm[bb], xf - 1.0, yf - 1.0, zf),
            u,
        );
        let y1 = Self::lerp(x1, x2, v);

        let x3 = Self::lerp(
            Self::grad3(self.perm[aa + 1], xf, yf, zf - 1.0),
            Self::grad3(self.perm[ba + 1], xf - 1.0, yf, zf - 1.0),
            u,
        );
        let x4 = Self::lerp(
            Self::grad3(self.perm[ab + 1], xf, yf - 1.0, zf - 1.0),
            Self::grad3(self.perm[bb + 1], xf - 1.0, yf - 1.0, zf - 1.0),
            u,
        );
        let y2 = Self::lerp(x3, x4, v);

        Self::lerp(y1, y2, w)
    }

    fn fbm2d(&self, mut x: f32, mut z: f32, octaves: u32) -> f32 {
        let mut total = 0.0;
        let mut amp = 0.5;
        let mut norm = 0.0;
        for _ in 0..octaves {
            total += self.perlin2d(x, z) * amp;
            norm += amp;
            x = x * 2.02 + 31.7;
            z = z * 2.02 - 17.3;
            amp *= 0.5;
        }
        total / norm
    }

    /// Кусочно-линейный сплайн Minecraft (превращает шум в характерные плато, долины и ступени)
    fn spline(val: f32, points: &[(f32, f32)]) -> f32 {
        if val <= points[0].0 {
            return points[0].1;
        }
        for i in 0..(points.len() - 1) {
            let (x0, y0) = points[i];
            let (x1, y1) = points[i + 1];
            if val <= x1 {
                let t = (val - x0) / (x1 - x0);
                let s = t * t * (3.0 - 2.0 * t);
                return y0 + (y1 - y0) * s;
            }
        }
        points[points.len() - 1].1
    }

    /// Параметры рельефа колонки (базовая высота и фактор 3D-уступов)
    pub fn column_terrain_params(&self, wx: i32, wz: i32) -> (f32, f32) {
        let x = wx as f32;
        let z = wz as f32;

        let cont = self.fbm2d(x * 0.0028 + 13.0, z * 0.0028 - 29.0, 4);
        let erosion = self.fbm2d(x * 0.0042 - 71.0, z * 0.0042 + 43.0, 4);
        let weird = self.fbm2d(x * 0.0075 + 19.0, z * 0.0075 + 83.0, 4);
        let pv = 1.0 - (3.0 * weird.abs() - 1.0).abs();

        let base_offset = Self::spline(
            cont,
            &[
                (-0.6, 38.0),
                (-0.15, 44.0),
                (0.15, 49.0),
                (0.45, 60.0),
                (0.75, 76.0),
            ],
        );

        let ridge_boost = Self::spline(
            pv,
            &[
                (-1.0, -3.0),
                (-0.2, 0.0),
                (0.25, 6.0),
                (0.65, 18.0),
                (1.0, 30.0),
            ],
        );

        let flat_factor = Self::spline(
            erosion,
            &[
                (-0.7, 1.25), // Горы и скалы
                (-0.1, 0.80), // Холмы
                (0.35, 0.30), // Равнины
                (0.75, 0.14), // Ровные луга
            ],
        );

        let target_height = base_offset + ridge_boost * flat_factor;
        // Более плотный вертикальный градиент (0.09 .. 0.24), чтобы поверхность не рассыпалась на микрощели
        let density_squash = (0.11 / flat_factor.max(0.35)).clamp(0.085, 0.25);
        (target_height, density_squash)
    }

    /// 3D-плотность мира + широкие пещеры Minecraft (галереи 4-7 блоков и большие подземные залы)
    pub fn is_solid_3d(&self, wx: i32, wy: i32, wz: i32, target_height: f32, squash: f32) -> bool {
        if wy <= 1 {
            return true; // Неразрушимое дно мира
        }

        let fx = wx as f32;
        let fy = wy as f32;
        let fz = wz as f32;

        // 1. Поверхность земли (без хаотичных дырок)
        let n_main = self.perlin3d(fx * 0.032, fy * 0.048, fz * 0.032) * 0.65
            + self.perlin3d(fx * 0.075 + 41.0, fy * 0.095, fz * 0.075 - 19.0) * 0.25
            + self.perlin3d(fx * 0.16 - 12.0, fy * 0.16, fz * 0.16 + 27.0) * 0.10;

        let base_density = (target_height - fy) * squash + n_main;
        if base_density <= 0.0 {
            return false;
        }

        let depth_below_surface = target_height - fy;

        // 2. Широкие подземные тоннели ("спагетти", ширина 4-7 блоков, с наклоном вниз)
        // На самой поверхности оставляем только редкие полноценные входы в пещеры
        let entrance_mask = self.perlin2d(fx * 0.015 + 55.0, fz * 0.015 - 35.0);
        let allow_tunnel = if depth_below_surface < 4.5 {
            entrance_mask > 0.18
        } else {
            true
        };

        if allow_tunnel {
            let warp_x = fx + fy * 0.7;
            let warp_z = fz - fy * 0.6;

            // Низкая частота (0.019) + увеличенный радиус (0.145) = широкие просторные галереи!
            let s1 = self.perlin3d(warp_x * 0.019 + 100.0, fy * 0.028, warp_z * 0.019 - 50.0)
                + 0.25 * self.perlin3d(fx * 0.055, fy * 0.07, fz * 0.055);
            let s2 = self.perlin3d(
                warp_x * 0.019 - 80.0,
                fy * 0.028 + 60.0,
                warp_z * 0.019 + 130.0,
            ) + 0.25 * self.perlin3d(fx * 0.055 + 25.0, fy * 0.07 - 15.0, fz * 0.055);

            // Плавное сужение у самого входа на поверхность, чтобы не было узких щелей
            let taper = ((depth_below_surface - 1.0) / 5.0).clamp(0.65, 1.0);
            let tunnel_radius = 0.148 * taper;

            if s1.abs() < tunnel_radius && s2.abs() < tunnel_radius {
                return false;
            }
        }

        // 3. Огромные подземные залы ("сырные" каверны) на глубине y = 5..36
        if (5..=36).contains(&wy) && depth_below_surface > 6.5 {
            let cheese = self.perlin3d(fx * 0.020 - 210.0, fy * 0.032 + 40.0, fz * 0.020 + 95.0)
                + 0.28 * self.perlin3d(fx * 0.055, fy * 0.07, fz * 0.055);
            let pillar = self.perlin2d(fx * 0.055 + 300.0, fz * 0.055 - 150.0).abs();

            // Реальный диапазон perlin3d ~ [-0.5..0.5], поэтому порог 0.19 открывает огромные пещеры!
            if cheese > 0.19 && pillar > 0.045 {
                return false;
            }
        }

        true
    }

    pub fn height_at(&self, wx: i32, wz: i32) -> usize {
        let (target_h, squash) = self.column_terrain_params(wx, wz);
        let top_search = (target_h as i32 + 18).min(126);
        for y in (1..=top_search).rev() {
            if self.is_solid_3d(wx, y, wz, target_h, squash) {
                return (y + 1) as usize;
            }
        }
        40
    }
}
