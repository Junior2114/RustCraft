struct SkyUniforms {
    inv_view_proj: mat4x4<f32>,
    sun_dir_time: vec4<f32>, // xyz: sun_dir, w: elapsed_time
    cloud_params: vec4<f32>, // x: cloud_quality (0 = Выкл, 1 = Быстро, 2 = Красиво)
};

@group(0) @binding(0)
var<uniform> sky: SkyUniforms;

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_sky(@builtin(vertex_index) vertex_index: u32) -> VertexOutput {
    var pos = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0)
    );
    var out: VertexOutput;
    let xy = pos[vertex_index];
    out.clip_position = vec4<f32>(xy, 0.9999, 1.0);
    out.ndc = xy;
    return out;
}

fn hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn value_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);

    let a = hash21(i + vec2<f32>(0.0, 0.0));
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));

    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm_clouds(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var value = 0.0;
    var amp = 0.5;
    let rot = mat2x2<f32>(0.80, -0.60, 0.60, 0.80);

    for (var i = 0; i < 5; i++) {
        value += amp * value_noise(p);
        p = rot * p * 2.04 + vec2<f32>(17.1, 31.7);
        amp *= 0.5;
    }
    return value;
}

fn fbm_clouds_fast(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    let rot = mat2x2<f32>(0.80, -0.60, 0.60, 0.80);
    let v1 = 0.65 * value_noise(p);
    p = rot * p * 2.04 + vec2<f32>(17.1, 31.7);
    let v2 = 0.35 * value_noise(p);
    return v1 + v2;
}

@fragment
fn fs_sky(in: VertexOutput) -> @location(0) vec4<f32> {
    let near_world = sky.inv_view_proj * vec4<f32>(in.ndc, 0.0, 1.0);
    let far_world = sky.inv_view_proj * vec4<f32>(in.ndc, 0.5, 1.0);
    let ray_dir = normalize(far_world.xyz / far_world.w - near_world.xyz / near_world.w);

    let sun_dir = normalize(sky.sun_dir_time.xyz);
    let moon_dir = -sun_dir;
    let time = sky.sun_dir_time.w;

    let sun_height = sun_dir.y;
    let day_factor = clamp((sun_height + 0.15) / 0.35, 0.0, 1.0);
    let sunset_factor = clamp(1.0 - abs(sun_height) / 0.28, 0.0, 1.0);

    // 1. Цвета неба для дня, ночи и заката/рассвета
    let day_horizon = vec3<f32>(0.62, 0.78, 1.0);
    let day_zenith = vec3<f32>(0.22, 0.48, 0.92);

    let night_horizon = vec3<f32>(0.04, 0.07, 0.14);
    let night_zenith = vec3<f32>(0.01, 0.02, 0.06);

    var horizon_color = mix(night_horizon, day_horizon, day_factor);
    let zenith_color = mix(night_zenith, day_zenith, day_factor);

    // Оранжево-розовое зарево на горизонте на закате и рассвете (с защитой от деления на ноль)
    let ray_xz = vec2<f32>(ray_dir.x, ray_dir.z);
    let sun_xz = vec2<f32>(sun_dir.x, sun_dir.z);
    let sun_azimuth_match = select(
        0.0,
        max(dot(normalize(ray_xz), normalize(sun_xz)), 0.0),
        length(ray_xz) > 0.001 && length(sun_xz) > 0.001
    );
    let sunset_glow = sunset_factor * (0.45 + 0.55 * pow(sun_azimuth_match, 3.0));
    horizon_color = mix(horizon_color, vec3<f32>(0.98, 0.48, 0.24), sunset_glow * 0.75);

    let up = clamp(ray_dir.y, 0.0, 1.0);
    var sky_color = mix(horizon_color, zenith_color, pow(up, 0.55));

    // 2. Звёзды ночью
    let night_visibility = (1.0 - day_factor) * smoothstep(0.05, 0.35, ray_dir.y);
    if (night_visibility > 0.01) {
        let star_uv = ray_dir.xz / (ray_dir.y + 0.45) * 95.0;
        let star_cell = floor(star_uv);
        let star_rnd = hash21(star_cell);
        if (star_rnd > 0.992) {
            let twinkle = 0.7 + 0.3 * sin(time * 2.5 + star_rnd * 100.0);
            let dist_center = length(fract(star_uv) - 0.5);
            let star_spot = smoothstep(0.35, 0.05, dist_center);
            sky_color += vec3<f32>(0.85, 0.92, 1.0) * star_spot * night_visibility * twinkle * 1.3;
        }
    }

    // 3. Солнце (днём и на закате)
    if (sun_height > -0.18) {
        let sun_cos = max(dot(ray_dir, sun_dir), 0.0);
        let sun_glow = pow(sun_cos, 8.0) * 0.25 + pow(sun_cos, 64.0) * 0.45;
        let sun_disc = smoothstep(0.9985, 0.9994, sun_cos);
        let sun_tint = mix(vec3<f32>(1.0, 0.55, 0.25), vec3<f32>(1.0, 0.95, 0.80), clamp(sun_height * 3.0, 0.0, 1.0));
        sky_color += sun_tint * sun_glow;
        sky_color = mix(sky_color, sun_tint * 1.45, sun_disc);
    }

    // 4. Луна (ночью)
    if (moon_dir.y > -0.15) {
        let moon_cos = max(dot(ray_dir, moon_dir), 0.0);
        let moon_glow = pow(moon_cos, 32.0) * 0.16;
        let moon_disc = smoothstep(0.9988, 0.9995, moon_cos);
        sky_color += vec3<f32>(0.55, 0.70, 0.95) * moon_glow;
        sky_color = mix(sky_color, vec3<f32>(0.90, 0.95, 1.05), moon_disc * 0.95);
    }

    // 5. Плывущие объёмные облака (0 = Выкл, 1 = Быстро, 2 = Красиво)
    if (sky.cloud_params.x > 0.5 && ray_dir.y > 0.01) {
        let is_fancy = sky.cloud_params.x > 1.5;
        let cloud_plane_dist = 1.0 / (ray_dir.y + 0.08);
        let cloud_uv = ray_dir.xz * cloud_plane_dist * 1.35 + vec2<f32>(time * 0.015, time * 0.006);

        let n = select(fbm_clouds_fast(cloud_uv), fbm_clouds(cloud_uv), is_fancy);
        let density = smoothstep(0.38, 0.62, n);
        if (density > 0.001) {
            let self_shadow = select(
                0.88,
                clamp((n - fbm_clouds_fast(cloud_uv + sun_dir.xz * 0.12)) * 3.5 + 0.70, 0.45, 1.0),
                is_fancy
            );
            let day_cloud_dark = vec3<f32>(0.72, 0.78, 0.88);
            let day_cloud_bright = vec3<f32>(1.0, 1.0, 0.98);

            let sunset_cloud = vec3<f32>(1.0, 0.62, 0.42);
            let night_cloud_dark = vec3<f32>(0.10, 0.14, 0.22);
            let night_cloud_bright = vec3<f32>(0.24, 0.30, 0.44);

            var c_dark = mix(night_cloud_dark, day_cloud_dark, day_factor);
            var c_bright = mix(night_cloud_bright, day_cloud_bright, day_factor);
            c_bright = mix(c_bright, sunset_cloud, sunset_factor * 0.65);

            let cloud_color = mix(c_dark, c_bright, self_shadow);
            let horizon_fade = smoothstep(0.01, 0.20, ray_dir.y);
            sky_color = mix(sky_color, cloud_color, density * 0.96 * horizon_fade);
        }
    }

    if (ray_dir.y < 0.0) {
        let down = clamp(-ray_dir.y * 4.0, 0.0, 1.0);
        let ground_haze = mix(vec3<f32>(0.03, 0.05, 0.10), vec3<f32>(0.47, 0.65, 1.0), day_factor);
        sky_color = mix(horizon_color, ground_haze, down);
    }

    return vec4<f32>(sky_color, 1.0);
}