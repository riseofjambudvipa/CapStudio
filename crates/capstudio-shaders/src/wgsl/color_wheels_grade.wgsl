// SPDX-License-Identifier: Apache-2.0
// CapStudio M26.1: Primary 3-Way LGG+Offset & Log S/M/H Color Wheels Compute Shader.
// Single-pass O(1)-per-pixel grading with precomputed Bradford/CAT16 white balance,
// pivot-centered contrast, partition-of-unity log zone weights, and luma-preserving saturation.

struct ColorWheelsUniforms {
    // Columns of the precomputed 3x3 linear sRGB white balance matrix (w unused).
    wb_col0: vec4<f32>,
    wb_col1: vec4<f32>,
    wb_col2: vec4<f32>,
    // Primary 3-way Lift/Gamma/Gain/Offset (rgb active, w unused).
    lift: vec4<f32>,
    gamma: vec4<f32>,
    gain: vec4<f32>,
    offset: vec4<f32>,
    // Log Shadows/Midtones/Highlights wheels (rgb active, w unused).
    log_shadow: vec4<f32>,
    log_midtone: vec4<f32>,
    log_highlight: vec4<f32>,
    // x = contrast, y = pivot, z = saturation, w = mix
    contrast_params: vec4<f32>,
    // x = low_range, y = high_range, z = contrast_mode (0=Power, 1=Linear), w = is_identity
    log_ranges: vec4<f32>,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var dst_tex: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(2) var<uniform> u: ColorWheelsUniforms;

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
    return vec3<f32>(
        srgb_to_linear_ch(rgb.r),
        srgb_to_linear_ch(rgb.g),
        srgb_to_linear_ch(rgb.b),
    );
}

fn linear_to_srgb(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        linear_to_srgb_ch(rgb.r),
        linear_to_srgb_ch(rgb.g),
        linear_to_srgb_ch(rgb.b),
    );
}

fn smoothstep_01(edge0: f32, edge1: f32, x: f32) -> f32 {
    let span = max(edge1 - edge0, 1.0e-6);
    let t = clamp((x - edge0) / span, 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

fn luma_709(rgb: vec3<f32>) -> f32 {
    return dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn apply_white_balance(rgb: vec3<f32>) -> vec3<f32> {
    let wb = mat3x3<f32>(u.wb_col0.xyz, u.wb_col1.xyz, u.wb_col2.xyz);
    return max(wb * rgb, vec3<f32>(0.0));
}

fn apply_lgg_offset(rgb: vec3<f32>) -> vec3<f32> {
    let c1 = max(rgb + u.offset.xyz, vec3<f32>(0.0));
    let c2 = c1 + u.lift.xyz * (vec3<f32>(1.0) - c1);
    let c3 = max(u.gain.xyz * c2, vec3<f32>(0.0));
    let inv_gamma = vec3<f32>(1.0) / max(u.gamma.xyz, vec3<f32>(1.0e-4));
    return pow(c3, inv_gamma);
}

fn apply_contrast(rgb: vec3<f32>) -> vec3<f32> {
    let contrast = u.contrast_params.x;
    let pivot = max(u.contrast_params.y, 1.0e-4);
    let mode = u.log_ranges.z;
    if (mode > 0.5) {
        return max((rgb - vec3<f32>(pivot)) * contrast + vec3<f32>(pivot), vec3<f32>(0.0));
    }
    let ratio = max(rgb / pivot, vec3<f32>(0.0));
    return pow(ratio, vec3<f32>(contrast)) * pivot;
}

fn apply_log_wheels(rgb: vec3<f32>) -> vec3<f32> {
    let y = clamp(luma_709(rgb), 0.0, 1.0);
    let low_r = u.log_ranges.x;
    let high_r = u.log_ranges.y;
    let w_shd = 1.0 - smoothstep_01(0.0, low_r, y);
    let w_hlt = smoothstep_01(high_r, 1.0, y);
    let w_mid = max(1.0 - w_shd - w_hlt, 0.0);
    let delta = u.log_shadow.xyz * w_shd + u.log_midtone.xyz * w_mid + u.log_highlight.xyz * w_hlt;
    return max(rgb + delta, vec3<f32>(0.0));
}

fn apply_saturation(rgb: vec3<f32>) -> vec3<f32> {
    let sat = u.contrast_params.z;
    let l = luma_709(rgb);
    return max(mix(vec3<f32>(l), rgb, sat), vec3<f32>(0.0));
}

@compute @workgroup_size(16, 16, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(src_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let px = textureLoad(src_tex, coord, 0);

    if (u.contrast_params.w <= 1.0e-7 || u.log_ranges.w > 0.5) {
        textureStore(dst_tex, coord, px);
        return;
    }

    var c = srgb_to_linear(px.rgb);
    c = apply_white_balance(c);
    c = apply_lgg_offset(c);
    c = apply_contrast(c);
    c = apply_log_wheels(c);
    c = apply_saturation(c);

    let graded = linear_to_srgb(c);
    let blended = mix(px.rgb, graded, u.contrast_params.w);
    textureStore(dst_tex, coord, vec4<f32>(clamp(blended, vec3<f32>(0.0), vec3<f32>(1.0)), px.a));
}
