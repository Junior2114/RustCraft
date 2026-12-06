mod body;
mod hand;
mod mesh;

use crate::cube::Vertex;
use std::cell::Cell;

pub struct SteveModel {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub num_indices: Cell<u32>,
    pub hand_vertex_buffer: wgpu::Buffer,
    pub hand_index_buffer: wgpu::Buffer,
    pub hand_num_indices: Cell<u32>,
}

impl SteveModel {
    pub fn new(device: &wgpu::Device) -> Self {
        let max_vertices = 16 * 24;
        let max_indices = 16 * 36;

        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Steve Vertex Buffer"),
            size: (max_vertices * std::mem::size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut indices = Vec::with_capacity(max_indices);
        for box_idx in 0..16u32 {
            for face_idx in 0..6u32 {
                let base = box_idx * 24 + face_idx * 4;
                indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
            }
        }

        let index_buffer = wgpu::util::DeviceExt::create_buffer_init(
            device,
            &wgpu::util::BufferInitDescriptor {
                label: Some("Steve Index Buffer"),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            },
        );

        let max_hand_vertices = 1024;
        let max_hand_indices = 1536;

        let hand_vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("First Person Hand Vertex Buffer"),
            size: (max_hand_vertices * std::mem::size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut hand_indices = Vec::with_capacity(max_hand_indices);
        for quad_idx in 0..(max_hand_vertices / 4) as u32 {
            let base = quad_idx * 4;
            hand_indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 3, base]);
        }

        let hand_index_buffer = wgpu::util::DeviceExt::create_buffer_init(
            device,
            &wgpu::util::BufferInitDescriptor {
                label: Some("First Person Hand Index Buffer"),
                contents: bytemuck::cast_slice(&hand_indices),
                usage: wgpu::BufferUsages::INDEX,
            },
        );

        Self {
            vertex_buffer,
            index_buffer,
            num_indices: Cell::new(6 * 36),
            hand_vertex_buffer,
            hand_index_buffer,
            hand_num_indices: Cell::new(36),
        }
    }
}