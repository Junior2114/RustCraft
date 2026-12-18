pub mod chunk;
pub mod noise;
pub mod save;

mod raycast;
mod ticks;

use crate::{
    block::BlockType,
    chunk::{Chunk, CHUNK_HEIGHT, CHUNK_SIZE},
    cube::Vertex,
};
use glam::Vec3;
use std::{
    collections::{HashMap, HashSet},
    sync::{
        mpsc::{self, Receiver, Sender},
        Arc, Mutex,
    },
    thread,
};
use wgpu::util::DeviceExt;

/// Вторая половина большого сундука.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ChestPair {
    pub partner: [i32; 3],
    /// `true`, если текущий блок — левая половина (шов с восточной стороны).
    pub self_is_left: bool,
}

/// Решает пару половин большого сундука по расположению блоков.
///
/// Ванильные правила: сундук соединяется только с соседом того же
/// ориентации; левая половина (`self_is_left`) стоит на
/// стороне, противоположной `clockwise` (см. `ChestBlock.getChestType`).
pub fn chest_pair_with(
    block_at: impl Fn([i32; 3]) -> BlockType,
    pos: [i32; 3],
    block: BlockType,
) -> Option<ChestPair> {
    let facing = block.chest_facing()?;
    let cw = crate::block::rotate_cw(facing);
    let ccw = crate::block::rotate_ccw(facing);
    let is_partner = |dir: (i32, i32)| {
        let neighbor = block_at([pos[0] + dir.0, pos[1], pos[2] + dir.1]);
        neighbor.is_chest() && neighbor.chest_facing() == Some(facing)
    };

    let left = is_partner(cw);
    let right = is_partner(ccw);
    if left == right {
        return None;
    }

    let (dir, self_is_left) = if left { (cw, true) } else { (ccw, false) };
    // Третий сундук в цепочке не даёт соединиться первым двум.
    if block_at([pos[0] + dir.0 * 2, pos[1], pos[2] + dir.1 * 2]).is_chest() {
        return None;
    }

    Some(ChestPair {
        partner: [pos[0] + dir.0, pos[1], pos[2] + dir.1],
        self_is_left,
    })
}

pub struct LoadedChunk {
    pub chunk: Chunk,
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub num_indices: u32,
}

struct ChunkGenTask {
    cx: i32,
    cz: i32,
    modified_snapshot: Arc<HashMap<[i32; 3], BlockType>>,
}

/// Пределы фоновой генерации чанков. На Android меньше параллельных задач
/// и загрузок мешей за кадр, чтобы не перегружать память и не давать рывков.
const MAX_CHUNK_WORKERS: usize = if cfg!(target_os = "android") { 4 } else { 6 };
const MAX_IN_FLIGHT_CHUNKS: usize = if cfg!(target_os = "android") { 8 } else { 16 };
const MAX_CHUNK_RESULTS_PER_FRAME: usize = if cfg!(target_os = "android") { 2 } else { 3 };
const INITIAL_SYNC_CHUNKS: usize = if cfg!(target_os = "android") { 5 } else { 9 };

struct ChunkGenResult {
    cx: i32,
    cz: i32,
    chunk: Chunk,
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}

pub struct World {
    pub chunks: HashMap<(i32, i32), LoadedChunk>,
    pub modified_blocks: HashMap<[i32; 3], BlockType>,
    /// Позиции сундуков для динамического рендера (их нет в мешах чанков).
    pub chest_positions: HashSet<[i32; 3]>,
    pub(super) decaying_grass: HashMap<[i32; 3], f32>,
    pub total_blocks: u32,
    last_player_chunk: Option<(i32, i32)>,
    last_render_distance: i32,

    task_tx: Sender<ChunkGenTask>,
    result_rx: Receiver<ChunkGenResult>,
    in_flight: HashSet<(i32, i32)>,
}

impl World {
    pub fn new(modified_blocks: HashMap<[i32; 3], BlockType>) -> Self {
        let (task_tx, task_rx) = mpsc::channel::<ChunkGenTask>();
        let (result_tx, result_rx) = mpsc::channel::<ChunkGenResult>();
        let shared_rx = Arc::new(Mutex::new(task_rx));

        let worker_count = thread::available_parallelism()
            .map(|n| (n.get().saturating_sub(1)).clamp(2, MAX_CHUNK_WORKERS))
            .unwrap_or(2);

        for _ in 0..worker_count {
            let rx = Arc::clone(&shared_rx);
            let tx = result_tx.clone();
            thread::spawn(move || loop {
                let task = {
                    let Ok(guard) = rx.lock() else { break };
                    guard.recv()
                };
                let Ok(task) = task else { break };

                let mut chunk = Chunk::generate(task.cx, task.cz);
                let base_wx = task.cx * CHUNK_SIZE as i32;
                let base_wz = task.cz * CHUNK_SIZE as i32;

                for (&[wx, wy, wz], &block) in task.modified_snapshot.iter() {
                    let lx = wx - base_wx;
                    let lz = wz - base_wz;
                    if (lx as u32) < CHUNK_SIZE as u32
                        && (wy as u32) < CHUNK_HEIGHT as u32
                        && (lz as u32) < CHUNK_SIZE as u32
                    {
                        chunk.set_block(lx as usize, wy as usize, lz as usize, block);
                    }
                }

                let (vertices, indices) = chunk.build_mesh(task.cx, task.cz, |wx, wy, wz| {
                    if let Some(&modified) = task.modified_snapshot.get(&[wx, wy, wz]) {
                        return modified.is_opaque();
                    }
                    Chunk::is_solid_world(wx, wy, wz)
                });

                if tx
                    .send(ChunkGenResult {
                        cx: task.cx,
                        cz: task.cz,
                        chunk,
                        vertices,
                        indices,
                    })
                    .is_err()
                {
                    break;
                }
            });
        }

        let chest_positions = modified_blocks
            .iter()
            .filter_map(|(&pos, &block)| block.is_chest().then_some(pos))
            .collect();

        Self {
            chunks: HashMap::new(),
            modified_blocks,
            chest_positions,
            decaying_grass: HashMap::new(),
            total_blocks: 0,
            last_player_chunk: None,
            last_render_distance: 0,
            task_tx,
            result_rx,
            in_flight: HashSet::new(),
        }
    }

    #[inline]
    pub fn world_to_chunk_coords(pos: Vec3) -> (i32, i32) {
        let cx = (pos.x.floor() as i32).div_euclid(CHUNK_SIZE as i32);
        let cz = (pos.z.floor() as i32).div_euclid(CHUNK_SIZE as i32);
        (cx, cz)
    }

    /// Физическая коллизия (факел не колидирует). Для рейкаста — `is_selectable_at`.
    pub fn is_solid(&self, wx: i32, wy: i32, wz: i32) -> bool {
        if wy < 0 || wy >= CHUNK_HEIGHT as i32 {
            return false;
        }
        if let Some(&modified) = self.modified_blocks.get(&[wx, wy, wz]) {
            return modified.is_collision_solid();
        }
        let cx = wx.div_euclid(CHUNK_SIZE as i32);
        let cz = wz.div_euclid(CHUNK_SIZE as i32);
        let lx = wx.rem_euclid(CHUNK_SIZE as i32);
        let lz = wz.rem_euclid(CHUNK_SIZE as i32);

        if let Some(loaded) = self.chunks.get(&(cx, cz)) {
            loaded.chunk.is_solid_local(lx, wy, lz)
        } else {
            Chunk::is_solid_world(wx, wy, wz)
        }
    }

    /// Вторая половина большого сундука (если сундук стоит вплотную
    /// к другому сундуку с той же ориентацией).
    ///
    /// Сундук не может быть частью цепочки из трёх: если с обеих сторон
    /// стоят сундуки, половины не соединяются.
    pub fn chest_pair(&self, pos: [i32; 3], block: BlockType) -> Option<ChestPair> {
        let lookup = |p: [i32; 3]| self.get_block(p[0], p[1], p[2]);
        chest_pair_with(lookup, pos, block)
    }

    pub fn get_block(&self, wx: i32, wy: i32, wz: i32) -> BlockType {
        if wy < 0 || wy >= CHUNK_HEIGHT as i32 {
            return BlockType::Air;
        }
        if let Some(&modified) = self.modified_blocks.get(&[wx, wy, wz]) {
            return modified;
        }
        let cx = wx.div_euclid(CHUNK_SIZE as i32);
        let cz = wz.div_euclid(CHUNK_SIZE as i32);
        let lx = wx.rem_euclid(CHUNK_SIZE as i32) as usize;
        let lz = wz.rem_euclid(CHUNK_SIZE as i32) as usize;

        if let Some(loaded) = self.chunks.get(&(cx, cz)) {
            loaded.chunk.get_block(lx, wy as usize, lz)
        } else if Chunk::is_solid_world(wx, wy, wz) {
            if !Chunk::is_solid_world(wx, wy + 1, wz) && wy > 26 {
                BlockType::Grass
            } else {
                BlockType::Stone
            }
        } else {
            BlockType::Air
        }
    }

    fn create_gpu_buffers(
        device: &wgpu::Device,
        vertices: &[Vertex],
        indices: &[u32],
    ) -> (wgpu::Buffer, wgpu::Buffer, u32) {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Chunk Vertex Buffer"),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Chunk Index Buffer"),
            contents: bytemuck::cast_slice(indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        (vertex_buffer, index_buffer, indices.len() as u32)
    }

    fn upload_mesh(
        device: &wgpu::Device,
        chunk: &Chunk,
        cx: i32,
        cz: i32,
        existing_chunks: &HashMap<(i32, i32), LoadedChunk>,
        modified_blocks: &HashMap<[i32; 3], BlockType>,
    ) -> (wgpu::Buffer, wgpu::Buffer, u32) {
        let (vertices, indices) = chunk.build_mesh(cx, cz, |wx, wy, wz| {
            if let Some(&modified) = modified_blocks.get(&[wx, wy, wz]) {
                return modified.is_opaque();
            }
            let ncx = wx.div_euclid(CHUNK_SIZE as i32);
            let ncz = wz.div_euclid(CHUNK_SIZE as i32);
            let lx = wx.rem_euclid(CHUNK_SIZE as i32);
            let lz = wz.rem_euclid(CHUNK_SIZE as i32);
            if let Some(neighbor) = existing_chunks.get(&(ncx, ncz)) {
                neighbor.chunk.is_opaque_local(lx, wy, lz)
            } else {
                Chunk::is_solid_world(wx, wy, wz)
            }
        });

        Self::create_gpu_buffers(device, &vertices, &indices)
    }
    fn rebuild_chunk_mesh(&mut self, device: &wgpu::Device, cx: i32, cz: i32) {
        if let Some(loaded) = self.chunks.remove(&(cx, cz)) {
            let (vertex_buffer, index_buffer, num_indices) = Self::upload_mesh(
                device,
                &loaded.chunk,
                cx,
                cz,
                &self.chunks,
                &self.modified_blocks,
            );
            self.chunks.insert(
                (cx, cz),
                LoadedChunk {
                    chunk: loaded.chunk,
                    vertex_buffer,
                    index_buffer,
                    num_indices,
                },
            );
        }
    }

    pub(super) fn apply_single_block(
        &mut self,
        device: &wgpu::Device,
        wx: i32,
        wy: i32,
        wz: i32,
        block: BlockType,
    ) {
        let cx = wx.div_euclid(CHUNK_SIZE as i32);
        let cz = wz.div_euclid(CHUNK_SIZE as i32);
        let lx = wx.rem_euclid(CHUNK_SIZE as i32) as usize;
        let lz = wz.rem_euclid(CHUNK_SIZE as i32) as usize;

        let changed = if let Some(loaded) = self.chunks.get_mut(&(cx, cz)) {
            let old_count = loaded.chunk.solid_count;
            let ok = loaded.chunk.set_block(lx, wy as usize, lz, block);
            if ok {
                self.total_blocks = self.total_blocks - old_count + loaded.chunk.solid_count;
                self.modified_blocks.insert([wx, wy, wz], block);
                if block.is_chest() {
                    self.chest_positions.insert([wx, wy, wz]);
                } else {
                    self.chest_positions.remove(&[wx, wy, wz]);
                }
            }
            ok
        } else {
            false
        };

        if changed {
            self.rebuild_chunk_mesh(device, cx, cz);
            if lx == 0 {
                self.rebuild_chunk_mesh(device, cx - 1, cz);
            } else if lx == CHUNK_SIZE - 1 {
                self.rebuild_chunk_mesh(device, cx + 1, cz);
            }
            if lz == 0 {
                self.rebuild_chunk_mesh(device, cx, cz - 1);
            } else if lz == CHUNK_SIZE - 1 {
                self.rebuild_chunk_mesh(device, cx, cz + 1);
            }
        }
    }

    pub fn set_block(
        &mut self,
        device: &wgpu::Device,
        wx: i32,
        wy: i32,
        wz: i32,
        block: BlockType,
    ) {
        if wy < 0 || wy >= CHUNK_HEIGHT as i32 {
            return;
        }

        self.apply_single_block(device, wx, wy, wz, block);

        if wy > 0 {
            let below = [wx, wy - 1, wz];
            if block != BlockType::Air {
                if self.get_block(wx, wy - 1, wz) == BlockType::Grass {
                    self.decaying_grass.entry(below).or_insert(0.0);
                }
            } else {
                self.decaying_grass.remove(&below);
            }
        }
    }

    pub fn update(&mut self, device: &wgpu::Device, player_pos: Vec3, render_distance: i32) {
        let center @ (pcx, pcz) = Self::world_to_chunk_coords(player_pos);

        if self.last_player_chunk != Some(center) || self.last_render_distance != render_distance {
            self.last_player_chunk = Some(center);
            self.last_render_distance = render_distance;
            let mut removed_blocks = 0u32;
            self.chunks.retain(|&(cx, cz), loaded| {
                let keep =
                    (cx - pcx).abs() <= render_distance && (cz - pcz).abs() <= render_distance;
                if !keep {
                    removed_blocks += loaded.chunk.solid_count;
                }
                keep
            });
            self.total_blocks = self.total_blocks.saturating_sub(removed_blocks);
        }

        let mut newly_inserted = Vec::new();
        for _ in 0..MAX_CHUNK_RESULTS_PER_FRAME {
            let Ok(mut res) = self.result_rx.try_recv() else {
                break;
            };
            self.in_flight.remove(&(res.cx, res.cz));

            if (res.cx - pcx).abs() > render_distance || (res.cz - pcz).abs() > render_distance {
                continue;
            }
            if self.chunks.contains_key(&(res.cx, res.cz)) {
                continue;
            }

            let base_wx = res.cx * CHUNK_SIZE as i32;
            let base_wz = res.cz * CHUNK_SIZE as i32;
            let mut had_recent_edits = false;
            for (&[wx, wy, wz], &block) in &self.modified_blocks {
                let lx = wx - base_wx;
                let lz = wz - base_wz;
                if (lx as u32) < CHUNK_SIZE as u32
                    && (wy as u32) < CHUNK_HEIGHT as u32
                    && (lz as u32) < CHUNK_SIZE as u32
                    && res
                        .chunk
                        .set_block(lx as usize, wy as usize, lz as usize, block)
                {
                    had_recent_edits = true;
                }
            }

            let (vertex_buffer, index_buffer, num_indices) = if had_recent_edits {
                Self::upload_mesh(
                    device,
                    &res.chunk,
                    res.cx,
                    res.cz,
                    &self.chunks,
                    &self.modified_blocks,
                )
            } else {
                Self::create_gpu_buffers(device, &res.vertices, &res.indices)
            };

            self.total_blocks += res.chunk.solid_count;
            self.chunks.insert(
                (res.cx, res.cz),
                LoadedChunk {
                    chunk: res.chunk,
                    vertex_buffer,
                    index_buffer,
                    num_indices,
                },
            );
            newly_inserted.push((res.cx, res.cz));
        }

        if !newly_inserted.is_empty() {
            let mut neighbors_to_rebuild = HashSet::new();
            for (cx, cz) in newly_inserted {
                for (ncx, ncz) in [(cx - 1, cz), (cx + 1, cz), (cx, cz - 1), (cx, cz + 1)] {
                    if self.chunks.contains_key(&(ncx, ncz)) {
                        neighbors_to_rebuild.insert((ncx, ncz));
                    }
                }
            }
            for (ncx, ncz) in neighbors_to_rebuild {
                self.rebuild_chunk_mesh(device, ncx, ncz);
            }
        }

        // Очередь уже заполнена — не сканируем и не сортируем квадрат чанков
        // каждый кадр (на телефоне это заметная лишняя работа).
        if !self.chunks.is_empty() && self.in_flight.len() >= MAX_IN_FLIGHT_CHUNKS {
            return;
        }

        let mut missing = Vec::new();
        for dz in -render_distance..=render_distance {
            for dx in -render_distance..=render_distance {
                let coords = (pcx + dx, pcz + dz);
                if !self.chunks.contains_key(&coords) && !self.in_flight.contains(&coords) {
                    let dist_sq = dx * dx + dz * dz;
                    missing.push((dist_sq, coords));
                }
            }
        }

        if missing.is_empty() {
            return;
        }

        missing.sort_unstable_by_key(|&(dist_sq, _)| dist_sq);

        if self.chunks.is_empty() {
            for (_, (cx, cz)) in missing.iter().take(INITIAL_SYNC_CHUNKS) {
                let mut chunk = Chunk::generate(*cx, *cz);
                let base_wx = *cx * CHUNK_SIZE as i32;
                let base_wz = *cz * CHUNK_SIZE as i32;
                for (&[wx, wy, wz], &block) in &self.modified_blocks {
                    let lx = wx - base_wx;
                    let lz = wz - base_wz;
                    if (lx as u32) < CHUNK_SIZE as u32
                        && (wy as u32) < CHUNK_HEIGHT as u32
                        && (lz as u32) < CHUNK_SIZE as u32
                    {
                        chunk.set_block(lx as usize, wy as usize, lz as usize, block);
                    }
                }
                let (vertex_buffer, index_buffer, num_indices) = Self::upload_mesh(
                    device,
                    &chunk,
                    *cx,
                    *cz,
                    &self.chunks,
                    &self.modified_blocks,
                );
                self.total_blocks += chunk.solid_count;
                self.chunks.insert(
                    (*cx, *cz),
                    LoadedChunk {
                        chunk,
                        vertex_buffer,
                        index_buffer,
                        num_indices,
                    },
                );
            }
            return;
        }

        // Один снимок правок на кадр вместо клонирования всей карты под каждую задачу.
        let snapshot = Arc::new(self.modified_blocks.clone());
        for (_, (cx, cz)) in missing {
            if self.in_flight.len() >= MAX_IN_FLIGHT_CHUNKS {
                break;
            }
            self.in_flight.insert((cx, cz));
            let _ = self.task_tx.send(ChunkGenTask {
                cx,
                cz,
                modified_snapshot: Arc::clone(&snapshot),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::BlockType;

    fn block_at(
        blocks: &std::collections::HashMap<[i32; 3], BlockType>,
    ) -> impl Fn([i32; 3]) -> BlockType + use<'_> {
        move |p: [i32; 3]| *blocks.get(&p).unwrap_or(&BlockType::Air)
    }

    #[test]
    fn two_adjacent_chests_form_a_pair() {
        // Сундук на западной стороне (0,0,0) и восточный сосед (1,0,0).
        // Для сундука (0,0,0) восточный сосед существует, западного нет,
        // значит по правилам правая половина — сам блок.
        let mut blocks = std::collections::HashMap::new();
        blocks.insert([1, 0, 0], BlockType::Chest);
        blocks.insert([0, 0, 0], BlockType::Chest);

        // Для (0,0,0): сосед на востоке, dir = ccw, self_is_left = false.
        let pair = chest_pair_with(block_at(&blocks), [0, 0, 0], BlockType::Chest).unwrap();
        assert_eq!(pair.partner, [1, 0, 0]);
        assert!(!pair.self_is_left);
        // Для (1,0,0): сосед на западе, dir = cw, self_is_left = true.
        let pair = chest_pair_with(block_at(&blocks), [1, 0, 0], BlockType::Chest).unwrap();
        assert_eq!(pair.partner, [0, 0, 0]);
        assert!(pair.self_is_left);
    }

    #[test]
    fn three_chests_do_not_pair() {
        let mut blocks = std::collections::HashMap::new();
        blocks.insert([1, 0, 0], BlockType::Chest);
        blocks.insert([0, 0, 0], BlockType::Chest);
        blocks.insert([2, 0, 0], BlockType::Chest);
        for pos in [[0, 0, 0], [1, 0, 0], [2, 0, 0]] {
            assert!(chest_pair_with(block_at(&blocks), pos, BlockType::Chest).is_none());
        }
    }

    #[test]
    fn chests_with_different_orientation_do_not_pair() {
        let mut blocks = std::collections::HashMap::new();
        blocks.insert([1, 0, 0], BlockType::ChestNorth);
        blocks.insert([0, 0, 0], BlockType::Chest);
        assert!(chest_pair_with(block_at(&blocks), [0, 0, 0], BlockType::Chest).is_none());
    }
}
