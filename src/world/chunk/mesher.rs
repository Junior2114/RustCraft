use super::{Chunk, CHUNK_HEIGHT, CHUNK_SIZE};
use crate::{block::BlockType, cube::Vertex};

impl Chunk {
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

    pub fn build_mesh<F>(&self, chunk_x: i32, chunk_z: i32, is_world_solid: F) -> (Vec<Vertex>, Vec<u32>)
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

        (vertices, indices)
    }
}