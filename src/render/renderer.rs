use crate::{
    camera::CameraUniform,
    game::GameState,
    pipelines,
    player::CameraPerspective,
    texture::Texture,
};
use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt;

pub struct Renderer {
    render_pipeline: wgpu::RenderPipeline,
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
        let diffuse_texture = Texture::from_layers(
            device,
            queue,
            &[
                include_bytes!("../../textures/grass.jpg"),
                include_bytes!("../../textures/dirt.webp"),
                include_bytes!("../../textures/stone.png"),
                include_bytes!("../../textures/oak_log.jpg"),
                include_bytes!("../../textures/oak_log_top.jpeg"),
                include_bytes!("../../textures/leaves.webp"),
                include_bytes!("../../textures/steve.jpeg"),
                include_bytes!("../../textures/compacted_dirt.jpeg"),
                include_bytes!("../../textures/oak_planks.png"),
                include_bytes!("../../textures/crafting_table_top.png"),
                include_bytes!("../../textures/crafting_table_front.png"),
                include_bytes!("../../textures/crafting_table_side.png"),
            ],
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
        let shadow_pipeline =
            pipelines::create_shadow_pipeline(device, &shadow_light_bind_group_layout);
        let sky_pipeline =
            pipelines::create_sky_pipeline(device, surface_format, &sky_bind_group_layout);

        let depth_view = Texture::create_depth_texture(device, width, height, "depth_texture");

        Self {
            render_pipeline,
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
        self.shadow_view =
            Texture::create_depth_texture(device, res, res, "shadow_depth_texture");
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

    pub fn sync_uniforms(&self, queue: &wgpu::Queue, game: &GameState) {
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
    }

    pub fn render_world(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        game: &GameState,
    ) {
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

            let (pcx, pcz) = crate::world::World::world_to_chunk_coords(game.player.position);
            for (&(cx, cz), loaded) in &game.world.chunks {
                if (cx - pcx).abs() > 5 || (cz - pcz).abs() > 5 {
                    continue;
                }
                if loaded.num_indices > 0 {
                    shadow_pass.set_vertex_buffer(0, loaded.vertex_buffer.slice(..));
                    shadow_pass.set_index_buffer(
                        loaded.index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32,
                    );
                    shadow_pass.draw_indexed(0..loaded.num_indices, 0, 0..1);
                }
            }

            if game.player.perspective != CameraPerspective::FirstPerson {
                shadow_pass.set_vertex_buffer(0, game.steve_model.vertex_buffer.slice(..));
                shadow_pass.set_index_buffer(
                    game.steve_model.index_buffer.slice(..),
                    wgpu::IndexFormat::Uint32,
                );
                shadow_pass.draw_indexed(0..game.steve_model.num_indices.get(), 0, 0..1);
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

            for loaded in game.world.chunks.values() {
                if loaded.num_indices > 0 {
                    render_pass.set_vertex_buffer(0, loaded.vertex_buffer.slice(..));
                    render_pass.set_index_buffer(
                        loaded.index_buffer.slice(..),
                        wgpu::IndexFormat::Uint32,
                    );
                    render_pass.draw_indexed(0..loaded.num_indices, 0, 0..1);
                }
            }

            if game.player.perspective != CameraPerspective::FirstPerson {
                render_pass.set_vertex_buffer(0, game.steve_model.vertex_buffer.slice(..));
                render_pass.set_index_buffer(
                    game.steve_model.index_buffer.slice(..),
                    wgpu::IndexFormat::Uint32,
                );
                render_pass.draw_indexed(0..game.steve_model.num_indices.get(), 0, 0..1);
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
            hand_pass.set_vertex_buffer(0, game.steve_model.hand_vertex_buffer.slice(..));
            hand_pass.set_index_buffer(
                game.steve_model.hand_index_buffer.slice(..),
                wgpu::IndexFormat::Uint32,
            );
            hand_pass.draw_indexed(0..game.steve_model.hand_num_indices.get(), 0, 0..1);
        }
    }

    pub fn render_steve_preview(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        game: &GameState,
        viewport: [f32; 4],
        look_x: f32,
        look_y: f32,
    ) {
        let [vx, vy, vw, vh] = viewport;
        if vw <= 2.0 || vh <= 2.0 {
            return;
        }

        game.steve_model.update_inventory_preview(queue, look_x, look_y);

        let aspect = vw / vh;
        let half_h = 1.08;
        let half_w = half_h * aspect;

        let preview_view = glam::camera::rh::view::look_at_mat4(
            Vec3::new(0.0, 1.02, -3.0),
            Vec3::new(0.0, 0.96, 0.0),
            Vec3::Y,
        );
        let preview_proj = glam::camera::rh::proj::directx::orthographic(
            -half_w,
            half_w,
            -half_h,
            half_h,
            0.1,
            10.0,
        );

        let preview_uniform = CameraUniform {
            view_proj: (preview_proj * preview_view).to_cols_array_2d(),
            light_view_proj: Mat4::IDENTITY.to_cols_array_2d(),
            camera_pos: [0.0, 1.02, -3.0, 1.0],
            fog_params: [100.0, 200.0, 0.0, 0.0],
            sun_dir: [0.3, 0.8, -0.5, 1.0],
            break_state: [0.0; 4],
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
        preview_pass.set_vertex_buffer(0, game.steve_model.vertex_buffer.slice(..));
        preview_pass.set_index_buffer(
            game.steve_model.index_buffer.slice(..),
            wgpu::IndexFormat::Uint32,
        );
        preview_pass.draw_indexed(0..game.steve_model.num_indices.get(), 0, 0..1);
    }
}