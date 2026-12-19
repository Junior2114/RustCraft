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
    collections::{HashMap, HashSet, VecDeque},
    sync::{
        mpsc::{self, Receiver, Sender},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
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
    pub water_vertex_buffer: wgpu::Buffer,
    pub water_index_buffer: wgpu::Buffer,
    pub water_num_indices: u32,
}

/// GPU-буферы одного чанка: непрозрачная геометрия и прозрачный меш воды.
struct GpuChunkMesh {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    num_indices: u32,
    water_vertex_buffer: wgpu::Buffer,
    water_index_buffer: wgpu::Buffer,
    water_num_indices: u32,
}

impl LoadedChunk {
    fn with_mesh(chunk: Chunk, mesh: GpuChunkMesh) -> Self {
        Self {
            chunk,
            vertex_buffer: mesh.vertex_buffer,
            index_buffer: mesh.index_buffer,
            num_indices: mesh.num_indices,
            water_vertex_buffer: mesh.water_vertex_buffer,
            water_index_buffer: mesh.water_index_buffer,
            water_num_indices: mesh.water_num_indices,
        }
    }
}

/// Снимок правок мира для фоновых воркеров: глобальная карта нужна для
/// проверки соседних блоков при построении меша, а индекс по чанкам — чтобы
/// применять только правки текущего чанка, а не перебирать весь мир.
struct ModifiedSnapshot {
    global: HashMap<[i32; 3], BlockType>,
    by_chunk: HashMap<(i32, i32), Vec<(u16, BlockType)>>,
}

/// Упаковывает локальные координаты блока в 15-битный ключ чанка
/// `(y << 8) | (z << 4) | x` и возвращает координаты чанка.
#[inline]
fn local_edit_key(wx: i32, wy: i32, wz: i32) -> Option<((i32, i32), u16)> {
    if wy < 0 || wy >= CHUNK_HEIGHT as i32 {
        return None;
    }
    let cx = wx.div_euclid(CHUNK_SIZE as i32);
    let cz = wz.div_euclid(CHUNK_SIZE as i32);
    let lx = wx.rem_euclid(CHUNK_SIZE as i32) as u16;
    let lz = wz.rem_euclid(CHUNK_SIZE as i32) as u16;
    Some(((cx, cz), ((wy as u16) << 8) | (lz << 4) | lx))
}

struct ChunkGenTask {
    cx: i32,
    cz: i32,
    modified_snapshot: Arc<ModifiedSnapshot>,
}

/// Пределы фоновой генерации чанков. На Android меньше параллельных задач
/// и загрузок мешей за кадр, чтобы не перегружать память и не давать рывков.
const MAX_CHUNK_WORKERS: usize = if cfg!(target_os = "android") { 4 } else { 6 };
const MAX_IN_FLIGHT_CHUNKS: usize = if cfg!(target_os = "android") { 8 } else { 16 };
const MAX_CHUNK_RESULTS_PER_FRAME: usize = if cfg!(target_os = "android") { 2 } else { 3 };
const INITIAL_SYNC_CHUNKS: usize = if cfg!(target_os = "android") { 5 } else { 9 };
/// Бюджет времени на обработку загрузок чанков и отложенных мешей за кадр.
/// Ограничивает пики времени кадра при быстром движении по миру.
const WORLD_UPDATE_BUDGET: Duration = if cfg!(target_os = "android") {
    Duration::from_micros(3500)
} else {
    Duration::from_micros(6000)
};

/// Очередь отложенного перестроения мешей без дубликатов.
///
/// Позволяет размазать перестроение соседних чанков по нескольким кадрам
/// вместо синхронного рывка при загрузке чанка или установке блока.
#[derive(Default)]
struct MeshRebuildQueue {
    order: VecDeque<(i32, i32)>,
    queued: HashSet<(i32, i32)>,
}

impl MeshRebuildQueue {
    /// Добавляет координаты в очередь; `false`, если они уже там.
    fn push(&mut self, cx: i32, cz: i32) -> bool {
        if self.queued.insert((cx, cz)) {
            self.order.push_back((cx, cz));
            true
        } else {
            false
        }
    }

    fn pop(&mut self) -> Option<(i32, i32)> {
        let coord = self.order.pop_front()?;
        self.queued.remove(&coord);
        Some(coord)
    }

    #[cfg(test)]
    fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    #[cfg(test)]
    fn clear(&mut self) {
        self.order.clear();
        self.queued.clear();
    }
}

struct ChunkGenResult {
    cx: i32,
    cz: i32,
    chunk: Chunk,
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    water_vertices: Vec<Vertex>,
    water_indices: Vec<u32>,
}

/// Перебирает факелы внутри чанка в мировых координатах.
///
/// Индекс факелов в `World` избавляет от ежекадрового сканирования 9 чанков
/// (почти 300 тысяч блоков) при сборе источников света и искр.
fn for_each_chunk_torch(chunk: &Chunk, cx: i32, cz: i32, mut f: impl FnMut([i32; 3])) {
    let base_x = cx * CHUNK_SIZE as i32;
    let base_z = cz * CHUNK_SIZE as i32;
    let max_y = chunk.max_surface_y.min(CHUNK_HEIGHT);
    for y in 0..max_y {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                if chunk.get_block(x, y, z) == BlockType::Torch {
                    f([base_x + x as i32, y as i32, base_z + z as i32]);
                }
            }
        }
    }
}

fn add_chunk_torches(chunk: &Chunk, cx: i32, cz: i32, out: &mut HashSet<[i32; 3]>) {
    for_each_chunk_torch(chunk, cx, cz, |pos| {
        out.insert(pos);
    });
}

#[cfg(test)]
fn remove_chunk_torches(chunk: &Chunk, cx: i32, cz: i32, out: &mut HashSet<[i32; 3]>) {
    for_each_chunk_torch(chunk, cx, cz, |pos| {
        out.remove(&pos);
    });
}

pub struct World {
    pub chunks: HashMap<(i32, i32), LoadedChunk>,
    pub modified_blocks: HashMap<[i32; 3], BlockType>,
    /// Индекс `modified_blocks` по чанкам для быстрой генерации и загрузки.
    modified_by_chunk: HashMap<(i32, i32), HashMap<u16, BlockType>>,
    /// Кэш снимка правок для воркеров; сбрасывается при изменении блока.
    modified_snapshot: Option<Arc<ModifiedSnapshot>>,
    /// Позиции сундуков для динамического рендера (их нет в мешах чанков).
    pub chest_positions: HashSet<[i32; 3]>,
    /// Позиции факелов в загруженных чанках: используются для света и искр
    /// без сканирования объёма чанков каждый кадр.
    pub torch_positions: HashSet<[i32; 3]>,
    pub(super) decaying_grass: HashMap<[i32; 3], f32>,
    /// Очередь клеток для ближайшего тика воды/песка (с дедупликацией).
    fluid_updates: VecDeque<[i32; 3]>,
    fluid_update_set: HashSet<[i32; 3]>,
    pub total_blocks: u32,
    last_player_chunk: Option<(i32, i32)>,
    last_render_distance: i32,

    task_tx: Sender<ChunkGenTask>,
    result_rx: Receiver<ChunkGenResult>,
    in_flight: HashSet<(i32, i32)>,
    pending_mesh_rebuilds: MeshRebuildQueue,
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

                if let Some(edits) = task.modified_snapshot.by_chunk.get(&(task.cx, task.cz)) {
                    for &(key, block) in edits {
                        let lx = (key & 15) as usize;
                        let lz = ((key >> 4) & 15) as usize;
                        let ly = (key >> 8) as usize;
                        chunk.set_block(lx, ly, lz, block);
                    }
                }

                let meshes = chunk.build_meshes(
                    task.cx,
                    task.cz,
                    |wx, wy, wz| {
                        if let Some(&modified) = task.modified_snapshot.global.get(&[wx, wy, wz]) {
                            return modified.is_opaque();
                        }
                        Chunk::is_solid_world(wx, wy, wz)
                    },
                    |wx, wy, wz| {
                        if let Some(&modified) = task.modified_snapshot.global.get(&[wx, wy, wz]) {
                            return modified;
                        }
                        Chunk::generated_block(wx, wy, wz)
                    },
                );

                if tx
                    .send(ChunkGenResult {
                        cx: task.cx,
                        cz: task.cz,
                        chunk,
                        vertices: meshes.vertices,
                        indices: meshes.indices,
                        water_vertices: meshes.water_vertices,
                        water_indices: meshes.water_indices,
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
        let mut modified_by_chunk: HashMap<(i32, i32), HashMap<u16, BlockType>> = HashMap::new();
        for (&[wx, wy, wz], &block) in &modified_blocks {
            if let Some((coord, key)) = local_edit_key(wx, wy, wz) {
                modified_by_chunk
                    .entry(coord)
                    .or_default()
                    .insert(key, block);
            }
        }

        Self {
            chunks: HashMap::new(),
            modified_blocks,
            modified_by_chunk,
            modified_snapshot: None,
            chest_positions,
            torch_positions: HashSet::new(),
            decaying_grass: HashMap::new(),
            fluid_updates: VecDeque::new(),
            fluid_update_set: HashSet::new(),
            total_blocks: 0,
            last_player_chunk: None,
            last_render_distance: 0,
            task_tx,
            result_rx,
            in_flight: HashSet::new(),
            pending_mesh_rebuilds: MeshRebuildQueue::default(),
        }
    }

    /// Применяет сохранённые правки одного чанка; возвращает `true`, если
    /// хотя бы один блок изменился.
    fn apply_chunk_edits(chunk: &mut Chunk, edits: Option<&HashMap<u16, BlockType>>) -> bool {
        let Some(edits) = edits else {
            return false;
        };
        let mut changed = false;
        for (&key, &block) in edits {
            let lx = (key & 15) as usize;
            let lz = ((key >> 4) & 15) as usize;
            let ly = (key >> 8) as usize;
            if chunk.set_block(lx, ly, lz, block) {
                changed = true;
            }
        }
        changed
    }

    /// Возвращает актуальный снимок правок, пересобирая его только после
    /// реальных изменений мира. Раньше клонирование всей карты правок
    /// происходило каждый кадр, пока генерировались недостающие чанки.
    fn edits_snapshot(&mut self) -> Arc<ModifiedSnapshot> {
        if let Some(snapshot) = &self.modified_snapshot {
            return Arc::clone(snapshot);
        }
        let by_chunk = self
            .modified_by_chunk
            .iter()
            .map(|(&coord, edits)| {
                (
                    coord,
                    edits.iter().map(|(&key, &block)| (key, block)).collect(),
                )
            })
            .collect();
        let snapshot = Arc::new(ModifiedSnapshot {
            global: self.modified_blocks.clone(),
            by_chunk,
        });
        self.modified_snapshot = Some(Arc::clone(&snapshot));
        snapshot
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
        } else {
            // Для незагруженных чанков отдаём тот же детерминированный блок,
            // который сгенерировал бы `Chunk::generate` (с песком и водой).
            Chunk::generated_block(wx, wy, wz)
        }
    }

    fn create_gpu_buffers(
        device: &wgpu::Device,
        vertices: &[Vertex],
        indices: &[u32],
    ) -> (wgpu::Buffer, wgpu::Buffer, u32) {
        // Пустой буфер допустим, но создаём его через явный размер, чтобы
        // не передавать нулевой срез в `create_buffer_init`.
        let vertex_buffer = if vertices.is_empty() {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Empty Chunk Vertex Buffer"),
                size: 4,
                usage: wgpu::BufferUsages::VERTEX,
                mapped_at_creation: false,
            })
        } else {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Chunk Vertex Buffer"),
                contents: bytemuck::cast_slice(vertices),
                usage: wgpu::BufferUsages::VERTEX,
            })
        };

        let index_buffer = if indices.is_empty() {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Empty Chunk Index Buffer"),
                size: 4,
                usage: wgpu::BufferUsages::INDEX,
                mapped_at_creation: false,
            })
        } else {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Chunk Index Buffer"),
                contents: bytemuck::cast_slice(indices),
                usage: wgpu::BufferUsages::INDEX,
            })
        };

        (vertex_buffer, index_buffer, indices.len() as u32)
    }

    fn build_gpu_mesh(
        device: &wgpu::Device,
        vertices: &[Vertex],
        indices: &[u32],
        water_vertices: &[Vertex],
        water_indices: &[u32],
    ) -> GpuChunkMesh {
        let (vertex_buffer, index_buffer, num_indices) =
            Self::create_gpu_buffers(device, vertices, indices);
        let (water_vertex_buffer, water_index_buffer, water_num_indices) =
            Self::create_gpu_buffers(device, water_vertices, water_indices);
        GpuChunkMesh {
            vertex_buffer,
            index_buffer,
            num_indices,
            water_vertex_buffer,
            water_index_buffer,
            water_num_indices,
        }
    }

    fn upload_mesh(
        device: &wgpu::Device,
        chunk: &Chunk,
        cx: i32,
        cz: i32,
        existing_chunks: &HashMap<(i32, i32), LoadedChunk>,
        modified_blocks: &HashMap<[i32; 3], BlockType>,
    ) -> GpuChunkMesh {
        let meshes = chunk.build_meshes(
            cx,
            cz,
            |wx, wy, wz| {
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
            },
            |wx, wy, wz| {
                if let Some(&modified) = modified_blocks.get(&[wx, wy, wz]) {
                    return modified;
                }
                if wy < 0 || wy >= CHUNK_HEIGHT as i32 {
                    return BlockType::Air;
                }
                let ncx = wx.div_euclid(CHUNK_SIZE as i32);
                let ncz = wz.div_euclid(CHUNK_SIZE as i32);
                let lx = wx.rem_euclid(CHUNK_SIZE as i32);
                let lz = wz.rem_euclid(CHUNK_SIZE as i32);
                if let Some(neighbor) = existing_chunks.get(&(ncx, ncz)) {
                    if (lx as u32) < CHUNK_SIZE as u32 && (lz as u32) < CHUNK_SIZE as u32 {
                        neighbor
                            .chunk
                            .get_block(lx as usize, wy as usize, lz as usize)
                    } else {
                        Chunk::generated_block(wx, wy, wz)
                    }
                } else {
                    Chunk::generated_block(wx, wy, wz)
                }
            },
        );

        Self::build_gpu_mesh(
            device,
            &meshes.vertices,
            &meshes.indices,
            &meshes.water_vertices,
            &meshes.water_indices,
        )
    }
    fn rebuild_chunk_mesh(&mut self, device: &wgpu::Device, cx: i32, cz: i32) {
        if let Some(loaded) = self.chunks.remove(&(cx, cz)) {
            let mesh = Self::upload_mesh(
                device,
                &loaded.chunk,
                cx,
                cz,
                &self.chunks,
                &self.modified_blocks,
            );
            self.chunks
                .insert((cx, cz), LoadedChunk::with_mesh(loaded.chunk, mesh));
        }
    }

    pub(super) fn apply_single_block(
        &mut self,
        _device: &wgpu::Device,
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
            let old_block = loaded.chunk.get_block(lx, wy as usize, lz);
            let ok = loaded.chunk.set_block(lx, wy as usize, lz, block);
            if ok {
                self.total_blocks = self.total_blocks - old_count + loaded.chunk.solid_count;
                self.modified_blocks.insert([wx, wy, wz], block);
                if let Some((coord, key)) = local_edit_key(wx, wy, wz) {
                    self.modified_by_chunk
                        .entry(coord)
                        .or_default()
                        .insert(key, block);
                }
                self.modified_snapshot = None;
                if block.is_chest() {
                    self.chest_positions.insert([wx, wy, wz]);
                } else {
                    self.chest_positions.remove(&[wx, wy, wz]);
                }
                if old_block == BlockType::Torch {
                    self.torch_positions.remove(&[wx, wy, wz]);
                }
                if block == BlockType::Torch {
                    self.torch_positions.insert([wx, wy, wz]);
                }
            }
            ok
        } else {
            false
        };

        if changed {
            self.schedule_fluid_neighborhood(wx, wy, wz);
            // Текущий чанк перестраиваем первым, соседей — по бюджету в update.
            self.pending_mesh_rebuilds.push(cx, cz);
            if lx == 0 {
                self.pending_mesh_rebuilds.push(cx - 1, cz);
            } else if lx == CHUNK_SIZE - 1 {
                self.pending_mesh_rebuilds.push(cx + 1, cz);
            }
            if lz == 0 {
                self.pending_mesh_rebuilds.push(cx, cz - 1);
            } else if lz == CHUNK_SIZE - 1 {
                self.pending_mesh_rebuilds.push(cx, cz + 1);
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

    /// Перестраивает отложенные меши, не превышая бюджет времени кадра.
    /// Хотя бы один меш обрабатывается за вызов, чтобы очередь не застряла.
    fn process_pending_meshes(&mut self, device: &wgpu::Device, deadline: Instant) {
        let mut rebuilt = 0usize;
        while let Some((cx, cz)) = self.pending_mesh_rebuilds.pop() {
            if rebuilt > 0 && Instant::now() >= deadline {
                // Ещё один кадр подождёт; возвращаем координаты в очередь.
                let _ = self.pending_mesh_rebuilds.push(cx, cz);
                break;
            }
            self.rebuild_chunk_mesh(device, cx, cz);
            rebuilt += 1;
        }
    }

    pub fn update(&mut self, device: &wgpu::Device, player_pos: Vec3, render_distance: i32) {
        let frame_start = Instant::now();
        let budget_deadline = frame_start + WORLD_UPDATE_BUDGET;
        let center @ (pcx, pcz) = Self::world_to_chunk_coords(player_pos);

        // Сначала обновляем то, что игрок только что изменил/поставил.
        self.process_pending_meshes(device, budget_deadline);

        if self.last_player_chunk != Some(center) || self.last_render_distance != render_distance {
            self.last_player_chunk = Some(center);
            self.last_render_distance = render_distance;
            let mut removed_blocks = 0u32;
            let mut removed_torches = Vec::new();
            self.chunks.retain(|&(cx, cz), loaded| {
                let keep =
                    (cx - pcx).abs() <= render_distance && (cz - pcz).abs() <= render_distance;
                if !keep {
                    removed_blocks += loaded.chunk.solid_count;
                    for_each_chunk_torch(&loaded.chunk, cx, cz, |pos| {
                        removed_torches.push(pos);
                    });
                }
                keep
            });
            for pos in removed_torches {
                self.torch_positions.remove(&pos);
            }
            self.total_blocks = self.total_blocks.saturating_sub(removed_blocks);
        }

        let mut newly_inserted = Vec::new();
        for processed in 0..MAX_CHUNK_RESULTS_PER_FRAME {
            if processed > 0 && Instant::now() >= budget_deadline {
                break;
            }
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

            let had_recent_edits = Self::apply_chunk_edits(
                &mut res.chunk,
                self.modified_by_chunk.get(&(res.cx, res.cz)),
            );

            let mesh = if had_recent_edits {
                Self::upload_mesh(
                    device,
                    &res.chunk,
                    res.cx,
                    res.cz,
                    &self.chunks,
                    &self.modified_blocks,
                )
            } else {
                Self::build_gpu_mesh(
                    device,
                    &res.vertices,
                    &res.indices,
                    &res.water_vertices,
                    &res.water_indices,
                )
            };

            self.total_blocks += res.chunk.solid_count;
            add_chunk_torches(&res.chunk, res.cx, res.cz, &mut self.torch_positions);
            self.chunks
                .insert((res.cx, res.cz), LoadedChunk::with_mesh(res.chunk, mesh));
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
            // Соседние меши ставим в очередь: они перестроятся по бюджету
            // в ближайших кадрах, без длинного рывка в текущем.
            let mut neighbors: Vec<(i32, i32)> = neighbors_to_rebuild.into_iter().collect();
            neighbors.sort_unstable_by_key(|&(cx, cz)| {
                (cx - pcx) * (cx - pcx) + (cz - pcz) * (cz - pcz)
            });
            for (ncx, ncz) in neighbors {
                self.pending_mesh_rebuilds.push(ncx, ncz);
            }
        }
        self.process_pending_meshes(device, budget_deadline);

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
            for (generated, (_, (cx, cz))) in missing.iter().take(INITIAL_SYNC_CHUNKS).enumerate() {
                if generated > 0 && Instant::now() >= budget_deadline {
                    break;
                }
                let mut chunk = Chunk::generate(*cx, *cz);
                Self::apply_chunk_edits(&mut chunk, self.modified_by_chunk.get(&(*cx, *cz)));
                let mesh = Self::upload_mesh(
                    device,
                    &chunk,
                    *cx,
                    *cz,
                    &self.chunks,
                    &self.modified_blocks,
                );
                self.total_blocks += chunk.solid_count;
                add_chunk_torches(&chunk, *cx, *cz, &mut self.torch_positions);
                self.chunks
                    .insert((*cx, *cz), LoadedChunk::with_mesh(chunk, mesh));
            }
            return;
        }

        // Кэшированный снимок правок: клонируется только после правок мира.
        let snapshot = self.edits_snapshot();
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
    fn torch_index_finds_only_torches_in_chunk() {
        let cx = -2;
        let cz = 3;
        let mut chunk = Chunk::generate(cx, cz);
        chunk.set_block(4, 90, 7, BlockType::Torch);
        chunk.set_block(5, 90, 7, BlockType::Torch);
        chunk.set_block(5, 90, 7, BlockType::Air);
        let mut found = HashSet::new();
        add_chunk_torches(&chunk, cx, cz, &mut found);
        let expected = [cx * CHUNK_SIZE as i32 + 4, 90, cz * CHUNK_SIZE as i32 + 7];
        assert_eq!(found.len(), 1);
        assert!(found.contains(&expected));
        remove_chunk_torches(&chunk, cx, cz, &mut found);
        assert!(found.is_empty());
    }

    #[test]
    fn mesh_rebuild_queue_deduplicates_and_keeps_order() {
        let mut queue = MeshRebuildQueue::default();
        assert!(queue.is_empty());
        assert!(queue.push(1, 2));
        assert!(!queue.push(1, 2));
        assert!(queue.push(3, 4));
        assert_eq!(queue.pop(), Some((1, 2)));
        assert!(queue.push(1, 2));
        assert_eq!(queue.pop(), Some((3, 4)));
        assert_eq!(queue.pop(), Some((1, 2)));
        assert_eq!(queue.pop(), None);
        assert!(queue.is_empty());
        queue.push(5, 6);
        queue.clear();
        assert!(queue.is_empty());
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
