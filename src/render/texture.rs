use image::imageops::FilterType;

pub struct Texture {
    pub bind_group: wgpu::BindGroup,
}

impl Texture {
    pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

    pub fn create_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
            label: Some("texture_array_bind_group_layout"),
        })
    }

    pub fn from_layers(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layers_bytes: &[&[u8]],
        layout: &wgpu::BindGroupLayout,
        label: &str,
    ) -> Self {
        // Приводим все слои к единому разрешению 256x256 с фильтрацией Nearest для четких пикселей
        let target_w = 256u32;
        let target_h = 256u32;
        // 12 базовых слоев + палка (12) + 3 инструмента (13..15) + булыжник (16) = +5
        let layer_count = (layers_bytes.len() + 12) as u32;

        let size = wgpu::Extent3d {
            width: target_w,
            height: target_h,
            depth_or_array_layers: layer_count,
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        for (layer_idx, bytes) in layers_bytes.iter().enumerate() {
            let mut img = image::load_from_memory(bytes).expect("Не удалось декодировать текстуру");

            // Для коры дуба (слой 3) автоматически обрезаем белые поля вокруг текстуры 16x16
            if layer_idx == 3 {
                let raw = img.to_rgba8();
                let (w, h) = raw.dimensions();
                let (mut min_x, mut min_y, mut max_x, mut max_y) = (w, h, 0, 0);
                for (x, y, p) in raw.enumerate_pixels() {
                    if p[0] < 180 && p[1] < 180 && p[2] < 180 {
                        min_x = min_x.min(x);
                        min_y = min_y.min(y);
                        max_x = max_x.max(x);
                        max_y = max_y.max(y);
                    }
                }
                if max_x > min_x + 4 && max_y > min_y + 4 {
                    img = img.crop_imm(
                        min_x + 2,
                        min_y + 2,
                        (max_x - min_x).saturating_sub(3),
                        (max_y - min_y).saturating_sub(3),
                    );
                }
            }

            let resized = img.resize_exact(target_w, target_h, FilterType::Nearest);
            let mut rgba = resized.to_rgba8();

            // Убираем белый фон у листвы (слой 5), делая просветы прозрачными
            if layer_idx == 5 {
                for pixel in rgba.pixels_mut() {
                    if pixel[0] > 215 && pixel[1] > 215 && pixel[2] > 215 {
                        pixel[3] = 0;
                    }
                }
            }

            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: layer_idx as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * target_w),
                    rows_per_image: Some(target_h),
                },
                wgpu::Extent3d {
                    width: target_w,
                    height: target_h,
                    depth_or_array_layers: 1,
                },
            );
        }

        // Слой 12: текстура палки с прозрачным фоном
        let stick_small = crate::ui::render_stick_icon();
        let stick_rgba =
            image::imageops::resize(&stick_small, target_w, target_h, FilterType::Nearest);
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: layers_bytes.len() as u32,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &stick_rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * target_w),
                rows_per_image: Some(target_h),
            },
            wgpu::Extent3d {
                width: target_w,
                height: target_h,
                depth_or_array_layers: 1,
            },
        );

        // Слои 13, 14, 15: деревянные инструменты
        let tool_imgs = [
            crate::ui::load_tool_icon(include_bytes!("../../textures/wooden_shovel.png")),
            crate::ui::load_tool_icon(include_bytes!("../../textures/wooden_pickaxe.png")),
            crate::ui::load_tool_icon(include_bytes!("../../textures/wooden_axe.png")),
        ];

        for (idx, tool_small) in tool_imgs.iter().enumerate() {
            let tool_rgba =
                image::imageops::resize(tool_small, target_w, target_h, FilterType::Nearest);
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: (layers_bytes.len() + 1 + idx) as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &tool_rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * target_w),
                    rows_per_image: Some(target_h),
                },
                wgpu::Extent3d {
                    width: target_w,
                    height: target_h,
                    depth_or_array_layers: 1,
                },
            );
        }

        // Слой 16: булыжник
        let cobble_rgba = image::load_from_memory(include_bytes!("../../textures/cobblestone.png"))
            .expect("Не удалось декодировать cobblestone.png")
            .resize_exact(target_w, target_h, FilterType::Nearest)
            .to_rgba8();

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: (layers_bytes.len() + 4) as u32,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &cobble_rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * target_w),
                rows_per_image: Some(target_h),
            },
            wgpu::Extent3d {
                width: target_w,
                height: target_h,
                depth_or_array_layers: 1,
            },
        );

        // Слои 17 и 18: угольная и железная руды
        let ore_bytes: [&[u8]; 2] = [
            include_bytes!("../../textures/coal_ore.png"),
            include_bytes!("../../textures/iron_ore.png"),
        ];

        for (idx, bytes) in ore_bytes.iter().enumerate() {
            let ore_rgba = image::load_from_memory(bytes)
                .expect("Не удалось декодировать текстуру руды")
                .resize_exact(target_w, target_h, FilterType::Nearest)
                .to_rgba8();

            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: (layers_bytes.len() + 5 + idx) as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &ore_rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * target_w),
                    rows_per_image: Some(target_h),
                },
                wgpu::Extent3d {
                    width: target_w,
                    height: target_h,
                    depth_or_array_layers: 1,
                },
            );
        }

        // Слои 19 и 20: уголь и необработанное железо
        let flat_drops = [
            crate::ui::load_tool_icon(include_bytes!("../../textures/coal.png")),
            crate::ui::load_tool_icon(include_bytes!("../../textures/raw_iron.png")),
        ];

        for (idx, drop_small) in flat_drops.iter().enumerate() {
            let drop_rgba =
                image::imageops::resize(drop_small, target_w, target_h, FilterType::Nearest);
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: (layers_bytes.len() + 7 + idx) as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &drop_rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * target_w),
                    rows_per_image: Some(target_h),
                },
                wgpu::Extent3d {
                    width: target_w,
                    height: target_h,
                    depth_or_array_layers: 1,
                },
            );
        }

        // Слои 21, 22, 23: каменные инструменты
        let stone_tools = [
            crate::ui::load_tool_icon(include_bytes!("../../textures/stone_shovel.png")),
            crate::ui::load_tool_icon(include_bytes!("../../textures/stone_pickaxe.png")),
            crate::ui::load_tool_icon(include_bytes!("../../textures/stone_axe.png")),
        ];

        for (idx, tool_small) in stone_tools.iter().enumerate() {
            let tool_rgba =
                image::imageops::resize(tool_small, target_w, target_h, FilterType::Nearest);
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: (layers_bytes.len() + 9 + idx) as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &tool_rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * target_w),
                    rows_per_image: Some(target_h),
                },
                wgpu::Extent3d {
                    width: target_w,
                    height: target_h,
                    depth_or_array_layers: 1,
                },
            );
        }

        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
            label: Some(label),
        });

        Self { bind_group }
    }

    pub fn create_depth_texture(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        label: &str,
    ) -> wgpu::TextureView {
        let size = wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        };
        let desc = wgpu::TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: Self::DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        };
        let texture = device.create_texture(&desc);
        texture.create_view(&wgpu::TextureViewDescriptor::default())
    }
}