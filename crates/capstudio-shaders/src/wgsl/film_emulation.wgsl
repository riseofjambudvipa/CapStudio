// SPDX-License-Identifier: Apache-2.0
// CapStudio Film Emulation Compute Shader:
// Radial Chromatic Aberration + Red-Channel Halation + PCG Procedural Grain + Vignette

struct FilmEmulationUniforms {
    halation_threshold: f32,
    halation_intensity: f32,
    halation_radius_px: f32,
    grain_amount: f32,
    grain_size: f32,
    grain_seed: u32,
    vignette_strength: f32,
    vignette_roundness: f32,
    vignette_feather: f32,
    chromatic_aberration_px: f32,
    _pad0: f32,
    _pad1: f32,
};

@group(0) @binding(0) var<uniform> params: FilmEmulationUniforms;
@group(0) @binding(1) var src_tex: texture_2d<f32>;
@group(0) @binding(2) var out_tex: texture_storage_2d<rgba8unorm, write>;

fn luma_bt709(rgb: vec3<f32>) -> f32 {
    return dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn clamp_coord(p: vec2<i32>, dims: vec2<u32>) -> vec2<i32> {
    let max_x = i32(dims.x) - 1;
    let max_y = i32(dims.y) - 1;
    return vec2<i32>(clamp(p.x, 0, max_x), clamp(p.y, 0, max_y));
}

fn sample_bilinear(pos: vec2<f32>, dims: vec2<u32>) -> vec4<f32> {
    let p_clamped = vec2<f32>(
        clamp(pos.x, 0.0, f32(dims.x) - 1.0),
        clamp(pos.y, 0.0, f32(dims.y) - 1.0),
    );
    let p0 = vec2<i32>(i32(floor(p_clamped.x)), i32(floor(p_clamped.y)));
    let frac = p_clamped - floor(p_clamped);
    let c00 = textureLoad(src_tex, clamp_coord(p0, dims), 0);
    let c10 = textureLoad(src_tex, clamp_coord(p0 + vec2<i32>(1, 0), dims), 0);
    let c01 = textureLoad(src_tex, clamp_coord(p0 + vec2<i32>(0, 1), dims), 0);
    let c11 = textureLoad(src_tex, clamp_coord(p0 + vec2<i32>(1, 1), dims), 0);
    let top = mix(c00, c10, frac.x);
    let bot = mix(c01, c11, frac.x);
    return mix(top, bot, frac.y);
}

fn pcg_hash(v: u32) -> u32 {
    let state = v * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

fn grain_noise(coord: vec2<u32>, grain_size: f32, seed: u32) -> f32 {
    let sz = max(grain_size, 0.5);
    let cx = u32(floor(f32(coord.x) / sz));
    let cy = u32(floor(f32(coord.y) / sz));
    let h0 = pcg_hash(cx ^ pcg_hash(cy ^ pcg_hash(seed)));
    return (f32(h0) / 4294967295.0) * 2.0 - 1.0;
}

fn highlight_excess(rgb: vec3<f32>, threshold: f32) -> f32 {
    let y = luma_bt709(rgb);
    return max(0.0, y - threshold) / max(1.0 - threshold, 0.0001);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let p = vec2<f32>(f32(gid.x), f32(gid.y));
    let uv = (p + vec2<f32>(0.5, 0.5)) / vec2<f32>(f32(dims.x), f32(dims.y));
    let delta = uv - vec2<f32>(0.5, 0.5);

    // 1. Radial chromatic aberration (red shifted outward, blue inward).
    let ca_offset = delta * (params.chromatic_aberration_px * 2.0);
    let r_sample = sample_bilinear(p + ca_offset, dims).r;
    let g_sample = textureLoad(src_tex, vec2<i32>(i32(gid.x), i32(gid.y)), 0);
    let b_sample = sample_bilinear(p - ca_offset, dims).b;
    var rgb = vec3<f32>(r_sample, g_sample.g, b_sample);

    // 2. Red-channel highlight halation (center + 8-direction ring kernel).
    if (params.halation_intensity > 0.0 && params.halation_radius_px > 0.0) {
        let r = params.halation_radius_px;
        let d = r * 0.70710677;
        var glow = highlight_excess(g_sample.rgb, params.halation_threshold) * 2.0;
        var w_sum = 2.0;

        let dirs = array<vec2<f32>, 8>(
            vec2<f32>(r, 0.0),
            vec2<f32>(-r, 0.0),
            vec2<f32>(0.0, r),
            vec2<f32>(0.0, -r),
            vec2<f32>(d, d),
            vec2<f32>(-d, d),
            vec2<f32>(d, -d),
            vec2<f32>(-d, -d),
        );
        for (var i: u32 = 0u; i < 8u; i = i + 1u) {
            let tap = sample_bilinear(p + dirs[i], dims).rgb;
            glow = glow + highlight_excess(tap, params.halation_threshold);
            w_sum = w_sum + 1.0;
        }
        let avg_glow = glow / w_sum;
        let halation_tint = vec3<f32>(1.0, 0.25, 0.06);
        rgb = rgb + halation_tint * (avg_glow * params.halation_intensity);
    }

    // 3. Deterministic PCG hash procedural film grain.
    if (params.grain_amount > 0.0) {
        let g = grain_noise(gid.xy, params.grain_size, params.grain_seed);
        let y_cur = clamp(luma_bt709(rgb), 0.0, 1.0);
        let midtone_weight = 1.0 - 0.5 * abs(2.0 * y_cur - 1.0);
        rgb = rgb + vec3<f32>(g * params.grain_amount * midtone_weight);
    }

    // 4. Smoothstep vignette with roundness & feather control.
    if (params.vignette_strength > 0.0) {
        let r_norm = abs(delta) * 2.0;
        let d_box = max(r_norm.x, r_norm.y);
        let d_circle = length(r_norm);
        let dist = mix(d_box, d_circle, clamp(params.vignette_roundness, 0.0, 1.0));
        let feather = max(params.vignette_feather, 0.01);
        let inner = clamp(1.0 - feather, 0.0, 0.99);
        let vig = smoothstep(inner, inner + feather, dist);
        let gain = 1.0 - clamp(params.vignette_strength, 0.0, 1.0) * vig;
        rgb = rgb * gain;
    }

    textureStore(
        out_tex,
        vec2<i32>(i32(gid.x), i32(gid.y)),
        vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), g_sample.a),
    );
}
