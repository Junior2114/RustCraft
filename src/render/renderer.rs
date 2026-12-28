use crate::{
    camera::CameraUniform,
    chunk::{
        Chunk, CHUNK_HEIGHT, CHUNK_MIN_Y, CHUNK_SIZE, CROSS_PLANT_MAX, CROSS_PLANT_MIN,
        LADDER_WALL_OFFSET,
    },
    game::GameState,
    gameplay::game::interaction::REACH_DISTANCE,
    lighting::MAX_POINT_LIGHTS,
    mesh_builder::MeshBuilder,
    pipelines,
    player::CameraPerspective,
    render::chest_model::{append_chest, ChestHalf, INDICES_PER_CHEST, VERTICES_PER_CHEST},
    texture::Texture,
};
use glam::{Mat4, Vec3};
use std::cell::Cell;
use wgpu::util::DeviceExt;

/// Максимум вершин для контура выделенного блока: 12 тонких коробок-рёбер
/// по 6 граней (4 вершины на грань).
const MAX_OUTLINE_VERTICES: usize = 12 * 24;
/// Максимум блоков в белой рамке дерева/руды (режим срубки, клавиша ~).
const MAX_HIGHLIGHT_BLOCKS: usize = 192;
const MAX_HIGHLIGHT_VERTICES: usize = MAX_HIGHLIGHT_BLOCKS * 12 * 24;
const OUTLINE_HALF_THICKNESS: f32 = 0.0035;
const OUTLINE_PADDING: f32 = 0.002;

/// Сундуки рисуются отдельно от мешей чанков, чтобы анимировать крышку.
const MAX_RENDERED_CHESTS: usize = 128;

/// Параметры 3D-портрета Стива в инвентаре.
pub struct StevePreview {
    pub viewport: [f32; 4],
    pub look: [f32; 2],
    /// Прямоугольник в физических пикселях, который нельзя перекрывать
    /// (подсказка с названием предмета).
    pub exclude: Option<[f32; 4]>,
}

/// Пирамида видимости для отсечения чанков за пределами экрана.
/// Это заметно снижает нагрузку на телефонах: рисуются только видимые чанки.
struct Frustum {
    planes: [[f32; 4]; 6],
}

impl Frustum {
    fn from_matrix(matrix: Mat4) -> Self {
        let c = matrix.to_cols_array_2d();
        let row = |i: usize| [c[0][i], c[1][i], c[2][i], c[3][i]];
        let r0 = row(0);
        let r1 = row(1);
        let r2 = row(2);
        let r3 = row(3);

        let plane = |a: [f32; 4], b: [f32; 4], sign: f32| {
            let mut p = [
                a[0] + b[0] * sign,
                a[1] + b[1] * sign,
                a[2] + b[2] * sign,
                a[3] + b[3] * sign,
            ];
            let len = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
            if len > 1e-6 {
                p[0] /= len;
                p[1] /= len;
                p[2] /= len;
                p[3] /= len;
            }
            p
        };

        Self {
            // DirectX-проекция: x,y в [-w; w], z в [0; w].
            planes: [
                plane(r3, r0, 1.0),
                plane(r3, r0, -1.0),
                plane(r3, r1, 1.0),
                plane(r3, r1, -1.0),
                r2,
                // far-плоскость отсутствует: проекция бесконечная, за неё не отсекаем.
                [0.0, 0.0, 0.0, f32::INFINITY],
            ],
        }
    }

    fn intersects_aabb(&self, min: Vec3, max: Vec3) -> bool {
        for p in &self.planes {
            // «Положительная» вершина AABB для данной плоскости.
            let x = if p[0] >= 0.0 { max.x } else { min.x };
            let y = if p[1] >= 0.0 { max.y } else { min.y };
            let z = if p[2] >= 0.0 { max.z } else { min.z };
            if p[0] * x + p[1] * y + p[2] * z + p[3] < 0.0 {
                return false;
            }
        }
        true
    }
}

pub struct Renderer {
    render_pipeline: wgpu::RenderPipeline,
    water_pipeline: wgpu::RenderPipeline,
    water_overlay_pipeline: wgpu::RenderPipeline,
    shadow_pipeline: wgpu::RenderPipeline,
    sky_pipeline: wgpu::RenderPipeline,

    uniform_buffer: wgpu::Buffer,
    uniform_bind_group: wgpu::BindGroup,

    shadow_light_buffer: wgpu::Buffer,
    shadow_light_bind_group: wgpu::BindGroup,
    shadow_view: wgpu::TextureView,
    shadow_sampler: wgpu::Sampler,
    shadow_sample_bind_group_layout: wgpu::BindGroupLayout,
    shadow_sample_bind_group: wgpu::BindGroup,
    current_shadow_res: u32,

    sky_buffer: wgpu::Buffer,
    sky_bind_group: wgpu::BindGroup,

    preview_uniform_buffer: wgpu::Buffer,
    preview_bind_group: wgpu::BindGroup,

    depth_view: wgpu::TextureView,
    diffuse_texture: Texture,

    outline_vertex_buffer: wgpu::Buffer,
    outline_index_buffer: wgpu::Buffer,
    outline_num_indices: Cell<u32>,

    highlight_vertex_buffer: wgpu::Buffer,
    highlight_index_buffer: wgpu::Buffer,
    highlight_num_indices: Cell<u32>,

    chest_vertex_buffer: wgpu::Buffer,
    chest_index_buffer: wgpu::Buffer,
    chest_num_indices: Cell<u32>,

    // Переиспользуемые буферы кадра: не выделяют память каждый кадр.
    outline_scratch: Vec<crate::cube::Vertex>,
    highlight_scratch: Vec<crate::cube::Vertex>,
    chest_scratch: Vec<crate::cube::Vertex>,
    visible_chests_scratch: Vec<([i32; 3], f32)>,
}

impl Renderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        surface_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        game: &GameState,
    ) -> Self {
        let camera_uniform = game.build_camera_uniform();

        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Camera Uniform Buffer"),
            contents: bytemuck::bytes_of(&camera_uniform),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let uniform_bind_group_layout = pipelines::create_uniform_bind_group_layout(device);
        let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &uniform_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
            label: Some("uniform_bind_group"),
        });

        let preview_uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Inventory Preview Uniform Buffer"),
            contents: bytemuck::bytes_of(&camera_uniform),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let preview_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &uniform_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: preview_uniform_buffer.as_entire_binding(),
            }],
            label: Some("preview_bind_group"),
        });

        let sky_uniform = game.player.camera.build_sky_uniform(
            game.elapsed_time,
            game.time_of_day,
            game.settings.cloud_quality,
        );
        let sky_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Sky Uniform Buffer"),
            contents: bytemuck::bytes_of(&sky_uniform),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let sky_bind_group_layout = pipelines::create_uniform_bind_group_layout(device);
        let sky_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &sky_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: sky_buffer.as_entire_binding(),
            }],
            label: Some("sky_bind_group"),
        });

        let texture_bind_group_layout = Texture::create_bind_group_layout(device);
        let diffuse_texture = Texture::from_assets(
            device,
            queue,
            &game.assets,
            &texture_bind_group_layout,
            "block_textures",
        );

        let shadow_light_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Shadow Light Matrix Buffer"),
            contents: bytemuck::cast_slice(&camera_uniform.light_view_proj),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let shadow_light_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
                label: Some("shadow_light_bind_group_layout"),
            });

        let shadow_light_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &shadow_light_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: shadow_light_buffer.as_entire_binding(),
            }],
            label: Some("shadow_light_bind_group"),
        });

        let initial_shadow_res = game.settings.shadow_resolution.max(512);
        let shadow_view = Texture::create_depth_texture(
            device,
            initial_shadow_res,
            initial_shadow_res,
            "shadow_depth_texture",
        );
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Shadow Sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });

        let shadow_sample_bind_group_layout =
            pipelines::create_shadow_sample_bind_group_layout(device);
        let shadow_sample_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &shadow_sample_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&shadow_sampler),
                },
            ],
            label: Some("shadow_sample_bind_group"),
        });

        let render_pipeline = pipelines::create_render_pipeline(
            device,
            surface_format,
            &uniform_bind_group_layout,
            &texture_bind_group_layout,
            &shadow_sample_bind_group_layout,
        );
        let water_pipeline = pipelines::create_water_pipeline(
            device,
            surface_format,
            &uniform_bind_group_layout,
            &texture_bind_group_layout,
            &shadow_sample_bind_group_layout,
        );
        let water_overlay_pipeline = pipelines::create_water_overlay_pipeline(
            device,
            surface_format,
            &uniform_bind_group_layout,
            &texture_bind_group_layout,
        );
        let shadow_pipeline =
            pipelines::create_shadow_pipeline(device, &shadow_light_bind_group_layout);
        let sky_pipeline =
            pipelines::create_sky_pipeline(device, surface_format, &sky_bind_group_layout);

        let depth_view = Texture::create_depth_texture(device, width, height, "depth_texture");

        let outline_vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Target Outline Vertex Buffer"),
            size: (MAX_OUTLINE_VERTICES * std::mem::size_of::<crate::cube::Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut outline_indices = Vec::with_capacity(MAX_OUTLINE_VERTICES / 4 * 6);
        for quad in 0..(MAX_OUTLINE_VERTICES / 4) as u32 {
            let base = quad * 4;
            outline_indices.extend_from_slice(&[
                base,
                base + 1,
                base + 2,
                base + 2,
                base + 3,
                base,
            ]);
        }
        let outline_index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Target Outline Index Buffer"),
            contents: bytemuck::cast_slice(&outline_indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        let highlight_vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Feller Highlight Vertex Buffer"),
            size: (MAX_HIGHLIGHT_VERTICES * std::mem::size_of::<crate::cube::Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut highlight_indices = Vec::with_capacity(MAX_HIGHLIGHT_VERTICES / 4 * 6);
        for quad in 0..(MAX_HIGHLIGHT_VERTICES / 4) as u32 {
            let base = quad * 4;
            highlight_indices.extend_from_slice(&[
                base,
                base + 1,
                base + 2,
                base + 2,
                base + 3,
                base,
            ]);
        }
        let highlight_index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Feller Highlight Index Buffer"),
            contents: bytemuck::cast_slice(&highlight_indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        let chest_vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Chest Vertex Buffer"),
            size: (MAX_RENDERED_CHESTS
                * VERTICES_PER_CHEST
                * std::mem::size_of::<crate::cube::Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut chest_indices = Vec::with_capacity(MAX_RENDERED_CHESTS * INDICES_PER_CHEST);
        for chest in 0..MAX_RENDERED_CHESTS as u32 {
            for quad in 0..(INDICES_PER_CHEST / 6) as u32 {
                let base = chest * VERTICES_PER_CHEST as u32 + quad * 4;
                chest_indices.extend_from_slice(&[
                    base,
                    base + 1,
                    base + 2,
                    base + 2,
                    base + 3,
                    base,
                ]);
            }
        }
        let chest_index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Chest Index Buffer"),
            contents: bytemuck::cast_slice(&chest_indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            render_pipeline,
            water_pipeline,
            water_overlay_pipeline,
            shadow_pipeline,
            sky_pipeline,
            uniform_buffer,
            uniform_bind_group,
            shadow_light_buffer,
            shadow_light_bind_group,
            shadow_view,
            shadow_sampler,
            shadow_sample_bind_group_layout,
            shadow_sample_bind_group,
            current_shadow_res: initial_shadow_res,
            sky_buffer,
            sky_bind_group,
            preview_uniform_buffer,
            preview_bind_group,
            depth_view,
            diffuse_texture,
            outline_vertex_buffer,
            outline_index_buffer,
            outline_num_indices: Cell::new(0),
            highlight_vertex_buffer,
            highlight_index_buffer,
            highlight_num_indices: Cell::new(0),
            chest_vertex_buffer,
            chest_index_buffer,
            chest_num_indices: Cell::new(0),
            outline_scratch: Vec::with_capacity(MAX_OUTLINE_VERTICES),
            highlight_scratch: Vec::with_capacity(MAX_HIGHLIGHT_VERTICES),
            chest_scratch: Vec::with_capacity(MAX_RENDERED_CHESTS * VERTICES_PER_CHEST),
            visible_chests_scratch: Vec::with_capacity(MAX_RENDERED_CHESTS),
        }
    }

    pub fn resize(&mut self, device: &wgpu::Device, width: u32, height: u32) {
        self.depth_view = Texture::create_depth_texture(device, width, height, "depth_texture");
    }

    pub fn set_shadow_resolution(&mut self, device: &wgpu::Device, resolution: u32) {
        let res = resolution.max(512);
        if self.current_shadow_res == res {
            return;
        }
        self.current_shadow_res = res;
        self.shadow_view = Texture::create_depth_texture(device, res, res, "shadow_depth_texture");
        self.shadow_sample_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &self.shadow_sample_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&self.shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.shadow_sampler),
                },
            ],
            label: Some("shadow_sample_bind_group"),
        });
    }

    pub fn sync_uniforms(&mut self, queue: &wgpu::Queue, game: &GameState) {
        let sky_uniform = game.player.camera.build_sky_uniform(
            game.elapsed_time,
            game.time_of_day,
            game.settings.cloud_quality,
        );
        queue.write_buffer(&self.sky_buffer, 0, bytemuck::bytes_of(&sky_uniform));

        let camera_uniform = game.build_camera_uniform();
        queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&camera_uniform));

        if game.settings.shadows_enabled {
            queue.write_buffer(
                &self.shadow_light_buffer,
                0,
                bytemuck::cast_slice(&camera_uniform.light_view_proj),
            );
        }

        self.update_target_outline(queue, game);
        self.update_feller_highlight(queue, game);
        self.update_chests(queue, game);
    }

    /// Собирает меши всех сундуков рядом с игроком. Крышка открытого
    /// сундука поворачивается вокруг заднего ребра, замок движется с ней.
    fn update_chests(&mut self, queue: &wgpu::Queue, game: &GameState) {
        if game.world.chest_positions.is_empty() {
            self.chest_num_indices.set(0);
            return;
        }
        let player = game.player.position;
        let max_distance = game.settings.render_distance as f32 * CHUNK_SIZE as f32 + 24.0;
        let max_distance_sq = max_distance * max_distance;

        let mut visible = std::mem::take(&mut self.visible_chests_scratch);
        visible.clear();
        // Ближайшие сундуки важнее: при переполнении буфера отбрасываем дальние,
        // а не случайные (порядок HashSet не определён).
        visible.extend(game.world.chest_positions.iter().filter_map(|&pos| {
            let center = Vec3::new(pos[0] as f32 + 0.5, pos[1] as f32, pos[2] as f32 + 0.5);
            let dist_sq = center.distance_squared(player);
            if dist_sq > max_distance_sq {
                return None;
            }
            let (cx, cz) = crate::world::World::world_to_chunk_coords(center);
            if !game.world.chunks.contains_key(&(cx, cz)) {
                return None;
            }
            game.world
                .get_block(pos[0], pos[1], pos[2])
                .is_chest()
                .then_some((pos, dist_sq))
        }));
        visible.sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
        visible.truncate(MAX_RENDERED_CHESTS);

        // Используем `chest_anim_coord`, а не `open_chest`: после закрытия
        // интерфейса координата остаётся заданной, пока крышка опускается.
        let opened_block = game
            .chest_anim_coord
            .map(|coord| (coord, game.world.get_block(coord[0], coord[1], coord[2])));
        let opened_pair = opened_block.and_then(|(coord, block)| {
            game.world.chest_pair(coord, block).map(|pair| pair.partner)
        });

        let mut vertices = std::mem::take(&mut self.chest_scratch);
        vertices.clear();
        let mut count = 0usize;
        for &(pos, _) in &visible {
            let block = game.world.get_block(pos[0], pos[1], pos[2]);
            let pair = game.world.chest_pair(pos, block);
            let half = pair.map(|pair| {
                if pair.self_is_left {
                    ChestHalf::Left
                } else {
                    ChestHalf::Right
                }
            });
            // Крышка открывается/закрывается у обеих половин большого сундука.
            let open = if game.chest_anim_coord == Some(pos) || opened_pair == Some(pos) {
                game.chest_open_amount
            } else {
                0.0
            };
            append_chest(&mut vertices, pos, block, open, half);
            count += 1;
        }

        self.chest_num_indices
            .set((count * INDICES_PER_CHEST) as u32);
        if !vertices.is_empty() {
            queue.write_buffer(
                &self.chest_vertex_buffer,
                0,
                bytemuck::cast_slice(&vertices),
            );
        }
        self.chest_scratch = vertices;
        self.visible_chests_scratch = visible;
    }

    /// Строит подсвеченный контур блока под прицелом по его реальным
    /// габаритам (факел, сундук, лестница, трава), а не по кубу 1×1×1.
    fn update_target_outline(&mut self, queue: &wgpu::Queue, game: &GameState) {
        let mut vertices = std::mem::take(&mut self.outline_scratch);
        vertices.clear();
        if let Some((min, max)) = target_outline_bounds(game) {
            let lo = min - Vec3::splat(OUTLINE_PADDING);
            let hi = max + Vec3::splat(OUTLINE_PADDING);
            let t = OUTLINE_HALF_THICKNESS;
            let mid = (lo + hi) * 0.5;
            let mut half_edge = |center: Vec3, half: Vec3| {
                push_outline_box(&mut vertices, center - half, center + half, 6);
            };

            for &(y, z) in &[(lo.y, lo.z), (lo.y, hi.z), (hi.y, lo.z), (hi.y, hi.z)] {
                let half_len = (hi.x - lo.x) * 0.5 + t;
                half_edge(Vec3::new(mid.x, y, z), Vec3::new(half_len, t, t));
            }
            for &(x, z) in &[(lo.x, lo.z), (lo.x, hi.z), (hi.x, lo.z), (hi.x, hi.z)] {
                let half_len = (hi.y - lo.y) * 0.5 + t;
                half_edge(Vec3::new(x, mid.y, z), Vec3::new(t, half_len, t));
            }
            for &(x, y) in &[(lo.x, lo.y), (lo.x, hi.y), (hi.x, lo.y), (hi.x, hi.y)] {
                let half_len = (hi.z - lo.z) * 0.5 + t;
                half_edge(Vec3::new(x, y, mid.z), Vec3::new(t, t, half_len));
            }
        }

        self.outline_num_indices
            .set((vertices.len() / 4 * 6) as u32);
        if !vertices.is_empty() {
            queue.write_buffer(
                &self.outline_vertex_buffer,
                0,
                bytemuck::cast_slice(&vertices),
            );
        }
        self.outline_scratch = vertices;
    }

    /// Белая рамка вокруг всего дерева (ствол + листва) или рудного блока,
    /// на который смотрит игрок, когда включён режим срубки (клавиша ~).
    fn update_feller_highlight(&mut self, queue: &wgpu::Queue, game: &GameState) {
        let mut vertices = std::mem::take(&mut self.highlight_scratch);
        vertices.clear();
        if game.feller_mode && game.game_mode != crate::player::GameMode::Spectator {
            let eye = game.player.eye_position();
            let dir = game.player.camera.forward();
            if let Some(hit) = game.world.raycast(eye, dir, REACH_DISTANCE) {
                let block = game
                    .world
                    .get_block(hit.block[0], hit.block[1], hit.block[2]);
                let blocks: Vec<[i32; 3]> = if block.is_log() {
                    game.world.tree_blocks(hit.block)
                } else if block.is_ore() {
                    vec![hit.block]
                } else {
                    Vec::new()
                };
                for pos in blocks.into_iter().take(MAX_HIGHLIGHT_BLOCKS) {
                    let min = Vec3::new(pos[0] as f32, pos[1] as f32, pos[2] as f32);
                    let max = min + Vec3::splat(1.0);
                    let lo = min - Vec3::splat(OUTLINE_PADDING);
                    let hi = max + Vec3::splat(OUTLINE_PADDING);
                    let t = OUTLINE_HALF_THICKNESS;
                    let mid = (lo + hi) * 0.5;
                    let mut half_edge = |center: Vec3, half: Vec3| {
                        push_outline_box(&mut vertices, center - half, center + half, 7);
                    };
                    for &(y, z) in &[(lo.y, lo.z), (lo.y, hi.z), (hi.y, lo.z), (hi.y, hi.z)] {
                        let half_len = (hi.x - lo.x) * 0.5 + t;
                        half_edge(Vec3::new(mid.x, y, z), Vec3::new(half_len, t, t));
                    }
                    for &(x, z) in &[(lo.x, lo.z), (lo.x, hi.z), (hi.x, lo.z), (hi.x, hi.z)] {
                        let half_len = (hi.y - lo.y) * 0.5 + t;
                        half_edge(Vec3::new(x, mid.y, z), Vec3::new(t, half_len, t));
                    }
                    for &(x, y) in &[(lo.x, lo.y), (lo.x, hi.y), (hi.x, lo.y), (hi.x, hi.y)] {
                        let half_len = (hi.z - lo.z) * 0.5 + t;
                        half_edge(Vec3::new(x, y, mid.z), Vec3::new(t, t, half_len));
                    }
                }
            }
        }
        self.highlight_num_indices
            .set((vertices.len() / 4 * 6) as u32);
        if !vertices.is_empty() {
            queue.write_buffer(
                &self.highlight_vertex_buffer,
                0,
                bytemuck::cast_slice(&vertices),
            );
        }
        self.highlight_scratch = vertices;
    }

    pub fn render_world(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        game: &GameState,
    ) {
        let frustum = Frustum::from_matrix(game.player.camera.build_view_projection_matrix());

        // 1. SHADOW PASS
        if game.settings.shadows_enabled {
            let mut shadow_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Shadow Pass"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            shadow_pass.set_pipeline(&self.shadow_pipeline);
            shadow_pass.set_bind_group(0, &self.shadow_light_bind_group, &[]);

            // Отсекаем чанки по пирамиде видимости источника света: в теневой
            // проход попадают только те, что реально отбрасывают тень.
            let shadow_matrix = game
                .player
                .camera
                .build_light_view_proj(game.time_of_day, game.settings.shadow_resolution);
            let shadow_frustum = Frustum::from_matrix(shadow_matrix);
            let (pcx, pcz) = crate::world::World::world_to_chunk_coords(game.player.position);
            for (&(cx, cz), loaded) in &game.world.chunks {
                if (cx - pcx).abs() > 4 || (cz - pcz).abs() > 4 {
                    continue;
                }
                if loaded.num_indices == 0 {
                    continue;
                }
                let min = Vec3::new(
                    cx as f32 * CHUNK_SIZE as f32,
                    CHUNK_MIN_Y as f32,
                    cz as f32 * CHUNK_SIZE as f32,
                );
                let max =
                    min + Vec3::new(CHUNK_SIZE as f32, CHUNK_HEIGHT as f32, CHUNK_SIZE as f32);
                if !shadow_frustum.intersects_aabb(min, max) {
                    continue;
                }
                shadow_pass.set_vertex_buffer(0, loaded.vertex_buffer.slice(..));
                shadow_pass
                    .set_index_buffer(loaded.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                shadow_pass.draw_indexed(0..loaded.num_indices, 0, 0..1);
            }

            let chest_indices = self.chest_num_indices.get();
            if chest_indices > 0 {
                shadow_pass.set_vertex_buffer(0, self.chest_vertex_buffer.slice(..));
                shadow_pass
                    .set_index_buffer(self.chest_index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                shadow_pass.draw_indexed(0..chest_indices, 0, 0..1);
            }

            if game.player.perspective != CameraPerspective::FirstPerson {
                shadow_pass.set_vertex_buffer(0, game.steve_model.vertex_buffer.slice(..));
                shadow_pass.set_index_buffer(
                    game.steve_model.index_buffer.slice(..),
                    wgpu::IndexFormat::Uint32,
                );
                shadow_pass.draw_indexed(0..game.steve_model.num_indices.get(), 0, 0..1);
            }
            if game.mobs.num_indices > 0 {
                shadow_pass.set_vertex_buffer(0, game.mobs.vertex_buffer.slice(..));
                shadow_pass
                    .set_index_buffer(game.mobs.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                shadow_pass.draw_indexed(0..game.mobs.num_indices, 0, 0..1);
            }
        }
        // 2. MAIN WORLD PASS
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Main Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.45,
                            g: 0.68,
                            b: 0.98,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            render_pass.set_pipeline(&self.sky_pipeline);
            render_pass.set_bind_group(0, &self.sky_bind_group, &[]);
            render_pass.draw(0..3, 0..1);

            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_bind_group(0, &self.uniform_bind_group, &[]);
            render_pass.set_bind_group(1, &self.diffuse_texture.bind_group, &[]);
            render_pass.set_bind_group(2, &self.shadow_sample_bind_group, &[]);

            for (&(cx, cz), loaded) in &game.world.chunks {
                if loaded.num_indices == 0 {
                    continue;
                }
                let min = Vec3::new(
                    cx as f32 * CHUNK_SIZE as f32,
                    CHUNK_MIN_Y as f32,
                    cz as f32 * CHUNK_SIZE as f32,
                );
                let max =
                    min + Vec3::new(CHUNK_SIZE as f32, CHUNK_HEIGHT as f32, CHUNK_SIZE as f32);
                if !frustum.intersects_aabb(min, max) {
                    continue;
                }
                render_pass.set_vertex_buffer(0, loaded.vertex_buffer.slice(..));
                render_pass
                    .set_index_buffer(loaded.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                render_pass.draw_indexed(0..loaded.num_indices, 0, 0..1);
            }

            let chest_indices = self.chest_num_indices.get();
            if chest_indices > 0 {
                render_pass.set_vertex_buffer(0, self.chest_vertex_buffer.slice(..));
                render_pass
                    .set_index_buffer(self.chest_index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                render_pass.draw_indexed(0..chest_indices, 0, 0..1);
            }

            if game.player.perspective != CameraPerspective::FirstPerson {
                render_pass.set_vertex_buffer(0, game.steve_model.vertex_buffer.slice(..));
                render_pass.set_index_buffer(
                    game.steve_model.index_buffer.slice(..),
                    wgpu::IndexFormat::Uint32,
                );
                render_pass.draw_indexed(0..game.steve_model.num_indices.get(), 0, 0..1);
            }

            if game.mobs.num_indices > 0 {
                render_pass.set_vertex_buffer(0, game.mobs.vertex_buffer.slice(..));
                render_pass
                    .set_index_buffer(game.mobs.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                render_pass.draw_indexed(0..game.mobs.num_indices, 0, 0..1);
            }

            if game.dropped_items.num_indices > 0 {
                render_pass.set_vertex_buffer(0, game.dropped_items.vertex_buffer.slice(..));
                render_pass.set_index_buffer(
                    game.dropped_items.index_buffer.slice(..),
                    wgpu::IndexFormat::Uint32,
                );
                render_pass.draw_indexed(0..game.dropped_items.num_indices, 0, 0..1);
            }

            if game.particles.num_indices > 0 {
                render_pass.set_vertex_buffer(0, game.particles.vertex_buffer.slice(..));
                render_pass.set_index_buffer(
                    game.particles.index_buffer.slice(..),
                    wgpu::IndexFormat::Uint32,
                );
                render_pass.draw_indexed(0..game.particles.num_indices, 0, 0..1);
            }

            // Прозрачный проход воды поверх всей непрозрачной геометрии.
            render_pass.set_pipeline(&self.water_pipeline);
            for (&(cx, cz), loaded) in &game.world.chunks {
                if loaded.water_num_indices == 0 {
                    continue;
                }
                let min = Vec3::new(
                    cx as f32 * CHUNK_SIZE as f32,
                    CHUNK_MIN_Y as f32,
                    cz as f32 * CHUNK_SIZE as f32,
                );
                let max =
                    min + Vec3::new(CHUNK_SIZE as f32, CHUNK_HEIGHT as f32, CHUNK_SIZE as f32);
                if !frustum.intersects_aabb(min, max) {
                    continue;
                }
                render_pass.set_vertex_buffer(0, loaded.water_vertex_buffer.slice(..));
                render_pass.set_index_buffer(
                    loaded.water_index_buffer.slice(..),
                    wgpu::IndexFormat::Uint32,
                );
                render_pass.draw_indexed(0..loaded.water_num_indices, 0, 0..1);
            }

            let outline_indices = self.outline_num_indices.get();
            if outline_indices > 0 {
                render_pass.set_pipeline(&self.render_pipeline);
                render_pass.set_vertex_buffer(0, self.outline_vertex_buffer.slice(..));
                render_pass.set_index_buffer(
                    self.outline_index_buffer.slice(..),
                    wgpu::IndexFormat::Uint32,
                );
                render_pass.draw_indexed(0..outline_indices, 0, 0..1);
            }

            let highlight_indices = self.highlight_num_indices.get();
            if highlight_indices > 0 {
                render_pass.set_pipeline(&self.render_pipeline);
                render_pass.set_vertex_buffer(0, self.highlight_vertex_buffer.slice(..));
                render_pass.set_index_buffer(
                    self.highlight_index_buffer.slice(..),
                    wgpu::IndexFormat::Uint32,
                );
                render_pass.draw_indexed(0..highlight_indices, 0, 0..1);
            }
        }

        // 3. FIRST-PERSON HAND PASS
        if game.player.perspective == CameraPerspective::FirstPerson
            && game.game_mode != crate::player::GameMode::Spectator
        {
            let mut hand_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("First Person Hand Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            hand_pass.set_pipeline(&self.render_pipeline);
            hand_pass.set_bind_group(0, &self.uniform_bind_group, &[]);
            hand_pass.set_bind_group(1, &self.diffuse_texture.bind_group, &[]);
            hand_pass.set_bind_group(2, &self.shadow_sample_bind_group, &[]);
            hand_pass.set_vertex_buffer(0, game.hand_model.vertex_buffer.slice(..));
            hand_pass.set_index_buffer(
                game.hand_model.index_buffer.slice(..),
                wgpu::IndexFormat::Uint32,
            );
            hand_pass.draw_indexed(0..game.hand_model.num_indices.get(), 0, 0..1);
        }

        // 4. UNDERWATER OVERLAY PASS
        if game.player.head_in_water {
            let mut overlay_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Underwater Overlay Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });
            overlay_pass.set_pipeline(&self.water_overlay_pipeline);
            overlay_pass.set_bind_group(0, &self.uniform_bind_group, &[]);
            overlay_pass.set_bind_group(1, &self.diffuse_texture.bind_group, &[]);
            overlay_pass.draw(0..3, 0..1);
        }
    }

    pub fn render_steve_preview(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        game: &GameState,
        preview: StevePreview,
    ) {
        let [vx, vy, vw, vh] = preview.viewport;
        let [look_x, look_y] = preview.look;
        if vw <= 2.0 || vh <= 2.0 {
            return;
        }

        game.steve_model.update_inventory_preview(
            queue,
            look_x,
            look_y,
            game.hotbar.armor_mask(),
            game.hotbar.has_lantern(),
        );

        let aspect = vw / vh;
        let half_h = 1.08;
        let half_w = half_h * aspect;

        let preview_view = glam::camera::rh::view::look_at_mat4(
            Vec3::new(0.0, 1.02, -3.0),
            Vec3::new(0.0, 0.96, 0.0),
            Vec3::Y,
        );
        let preview_proj = glam::camera::rh::proj::directx::orthographic(
            -half_w, half_w, -half_h, half_h, 0.1, 10.0,
        );

        let preview_uniform = CameraUniform {
            view_proj: (preview_proj * preview_view).to_cols_array_2d(),
            light_view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            camera_pos: [0.0, 1.02, -3.0, 1.0],
            fog_params: [100.0, 200.0, 0.0, 0.0],
            sun_dir: [0.3, 0.8, -0.5, 1.0],
            break_state: [0.0; 4],
            lighting_params: [1.0, 0.0, 0.0, 0.0],
            light_positions: [[0.0; 4]; MAX_POINT_LIGHTS],
            light_colors: [[0.0; 4]; MAX_POINT_LIGHTS],
            light_params: [0.0; 4],
            emissive_layers: crate::camera::emissive_uniform_data().0,
        };
        queue.write_buffer(
            &self.preview_uniform_buffer,
            0,
            bytemuck::bytes_of(&preview_uniform),
        );

        let mut preview_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Inventory 3D Steve Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });

        preview_pass.set_viewport(vx, vy, vw, vh, 0.0, 1.0);
        preview_pass.set_pipeline(&self.render_pipeline);
        preview_pass.set_bind_group(0, &self.preview_bind_group, &[]);
        preview_pass.set_bind_group(1, &self.diffuse_texture.bind_group, &[]);
        preview_pass.set_bind_group(2, &self.shadow_sample_bind_group, &[]);
        preview_pass.set_vertex_buffer(0, game.steve_model.preview_vertex_buffer.slice(..));
        preview_pass.set_index_buffer(
            game.steve_model.index_buffer.slice(..),
            wgpu::IndexFormat::Uint32,
        );
        // Подсказка с названием предмета уже нарисована egui: рисуем Стива
        // только вокруг её прямоугольника, чтобы он не перекрывал текст.
        for [sx, sy, sw, sh] in preview_scissor_bands([vx, vy, vw, vh], preview.exclude) {
            preview_pass.set_scissor_rect(sx, sy, sw, sh);
            preview_pass.draw_indexed(0..game.steve_model.num_indices.get(), 0, 0..1);
        }
    }
}

/// Прямоугольники (x, y, ширина, высота) внутри `viewport`, которые не
/// попадают в `cut`. Если `cut` нет или он не пересекает портрет, возвращает
/// весь портрет одним прямоугольником.
fn preview_scissor_bands(viewport: [f32; 4], cut: Option<[f32; 4]>) -> Vec<[u32; 4]> {
    let round_rect = |r: [f32; 4]| -> (i32, i32, i32, i32) {
        let x0 = r[0].floor() as i32;
        let y0 = r[1].floor() as i32;
        let x1 = (r[0] + r[2]).ceil() as i32;
        let y1 = (r[1] + r[3]).ceil() as i32;
        (x0, y0, x1, y1)
    };
    let (vx0, vy0, vx1, vy1) = round_rect(viewport);
    let full = || {
        vec![[
            vx0 as u32,
            vy0 as u32,
            (vx1 - vx0).max(0) as u32,
            (vy1 - vy0).max(0) as u32,
        ]]
    };
    let Some(cut) = cut else {
        return full();
    };
    let (cx0, cy0, cx1, cy1) = round_rect(cut);
    let ix0 = cx0.max(vx0);
    let iy0 = cy0.max(vy0);
    let ix1 = cx1.min(vx1);
    let iy1 = cy1.min(vy1);
    if ix0 >= ix1 || iy0 >= iy1 {
        return full();
    }
    let mut bands = Vec::new();
    let mut push = |x0: i32, y0: i32, x1: i32, y1: i32| {
        if x1 > x0 && y1 > y0 {
            bands.push([x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32]);
        }
    };
    // Сверху и снизу от подсказки — во всю ширину портрета.
    push(vx0, vy0, vx1, iy0);
    push(vx0, iy1, vx1, vy1);
    // Слева и справа от подсказки — только по её высоте.
    push(vx0, iy0, ix0, iy1);
    push(ix1, iy0, vx1, iy1);
    bands
}

/// Габариты блока под прицелом (факел — его 3D-столбик 2×10×2 пикселя).
fn target_outline_bounds(game: &GameState) -> Option<(Vec3, Vec3)> {
    if game.game_mode == crate::player::GameMode::Spectator {
        return None;
    }
    let eye = game.player.eye_position();
    let dir = game.player.camera.forward();
    let hit = game.world.raycast(eye, dir, REACH_DISTANCE)?;
    let [bx, by, bz] = hit.block;
    let block = game.world.get_block(bx, by, bz);
    if block.is_torch() {
        let min = Vec3::new(bx as f32 + 7.0 / 16.0, by as f32, bz as f32 + 7.0 / 16.0);
        let max = Vec3::new(
            bx as f32 + 9.0 / 16.0,
            by as f32 + 10.0 / 16.0,
            bz as f32 + 9.0 / 16.0,
        );
        Some((min, max))
    } else if block.is_chest() {
        // Ванильный сундук занимает 14×14×14 пикселей; у большого сундука
        // внутренние стороны половин доходят до границы блока.
        let pair = game.world.chest_pair([bx, by, bz], block);
        let bounds = match pair {
            Some(pair) => {
                let (min_a, max_a) =
                    chest_half_bounds([bx, by, bz], block, Some(pair.self_is_left));
                let partner_block =
                    game.world
                        .get_block(pair.partner[0], pair.partner[1], pair.partner[2]);
                let (min_b, max_b) =
                    chest_half_bounds(pair.partner, partner_block, Some(!pair.self_is_left));
                (min_a.min(min_b), max_a.max(max_b))
            }
            None => chest_half_bounds([bx, by, bz], block, None),
        };
        Some(bounds)
    } else if block.is_door() || block.is_trapdoor() {
        let state = game.world.get_state(bx, by, bz);
        let b = if block.is_door() {
            crate::block::door_box(block.is_door_open(), state)
        } else {
            crate::block::trapdoor_box(block.is_trapdoor_open(), state)
        };
        let min = Vec3::new(
            bx as f32 + b.min[0],
            by as f32 + b.min[1],
            bz as f32 + b.min[2],
        );
        let max = Vec3::new(
            bx as f32 + b.max[0],
            by as f32 + b.max[1],
            bz as f32 + b.max[2],
        );
        Some((min, max))
    } else if block.is_ladder() {
        Some(ladder_outline_bounds([bx, by, bz], block))
    } else if block.is_cross_plant() {
        Some(cross_plant_outline_bounds([bx, by, bz]))
    } else {
        let min = Vec3::new(bx as f32, by as f32, bz as f32);
        let max = min + Vec3::splat(1.0);
        Some((min, max))
    }
}

/// Габариты лестницы: плоская панель вплотную к стене, толщина как у меша
/// (`LADDER_WALL_OFFSET`), высота и ширина — целый блок.
fn ladder_outline_bounds(pos: [i32; 3], block: crate::block::BlockType) -> (Vec3, Vec3) {
    let facing = block.ladder_facing().unwrap_or((0, 1));
    let mut min = Vec3::new(pos[0] as f32, pos[1] as f32, pos[2] as f32);
    let mut max = min + Vec3::splat(1.0);
    let thick = LADDER_WALL_OFFSET;
    if facing.1 > 0 {
        max.z = pos[2] as f32 + thick;
    } else if facing.1 < 0 {
        min.z = pos[2] as f32 + 1.0 - thick;
    } else if facing.0 > 0 {
        max.x = pos[0] as f32 + thick;
    } else {
        min.x = pos[0] as f32 + 1.0 - thick;
    }
    (min, max)
}

/// Габариты короткой травы: две скрещённые плоскости в границах 5%..95% по
/// X/Z и на высоту растения (9..16 px), как в мешере.
fn cross_plant_outline_bounds(pos: [i32; 3]) -> (Vec3, Vec3) {
    let height = Chunk::plant_height_px(pos[0], pos[1], pos[2]) / 16.0;
    let min = Vec3::new(
        pos[0] as f32 + CROSS_PLANT_MIN,
        pos[1] as f32,
        pos[2] as f32 + CROSS_PLANT_MIN,
    );
    let max = Vec3::new(
        pos[0] as f32 + CROSS_PLANT_MAX,
        pos[1] as f32 + height,
        pos[2] as f32 + CROSS_PLANT_MAX,
    );
    (min, max)
}

/// Габариты одной половины сундука в мировых координатах.
///
/// `self_is_left = None` — одиночный сундук 14×14 пикселей. У половины
/// сторона шва доходит до границы блока, остальные стороны врезаны на 1 px.
fn chest_half_bounds(
    pos: [i32; 3],
    block: crate::block::BlockType,
    self_is_left: Option<bool>,
) -> (Vec3, Vec3) {
    let mut min = Vec3::new(
        pos[0] as f32 + 1.0 / 16.0,
        pos[1] as f32,
        pos[2] as f32 + 1.0 / 16.0,
    );
    let mut max = Vec3::new(
        pos[0] as f32 + 15.0 / 16.0,
        pos[1] as f32 + 14.0 / 16.0,
        pos[2] as f32 + 15.0 / 16.0,
    );
    if let (Some(facing), Some(is_left)) = (block.chest_facing(), self_is_left) {
        let seam = if is_left {
            crate::block::rotate_cw(facing)
        } else {
            crate::block::rotate_ccw(facing)
        };
        if seam.0 > 0 {
            max.x = pos[0] as f32 + 1.0;
        } else if seam.0 < 0 {
            min.x = pos[0] as f32;
        }
        if seam.1 > 0 {
            max.z = pos[2] as f32 + 1.0;
        } else if seam.1 < 0 {
            min.z = pos[2] as f32;
        }
    }
    (min, max)
}

fn push_outline_box(vertices: &mut Vec<crate::cube::Vertex>, min: Vec3, max: Vec3, face_id: u32) {
    let center = (min + max) * 0.5;
    let half = (max - min) * 0.5;
    let start = vertices.len();
    MeshBuilder::push_box(
        vertices,
        Mat4::from_translation(center),
        half,
        [[0.0; 4]; 6],
        0,
    );
    for vertex in &mut vertices[start..] {
        vertex.face_id = face_id;
        vertex.tex_coords = [0.0, 0.0];
        vertex.tex_layer = 0;
        vertex.uv_rect = [0.0, 0.0, 1.0, 1.0];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frustum_keeps_visible_chunks_and_culls_chunks_behind() {
        // Камера в начале координат смотрит вдоль +X.
        let camera = crate::camera::Camera::new(Vec3::ZERO, 0.0, 0.0, 800, 600);
        let frustum = Frustum::from_matrix(camera.build_view_projection_matrix());

        let in_front = (Vec3::new(20.0, -20.0, -20.0), Vec3::new(40.0, 20.0, 20.0));
        assert!(frustum.intersects_aabb(in_front.0, in_front.1));

        let behind = (Vec3::new(-40.0, -20.0, -20.0), Vec3::new(-20.0, 20.0, 20.0));
        assert!(!frustum.intersects_aabb(behind.0, behind.1));

        let around_camera = (Vec3::new(-4.0, -4.0, -4.0), Vec3::new(4.0, 4.0, 4.0));
        assert!(frustum.intersects_aabb(around_camera.0, around_camera.1));
    }

    #[test]
    fn ladder_outline_matches_thin_panel_against_wall() {
        use crate::block::BlockType;
        let (min, max) = ladder_outline_bounds([2, 5, -3], BlockType::Ladder);
        assert_eq!(min, Vec3::new(2.0, 5.0, -3.0));
        assert!((max.z - (-3.0 + LADDER_WALL_OFFSET)).abs() < 1e-6);
        assert!((max.x - 3.0).abs() < 1e-6);
        assert!((max.y - 6.0).abs() < 1e-6);

        let (min, max) = ladder_outline_bounds([2, 5, -3], BlockType::LadderNorth);
        assert!((min.z - (-2.0 - LADDER_WALL_OFFSET)).abs() < 1e-6);
        assert!((min.x - 2.0).abs() < 1e-6);
        assert!((max.z - (-2.0)).abs() < 1e-6);

        let (min, max) = ladder_outline_bounds([2, 5, -3], BlockType::LadderEast);
        assert!((max.x - (2.0 + LADDER_WALL_OFFSET)).abs() < 1e-6);
        assert!((min.z - (-3.0)).abs() < 1e-6);
        assert!((min.x - 2.0).abs() < 1e-6);

        let (min, max) = ladder_outline_bounds([2, 5, -3], BlockType::LadderWest);
        assert!((min.x - (3.0 - LADDER_WALL_OFFSET)).abs() < 1e-6);
        assert!((max.z - (-2.0)).abs() < 1e-6);
    }

    #[test]
    fn cross_plant_outline_uses_plant_extents_and_height() {
        let pos = [4, 9, 7];
        let (min, max) = cross_plant_outline_bounds(pos);
        assert_eq!(
            min,
            Vec3::new(4.0 + CROSS_PLANT_MIN, 9.0, 7.0 + CROSS_PLANT_MIN)
        );
        assert!((max.x - (4.0 + CROSS_PLANT_MAX)).abs() < 1e-6);
        assert!((max.z - (7.0 + CROSS_PLANT_MAX)).abs() < 1e-6);
        let expected_h = Chunk::plant_height_px(4, 9, 7) / 16.0;
        assert!((max.y - (9.0 + expected_h)).abs() < 1e-6);
        assert!(max.y <= 10.0 && max.y >= 9.0 + 9.0 / 16.0);
    }
}
