/// Уровень моря, как в оригинальном Minecraft (первый воздух над водой).
pub const SEA_LEVEL: i32 = 63;

/// Сдвиг начала координат шума: выбран так, чтобы область спавна была
/// разнообразной (лес, равнины, пляжи, океан, озёра, пустыни и горы рядом).
const WORLD_SHIFT_X: i32 = -600;
const WORLD_SHIFT_Z: i32 = 360;

/// Итоговые параметры колонки мира, вычисляемые из шума.
#[derive(Clone, Copy, Debug)]
pub struct TerrainColumn {
    /// Итоговая поверхность рельефа (с учётом речных долин и озёрных чаш).
    pub target_height: f32,
    /// Фактор вертикальной плотности 3D-шума.
    pub squash: f32,
    /// Континентальность: <0 — океан, >0 — суша.
    pub continentalness: f32,
    /// Температура биома.
    pub temperature: f32,
    /// Влажность биома.
    pub humidity: f32,
    /// Уровень воды в озёрной котловине (если колонка внутри озера).
    pub lake_level: Option<i32>,
}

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

    /// Плавный переход 0..1 (smoothstep), как в ванильных сплайнах.
    #[inline]
    fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
        let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// Сила речной долины в точке: 1 на оси русла, 0 вне поймы.
    /// Как в Minecraft, русло задаётся извилистым нулём шума (abs).
    pub fn river_strength(&self, wx: i32, wz: i32) -> f32 {
        let x = (wx + WORLD_SHIFT_X) as f32;
        let z = (wz + WORLD_SHIFT_Z) as f32;
        // Искривляем домен, чтобы река не была прямой.
        let warp_x = self.perlin2d(x * 0.006 + 91.0, z * 0.006 - 37.0) * 28.0;
        let warp_z = self.perlin2d(x * 0.006 - 53.0, z * 0.006 + 67.0) * 28.0;
        let river = self
            .perlin2d((x + warp_x) * 0.0022 + 211.0, (z + warp_z) * 0.0022 - 97.0)
            .abs();
        let half_width = 0.016 + self.perlin2d(x * 0.01 + 19.0, z * 0.01 + 83.0) * 0.0045;
        let outer = half_width * 2.4;
        if river >= outer {
            0.0
        } else {
            Self::smoothstep(0.0, 1.0, 1.0 - river / outer)
        }
    }

    /// Температура биома (чем больше — тем жарче).
    pub fn temperature(&self, wx: i32, wz: i32) -> f32 {
        self.temperature_at(wx as f32, wz as f32)
    }

    /// Температура в дробной точке: нужна для плавных переходов цвета
    /// (например, травы на границах биомов).
    pub fn temperature_at(&self, wx: f32, wz: f32) -> f32 {
        self.fbm2d(
            (wx + WORLD_SHIFT_X as f32) * 0.0070 + 7.0,
            (wz + WORLD_SHIFT_Z as f32) * 0.0070 - 53.0,
            3,
        )
    }

    /// Влажность биома (чем больше — тем влажнее, гуще леса).
    pub fn humidity(&self, wx: i32, wz: i32) -> f32 {
        self.humidity_at(wx as f32, wz as f32)
    }

    /// Влажность в дробной точке для плавных переходов цвета.
    pub fn humidity_at(&self, wx: f32, wz: f32) -> f32 {
        self.fbm2d(
            (wx + WORLD_SHIFT_X as f32) * 0.0065 - 29.0,
            (wz + WORLD_SHIFT_Z as f32) * 0.0065 + 61.0,
            3,
        )
    }

    /// Полные параметры колонки: рельеф, климат и уровень озера (если колонка
    /// лежит в озёрной котловине выше уровня моря).
    ///
    /// `target_height` — это уже итоговая поверхность с учётом речных долин и
    /// озёрных чаш, поэтому 3D-плотность (`is_solid_3d`) и вода согласованы.
    pub fn column_info(&self, wx: i32, wz: i32) -> TerrainColumn {
        let x = (wx + WORLD_SHIFT_X) as f32;
        let z = (wz + WORLD_SHIFT_Z) as f32;
        let cont = self.fbm2d(x * 0.0045 + 41.0, z * 0.0045 - 17.0, 4);
        let erosion = self.fbm2d(x * 0.0075 - 71.0, z * 0.0075 + 43.0, 4);
        let weird = self.fbm2d(x * 0.0105 + 19.0, z * 0.0105 + 83.0, 4);
        let pv = 1.0 - (3.0 * weird.abs() - 1.0).abs();

        // Высоты в духе ванильного Minecraft: глубокий океан (~30),
        // побережье у уровня моря (63), равнины 67..72, холмы и горы до ~118.
        let base_offset = Self::spline(
            cont,
            &[
                (-0.50, 28.0),
                (-0.30, 40.0),
                (-0.15, 52.0),
                (-0.06, 60.0),
                (0.00, 64.0),
                (0.08, 67.5),
                (0.20, 71.0),
                (0.35, 77.0),
                (0.50, 86.0),
            ],
        );

        let ridge_boost = Self::spline(
            pv,
            &[
                (-1.0, -4.0),
                (-0.3, 0.0),
                (0.2, 5.0),
                (0.55, 14.0),
                (0.85, 24.0),
                (1.0, 30.0),
            ],
        );

        let flat_factor = Self::spline(
            erosion,
            &[
                (-0.55, 1.35), // Горы и скалы
                (-0.15, 0.85), // Холмы
                (0.05, 0.55),  // Равнины
                (0.25, 0.30),  // Луга
                (0.55, 0.16),  // Плоские плато
            ],
        );

        // Хребты появляются только вдали от берега: у океана рельеф пологий.
        let inland = Self::smoothstep(-0.04, 0.18, cont);
        let mut target_height = (base_offset + ridge_boost * flat_factor * inland).min(118.0);

        // 1. Речные долины: плавно опускаем рельеф к руслу чуть ниже уровня
        //    моря. Там, где итоговая высота < SEA_LEVEL, генератор зальёт воду
        //    до уровня моря — река сама соединится с океаном.
        let river = self.river_strength(wx, wz);
        if river > 0.0 {
            const RIVER_BED: f32 = SEA_LEVEL as f32 - 5.0;
            // Ограничиваем глубину вреза (22 блока), чтобы реки в горах
            // превращались в ущелья, а не в вертикальные колодцы.
            let carve = (target_height - RIVER_BED).clamp(0.0, 22.0) * river;
            target_height -= carve;
        }

        // 2. Озёра в котловинах выше уровня моря: разреженные пятна шума,
        //    чаша плавно углубляется к центру, а гладь лежит на общем уровне.
        let mut lake_level = None;
        if target_height > SEA_LEVEL as f32 + 1.5 {
            let lake_noise = self.perlin2d(x * 0.0085 + 123.4, z * 0.0085 - 77.7);
            const LAKE_THRESHOLD: f32 = 0.42;
            if lake_noise > LAKE_THRESHOLD {
                let strength = Self::smoothstep(LAKE_THRESHOLD, LAKE_THRESHOLD + 0.14, lake_noise);
                let low = self.perlin2d(x * 0.0028 + 301.0, z * 0.0028 - 113.0);
                // Квантуем уровень, чтобы вся чаша имела одну горизонтальную гладь.
                let raw_level = SEA_LEVEL as f32 + 3.0 + (low.clamp(-0.6, 0.6) + 0.6) * 16.0;
                let level = ((raw_level * 0.5).round() * 2.0) as i32;
                if target_height > level as f32 + 1.5 {
                    let carved = level as f32 - 1.0 - 3.0 * strength;
                    target_height = target_height.min(carved);
                    lake_level = Some(level);
                }
            }
        }

        TerrainColumn {
            target_height,
            squash: (0.11 / flat_factor.max(0.35)).clamp(0.085, 0.25),
            continentalness: cont,
            temperature: self.temperature(wx, wz),
            humidity: self.humidity(wx, wz),
            lake_level,
        }
    }

    /// Параметры рельефа колонки (итоговая высота и фактор 3D-уступов).
    pub fn column_terrain_params(&self, wx: i32, wz: i32) -> (f32, f32) {
        let info = self.column_info(wx, wz);
        (info.target_height, info.squash)
    }

    /// 3D-плотность мира + широкие пещеры Minecraft (галереи 4-7 блоков и большие подземные залы)
    pub fn is_solid_3d(&self, wx: i32, wy: i32, wz: i32, target_height: f32, squash: f32) -> bool {
        // Неразрушимое дно мира: только самые нижние слои (бедрок).
        if wy <= -61 {
            return true;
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
        if (-60..=36).contains(&wy) && depth_below_surface > 6.5 {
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
        let info = self.column_info(wx, wz);
        let top_search = (info.target_height as i32 + 18).min(126);
        for y in (1..=top_search).rev() {
            if self.is_solid_3d(wx, y, wz, info.target_height, info.squash) {
                return (y + 1) as usize;
            }
        }
        40
    }
}
