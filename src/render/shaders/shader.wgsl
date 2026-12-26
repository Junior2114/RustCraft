struct Uniforms {
    view_proj: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,      // xyz: camera_pos, w: brightness
    fog_params: vec4<f32>,      // x: fog_start, y: fog_end, z: fog_enabled, w: shadows_enabled
    sun_dir: vec4<f32>,         // xyz: sun_dir, w: daylight (0.0 .. 1.0)
    break_state: vec4<f32>,
    lighting_params: vec4<f32>, // x: sky_exposure, y: число emissive-слоёв
    light_positions: array<vec4<f32>, 8>, // xyz: позиция, w: радиус
    light_colors: array<vec4<f32>, 8>,    // rgb: цвет * яркость
    light_params: vec4<f32>,              // x: количество источников
    emissive_layers: array<vec4<f32>, 4>, // x: слой, y: сила, z: режим
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@group(1) @binding(0)
var t_diffuse: texture_2d_array<f32>;
@group(1) @binding(1)
var s_diffuse: sampler;
// Вертикальные анимационные полосы воды (32 кадра) и подводный оверлей.
// Числовые значения совпадают с `TextureId::Water` (62) и `WaterFlow` (63).
@group(1) @binding(2)
var t_water_still: texture_2d<f32>;
@group(1) @binding(3)
var t_water_flow: texture_2d<f32>;
@group(1) @binding(4)
var t_water_overlay: texture_2d<f32>;
@group(1) @binding(5)
var s_water: sampler;

const WATER_STILL_LAYER: u32 = 62u;
const WATER_FLOW_LAYER: u32 = 63u;
const WATER_FRAMES: f32 = 32.0;

@group(2) @binding(0)
var t_shadow: texture_depth_2d;
@group(2) @binding(1)
var s_shadow: sampler_comparison;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) tex_coords: vec2<f32>,
    @location(2) face_id: u32,
    @location(3) tex_layer: u32,
    @location(4) uv_rect: vec4<f32>,
    @location(5) tint: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) tex_coords: vec2<f32>,
    @location(1) world_pos: vec3<f32>,
    @location(2) shadow_pos: vec3<f32>,
    @location(3) @interpolate(flat) face_id: u32,
    @location(4) @interpolate(flat) tex_layer: u32,
    @location(5) @interpolate(flat) uv_rect: vec4<f32>,
    @location(6) tint: vec3<f32>,
};

@vertex
fn vs_main(model: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.tex_coords = model.tex_coords;
    out.world_pos = model.position;
    out.face_id = model.face_id;
    out.tex_layer = model.tex_layer;
    out.uv_rect = model.uv_rect;
    out.tint = model.tint.rgb;
    out.clip_position = uniforms.view_proj * vec4<f32>(model.position, 1.0);

    let light_space = uniforms.light_view_proj * vec4<f32>(model.position, 1.0);
    let proj_coords = light_space.xyz / light_space.w;
    out.shadow_pos = vec3<f32>(
        proj_coords.x * 0.5 + 0.5,
        -proj_coords.y * 0.5 + 0.5,
        proj_coords.z
    );

    return out;
}

fn calc_shadow(shadow_pos: vec3<f32>) -> f32 {
    if (shadow_pos.x < 0.0 || shadow_pos.x > 1.0 || shadow_pos.y < 0.0 || shadow_pos.y > 1.0 || shadow_pos.z > 1.0) {
        return 1.0;
    }

    let texel = 0.5 / f32(textureDimensions(t_shadow).x);
    var shadow = 0.0;
    shadow += textureSampleCompare(t_shadow, s_shadow, shadow_pos.xy + vec2<f32>(-texel, -texel), shadow_pos.z);
    shadow += textureSampleCompare(t_shadow, s_shadow, shadow_pos.xy + vec2<f32>( texel, -texel), shadow_pos.z);
    shadow += textureSampleCompare(t_shadow, s_shadow, shadow_pos.xy + vec2<f32>(-texel,  texel), shadow_pos.z);
    shadow += textureSampleCompare(t_shadow, s_shadow, shadow_pos.xy + vec2<f32>( texel,  texel), shadow_pos.z);
    return shadow * 0.25;
}
@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Контур блока под прицелом (face_id = 6 — чёрный), белая рамка
    // выбранного дерева/руды в режиме срубки (face_id = 7).
    if (in.face_id == 6u) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    if (in.face_id == 7u) {
        return vec4<f32>(1.0, 1.0, 1.0, 1.0);
    }

    var tex_color: vec4<f32>;
    if (in.tex_layer == WATER_STILL_LAYER || in.tex_layer == WATER_FLOW_LAYER) {
        // 32 кадра по вертикали, ~10 кадров/с (2 игровых тика на кадр),
        // как в анимации воды Minecraft. `tex_coords` уже повёрнуты мешером
        // под направление течения; по вертикали анимация движется вниз (+v).
        let frame = u32(floor(max(uniforms.lighting_params.z, 0.0) * 10.0)) % 32u;
        let local = clamp(fract(in.tex_coords), vec2<f32>(0.0), vec2<f32>(0.9999));
        let strip_uv = vec2<f32>(local.x, (f32(frame) + local.y) / WATER_FRAMES);
        let dtex = dpdx(in.tex_coords);
        let dtex_y = dpdy(in.tex_coords);
        let ddx = vec2<f32>(dtex.x, dtex.y / WATER_FRAMES);
        let ddy = vec2<f32>(dtex_y.x, dtex_y.y / WATER_FRAMES);
        if (in.tex_layer == WATER_STILL_LAYER) {
            tex_color = textureSampleGrad(
                t_water_still,
                s_water,
                strip_uv,
                ddx,
                ddy,
            );
        } else {
            tex_color = textureSampleGrad(
                t_water_flow,
                s_water,
                strip_uv,
                ddx,
                ddy,
            );
        }
    } else {
        // Градиенты считаем от целых `tex_coords`, а не от `fract()`: иначе на
        // швах жадных квадов производная скачет и мип выбирается неверно.
        let uv_span = in.uv_rect.zw - in.uv_rect.xy;
        let tiled_uv = in.uv_rect.xy + fract(in.tex_coords) * uv_span;
        let ddx = dpdx(in.tex_coords) * uv_span;
        let ddy = dpdy(in.tex_coords) * uv_span;
        tex_color = textureSampleGrad(
            t_diffuse,
            s_diffuse,
            tiled_uv,
            i32(in.tex_layer),
            ddx,
            ddy,
        );
    }
    if (tex_color.a < 0.5) {
        discard;
    }
    // Плавный биомный оттенок (например, трава в берёзовом лесу).
    tex_color = vec4<f32>(tex_color.rgb * in.tint, tex_color.a);

    var face_light = 1.0;
    if (in.face_id == 1u) {
        face_light = 0.45; // Низ (-Y)
    } else if (in.face_id == 2u || in.face_id == 3u) {
        face_light = 0.86; // Перед/Зад (±Z)
    } else if (in.face_id == 4u || in.face_id == 5u) {
        face_light = 0.74; // Право/Лево (±X)
    }

    let daylight = uniforms.sun_dir.w;
    let brightness = uniforms.camera_pos.w;
    let sky_exposure = uniforms.lighting_params.x;

    // Минимальная гамма в глубокой пещере ниже, чем на открытой местности ночью
    let cave_min_gamma = 0.03 + brightness * 0.14;
    let surface_min_gamma = 0.08 + brightness * 0.28;
    let min_gamma = mix(cave_min_gamma, surface_min_gamma, sky_exposure);

    let cave_ambient = vec3<f32>(0.05, 0.06, 0.09);
    let surface_ambient = mix(vec3<f32>(0.14, 0.18, 0.28), vec3<f32>(0.96, 0.98, 1.0), daylight);
    let ambient_light = max(
        mix(cave_ambient, surface_ambient, sky_exposure),
        vec3<f32>(min_gamma)
    );

    var light_color = ambient_light * face_light;
    if (uniforms.fog_params.w > 0.5) {
        let light_dir = select(-uniforms.sun_dir.xyz, uniforms.sun_dir.xyz, uniforms.sun_dir.y > -0.1);
        var n_dot_l = light_dir.y;
        if (in.face_id == 1u) { n_dot_l = -light_dir.y; }
        else if (in.face_id == 2u) { n_dot_l = light_dir.z; }
        else if (in.face_id == 3u) { n_dot_l = -light_dir.z; }
        else if (in.face_id == 4u) { n_dot_l = light_dir.x; }
        else if (in.face_id == 5u) { n_dot_l = -light_dir.x; }

        let raw_shadow = select(calc_shadow(in.shadow_pos), 0.0, n_dot_l <= 0.0);
        let sun_visibility = raw_shadow * sky_exposure;

        let shadow_tint = max(
            mix(cave_ambient, mix(vec3<f32>(0.12, 0.16, 0.25), vec3<f32>(0.38, 0.43, 0.55), daylight), sky_exposure),
            vec3<f32>(min_gamma * 0.9)
        );
        let sun_tint = max(
            mix(vec3<f32>(0.16, 0.20, 0.30), vec3<f32>(1.08, 1.02, 0.94), daylight),
            vec3<f32>(min_gamma)
        );
        light_color = mix(shadow_tint, sun_tint, sun_visibility) * face_light;
    }

    var lit_rgb = tex_color.rgb * light_color;

    // Точечные источники (горящие печи, факелы и т.п.). Свет складывается
    // с фоновым и мягко затухает к границе радиуса.
    let light_count = u32(uniforms.light_params.x);
    var point_light = vec3<f32>(0.0);
    for (var i = 0u; i < 8u; i = i + 1u) {
        if (i >= light_count) {
            break;
        }
        let light_pos = uniforms.light_positions[i];
        let point_light_color = uniforms.light_colors[i];
        let dist = distance(in.world_pos, light_pos.xyz);
        if (dist < light_pos.w) {
            let falloff = 1.0 - dist / light_pos.w;
            point_light += point_light_color.rgb * (falloff * falloff);
        }
    }
    lit_rgb += tex_color.rgb * point_light;

    // Самосвечение слоёв задаётся из Rust через uniform: шейдер не знает
    // конкретных номеров текстур. Режим 1 светится только по яркости пламени,
    // чтобы палка факела оставалась обычной древесиной.
    let emissive_count = u32(uniforms.lighting_params.y);
    for (var i = 0u; i < 4u; i = i + 1u) {
        if (i >= emissive_count) {
            break;
        }
        let entry = uniforms.emissive_layers[i];
        if (abs(f32(in.tex_layer) - entry.x) < 0.5) {
            var boost = entry.y;
            if (entry.z > 0.5) {
                boost *= smoothstep(0.55, 0.75, tex_color.g);
            }
            lit_rgb = max(lit_rgb, tex_color.rgb * boost);
            break;
        }
    }

    if (uniforms.break_state.w > 0.001) {
        var face_normal = vec3<f32>(0.0, 1.0, 0.0);
        if (in.face_id == 1u) { face_normal = vec3<f32>(0.0, -1.0, 0.0); }
        else if (in.face_id == 2u) { face_normal = vec3<f32>(0.0, 0.0, 1.0); }
        else if (in.face_id == 3u) { face_normal = vec3<f32>(0.0, 0.0, -1.0); }
        else if (in.face_id == 4u) { face_normal = vec3<f32>(1.0, 0.0, 0.0); }
        else if (in.face_id == 5u) { face_normal = vec3<f32>(-1.0, 0.0, 0.0); }

        let block_coord = floor(in.world_pos - face_normal * 0.01);
        if (in.tex_layer != 6u && all(block_coord == uniforms.break_state.xyz)) {
            let stage = floor(uniforms.break_state.w * 10.0);
            let px = floor(fract(in.tex_coords) * 16.0);
            let dist_center = length(px - vec2<f32>(7.5, 7.5));
            let cell_hash = fract(sin(dot(px, vec2<f32>(12.9898, 78.233))) * 43758.5453);
            let crack_radius = (stage + 1.0) * 1.15;

            if (dist_center < crack_radius && cell_hash > (0.78 - stage * 0.055)) {
                lit_rgb *= 0.22;
            }
            lit_rgb *= (1.0 - uniforms.break_state.w * 0.25);
        }
    }

    if (uniforms.fog_params.z > 0.5) {
        let dist = distance(in.world_pos.xz, uniforms.camera_pos.xz);
        let fog_factor = clamp(
            (dist - uniforms.fog_params.x) / (uniforms.fog_params.y - uniforms.fog_params.x),
            0.0,
            1.0
        );
        let surface_fog = mix(vec3<f32>(0.04, 0.07, 0.14), vec3<f32>(0.62, 0.78, 1.0), daylight);
        let fog_color = mix(vec3<f32>(0.02, 0.02, 0.03), surface_fog, sky_exposure);
        lit_rgb = mix(lit_rgb, fog_color, fog_factor);
    }

    return vec4<f32>(lit_rgb, tex_color.a);
}