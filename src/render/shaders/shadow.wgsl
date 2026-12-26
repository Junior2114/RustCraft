struct LightUniform {
    light_view_proj: mat4x4<f32>,
};

@group(0) @binding(0)
var<uniform> light: LightUniform;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) tex_coords: vec2<f32>,
    @location(2) face_id: u32,
    @location(3) tex_layer: u32,
    @location(4) uv_rect: vec4<f32>,
    @location(5) tint: vec4<f32>,
};

@vertex
fn vs_shadow(model: VertexInput) -> @builtin(position) vec4<f32> {
    return light.light_view_proj * vec4<f32>(model.position, 1.0);
}