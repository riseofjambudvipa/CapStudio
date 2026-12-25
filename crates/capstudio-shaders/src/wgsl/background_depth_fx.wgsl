// SPDX-License-Identifier: Apache-2.0
// Milestone 31.1: Foreground Color Decontamination, Background Light-Wrap & Depth Bokeh WGSL.

struct BgDepthFxUniforms {
    decontam_strength: f32,
    light_wrap_strength: f32,
    light_wrap_radius_px: f32,
    bokeh_radius_px: f32,
    focus_depth: f32,
    dof_range: f32,
    matte_threshold: f32,
    matte_feather: f32,
    sky_tint_r: f32,
    sky_tint_g: f32,
    sky_tint_b: f32,
    sky_blend: f32,
};

@group(0) @binding(0) var fg_tex: texture_2d<f32>;
@group(0) @binding(1) var bg_tex: texture_2d<f32>;
@group(0) @binding(2) var matte_tex: texture_2d<f32>;
@group(0) @binding(3) var depth_tex: texture_2d<f32>;
@group(0) @binding(4) var out_tex: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(5) var<uniform> params: BgDepthFxUniforms;

fn srgb_to_linear_ch(c: f32) -> f32 {
    let x = clamp(c, 0.0, 1.0);
    if (x <= 0.04045) {
        return x / 12.92;
    }
    return pow((x + 0.055) / 1.055, 2.4);
}

fn linear_to_srgb_ch(c: f32) -> f32 {
    let x = clamp(c, 0.0, 1.0);
    if (x <= 0.0031308) {
        return x * 12.92;
    }
    return 1.055 * pow(x, 1.0 / 2.4) - 0.055;
}

fn srgb_to_linear(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(srgb_to_linear_ch(rgb.r), srgb_to_linear_ch(rgb.g), srgb_to_linear_ch(rgb.b));
}

fn linear_to_srgb(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(linear_to_srgb_ch(rgb.r), linear_to_srgb_ch(rgb.g), linear_to_srgb_ch(rgb.b));
}

fn smooth_matte(raw_alpha: f32, threshold: f32, feather: f32) -> f32 {
    let lo = clamp(threshold - feather, 0.0, 1.0);
    let hi = clamp(threshold + feather, 0.0, 1.0);
    if (hi <= lo) {
        return select(0.0, 1.0, raw_alpha >= threshold);
    }
    let t = clamp((raw_alpha - lo) / (hi - lo), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

fn clamp_coord(c: vec2<i32>, dims: vec2<i32>) -> vec2<i32> {
    return vec2<i32>(clamp(c.x, 0, dims.x - 1), clamp(c.y, 0, dims.y - 1));
}

fn sample_bg_bokeh(coord: vec2<i32>, dims: vec2<i32>, coc: f32) -> vec3<f32> {
    let center_bg = srgb_to_linear(textureLoad(bg_tex, coord, 0).rgb);
    if (coc <= 0.25) {
        return center_bg;
    }
    let r = max(1, i32(round(coc)));
    let r_in = max(1, i32(floor(coc * 0.5)));
    let r_hi = max(1, i32(round(coc * 0.85)));
    var offsets = array<vec2<i32>, 8>(
        vec2<i32>(r_in, 0),
        vec2<i32>(-r_in, 0),
        vec2<i32>(0, r_in),
        vec2<i32>(0, -r_in),
        vec2<i32>(r, r_in),
        vec2<i32>(-r, -r_in),
        vec2<i32>(-r_in, r_hi),
        vec2<i32>(r_in, -r_hi)
    );
    var acc = center_bg;
    var wsum = 1.0;
    for (var i = 0; i < 8; i = i + 1) {
        let sc = clamp_coord(coord + offsets[i], dims);
        let sm = textureLoad(matte_tex, sc, 0).r;
        let bg_w = max(0.05, 1.0 - sm);
        acc = acc + srgb_to_linear(textureLoad(bg_tex, sc, 0).rgb) * bg_w;
        wsum = wsum + bg_w;
    }
    return acc / wsum;
}

fn sample_light_wrap(coord: vec2<i32>, dims: vec2<i32>, radius_px: f32) -> vec3<f32> {
    let r = max(1, i32(round(radius_px)));
    var acc = srgb_to_linear(textureLoad(bg_tex, coord, 0).rgb);
    acc = acc + srgb_to_linear(textureLoad(bg_tex, clamp_coord(coord + vec2<i32>(r, 0), dims), 0).rgb);
    acc = acc + srgb_to_linear(textureLoad(bg_tex, clamp_coord(coord + vec2<i32>(-r, 0), dims), 0).rgb);
    acc = acc + srgb_to_linear(textureLoad(bg_tex, clamp_coord(coord + vec2<i32>(0, r), dims), 0).rgb);
    acc = acc + srgb_to_linear(textureLoad(bg_tex, clamp_coord(coord + vec2<i32>(0, -r), dims), 0).rgb);
    return acc * 0.2;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let udims = textureDimensions(out_tex);
    if (gid.x >= udims.x || gid.y >= udims.y) {
        return;
    }
    let dims = vec2<i32>(i32(udims.x), i32(udims.y));
    let coord = vec2<i32>(i32(gid.x), i32(gid.y));

    let fg_lin = srgb_to_linear(textureLoad(fg_tex, coord, 0).rgb);
    let raw_m = textureLoad(matte_tex, coord, 0).r;
    let depth = textureLoad(depth_tex, coord, 0).r;

    let fg_a = smooth_matte(raw_m, params.matte_threshold, params.matte_feather);
    let edge_band = 4.0 * fg_a * (1.0 - fg_a);

    let coc = clamp(abs(depth - params.focus_depth) / max(params.dof_range, 0.01), 0.0, 1.0) * params.bokeh_radius_px;
    var bg_lin = sample_bg_bokeh(coord, dims, coc);
    let sky_tint = vec3<f32>(params.sky_tint_r, params.sky_tint_g, params.sky_tint_b);
    bg_lin = mix(bg_lin, clamp(bg_lin * sky_tint, vec3<f32>(0.0), vec3<f32>(1.0)), params.sky_blend);

    let luma = dot(fg_lin, vec3<f32>(0.2126, 0.7152, 0.0722));
    let fg_decontam = mix(fg_lin, vec3<f32>(luma), edge_band * params.decontam_strength);

    let bg_wrap = sample_light_wrap(coord, dims, params.light_wrap_radius_px);
    let wrap_amt = edge_band * params.light_wrap_strength;
    let fg_wrapped = clamp(fg_decontam + bg_wrap * wrap_amt * (vec3<f32>(1.0) - fg_decontam), vec3<f32>(0.0), vec3<f32>(1.0));

    let out_lin = bg_lin * (1.0 - fg_a) + fg_wrapped * fg_a;
    let out_srgb = linear_to_srgb(out_lin);
    textureStore(out_tex, coord, vec4<f32>(clamp(out_srgb, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0));
}
