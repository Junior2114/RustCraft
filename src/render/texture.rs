use crate::assets::Assets;

/// Размер стороны тайла в массиве текстур блоков.
const BLOCK_TEXTURE_SIZE: u32 = 256;
/// 256 → 128 → … → 1: полная цепочка мип-уровней для одного тайла.
const BLOCK_MIP_LEVELS: u32 = 9;

/// Усредняет 2×2 пикселя в один (box-фильтр) для следующего мип-уровня.
/// Текстура хранится в формате `Rgba8UnormSrgb`, поэтому усреднение ведётся
/// в линейном пространстве (иначе мип-уровни заметно светлее исходника —
/// классическая проблема mipmap brightening).
fn downsample_mip(src: &[u8], src_size: u32) -> Vec<u8> {
    let dst_size = (src_size / 2).max(1);
    let src_size_usize = src_size as usize;
    let mut out = vec![0u8; (dst_size * dst_size * 4) as usize];
    for y in 0..dst_size {
        for x in 0..dst_size {
            let mut acc = [0.0f32; 4];
            for dy in 0..2 {
                for dx in 0..2 {
                    let sx = ((x * 2 + dx).min(src_size - 1)) as usize;
                    let sy = ((y * 2 + dy).min(src_size - 1)) as usize;
                    let idx = (sy * src_size_usize + sx) * 4;
                    for c in 0..4 {
                        acc[c] += srgb_to_linear(src[idx + c]);
                    }
                }
            }
            let o = ((y * dst_size + x) * 4) as usize;
            for c in 0..4 {
                out[o + c] = linear_to_srgb(acc[c] / 4.0);
            }
        }
    }
    out
}

/// sRGB → линейное пространство (стандартная передаточная характеристика sRGB).
fn srgb_to_linear(v: u8) -> f32 {
    let c = v as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Линейное пространство → sRGB (стандартная передаточная характеристика sRGB).
fn linear_to_srgb(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let v = if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (v * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Загружает один мип-уровень одного слоя, выравнивая строки под wgpu.
fn write_mip_layer(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    layer: u32,
    mip_level: u32,
    size: u32,
    rgba: &[u8],
) {
    let row_bytes = (size * 4) as usize;
    let padded_row = row_bytes.div_ceil(256) * 256;
    let extent = wgpu::Extent3d {
        width: size,
        height: size,
        depth_or_array_layers: 1,
    };
    if padded_row == row_bytes {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: layer,
                },
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row_bytes as u32),
                rows_per_image: Some(size),
            },
            extent,
        );
    } else {
        let mut padded = vec![0u8; padded_row * size as usize];
        for y in 0..size as usize {
            padded[y * padded_row..y * padded_row + row_bytes]
                .copy_from_slice(&rgba[y * row_bytes..(y + 1) * row_bytes]);
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: layer,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &padded,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_row as u32),
                rows_per_image: Some(size),
            },
            extent,
        );
    }
}

/// Загружает прямоугольную RGBA-текстуру, выравнивая строки под wgpu.
fn write_rgba_texture(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    width: u32,
    height: u32,
    rgba: &[u8],
) {
    let row_bytes = (width * 4) as usize;
    let padded_row = row_bytes.div_ceil(256) * 256;
    let extent = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    if padded_row == row_bytes {
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row_bytes as u32),
                rows_per_image: Some(height),
            },
            extent,
        );
    } else {
        let mut padded = vec![0u8; padded_row * height as usize];
        for y in 0..height as usize {
            padded[y * padded_row..y * padded_row + row_bytes]
                .copy_from_slice(&rgba[y * row_bytes..(y + 1) * row_bytes]);
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &padded,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_row as u32),
                rows_per_image: Some(height),
            },
            extent,
        );
    }
}

fn create_water_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    image: &image::RgbaImage,
) -> wgpu::TextureView {
    let (width, height) = image.dimensions();
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    write_rgba_texture(queue, &texture, width, height, image.as_raw());
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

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
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
            label: Some("texture_array_bind_group_layout"),
        })
    }

    pub fn from_assets(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        assets: &Assets,
        layout: &wgpu::BindGroupLayout,
        label: &str,
    ) -> Self {
        let target_w = BLOCK_TEXTURE_SIZE;
        let target_h = BLOCK_TEXTURE_SIZE;
        let layer_count = assets.gpu_layers.len() as u32;

        let size = wgpu::Extent3d {
            width: target_w,
            height: target_h,
            depth_or_array_layers: layer_count,
        };

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size,
            mip_level_count: BLOCK_MIP_LEVELS,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        // Уровень 0 — исходные тайлы; остальные мипы строим box-фильтром,
        // чтобы дальние блоки брали готовый уменьшенный уровень и не грузили
        // кэш текстур полным 256×256 каждым фрагментом.
        for (layer_idx, rgba) in assets.gpu_layers.iter().enumerate() {
            write_mip_layer(
                queue,
                &texture,
                layer_idx as u32,
                0,
                target_w,
                rgba.as_raw(),
            );
        }
        let mut prev_level: Vec<Vec<u8>> = Vec::new();
        let mut prev_size = target_w;
        for mip_level in 1..BLOCK_MIP_LEVELS {
            let next_size = (prev_size / 2).max(1);
            let mut next_level = Vec::with_capacity(assets.gpu_layers.len());
            for (layer_idx, rgba) in assets.gpu_layers.iter().enumerate() {
                let source: &[u8] = if mip_level == 1 {
                    rgba.as_raw()
                } else {
                    &prev_level[layer_idx]
                };
                let data = downsample_mip(source, prev_size);
                write_mip_layer(
                    queue,
                    &texture,
                    layer_idx as u32,
                    mip_level,
                    next_size,
                    &data,
                );
                next_level.push(data);
            }
            prev_level = next_level;
            prev_size = next_size;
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

        // Анимационные полосы воды и подводный оверлей. Текстуры серые,
        // поэтому в `Assets` уже тонированы в синий; шейдер выбирает кадр
        // по времени и поворачивает UV по направлению течения.
        let water_still_view =
            create_water_texture(device, queue, "water_still_strip", &assets.water_still);
        let water_flow_view =
            create_water_texture(device, queue, "water_flow_strip", &assets.water_flow);
        let water_overlay_view =
            create_water_texture(device, queue, "water_overlay", &assets.water_overlay);
        let water_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Water Sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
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
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&water_still_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&water_flow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&water_overlay_view),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(&water_sampler),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mip_downsample_averages_pixels_and_halves_size() {
        // Черный → черный, белый → белый (sRGB-корректное вычисление).
        let black = vec![0u8, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255];
        assert_eq!(downsample_mip(&black, 2), vec![0, 0, 0, 255]);

        let white = vec![
            255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
        ];
        assert_eq!(downsample_mip(&white, 2), vec![255, 255, 255, 255]);

        // Смешанный пиксель: среднее в линейном пространстве темнее, чем
        // naive usredнение в sRGB (classic mipmap brightening).
        let mixed = vec![
            255, 255, 255, 255, // пиксель (0,0)
            0, 0, 0, 255, // пиксель (1,0)
            0, 0, 0, 255, // пиксель (0,1)
            0, 0, 0, 255, // пиксель (1,1)
        ];
        let dst = downsample_mip(&mixed, 2);
        assert_eq!(dst.len(), 4);
        // srgb_to_linear(255)=1.0, среднее = 0.25, linear_to_srgb(0.25) ≈ 137,
        // что темнее naive sRGB-среднего 63 (без фигты мипы были бы светлее).
        assert!(
            dst[0] > 100 && dst[0] < 160,
            "R={} должен быть в линейном пространстве темнее sRGB-среднего 63",
            dst[0]
        );
        assert_eq!(dst[3], 255);
    }
}
