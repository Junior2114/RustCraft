use super::{Chunk, CHUNK_HEIGHT, CHUNK_SIZE};
use crate::{assets::TextureId, block::BlockType, cube::Vertex, mesh_builder::MeshBuilder};

impl Chunk {
    #[allow(clippy::too_many_arguments)] // геометрия одного жадного квада
    fn emit_greedy_quad(
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u32>,
        face_idx: usize,
        p0: [f32; 3],
        p1: [f32; 3],
        p2: [f32; 3],
        p3: [f32; 3],
        w: f32,
        h: f32,
        block: BlockType,
    ) {
        let base_vertex = vertices.len() as u32;
        let (tex_layer, uv_rect) = block.face_texture(face_idx);

        let uvs = if face_idx <= 1 {
            [[0.0, 0.0], [0.0, h], [w, h], [w, 0.0]]
        } else {
            [[0.0, h], [w, h], [w, 0.0], [0.0, 0.0]]
        };

        let positions = [p0, p1, p2, p3];
        for i in 0..4 {
            vertices.push(Vertex {
                position: positions[i],
                tex_coords: uvs[i],
                face_id: face_idx as u32,
                tex_layer,
                uv_rect,
            });
        }

        indices.extend_from_slice(&[
            base_vertex,
            base_vertex + 1,
            base_vertex + 2,
            base_vertex + 2,
            base_vertex + 3,
            base_vertex,
        ]);
    }

    pub fn build_mesh<F>(
        &self,
        chunk_x: i32,
        chunk_z: i32,
        is_world_solid: F,
    ) -> (Vec<Vertex>, Vec<u32>)
    where
        F: Fn(i32, i32, i32) -> bool,
    {
        if self.solid_count == 0 {
            return (Vec::new(), Vec::new());
        }

        let mut vertices = Vec::with_capacity(1024);
        let mut indices = Vec::with_capacity(1536);

        let base_wx = chunk_x * CHUNK_SIZE as i32;
        let base_wz = chunk_z * CHUNK_SIZE as i32;
        let max_y = self.max_surface_y.min(CHUNK_HEIGHT);

        let check_neighbor = |lx: i32, ly: i32, lz: i32| -> bool {
            if (lx as u32) < CHUNK_SIZE as u32
                && (ly as u32) < CHUNK_HEIGHT as u32
                && (lz as u32) < CHUNK_SIZE as u32
            {
                self.is_opaque_local(lx, ly, lz)
            } else if ly < 0 {
                true
            } else if ly >= CHUNK_HEIGHT as i32 {
                false
            } else {
                is_world_solid(base_wx + lx, ly, base_wz + lz)
            }
        };

        // 1. ВЕРХ (+Y, face_idx = 0) и НИЗ (-Y, face_idx = 1)
        for face_idx in 0..=1 {
            let dy = if face_idx == 0 { 1 } else { -1 };
            let mut mask = [BlockType::Air; CHUNK_SIZE * CHUNK_SIZE];

            for y in 0..max_y {
                let mut has_any = false;
                for z in 0..CHUNK_SIZE {
                    for x in 0..CHUNK_SIZE {
                        let block = self.get_block(x, y, z);
                        if block != BlockType::Air
                            && !block.is_torch()
                            && !block.is_cross_plant()
                            && !block.is_chest()
                            && !block.is_ladder()
                            && !check_neighbor(x as i32, y as i32 + dy, z as i32)
                        {
                            mask[z * CHUNK_SIZE + x] = block;
                            has_any = true;
                        } else {
                            mask[z * CHUNK_SIZE + x] = BlockType::Air;
                        }
                    }
                }
                if !has_any {
                    continue;
                }

                for z in 0..CHUNK_SIZE {
                    let mut x = 0;
                    while x < CHUNK_SIZE {
                        let block = mask[z * CHUNK_SIZE + x];
                        if block == BlockType::Air {
                            x += 1;
                            continue;
                        }

                        let mut w = 1;
                        while x + w < CHUNK_SIZE && mask[z * CHUNK_SIZE + x + w] == block {
                            w += 1;
                        }

                        let mut h = 1;
                        'outer_y: while z + h < CHUNK_SIZE {
                            for k in 0..w {
                                if mask[(z + h) * CHUNK_SIZE + x + k] != block {
                                    break 'outer_y;
                                }
                            }
                            h += 1;
                        }

                        for dz in 0..h {
                            for dx in 0..w {
                                mask[(z + dz) * CHUNK_SIZE + x + dx] = BlockType::Air;
                            }
                        }

                        let x0 = (base_wx + x as i32) as f32;
                        let x1 = x0 + w as f32;
                        let z0 = (base_wz + z as i32) as f32;
                        let z1 = z0 + h as f32;

                        if face_idx == 0 {
                            let yf = (y + 1) as f32;
                            Self::emit_greedy_quad(
                                &mut vertices,
                                &mut indices,
                                0,
                                [x0, yf, z0],
                                [x0, yf, z1],
                                [x1, yf, z1],
                                [x1, yf, z0],
                                w as f32,
                                h as f32,
                                block,
                            );
                        } else {
                            let yf = y as f32;
                            Self::emit_greedy_quad(
                                &mut vertices,
                                &mut indices,
                                1,
                                [x0, yf, z1],
                                [x0, yf, z0],
                                [x1, yf, z0],
                                [x1, yf, z1],
                                w as f32,
                                h as f32,
                                block,
                            );
                        }

                        x += w;
                    }
                }
            }
        }
        // 2. ПЕРЕД (+Z, face_idx = 2) и ЗАД (-Z, face_idx = 3)
        for face_idx in 2..=3 {
            let dz = if face_idx == 2 { 1 } else { -1 };
            let mut mask = vec![BlockType::Air; CHUNK_SIZE * max_y];

            for z in 0..CHUNK_SIZE {
                let mut has_any = false;
                for y in 0..max_y {
                    for x in 0..CHUNK_SIZE {
                        let block = self.get_block(x, y, z);
                        if block != BlockType::Air
                            && !block.is_torch()
                            && !block.is_cross_plant()
                            && !block.is_chest()
                            && !block.is_ladder()
                            && !check_neighbor(x as i32, y as i32, z as i32 + dz)
                        {
                            mask[y * CHUNK_SIZE + x] = block;
                            has_any = true;
                        } else {
                            mask[y * CHUNK_SIZE + x] = BlockType::Air;
                        }
                    }
                }
                if !has_any {
                    continue;
                }

                for y in 0..max_y {
                    let mut x = 0;
                    while x < CHUNK_SIZE {
                        let block = mask[y * CHUNK_SIZE + x];
                        if block == BlockType::Air {
                            x += 1;
                            continue;
                        }

                        let mut w = 1;
                        while x + w < CHUNK_SIZE && mask[y * CHUNK_SIZE + x + w] == block {
                            w += 1;
                        }

                        let mut h = 1;
                        'outer_z: while y + h < max_y {
                            for k in 0..w {
                                if mask[(y + h) * CHUNK_SIZE + x + k] != block {
                                    break 'outer_z;
                                }
                            }
                            h += 1;
                        }

                        for dy in 0..h {
                            for dx in 0..w {
                                mask[(y + dy) * CHUNK_SIZE + x + dx] = BlockType::Air;
                            }
                        }

                        let x0 = (base_wx + x as i32) as f32;
                        let x1 = x0 + w as f32;
                        let y0 = y as f32;
                        let y1 = y0 + h as f32;

                        if face_idx == 2 {
                            let zf = (base_wz + z as i32 + 1) as f32;
                            Self::emit_greedy_quad(
                                &mut vertices,
                                &mut indices,
                                2,
                                [x0, y0, zf],
                                [x1, y0, zf],
                                [x1, y1, zf],
                                [x0, y1, zf],
                                w as f32,
                                h as f32,
                                block,
                            );
                        } else {
                            let zf = (base_wz + z as i32) as f32;
                            Self::emit_greedy_quad(
                                &mut vertices,
                                &mut indices,
                                3,
                                [x1, y0, zf],
                                [x0, y0, zf],
                                [x0, y1, zf],
                                [x1, y1, zf],
                                w as f32,
                                h as f32,
                                block,
                            );
                        }

                        x += w;
                    }
                }
            }
        }

        // 3. ПРАВО (+X, face_idx = 4) и ЛЕВО (-X, face_idx = 5)
        for face_idx in 4..=5 {
            let dx = if face_idx == 4 { 1 } else { -1 };
            let mut mask = vec![BlockType::Air; CHUNK_SIZE * max_y];

            for x in 0..CHUNK_SIZE {
                let mut has_any = false;
                for y in 0..max_y {
                    for z in 0..CHUNK_SIZE {
                        let block = self.get_block(x, y, z);
                        if block != BlockType::Air
                            && !block.is_torch()
                            && !block.is_cross_plant()
                            && !block.is_chest()
                            && !block.is_ladder()
                            && !check_neighbor(x as i32 + dx, y as i32, z as i32)
                        {
                            mask[y * CHUNK_SIZE + z] = block;
                            has_any = true;
                        } else {
                            mask[y * CHUNK_SIZE + z] = BlockType::Air;
                        }
                    }
                }
                if !has_any {
                    continue;
                }

                for y in 0..max_y {
                    let mut z = 0;
                    while z < CHUNK_SIZE {
                        let block = mask[y * CHUNK_SIZE + z];
                        if block == BlockType::Air {
                            z += 1;
                            continue;
                        }

                        let mut w = 1;
                        while z + w < CHUNK_SIZE && mask[y * CHUNK_SIZE + z + w] == block {
                            w += 1;
                        }

                        let mut h = 1;
                        'outer_x: while y + h < max_y {
                            for k in 0..w {
                                if mask[(y + h) * CHUNK_SIZE + z + k] != block {
                                    break 'outer_x;
                                }
                            }
                            h += 1;
                        }

                        for dy in 0..h {
                            for dz in 0..w {
                                mask[(y + dy) * CHUNK_SIZE + z + dz] = BlockType::Air;
                            }
                        }

                        let z0 = (base_wz + z as i32) as f32;
                        let z1 = z0 + w as f32;
                        let y0 = y as f32;
                        let y1 = y0 + h as f32;

                        if face_idx == 4 {
                            let xf = (base_wx + x as i32 + 1) as f32;
                            Self::emit_greedy_quad(
                                &mut vertices,
                                &mut indices,
                                4,
                                [xf, y0, z1],
                                [xf, y0, z0],
                                [xf, y1, z0],
                                [xf, y1, z1],
                                w as f32,
                                h as f32,
                                block,
                            );
                        } else {
                            let xf = (base_wx + x as i32) as f32;
                            Self::emit_greedy_quad(
                                &mut vertices,
                                &mut indices,
                                5,
                                [xf, y0, z0],
                                [xf, y0, z1],
                                [xf, y1, z1],
                                [xf, y1, z0],
                                w as f32,
                                h as f32,
                                block,
                            );
                        }

                        z += w;
                    }
                }
            }
        }

        // 4. РАСТЕНИЯ-КРЕСТ (короткая трава): две скрещённые плоскости
        // с alpha-cutout и двусторонней видимостью.
        for y in 0..max_y {
            for z in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    let block = self.get_block(x, y, z);
                    if block.is_cross_plant() {
                        Self::emit_cross_plant(
                            &mut vertices,
                            &mut indices,
                            base_wx + x as i32,
                            y as i32,
                            base_wz + z as i32,
                        );
                    }
                }
            }
        }

        // 5. ФАКЕЛЫ: объёмная 3D-геометрия (2×10×2 пикселя, как в Minecraft)
        for y in 0..max_y {
            for z in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    if self.get_block(x, y, z) == BlockType::Torch {
                        Self::emit_torch(
                            &mut vertices,
                            &mut indices,
                            base_wx + x as i32,
                            y as i32,
                            base_wz + z as i32,
                        );
                    }
                }
            }
        }

        // 6. ЛЕСТНИЦЫ: плоская панель у стены, видимая с обеих сторон.
        for y in 0..max_y {
            for z in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    let block = self.get_block(x, y, z);
                    if block.is_ladder() {
                        Self::emit_ladder(
                            &mut vertices,
                            &mut indices,
                            base_wx + x as i32,
                            y as i32,
                            base_wz + z as i32,
                            block,
                        );
                    }
                }
            }
        }

        (vertices, indices)
    }

    /// Детерминированная высота растения (9..16 пикселей) по координатам.
    fn plant_height_px(wx: i32, wy: i32, wz: i32) -> f32 {
        let mut h = (wx as u32).wrapping_mul(374761393)
            ^ (wy as u32).wrapping_mul(668265263)
            ^ (wz as u32).wrapping_mul(2246822519);
        h = (h ^ (h >> 13)).wrapping_mul(1274126177);
        h ^= h >> 16;
        9.0 + (h % 8) as f32
    }

    /// Лестница: плоский квад 16×16 пикселей в 0.5 px от стены.
    ///
    /// Рисуется с обеих сторон, потому что пайплайн отсекает задние грани,
    /// а смотреть на лестницу можно и снизу, и сбоку.
    fn emit_ladder(
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u32>,
        wx: i32,
        wy: i32,
        wz: i32,
        block: BlockType,
    ) {
        let layer = TextureId::Ladder.layer();
        let uv_rect = [0.001, 0.001, 0.999, 0.999];
        let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
        let facing = block.ladder_facing().unwrap_or((0, 1));
        let y0 = wy as f32;
        let y1 = y0 + 1.0;
        const OFF: f32 = 0.5 / 16.0;

        let (corners, face_id) = if facing.1 > 0 {
            let z = wz as f32 + OFF;
            (
                [
                    [wx as f32, y0, z],
                    [wx as f32 + 1.0, y0, z],
                    [wx as f32 + 1.0, y1, z],
                    [wx as f32, y1, z],
                ],
                2,
            )
        } else if facing.1 < 0 {
            let z = wz as f32 + 1.0 - OFF;
            (
                [
                    [wx as f32 + 1.0, y0, z],
                    [wx as f32, y0, z],
                    [wx as f32, y1, z],
                    [wx as f32 + 1.0, y1, z],
                ],
                3,
            )
        } else if facing.0 > 0 {
            let x = wx as f32 + OFF;
            (
                [
                    [x, y0, wz as f32 + 1.0],
                    [x, y0, wz as f32],
                    [x, y1, wz as f32],
                    [x, y1, wz as f32 + 1.0],
                ],
                4,
            )
        } else {
            let x = wx as f32 + 1.0 - OFF;
            (
                [
                    [x, y0, wz as f32],
                    [x, y0, wz as f32 + 1.0],
                    [x, y1, wz as f32 + 1.0],
                    [x, y1, wz as f32],
                ],
                5,
            )
        };

        let mut emit_quad = |corners: [[f32; 3]; 4], coords: [[f32; 2]; 4]| {
            let base = vertices.len() as u32;
            MeshBuilder::push_quad_raw(vertices, corners, coords, face_id, layer, uv_rect);
            indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
        };
        emit_quad(corners, uvs);
        emit_quad(
            [corners[1], corners[0], corners[3], corners[2]],
            [uvs[1], uvs[0], uvs[3], uvs[2]],
        );
    }

    /// Короткая трава: две скрещённые плоскости 16×16 пикселей.
    /// Каждая плоскость рисуется с обеих сторон, потому что основной
    /// пайплайн отсекает задние грани.
    fn emit_cross_plant(
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u32>,
        wx: i32,
        wy: i32,
        wz: i32,
    ) {
        let layer = TextureId::ShortGrass.layer();
        let uv_rect = [0.001, 0.001, 0.999, 0.999];
        // Высота 9..16 пикселей; текстура обрезается снизу, а не сжимается,
        // поэтому травинки сохраняют естественные пропорции.
        let height = Self::plant_height_px(wx, wy, wz) / 16.0;
        let top_v = 1.0 - height;
        let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, top_v], [0.0, top_v]];

        let x0 = wx as f32 + 0.05;
        let x1 = wx as f32 + 0.95;
        let z0 = wz as f32 + 0.05;
        let z1 = wz as f32 + 0.95;
        let cx = wx as f32 + 0.5;
        let cz = wz as f32 + 0.5;
        let y0 = wy as f32;
        let y1 = y0 + height;

        let mut emit_quad = |corners: [[f32; 3]; 4], coords: [[f32; 2]; 4]| {
            let base = vertices.len() as u32;
            MeshBuilder::push_quad_raw(vertices, corners, coords, 0, layer, uv_rect);
            indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
        };

        // Плоскость вдоль X (z = центр блока).
        let plane_x = [[x0, y0, cz], [x1, y0, cz], [x1, y1, cz], [x0, y1, cz]];
        emit_quad(plane_x, uvs);
        emit_quad(
            [plane_x[1], plane_x[0], plane_x[3], plane_x[2]],
            [uvs[1], uvs[0], uvs[3], uvs[2]],
        );

        // Плоскость вдоль Z (x = центр блока).
        let plane_z = [[cx, y0, z0], [cx, y0, z1], [cx, y1, z1], [cx, y1, z0]];
        emit_quad(plane_z, uvs);
        emit_quad(
            [plane_z[1], plane_z[0], plane_z[3], plane_z[2]],
            [uvs[1], uvs[0], uvs[3], uvs[2]],
        );
    }

    /// Геометрия факела: объёмный столбик 2×10×2 пикселя (1/8 × 10/16 × 1/8 блока),
    /// как у ванильной модели `template_torch` (3D-параллелепипед, а не крест).
    ///
    /// Боковые грани берут полосу `torch.png` 7..9 × 6..16, верх — пламя
    /// 7..9 × 6..8, низ — торец палки 7..9 × 13..15.
    fn emit_torch(vertices: &mut Vec<Vertex>, indices: &mut Vec<u32>, wx: i32, wy: i32, wz: i32) {
        let layer = TextureId::Torch.layer();
        let side_uv = [7.0 / 16.0, 6.0 / 16.0, 9.0 / 16.0, 1.0];
        let top_uv = [7.0 / 16.0, 6.0 / 16.0, 9.0 / 16.0, 8.0 / 16.0];
        let bottom_uv = [7.0 / 16.0, 13.0 / 16.0, 9.0 / 16.0, 15.0 / 16.0];

        let x0 = wx as f32 + 7.0 / 16.0;
        let x1 = wx as f32 + 9.0 / 16.0;
        let z0 = wz as f32 + 7.0 / 16.0;
        let z1 = wz as f32 + 9.0 / 16.0;
        let y0 = wy as f32;
        let y1 = y0 + 10.0 / 16.0;

        // [0,1] внизу слева, [1,1] внизу справа, [1,0] сверху справа, [0,0] сверху слева.
        let side_coords = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
        type Quad = [[f32; 3]; 4];
        let side_faces: [(Quad, u32); 4] = [
            // +Z (перед)
            ([[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], 2),
            // -Z (зад)
            ([[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]], 3),
            // +X (право)
            ([[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]], 4),
            // -X (лево)
            ([[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]], 5),
        ];

        let mut emit = |quad: Quad, coords: [[f32; 2]; 4], face_id: u32, uv_rect: [f32; 4]| {
            let base = vertices.len() as u32;
            MeshBuilder::push_quad_raw(vertices, quad, coords, face_id, layer, uv_rect);
            indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
        };

        for (quad, face_id) in side_faces {
            emit(quad, side_coords, face_id, side_uv);
        }

        // Верх (+Y): порядок вершин как у верхних граней куба.
        emit(
            [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
            [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]],
            0,
            top_uv,
        );
        // Низ (-Y).
        emit(
            [[x0, y0, z1], [x0, y0, z0], [x1, y0, z0], [x1, y0, z1]],
            [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]],
            1,
            bottom_uv,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plant_heights_vary_and_stay_in_range() {
        let mut seen = std::collections::HashSet::new();
        for x in -3..=3 {
            for y in 0..10 {
                for z in -3..=3 {
                    let h = Chunk::plant_height_px(x, y, z);
                    assert!((9.0..=16.0).contains(&h), "height {h}");
                    seen.insert(h as u32);
                }
            }
        }
        assert!(seen.len() > 1, "heights are all equal: {seen:?}");
    }

    #[test]
    fn short_grass_is_generated_on_grass_surfaces() {
        let mut found = false;
        for cx in -2..=2 {
            for cz in -2..=2 {
                let chunk = Chunk::generate(cx, cz);
                for block in &chunk.blocks {
                    if *block == BlockType::ShortGrass {
                        found = true;
                    }
                }
            }
        }
        assert!(found, "natural short grass was not generated");
    }
}
