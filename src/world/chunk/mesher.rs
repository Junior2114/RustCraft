use super::{
    y_from_index, y_in_range, Chunk, ChunkMeshes, CHUNK_HEIGHT, CHUNK_MIN_Y, CHUNK_SIZE,
    CROSS_PLANT_MAX, CROSS_PLANT_MIN, LADDER_WALL_OFFSET,
};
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
        // Цвет травы берётся в центре квада. Квады травы не сливаются
        // (см. build_meshes), поэтому центр квада — центр блока, и каждая
        // клетка получает ровно цвет своего биома.
        let center_x = (p0[0] + p1[0] + p2[0] + p3[0]) * 0.25;
        let center_z = (p0[2] + p1[2] + p2[2] + p3[2]) * 0.25;
        // У блока травы тонируются только верхняя грань и зелёный оверлей
        // на боках; земля на боках и на низу остаётся своего цвета.
        let grass_color = if block == BlockType::Grass || block == BlockType::ShortGrass {
            Some(super::generate::grass_tint_at(center_x, center_z))
        } else {
            None
        };
        let tinted = block == BlockType::ShortGrass || (block == BlockType::Grass && face_idx == 0);
        let quad_tint = match grass_color {
            Some(c) if tinted => [c[0], c[1], c[2], 1.0],
            _ => [1.0, 1.0, 1.0, 1.0],
        };
        for i in 0..4 {
            vertices.push(Vertex {
                position: positions[i],
                tex_coords: uvs[i],
                face_id: face_idx as u32,
                tex_layer,
                uv_rect,
                tint: quad_tint,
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

        // Боковые грани блока травы: зелёная полоса — отдельный слой
        // `grass_block_side_overlay.png`, окрашенный в цвет биома. Земля
        // под ним не тонируется.
        if block == BlockType::Grass && (2..=5).contains(&face_idx) {
            if let Some(c) = grass_color {
                let normal = match face_idx {
                    2 => [0.0, 0.0, 1.0],
                    3 => [0.0, 0.0, -1.0],
                    4 => [1.0, 0.0, 0.0],
                    _ => [-1.0, 0.0, 0.0],
                };
                let overlay_base = vertices.len() as u32;
                let overlay_layer = TextureId::GrassOverlay.layer();
                for i in 0..4 {
                    vertices.push(Vertex {
                        position: [
                            positions[i][0] + normal[0] * 0.002,
                            positions[i][1] + normal[1] * 0.002,
                            positions[i][2] + normal[2] * 0.002,
                        ],
                        tex_coords: uvs[i],
                        face_id: face_idx as u32,
                        tex_layer: overlay_layer,
                        uv_rect,
                        tint: [c[0], c[1], c[2], 1.0],
                    });
                }
                indices.extend_from_slice(&[
                    overlay_base,
                    overlay_base + 1,
                    overlay_base + 2,
                    overlay_base + 2,
                    overlay_base + 3,
                    overlay_base,
                ]);
            }
        }
    }

    /// Квад воды: текстура берётся из анимационной полосы по `tex_layer`
    /// (Water — стоячая, WaterFlow — текущая/падающая), `tex_coords` задают
    /// тайлинг в мировых координатах и поворот направления течения.
    fn emit_water_quad(
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u32>,
        face_idx: usize,
        positions: [[f32; 3]; 4],
        tex_coords: [[f32; 2]; 4],
        tex_layer: u32,
    ) {
        let base_vertex = vertices.len() as u32;
        for i in 0..4 {
            vertices.push(Vertex {
                position: positions[i],
                tex_coords: tex_coords[i],
                face_id: face_idx as u32,
                tex_layer,
                uv_rect: [0.0, 0.0, 1.0, 1.0],
                tint: [1.0, 1.0, 1.0, 1.0],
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

    /// Совместимая обёртка: возвращает объединённый меш (непрозрачные блоки
    /// и вода в одном буфере). Игровой рендер использует `build_meshes`,
    /// чтобы рисовать воду отдельным прозрачным проходом.
    pub fn build_mesh<F>(
        &self,
        chunk_x: i32,
        chunk_z: i32,
        is_world_solid: F,
    ) -> (Vec<Vertex>, Vec<u32>)
    where
        F: Fn(i32, i32, i32) -> bool,
    {
        let mut meshes =
            self.build_meshes(chunk_x, chunk_z, is_world_solid, |_, _, _| BlockType::Air);
        let base = meshes.vertices.len() as u32;
        meshes.vertices.extend_from_slice(&meshes.water_vertices);
        meshes
            .indices
            .extend(meshes.water_indices.iter().map(|idx| idx + base));
        (meshes.vertices, meshes.indices)
    }

    pub fn build_meshes<F, B>(
        &self,
        chunk_x: i32,
        chunk_z: i32,
        is_world_opaque: F,
        world_block: B,
    ) -> ChunkMeshes
    where
        F: Fn(i32, i32, i32) -> bool,
        B: Fn(i32, i32, i32) -> BlockType,
    {
        if self.solid_count == 0 {
            return ChunkMeshes::default();
        }

        let mut vertices = Vec::with_capacity(1024);
        let mut indices = Vec::with_capacity(1536);
        let mut water_vertices = Vec::new();
        let mut water_indices = Vec::new();

        let base_wx = chunk_x * CHUNK_SIZE as i32;
        let base_wz = chunk_z * CHUNK_SIZE as i32;
        let max_y = self.max_surface_y.min(CHUNK_HEIGHT);
        // Один буфер маски на все шесть проходов вместо шести аллокаций.
        let mut mask = vec![BlockType::Air; (CHUNK_SIZE * max_y).max(CHUNK_SIZE * CHUNK_SIZE)];
        // Растения, факелы и лестницы собираются во время первого прохода,
        // чтобы не сканировать объём чанка ещё три раза.
        let mut cross_blocks: Vec<(i32, i32, i32)> = Vec::new();
        let mut torch_blocks: Vec<(i32, i32, i32)> = Vec::new();
        let mut ladder_blocks: Vec<(i32, i32, i32)> = Vec::new();
        let mut cauldron_blocks: Vec<(i32, i32, i32)> = Vec::new();
        let mut water_blocks: Vec<(i32, i32, i32)> = Vec::new();
        let mut door_blocks: Vec<(i32, i32, i32)> = Vec::new();
        let mut trapdoor_blocks: Vec<(i32, i32, i32)> = Vec::new();

        // `y` здесь и ниже — мировая высота блока.
        let check_neighbor = |lx: i32, y: i32, lz: i32| -> bool {
            if (lx as u32) < CHUNK_SIZE as u32 && (lz as u32) < CHUNK_SIZE as u32 && y_in_range(y) {
                self.is_opaque_local(lx, y, lz)
            } else if y < CHUNK_MIN_Y {
                true
            } else if !y_in_range(y) {
                false
            } else {
                is_world_opaque(base_wx + lx, y, base_wz + lz)
            }
        };
        // Точный тип блока-соседа (уровень воды, направление течения), в том
        // числе за границей чанка — через переданный `world_block`.
        let neighbor_block = |lx: i32, y: i32, lz: i32| -> BlockType {
            if (lx as u32) < CHUNK_SIZE as u32 && (lz as u32) < CHUNK_SIZE as u32 && y_in_range(y) {
                self.get_block(lx as usize, y, lz as usize)
            } else if !y_in_range(y) {
                BlockType::Air
            } else {
                world_block(base_wx + lx, y, base_wz + lz)
            }
        };

        // 1. ВЕРХ (+Y, face_idx = 0) и НИЗ (-Y, face_idx = 1)
        for face_idx in 0..=1 {
            let dy = if face_idx == 0 { 1 } else { -1 };

            for sy in 0..max_y {
                let wy = y_from_index(sy);
                let mut has_any = false;
                for z in 0..CHUNK_SIZE {
                    for x in 0..CHUNK_SIZE {
                        let block = self.get_block(x, wy, z);
                        if face_idx == 0 {
                            if block.is_cross_plant() {
                                cross_blocks.push((x as i32, wy, z as i32));
                            } else if block == BlockType::Torch {
                                torch_blocks.push((x as i32, wy, z as i32));
                            } else if block.is_ladder() {
                                ladder_blocks.push((x as i32, wy, z as i32));
                            } else if block.is_cauldron() {
                                cauldron_blocks.push((x as i32, wy, z as i32));
                            } else if block.is_door() {
                                door_blocks.push((x as i32, wy, z as i32));
                            } else if block.is_trapdoor() {
                                trapdoor_blocks.push((x as i32, wy, z as i32));
                            } else if block.is_water() {
                                water_blocks.push((x as i32, wy, z as i32));
                            }
                        }
                        if block != BlockType::Air
                            && !block.is_torch()
                            && !block.is_cross_plant()
                            && !block.is_chest()
                            && !block.is_ladder()
                            && !block.is_cauldron()
                            && !block.is_door()
                            && !block.is_trapdoor()
                            && !block.is_water()
                            && !check_neighbor(x as i32, wy + dy, z as i32)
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
                        while block != BlockType::Grass
                            && x + w < CHUNK_SIZE
                            && mask[z * CHUNK_SIZE + x + w] == block
                        {
                            w += 1;
                        }

                        let mut h = 1;
                        'outer_y: while block != BlockType::Grass && z + h < CHUNK_SIZE {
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
                            let yf = (wy + 1) as f32;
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
                            let yf = wy as f32;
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

            for z in 0..CHUNK_SIZE {
                let mut has_any = false;
                for y in 0..max_y {
                    let wy = y_from_index(y);
                    for x in 0..CHUNK_SIZE {
                        let block = self.get_block(x, wy, z);
                        if block != BlockType::Air
                            && !block.is_torch()
                            && !block.is_cross_plant()
                            && !block.is_chest()
                            && !block.is_ladder()
                            && !block.is_cauldron()
                            && !block.is_door()
                            && !block.is_trapdoor()
                            && !block.is_water()
                            && !check_neighbor(x as i32, wy, z as i32 + dz)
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
                        while block != BlockType::Grass
                            && x + w < CHUNK_SIZE
                            && mask[y * CHUNK_SIZE + x + w] == block
                        {
                            w += 1;
                        }

                        let mut h = 1;
                        'outer_z: while block != BlockType::Grass && y + h < max_y {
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
                        let y0 = y_from_index(y) as f32;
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

            for x in 0..CHUNK_SIZE {
                let mut has_any = false;
                for y in 0..max_y {
                    let wy = y_from_index(y);
                    for z in 0..CHUNK_SIZE {
                        let block = self.get_block(x, wy, z);
                        if block != BlockType::Air
                            && !block.is_torch()
                            && !block.is_cross_plant()
                            && !block.is_chest()
                            && !block.is_ladder()
                            && !block.is_cauldron()
                            && !block.is_door()
                            && !block.is_trapdoor()
                            && !block.is_water()
                            && !check_neighbor(x as i32 + dx, wy, z as i32)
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
                        while block != BlockType::Grass
                            && z + w < CHUNK_SIZE
                            && mask[y * CHUNK_SIZE + z + w] == block
                        {
                            w += 1;
                        }

                        let mut h = 1;
                        'outer_x: while block != BlockType::Grass && y + h < max_y {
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
                        let y0 = y_from_index(y) as f32;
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
        for (x, y, z) in cross_blocks {
            Self::emit_cross_plant(&mut vertices, &mut indices, base_wx + x, y, base_wz + z);
        }

        // 5. ФАКЕЛЫ: объёмная 3D-геометрия (2×10×2 пикселя, как в Minecraft)
        for (x, y, z) in torch_blocks {
            Self::emit_torch(&mut vertices, &mut indices, base_wx + x, y, base_wz + z);
        }

        // 6. ЛЕСТНИЦЫ: плоская панель у стены, видимая с обеих сторон.
        for (x, y, z) in ladder_blocks {
            let block = self.get_block(x as usize, y, z as usize);
            Self::emit_ladder(
                &mut vertices,
                &mut indices,
                base_wx + x,
                y,
                base_wz + z,
                block,
            );
        }

        // 6b. КОТЛЫ: полый блок — внешний куб с прозрачными проёмами и
        // внутренние стенки/дно, видимые через верхнее отверстие.
        for (x, y, z) in cauldron_blocks {
            Self::emit_cauldron(&mut vertices, &mut indices, base_wx + x, y, base_wz + z);
        }

        // 6c. ДВЕРИ: тонкая панель (1 px) высотой в 1 блок, стоящая в
        // центре клетки. В открытом состоянии поворачивается к правой стене
        // (или к левой, если стены справа нет).
        for (x, y, z) in door_blocks {
            let block = self.get_block(x as usize, y, z as usize);
            // Стена справа — если хотя бы один из двух блоков двери (нижний
            // и верхний) имеет твёрдого соседа справа.
            let right_wall = neighbor_block(x + 1, y, z).is_collision_solid()
                || neighbor_block(x + 1, y + 1, z).is_collision_solid();
            Self::emit_door(
                &mut vertices,
                &mut indices,
                base_wx + x,
                y,
                base_wz + z,
                block,
                right_wall,
            );
        }

        // 6d. ЛЮКИ: тонкая горизонтальная панель (1 px).
        for (x, y, z) in trapdoor_blocks {
            let block = self.get_block(x as usize, y, z as usize);
            Self::emit_trapdoor(
                &mut vertices,
                &mut indices,
                base_wx + x,
                y,
                base_wz + z,
                block,
            );
        }

        // 7. ВОДА: отдельный прозрачный меш. Верхняя поверхность строится
        // по высотам углов: угол усредняет высоты соседних клеток воды,
        // поэтому уровни 0..7 плавно перетекают друг в друга наклонной
        // поверхностью, как в Minecraft, а не ступеньками из целых блоков.
        // Верх источника — стоячая вода, течение/водопад — поток; UV
        // поворачиваются так, чтобы анимация шла вдоль направления течения.
        // Высота клетки для угла: полная, если над клеткой есть вода или
        // это падающий столб, иначе — высота поверхности по уровню.
        let water_col_height = |cx: i32, cy: i32, cz: i32| -> Option<f32> {
            let b = neighbor_block(cx, cy, cz);
            if !b.is_water() {
                return None;
            }
            if b == BlockType::WaterFalling || neighbor_block(cx, cy + 1, cz).is_water() {
                Some(1.0)
            } else {
                Some(b.water_surface_height())
            }
        };
        for (x, y, z) in water_blocks {
            let block = self.get_block(x as usize, y, z as usize);
            let is_still = block == BlockType::Water;
            let tex_layer = if is_still {
                TextureId::Water.layer()
            } else {
                TextureId::WaterFlow.layer()
            };
            let height = block.water_surface_height();
            let x0 = (base_wx + x) as f32;
            let x1 = x0 + 1.0;
            let y_bottom = y as f32;
            let z0 = (base_wz + z) as f32;
            let z1 = z0 + 1.0;
            let above = neighbor_block(x, y + 1, z);
            // Полная высота клетки (падающий столб или вода сверху).
            let full = block == BlockType::WaterFalling || above.is_water();

            // Высоты четырёх углов верхней поверхности: среднее по всем
            // клеткам воды, которые сходятся в этом углу.
            let mut corners = [[0.0f32; 2]; 2];
            for (ix, row) in corners.iter_mut().enumerate() {
                for (iz, corner) in row.iter_mut().enumerate() {
                    let dx = if ix == 0 { -1 } else { 1 };
                    let dz = if iz == 0 { -1 } else { 1 };
                    let mut sum = 0.0f32;
                    let mut cnt = 0u32;
                    for (ox, oz) in [(0, 0), (dx, 0), (0, dz), (dx, dz)] {
                        if let Some(h) = water_col_height(x + ox, y, z + oz) {
                            sum += h;
                            cnt += 1;
                        }
                    }
                    *corner = if cnt > 0 { sum / cnt as f32 } else { height };
                }
            }
            let c00 = corners[0][0];
            let c10 = corners[1][0];
            let c01 = corners[0][1];
            let c11 = corners[1][1];

            // Горизонтальное направление потока: к соседу с более низкой
            // поверхностью (больший уровень) или к перепаду вниз.
            let flow_dir = if is_still || block == BlockType::WaterFalling {
                (0, 1)
            } else {
                let own_level = block.water_level().unwrap_or(7);
                let mut best: Option<(u8, (i32, i32))> = None;
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let nb = neighbor_block(x + dx, y, z + dz);
                    let candidate_level = if nb.is_water() {
                        if nb == BlockType::WaterFalling {
                            Some(8)
                        } else {
                            let level = nb.water_level().unwrap_or(7);
                            (level > own_level).then_some(level)
                        }
                    } else if !nb.is_opaque() {
                        let below_nb = neighbor_block(x + dx, y - 1, z + dz);
                        (below_nb == BlockType::Air || below_nb == BlockType::ShortGrass)
                            .then_some(8)
                    } else {
                        None
                    };
                    if let Some(level) = candidate_level {
                        if best.is_none_or(|(cur, _)| level > cur) {
                            best = Some((level, (dx, dz)));
                        }
                    }
                }
                best.map_or((0, 1), |(_, dir)| dir)
            };
            let flow_dir_f = (flow_dir.0 as f32, flow_dir.1 as f32);

            // Верх (+Y): только если сверху не вода.
            if !above.is_water() {
                let tex_coords = if is_still {
                    [[x0, z0], [x0, z1], [x1, z1], [x1, z0]]
                } else {
                    // Поворачиваем плоскость текстуры: +v вдоль направления
                    // течения, +u — перпендикулярно.
                    let map = |wx: f32, wz: f32| -> [f32; 2] {
                        let s = -flow_dir_f.1 * wx + flow_dir_f.0 * wz;
                        let t = flow_dir_f.0 * wx + flow_dir_f.1 * wz;
                        [s, t]
                    };
                    [map(x0, z0), map(x0, z1), map(x1, z1), map(x1, z0)]
                };
                Self::emit_water_quad(
                    &mut water_vertices,
                    &mut water_indices,
                    0,
                    [
                        [x0, y_bottom + c00, z0],
                        [x0, y_bottom + c01, z1],
                        [x1, y_bottom + c11, z1],
                        [x1, y_bottom + c10, z0],
                    ],
                    tex_coords,
                    tex_layer,
                );
            }

            // Низ (-Y): только если снизу не вода и не непрозрачный блок.
            let below = neighbor_block(x, y - 1, z);
            if !below.is_water() && !below.is_opaque() {
                Self::emit_water_quad(
                    &mut water_vertices,
                    &mut water_indices,
                    1,
                    [
                        [x0, y_bottom, z1],
                        [x0, y_bottom, z0],
                        [x1, y_bottom, z0],
                        [x1, y_bottom, z1],
                    ],
                    [[x0, z1], [x0, z0], [x1, z0], [x1, z1]],
                    tex_layer,
                );
            }

            // Боковые грани: 2=+Z, 3=-Z, 4=+X, 5=-X. Верхний край каждой
            // грани идёт по высотам углов, нижний — по поверхности соседа
            // (у непрозрачного/воздуха — дно клетки). Между двумя открытыми
            // клетками воды высоты общие, поэтому лишняя стенка не рисуется.
            for (face_idx, dx, dz, ca, cb) in [
                (2usize, 0, 1, c01, c11),
                (3, 0, -1, c10, c00),
                (4, 1, 0, c11, c10),
                (5, -1, 0, c00, c01),
            ] {
                let nb = neighbor_block(x + dx, y, z + dz);
                if nb.is_opaque() {
                    continue;
                }
                let nb_present = neighbor_block(x + dx, y + 1, z + dz);
                let nb_full = nb == BlockType::WaterFalling || nb_present.is_water();
                let top_a = if full { 1.0 } else { ca };
                let top_b = if full { 1.0 } else { cb };
                let (bot_a, bot_b) = if !nb.is_water() {
                    (0.0, 0.0)
                } else if nb_full {
                    (1.0, 1.0)
                } else {
                    (ca, cb)
                };
                if top_a <= bot_a + 1e-4 && top_b <= bot_b + 1e-4 {
                    continue;
                }
                let top_a = top_a.max(bot_a);
                let top_b = top_b.max(bot_b);
                let ya0 = y_bottom + bot_a;
                let yb0 = y_bottom + bot_b;
                let ya1 = y_bottom + top_a;
                let yb1 = y_bottom + top_b;
                let (positions, tex_coords) = match face_idx {
                    2 => (
                        [[x0, ya0, z1], [x1, yb0, z1], [x1, yb1, z1], [x0, ya1, z1]],
                        [[x0, -ya0], [x1, -yb0], [x1, -yb1], [x0, -ya1]],
                    ),
                    3 => (
                        [[x1, ya0, z0], [x0, yb0, z0], [x0, yb1, z0], [x1, ya1, z0]],
                        [[x1, -ya0], [x0, -yb0], [x0, -yb1], [x1, -ya1]],
                    ),
                    4 => (
                        [[x1, ya0, z1], [x1, yb0, z0], [x1, yb1, z0], [x1, ya1, z1]],
                        [[z1, -ya0], [z0, -yb0], [z0, -yb1], [z1, -ya1]],
                    ),
                    _ => (
                        [[x0, ya0, z0], [x0, yb0, z1], [x0, yb1, z1], [x0, ya1, z0]],
                        [[z0, -ya0], [z1, -yb0], [z1, -yb1], [z0, -ya1]],
                    ),
                };
                Self::emit_water_quad(
                    &mut water_vertices,
                    &mut water_indices,
                    face_idx,
                    positions,
                    tex_coords,
                    tex_layer,
                );
            }
        }

        ChunkMeshes {
            vertices,
            indices,
            water_vertices,
            water_indices,
        }
    }

    /// Котёл: внешний куб 16×16×16 с текстурами `cauldron_top/side/bottom`
    /// (в них есть прозрачные проёмы) и внутренняя полость с текстурой
    /// `cauldron_inner`: дно на высоте 3 пикселя и четыре стенки от дна до
    /// верхнего бортика. Внутренние грани смотрят внутрь, поэтому видны
    /// сквозь отверстие сверху, а задние грани отсекаются как обычно.
    fn emit_cauldron(
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u32>,
        wx: i32,
        wy: i32,
        wz: i32,
    ) {
        let eps = 0.002;
        let rect = [eps, eps, 1.0 - eps, 1.0 - eps];
        let coords = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
        let x0 = wx as f32;
        let x1 = x0 + 1.0;
        let y0 = wy as f32;
        let y1 = y0 + 1.0;
        let z0 = wz as f32;
        let z1 = z0 + 1.0;

        let mut emit =
            |corners: [[f32; 3]; 4], face_id: u32, layer: u32, tex_coords: [[f32; 2]; 4]| {
                let base = vertices.len() as u32;
                MeshBuilder::push_quad_raw(vertices, corners, tex_coords, face_id, layer, rect);
                indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
            };

        let top_layer = TextureId::CauldronTop.layer();
        let side_layer = TextureId::CauldronSide.layer();
        let bottom_layer = TextureId::CauldronBottom.layer();
        let inner_layer = TextureId::CauldronInner.layer();

        // Внешние грани.
        emit(
            [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
            0,
            top_layer,
            coords,
        );
        emit(
            [[x0, y0, z1], [x0, y0, z0], [x1, y0, z0], [x1, y0, z1]],
            1,
            bottom_layer,
            coords,
        );
        emit(
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
            2,
            side_layer,
            coords,
        );
        emit(
            [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
            3,
            side_layer,
            coords,
        );
        emit(
            [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
            4,
            side_layer,
            coords,
        );
        emit(
            [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
            5,
            side_layer,
            coords,
        );

        // Внутренняя полость: отверстие в текстуре бортика 3..13 пикселей.
        let inset = 3.0 / 16.0;
        let ix0 = x0 + inset;
        let ix1 = x1 - inset;
        let iz0 = z0 + inset;
        let iz1 = z1 - inset;
        let iy0 = y0 + inset;
        let iy1 = y1;
        // Дно полости смотрит вверх.
        emit(
            [
                [ix0, iy0, iz0],
                [ix0, iy0, iz1],
                [ix1, iy0, iz1],
                [ix1, iy0, iz0],
            ],
            0,
            inner_layer,
            coords,
        );
        // Четыре внутренние стенки, нормали внутрь.
        emit(
            [
                [ix1, iy0, iz1],
                [ix0, iy0, iz1],
                [ix0, iy1, iz1],
                [ix1, iy1, iz1],
            ],
            3,
            inner_layer,
            coords,
        );
        emit(
            [
                [ix0, iy0, iz0],
                [ix1, iy0, iz0],
                [ix1, iy1, iz0],
                [ix0, iy1, iz0],
            ],
            2,
            inner_layer,
            coords,
        );
        emit(
            [
                [ix1, iy0, iz0],
                [ix1, iy0, iz1],
                [ix1, iy1, iz1],
                [ix1, iy1, iz0],
            ],
            5,
            inner_layer,
            coords,
        );
        emit(
            [
                [ix0, iy0, iz1],
                [ix0, iy0, iz0],
                [ix0, iy1, iz0],
                [ix0, iy1, iz1],
            ],
            4,
            inner_layer,
            coords,
        );
    }

    /// Дверь: тонкая вертикальная панель (1/16 блока) на всю высоту блока.
    /// Закрыта — стоит в центре клетки; открыта — повёрнута на 90° к
    /// правой стене (или к левой, если стены справа нет).
    fn emit_door(
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u32>,
        wx: i32,
        wy: i32,
        wz: i32,
        block: BlockType,
        right_wall: bool,
    ) {
        // Текстура двери: нижняя/верхняя половина.
        let layer = block.icon_texture().layer();
        // UV берём целиком.
        let uv_rect = [0.001, 0.001, 0.999, 0.999];
        let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
        let t = 1.0 / 16.0;
        let z0 = wz as f32;
        let z1 = z0 + 1.0;
        let y0 = wy as f32;
        let y1 = y0 + 1.0;

        // Панель: вертикальный прямоугольник. Закрыта — в плоскости X=0.5
        // (толщина t вдоль X). Открыта — у правой/левой границы клетки,
        // плоскость вдоль Z.
        let open = block.is_door_open();
        let mut panels: Vec<([[f32; 3]; 4], u32)> = Vec::new();
        if !open {
            let cx = wx as f32 + 0.5;
            let hx0 = cx - t * 0.5;
            let hx1 = cx + t * 0.5;
            // плоскость X=const, видна с обеих сторон
            panels.push((
                [[hx0, y0, z0], [hx1, y0, z0], [hx1, y1, z0], [hx0, y1, z0]],
                3,
            ));
            panels.push((
                [[hx1, y0, z1], [hx0, y0, z1], [hx0, y1, z1], [hx1, y1, z1]],
                2,
            ));
        } else if right_wall {
            // открытая к правой стене: панель у X=1, плоскость Z
            let px = wx as f32 + 1.0 - t * 0.5;
            let px0 = px - t * 0.5;
            let px1 = px + t * 0.5;
            panels.push((
                [[px0, y0, z0], [px0, y0, z1], [px0, y1, z1], [px0, y1, z0]],
                5,
            ));
            panels.push((
                [[px1, y0, z1], [px1, y0, z0], [px1, y1, z0], [px1, y1, z1]],
                4,
            ));
        } else {
            // открытая к левой стене: панель у X=0
            let px = wx as f32 + t * 0.5;
            let px0 = px - t * 0.5;
            let px1 = px + t * 0.5;
            panels.push((
                [[px0, y0, z0], [px0, y0, z1], [px0, y1, z1], [px0, y1, z0]],
                5,
            ));
            panels.push((
                [[px1, y0, z1], [px1, y0, z0], [px1, y1, z0], [px1, y1, z1]],
                4,
            ));
        }

        for (corners, face_id) in panels {
            let base = vertices.len() as u32;
            MeshBuilder::push_quad_raw(vertices, corners, uvs, face_id, layer, uv_rect);
            indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
            // обратная сторона
            let base2 = vertices.len() as u32;
            MeshBuilder::push_quad_raw(
                vertices,
                [corners[1], corners[0], corners[3], corners[2]],
                [uvs[1], uvs[0], uvs[3], uvs[2]],
                face_id,
                layer,
                uv_rect,
            );
            indices.extend_from_slice(&[base2, base2 + 1, base2 + 2, base2 + 2, base2 + 3, base2]);
        }
    }

    /// Люк: тонкая горизонтальная панель (1/16 блока).
    fn emit_trapdoor(
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u32>,
        wx: i32,
        wy: i32,
        wz: i32,
        block: BlockType,
    ) {
        let layer = block.icon_texture().layer();
        let uv_rect = [0.001, 0.001, 0.999, 0.999];
        let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
        let t = 1.0 / 16.0;
        let x0 = wx as f32;
        let x1 = x0 + 1.0;
        let z0 = wz as f32;
        let z1 = z0 + 1.0;
        let y0 = wy as f32;
        let y1 = y0 + 1.0;

        let open = block.is_trapdoor_open();
        // Закрытый люк — горизонтальная панель в центре блока.
        // Открытый — вертикальная панель у южной границы (упрощение).
        let panels: Vec<([[f32; 3]; 4], u32)> = if !open {
            let cy = wy as f32 + 0.5;
            let ly0 = cy - t * 0.5;
            let ly1 = cy + t * 0.5;
            vec![
                (
                    [[x0, ly0, z0], [x1, ly0, z0], [x1, ly1, z0], [x0, ly1, z0]],
                    3,
                ),
                (
                    [[x1, ly0, z1], [x0, ly0, z1], [x0, ly1, z1], [x1, ly1, z1]],
                    2,
                ),
            ]
        } else {
            let pz = wz as f32 + 1.0 - t * 0.5;
            let pz0 = pz - t * 0.5;
            let pz1 = pz + t * 0.5;
            vec![
                (
                    [[x0, y0, pz0], [x1, y0, pz0], [x1, y1, pz0], [x0, y1, pz0]],
                    3,
                ),
                (
                    [[x1, y0, pz1], [x0, y0, pz1], [x0, y1, pz1], [x1, y1, pz1]],
                    2,
                ),
            ]
        };

        for (corners, face_id) in panels {
            let base = vertices.len() as u32;
            MeshBuilder::push_quad_raw(vertices, corners, uvs, face_id, layer, uv_rect);
            indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
            let base2 = vertices.len() as u32;
            MeshBuilder::push_quad_raw(
                vertices,
                [corners[1], corners[0], corners[3], corners[2]],
                [uvs[1], uvs[0], uvs[3], uvs[2]],
                face_id,
                layer,
                uv_rect,
            );
            indices.extend_from_slice(&[base2, base2 + 1, base2 + 2, base2 + 2, base2 + 3, base2]);
        }
    }

    /// Детерминированная высота растения (9..16 пикселей) по координатам.
    pub(crate) fn plant_height_px(wx: i32, wy: i32, wz: i32) -> f32 {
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
        let off = LADDER_WALL_OFFSET;

        let (corners, face_id) = if facing.1 > 0 {
            let z = wz as f32 + off;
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
            let z = wz as f32 + 1.0 - off;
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
            let x = wx as f32 + off;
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
            let x = wx as f32 + 1.0 - off;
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

        let x0 = wx as f32 + CROSS_PLANT_MIN;
        let x1 = wx as f32 + CROSS_PLANT_MAX;
        let z0 = wz as f32 + CROSS_PLANT_MIN;
        let z1 = wz as f32 + CROSS_PLANT_MAX;
        let cx = wx as f32 + 0.5;
        let cz = wz as f32 + 0.5;
        let y0 = wy as f32;
        let y1 = y0 + height;

        let tint = {
            let c = super::generate::grass_tint_at(wx as f32 + 0.5, wz as f32 + 0.5);
            [c[0], c[1], c[2], 1.0]
        };
        let mut emit_quad = |corners: [[f32; 3]; 4], coords: [[f32; 2]; 4]| {
            let base = vertices.len() as u32;
            MeshBuilder::push_quad_raw(vertices, corners, coords, 0, layer, uv_rect);
            for v in &mut vertices[base as usize..] {
                v.tint = tint;
            }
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
    fn water_geometry_is_built_into_separate_transparent_mesh() {
        let mut found = None;
        'search: for cx in -4..=4 {
            for cz in -4..=4 {
                let chunk = Chunk::generate(cx, cz);
                if chunk.blocks.iter().any(|b| b.is_water()) {
                    found = Some((cx, cz, chunk));
                    break 'search;
                }
            }
        }
        let (cx, cz, chunk) = found.expect("в сгенерированных чанках должна быть вода");
        let meshes = chunk.build_meshes(cx, cz, |_, _, _| false, |_, _, _| BlockType::Air);
        assert!(!meshes.water_vertices.is_empty());
        assert_eq!(meshes.water_vertices.len() % 4, 0);
        assert_eq!(meshes.water_indices.len() % 6, 0);
        assert!(
            !meshes.vertices.is_empty(),
            "суша тоже должна попасть в меш"
        );
    }

    #[test]
    fn water_mesh_slopes_between_levels_and_flow_rotates_uv() {
        use crate::world::chunk::{CHUNK_SIZE, CHUNK_VOLUME};
        let mut chunk = Chunk {
            blocks: vec![BlockType::Air; CHUNK_VOLUME],
            min_surface_y: CHUNK_HEIGHT,
            max_surface_y: 0,
            solid_count: 0,
        };
        for x in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                chunk.set_block(x, 9, z, BlockType::Stone);
            }
        }
        // Источник -> уровень 1 (течёт на восток к уровню 2) -> уровень 2.
        chunk.set_block(4, 10, 5, BlockType::Water);
        chunk.set_block(5, 10, 5, BlockType::Water1);
        chunk.set_block(6, 10, 5, BlockType::Water2);
        let meshes = chunk.build_meshes(0, 0, |_, _, _| false, |_, _, _| BlockType::Air);
        let water = &meshes.water_vertices;

        // Верхние грани — это квады из 4 вершин; ищем нужную клетку по
        // центру квада, чтобы соседние клетки не смешивались.
        let top_quad = |cell_x: i32, layer: u32| -> Vec<&Vertex> {
            water
                .as_chunks::<4>()
                .0
                .iter()
                .find(|q| {
                    q.iter().all(|v| v.face_id == 0)
                        && q.iter().all(|v| v.tex_layer == layer)
                        && ((q.iter().map(|v| v.position[0]).sum::<f32>() / 4.0)
                            - (cell_x as f32 + 0.5))
                            .abs()
                            < 1e-4
                })
                .map(|q| q.iter().collect())
                .unwrap_or_default()
        };

        // Верх источника наклонён к уровню 1: левые углы 8/9, правые —
        // среднее (8/9 + 7/9) / 2 = 5/6. Полного блока (высота 1.0) нет.
        let source_top = top_quad(4, TextureId::Water.layer());
        assert_eq!(source_top.len(), 4, "у источника должна быть верхняя грань");
        for v in &source_top {
            let expected = if v.position[0] == 4.0 {
                10.0 + 8.0 / 9.0
            } else {
                10.0 + 5.0 / 6.0
            };
            assert!(
                (v.position[1] - expected).abs() < 1e-4,
                "высота угла источника: {} вместо {expected}",
                v.position[1]
            );
        }

        // Уровень 1: слева 5/6 (общая со средним источника), справа 13/18.
        let flow_top = top_quad(5, TextureId::WaterFlow.layer());
        assert_eq!(
            flow_top.len(),
            4,
            "у текущей воды должна быть верхняя грань"
        );
        for v in &flow_top {
            let expected = if v.position[0] == 5.0 {
                10.0 + 5.0 / 6.0
            } else {
                10.0 + 13.0 / 18.0
            };
            assert!((v.position[1] - expected).abs() < 1e-4);
        }
        // Направление потока на восток: v растёт вдоль +X, u вдоль +Z.
        for v in &flow_top {
            assert!((v.tex_coords[0] - v.position[2]).abs() < 1e-4);
            assert!((v.tex_coords[1] - v.position[0]).abs() < 1e-4);
        }

        // Уровень 2 (клетка x=6): слева 13/18, справа 6/9 (край у воздуха).
        let level2_top = top_quad(6, TextureId::WaterFlow.layer());
        assert_eq!(level2_top.len(), 4);
        for v in &level2_top {
            let expected = if v.position[0] == 6.0 {
                10.0 + 13.0 / 18.0
            } else {
                10.0 + 6.0 / 9.0
            };
            assert!((v.position[1] - expected).abs() < 1e-4);
        }
        // Между открытыми клетками разного уровня нет вертикальных стенок
        // на всю высоту блока: поверхность непрерывна и наклонна.
        assert!(water.iter().all(|v| {
            !(v.face_id == 4
                && (v.position[0] - 6.0).abs() < 1e-4
                && v.position[1] > 10.0
                && v.position[1] < 11.0)
        }));
    }

    /// Гарантия: после меширования верхние грани травы в тайге темнее,
    /// чем в обычном лесу. Тест проверяет реальные вершины чанка, а не
    /// только функцию оттенка: именно здесь раньше терялся цвет из-за
    /// склейки больших квадов (tint считался только в углах квада).
    #[test]
    fn taiga_grass_is_cooler_green_after_meshing() {
        use crate::world::biome::{biome_of, world_noise, Biome};

        fn column_biome(wx: i32, wz: i32) -> Biome {
            biome_of(&world_noise().column_info(wx, wz))
        }

        fn grass_top_tint_avg(cx: i32, cz: i32) -> Option<[f32; 3]> {
            let chunk = Chunk::generate(cx, cz);
            let mut is_grass_surface = false;
            for z in 0..16 {
                for x in 0..16 {
                    for y in crate::world::chunk::CHUNK_MIN_Y..crate::world::chunk::CHUNK_MAX_Y {
                        if chunk.get_block(x, y, z) == BlockType::Grass
                            && chunk.get_block(x, y + 1, z) == BlockType::Air
                        {
                            is_grass_surface = true;
                        }
                    }
                }
            }
            if !is_grass_surface {
                return None;
            }
            let meshes = chunk.build_meshes(cx, cz, |_, _, _| false, |_, _, _| BlockType::Air);
            let layer = TextureId::GrassTop.layer();
            let mut sum = [0.0f32; 3];
            let mut count = 0.0f32;
            for v in &meshes.vertices {
                if v.face_id == 0 && v.tex_layer == layer && v.position[1] > 40.0 {
                    for (sum, value) in sum.iter_mut().zip(v.tint) {
                        *sum += value;
                    }
                    count += 1.0;
                }
            }
            (count > 0.0).then(|| [sum[0] / count, sum[1] / count, sum[2] / count])
        }

        let mut taiga: Option<(i32, i32, [f32; 3])> = None;
        let mut forest: Option<(i32, i32, [f32; 3])> = None;
        for cz in (-16..=16).rev() {
            for cx in (-16..=16).rev() {
                if taiga.is_some() && forest.is_some() {
                    break;
                }
                let wx = cx * 16 + 8;
                let wz = cz * 16 + 8;
                let b = column_biome(wx, wz);
                if b != Biome::Taiga && b != Biome::Forest {
                    continue;
                }
                // Чанк должен целиком лежать в одном биоме.
                let corners = [
                    column_biome(cx * 16, cz * 16),
                    column_biome(cx * 16 + 15, cz * 16),
                    column_biome(cx * 16, cz * 16 + 15),
                    column_biome(cx * 16 + 15, cz * 16 + 15),
                ];
                if corners.iter().any(|&c| c != b) {
                    continue;
                }
                if let Some(t) = grass_top_tint_avg(cx, cz) {
                    if b == Biome::Taiga && taiga.is_none() {
                        taiga = Some((cx, cz, t));
                    } else if b == Biome::Forest && forest.is_none() {
                        forest = Some((cx, cz, t));
                    }
                }
            }
        }
        let (tx, tz, taiga_tint) = taiga.expect("не найден чанк тайги");
        let (fx, fz, forest_tint) = forest.expect("не найден чанк леса");
        // Тайга холоднее и зеленее: доля синего к зелёному заметно выше,
        // а зелёный канал не ниже, чем в обычном лесу.
        assert!(
            taiga_tint[2] / taiga_tint[1] > (forest_tint[2] / forest_tint[1]) * 1.2,
            "трава тайги ({tx},{tz}) = {taiga_tint:?} не зеленее леса ({fx},{fz}) = {forest_tint:?}"
        );
        assert!(taiga_tint[1] >= forest_tint[1] * 0.98);
        // Каждая верхняя грань травы в тайге получает холодный оттенок, а
        // на боках есть тонированный оверлей травы.
        let chunk = Chunk::generate(tx, tz);
        let meshes = chunk.build_meshes(tx, tz, |_, _, _| false, |_, _, _| BlockType::Air);
        let layer = TextureId::GrassTop.layer();
        let overlay = TextureId::GrassOverlay.layer();
        let mut checked = 0;
        let mut overlay_checked = 0;
        for v in &meshes.vertices {
            if v.face_id == 0 && v.tex_layer == layer && v.position[1] > 40.0 {
                assert!(
                    v.tint[2] > v.tint[0] + 0.2,
                    "верх травы тайги без холодного оттенка: {:?}",
                    v.tint
                );
                checked += 1;
            }
            if v.tex_layer == overlay && (2..=5).contains(&v.face_id) {
                assert!(
                    v.tint[2] > v.tint[0] + 0.2,
                    "оверлей на боку травы тайги без оттенка: {:?}",
                    v.tint
                );
                overlay_checked += 1;
            }
        }
        assert!(checked > 16, "проверено слишком мало граней: {checked}");
        assert!(overlay_checked > 0, "на боках травы нет оверлея");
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
