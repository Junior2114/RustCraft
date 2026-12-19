struct Uniforms {
    view_proj: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    fog_params: vec4<f32>,
    sun_dir: vec4<f32>,
    break_state: vec4<f32>,
    lighting_params: vec4<f32>, // z: elapsed_time
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@group(1) @binding(4)
var t_water_overlay: texture_2d<f32>;
@group(1) @binding(5)
var s_water: sampler;

struct OverlayOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) screen_uv: vec2<f32>,
};

@vertex
fn vs_overlay(@builtin(vertex_index) index: u32) -> OverlayOut {
    // Один полноэкранный треугольник без вершинного буфера.
    let x = select(-1.0, 3.0, index == 1u);
    let y = select(-1.0, 3.0, index == 2u);
    var out: OverlayOut;
    out.clip_position = vec4<f32>(x, y, 0.0, 1.0);
    out.screen_uv = vec2<f32>((x + 1.0) * 0.5, (1.0 - y) * 0.5);
    return out;
}

@fragment
fn fs_overlay(in: OverlayOut) -> @location(0) vec4<f32> {
    // Подводный оверлей тайлится по экрану и слегка плывёт со временем.
    let aspect = 16.0 / 9.0;
    let drift = vec2<f32>(uniforms.lighting_params.z * 0.015, uniforms.lighting_params.z * 0.01);
    let uv = fract(in.screen_uv * vec2<f32>(aspect * 4.0, 4.0) + drift);
    let tex = textureSample(t_water_overlay, s_water, uv);
    return vec4<f32>(tex.rgb, tex.a * 0.62);
}
