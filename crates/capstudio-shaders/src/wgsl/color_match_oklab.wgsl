// SPDX-License-Identifier: Apache-2.0
// CapStudio Shot-to-Shot Oklab Continuity Color Match with I-Line Skin-Tone Protection Compute Shader

struct ContinuityColorMatchUniforms {
    src_mean: vec4<f32>,
    dst_mean: vec4<f32>,
    scale: vec4<f32>,
    strength: f32,
    luma_weight: f32,
    skin_protection: f32,
    skin_hue_tolerance: f32,
};

@group(0) @binding(0) var<uniform> params: ContinuityColorMatchUniforms;
@group(0) @binding(1) var src_tex: texture_2d<f32>;
@group(0) @binding(2) var out_tex: texture_storage_2d<rgba8unorm, write>;

const OKLAB_SKIN_I_LINE_RAD: f32 = 0.72;

fn srgb_to_linear_channel(c: f32) -> f32 {
    if (c <= 0.04045) {
        return c / 12.92;
    }
    return pow((c + 0.055) / 1.055, 2.4);
}

fn linear_to_srgb_channel(c: f32) -> f32 {
    let clamped = clamp(c, 0.0, 1.0);
    if (clamped <= 0.0031308) {
        return clamped * 12.92;
    }
    return 1.055 * pow(clamped, 1.0 / 2.4) - 0.055;
}

fn srgb_to_linear(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        srgb_to_linear_channel(rgb.x),
        srgb_to_linear_channel(rgb.y),
        srgb_to_linear_channel(rgb.z)
    );
}

fn linear_to_srgb(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        linear_to_srgb_channel(rgb.x),
        linear_to_srgb_channel(rgb.y),
        linear_to_srgb_channel(rgb.z)
    );
}

fn cbrt_signed(x: f32) -> f32 {
    if (x >= 0.0) {
        return pow(x, 1.0 / 3.0);
    }
    return -pow(-x, 1.0 / 3.0);
}

fn linear_srgb_to_oklab(rgb: vec3<f32>) -> vec3<f32> {
    let l = 0.4122214708 * rgb.x + 0.5363325363 * rgb.y + 0.0514459929 * rgb.z;
    let m = 0.2119034982 * rgb.x + 0.6806995451 * rgb.y + 0.1073969566 * rgb.z;
    let s = 0.0883024619 * rgb.x + 0.2817188376 * rgb.y + 0.6299787005 * rgb.z;

    let l_ = cbrt_signed(l);
    let m_ = cbrt_signed(m);
    let s_ = cbrt_signed(s);

    return vec3<f32>(
        0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
        1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
        0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_
    );
}

fn oklab_to_linear_srgb(lab: vec3<f32>) -> vec3<f32> {
    let l_ = lab.x + 0.3963377774 * lab.y + 0.2158037573 * lab.z;
    let m_ = lab.x - 0.1055613458 * lab.y - 0.0638541728 * lab.z;
    let s_ = lab.x - 0.0894841775 * lab.y - 1.2914855480 * lab.z;

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    return vec3<f32>(
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s
    );
}

fn skin_i_line_mask(lab: vec3<f32>, tol: f32) -> f32 {
    let chroma = sqrt(lab.y * lab.y + lab.z * lab.z);
    let hue = atan2(lab.z, lab.y);
    let d_hue = abs(atan2(sin(hue - OKLAB_SKIN_I_LINE_RAD), cos(hue - OKLAB_SKIN_I_LINE_RAD)));
    let hue_mask = 1.0 - smoothstep(tol * 0.5, tol, d_hue);
    let chroma_mask = smoothstep(0.02, 0.05, chroma) * (1.0 - smoothstep(0.16, 0.24, chroma));
    let luma_mask = smoothstep(0.18, 0.28, lab.x) * (1.0 - smoothstep(0.86, 0.96, lab.x));
    return clamp(hue_mask * chroma_mask * luma_mask, 0.0, 1.0);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let src = textureLoad(src_tex, coord, 0);
    let lab = linear_srgb_to_oklab(srgb_to_linear(src.rgb));

    let matched_l = params.dst_mean.x + (lab.x - params.src_mean.x) * params.scale.x;
    let matched_a = params.dst_mean.y + (lab.y - params.src_mean.y) * params.scale.y;
    let matched_b = params.dst_mean.z + (lab.z - params.src_mean.z) * params.scale.z;

    let transferred = vec3<f32>(
        mix(lab.x, matched_l, params.luma_weight),
        matched_a,
        matched_b
    );

    let skin_mask = skin_i_line_mask(lab, params.skin_hue_tolerance);
    let eff_strength = clamp(params.strength * (1.0 - skin_mask * params.skin_protection), 0.0, 1.0);
    let out_lab = mix(lab, transferred, eff_strength);

    let out_rgb = linear_to_srgb(oklab_to_linear_srgb(out_lab));
    textureStore(out_tex, coord, vec4<f32>(out_rgb, src.a));
}
