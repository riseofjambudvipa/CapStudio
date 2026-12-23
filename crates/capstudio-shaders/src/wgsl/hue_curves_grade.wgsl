// SPDX-License-Identifier: Apache-2.0
// CapStudio M25.1: 6-Curve Periodic Cubic Spline Hue/Sat/Lum Grading Compute Shader.
// Evaluates baked 256-sample 1D LUTs (64 x vec4<f32> each) in cylindrical HSL with
// branch-free O(1) linear interpolation and achromatic protection.

struct HueCurvesUniforms {
    // x = mix [0, 1], y = is_identity (1.0 bypass, 0.0 active), z = achromatic_eps, w = pad
    params: vec4<f32>,
    hue_vs_hue: array<vec4<f32>, 64>,
    hue_vs_sat: array<vec4<f32>, 64>,
    hue_vs_lum: array<vec4<f32>, 64>,
    lum_vs_sat: array<vec4<f32>, 64>,
    sat_vs_sat: array<vec4<f32>, 64>,
    sat_vs_lum: array<vec4<f32>, 64>,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var dst_tex: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(2) var<uniform> u: HueCurvesUniforms;

fn fetch_hue_vs_hue(idx: u32) -> f32 {
    return u.hue_vs_hue[idx >> 2u][idx & 3u];
}

fn fetch_hue_vs_sat(idx: u32) -> f32 {
    return u.hue_vs_sat[idx >> 2u][idx & 3u];
}

fn fetch_hue_vs_lum(idx: u32) -> f32 {
    return u.hue_vs_lum[idx >> 2u][idx & 3u];
}

fn fetch_lum_vs_sat(idx: u32) -> f32 {
    return u.lum_vs_sat[idx >> 2u][idx & 3u];
}

fn fetch_sat_vs_sat(idx: u32) -> f32 {
    return u.sat_vs_sat[idx >> 2u][idx & 3u];
}

fn fetch_sat_vs_lum(idx: u32) -> f32 {
    return u.sat_vs_lum[idx >> 2u][idx & 3u];
}

fn sample_hue_vs_hue(x: f32) -> f32 {
    let pos = fract(x) * 256.0;
    let i0 = u32(floor(pos)) & 255u;
    let i1 = (i0 + 1u) & 255u;
    return mix(fetch_hue_vs_hue(i0), fetch_hue_vs_hue(i1), fract(pos));
}

fn sample_hue_vs_sat(x: f32) -> f32 {
    let pos = fract(x) * 256.0;
    let i0 = u32(floor(pos)) & 255u;
    let i1 = (i0 + 1u) & 255u;
    return mix(fetch_hue_vs_sat(i0), fetch_hue_vs_sat(i1), fract(pos));
}

fn sample_hue_vs_lum(x: f32) -> f32 {
    let pos = fract(x) * 256.0;
    let i0 = u32(floor(pos)) & 255u;
    let i1 = (i0 + 1u) & 255u;
    return mix(fetch_hue_vs_lum(i0), fetch_hue_vs_lum(i1), fract(pos));
}

fn sample_lum_vs_sat(x: f32) -> f32 {
    let pos = clamp(x, 0.0, 1.0) * 255.0;
    let i0 = min(u32(floor(pos)), 255u);
    let i1 = min(i0 + 1u, 255u);
    return mix(fetch_lum_vs_sat(i0), fetch_lum_vs_sat(i1), fract(pos));
}

fn sample_sat_vs_sat(x: f32) -> f32 {
    let pos = clamp(x, 0.0, 1.0) * 255.0;
    let i0 = min(u32(floor(pos)), 255u);
    let i1 = min(i0 + 1u, 255u);
    return mix(fetch_sat_vs_sat(i0), fetch_sat_vs_sat(i1), fract(pos));
}

fn sample_sat_vs_lum(x: f32) -> f32 {
    let pos = clamp(x, 0.0, 1.0) * 255.0;
    let i0 = min(u32(floor(pos)), 255u);
    let i1 = min(i0 + 1u, 255u);
    return mix(fetch_sat_vs_lum(i0), fetch_sat_vs_lum(i1), fract(pos));
}

fn rgb_to_hsl(rgb: vec3<f32>) -> vec3<f32> {
    let c_max = max(rgb.r, max(rgb.g, rgb.b));
    let c_min = min(rgb.r, min(rgb.g, rgb.b));
    let delta = c_max - c_min;
    let l = 0.5 * (c_max + c_min);

    if (delta <= 1.0e-6) {
        return vec3<f32>(0.0, 0.0, l);
    }

    let denom = max(1.0 - abs(2.0 * l - 1.0), 1.0e-6);
    let s = clamp(delta / denom, 0.0, 1.0);

    var h: f32 = 0.0;
    if (abs(c_max - rgb.r) <= 1.0e-7) {
        h = ((rgb.g - rgb.b) / delta) / 6.0;
    } else if (abs(c_max - rgb.g) <= 1.0e-7) {
        h = (((rgb.b - rgb.r) / delta) + 2.0) / 6.0;
    } else {
        h = (((rgb.r - rgb.g) / delta) + 4.0) / 6.0;
    }
    return vec3<f32>(fract(h), s, l);
}

fn hsl_to_rgb(hsl: vec3<f32>) -> vec3<f32> {
    let h = fract(hsl.x);
    let s = clamp(hsl.y, 0.0, 1.0);
    let l = clamp(hsl.z, 0.0, 1.0);
    let c = (1.0 - abs(2.0 * l - 1.0)) * s;
    let h6 = h * 6.0;
    let x = c * (1.0 - abs((h6 % 2.0) - 1.0));
    let m = l - 0.5 * c;

    var rgb1 = vec3<f32>(c, 0.0, x);
    if (h6 < 1.0) {
        rgb1 = vec3<f32>(c, x, 0.0);
    } else if (h6 < 2.0) {
        rgb1 = vec3<f32>(x, c, 0.0);
    } else if (h6 < 3.0) {
        rgb1 = vec3<f32>(0.0, c, x);
    } else if (h6 < 4.0) {
        rgb1 = vec3<f32>(0.0, x, c);
    } else if (h6 < 5.0) {
        rgb1 = vec3<f32>(x, 0.0, c);
    }
    return clamp(rgb1 + vec3<f32>(m), vec3<f32>(0.0), vec3<f32>(1.0));
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(src_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let px = textureLoad(src_tex, coord, 0);

    if (u.params.x <= 1.0e-7 || u.params.y > 0.5) {
        textureStore(dst_tex, coord, px);
        return;
    }

    let hsl = rgb_to_hsl(px.rgb);
    let chroma = select(0.0, 1.0, hsl.y >= u.params.z);

    let dh = sample_hue_vs_hue(hsl.x) * chroma;
    let h_sat = mix(1.0, sample_hue_vs_sat(hsl.x), chroma);
    let h_lum = sample_hue_vs_lum(hsl.x) * chroma;
    let l_sat = sample_lum_vs_sat(hsl.z);
    let s_sat = sample_sat_vs_sat(hsl.y);
    let s_lum = sample_sat_vs_lum(hsl.y);

    let h_out = fract(hsl.x + dh);
    let s_out = clamp(hsl.y * h_sat * l_sat * s_sat, 0.0, 1.0);
    let l_out = clamp(hsl.z + h_lum + s_lum, 0.0, 1.0);
    let graded = hsl_to_rgb(vec3<f32>(h_out, s_out, l_out));
    let blended = mix(px.rgb, graded, u.params.x);

    textureStore(dst_tex, coord, vec4<f32>(clamp(blended, vec3<f32>(0.0), vec3<f32>(1.0)), px.a));
}
