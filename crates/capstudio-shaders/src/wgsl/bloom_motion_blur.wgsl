/* SPDX-License-Identifier: Apache-2.0 */

// Physical anamorphic bloom, C^1 quadratic soft-knee threshold glow, and
// directional shutter motion blur compute pass (M27.1).
// Uses integer-coordinate textureLoad to satisfy strict WebGPU baseline validation.

struct BloomMotionBlurUniforms {
    // [threshold, knee, bloom_radius_px, anamorphic_ratio]
    bloom_shape: vec4<f32>,
    // [tint_r, tint_g, tint_b, bloom_intensity]
    bloom_tint_intensity: vec4<f32>,
    // [shutter_length_px, shutter_angle_rad, shutter_samples, identity_flag]
    shutter_params: vec4<f32>,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var dst_tex: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(2) var<uniform> params: BloomMotionBlurUniforms;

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
        srgb_to_linear_ch(rgb.x),
        srgb_to_linear_ch(rgb.y),
        srgb_to_linear_ch(rgb.z)
    );
}

fn linear_to_srgb(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        linear_to_srgb_ch(rgb.x),
        linear_to_srgb_ch(rgb.y),
        linear_to_srgb_ch(rgb.z)
    );
}

fn rec709_luma(rgb: vec3<f32>) -> f32 {
    return 0.2126 * rgb.x + 0.7152 * rgb.y + 0.0722 * rgb.z;
}

fn load_clamped_linear(coord: vec2<i32>, dims: vec2<i32>) -> vec3<f32> {
    let cx = clamp(coord.x, 0, dims.x - 1);
    let cy = clamp(coord.y, 0, dims.y - 1);
    let px = textureLoad(src_tex, vec2<i32>(cx, cy), 0);
    return srgb_to_linear(px.rgb);
}

fn sample_bilinear_clamped_linear(pos: vec2<f32>, dims: vec2<i32>) -> vec3<f32> {
    let max_pos = vec2<f32>(f32(dims.x - 1), f32(dims.y - 1));
    let p = clamp(pos, vec2<f32>(0.0, 0.0), max_pos);
    let x0 = i32(floor(p.x));
    let y0 = i32(floor(p.y));
    let fx = p.x - f32(x0);
    let fy = p.y - f32(y0);

    let c00 = load_clamped_linear(vec2<i32>(x0, y0), dims);
    let c10 = load_clamped_linear(vec2<i32>(x0 + 1, y0), dims);
    let c01 = load_clamped_linear(vec2<i32>(x0, y0 + 1), dims);
    let c11 = load_clamped_linear(vec2<i32>(x0 + 1, y0 + 1), dims);

    let top = mix(c00, c10, fx);
    let bot = mix(c01, c11, fx);
    return mix(top, bot, fy);
}

fn extract_bright_soft_knee(rgb: vec3<f32>, threshold: f32, knee: f32) -> vec3<f32> {
    let br = max(rec709_luma(rgb), 0.0);
    if (br <= 1e-6) {
        return vec3<f32>(0.0, 0.0, 0.0);
    }
    var contrib = max(br - threshold, 0.0);
    if (knee > 1e-6) {
        let soft = clamp(br - threshold + knee, 0.0, 2.0 * knee);
        let soft_term = (soft * soft) / (4.0 * knee);
        contrib = max(max(soft_term, br - threshold), 0.0);
    }
    return rgb * (contrib / br);
}

fn eval_bloom_at(coord: vec2<i32>, dims: vec2<i32>) -> vec3<f32> {
    let threshold = params.bloom_shape.x;
    let knee = params.bloom_shape.y;
    let radius = clamp(i32(round(params.bloom_shape.z)), 0, 16);
    let anamorphic = max(params.bloom_shape.w, 1.0);
    if (radius == 0) {
        return extract_bright_soft_knee(load_clamped_linear(coord, dims), threshold, knee);
    }

    let sigma = max(f32(radius) / 2.5, 0.5);
    let inv_two_sigma2 = 1.0 / (2.0 * sigma * sigma);
    var acc = vec3<f32>(0.0, 0.0, 0.0);
    var wsum = 0.0;

    for (var ky = -radius; ky <= radius; ky = ky + 1) {
        let wy = exp(-f32(ky * ky) * inv_two_sigma2);
        for (var kx = -radius; kx <= radius; kx = kx + 1) {
            let wx = exp(-f32(kx * kx) * inv_two_sigma2);
            let w = wx * wy;
            let off_x = i32(round(f32(kx) * anamorphic));
            let s = load_clamped_linear(coord + vec2<i32>(off_x, ky), dims);
            acc = acc + extract_bright_soft_knee(s, threshold, knee) * w;
            wsum = wsum + w;
        }
    }
    if (wsum > 0.0) {
        return acc / wsum;
    }
    return vec3<f32>(0.0, 0.0, 0.0);
}

@compute @workgroup_size(16, 16, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let udims = textureDimensions(src_tex);
    if (gid.x >= udims.x || gid.y >= udims.y) {
        return;
    }
    let dims = vec2<i32>(i32(udims.x), i32(udims.y));
    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let src_px = textureLoad(src_tex, coord, 0);

    if (params.shutter_params.w > 0.5) {
        textureStore(dst_tex, coord, src_px);
        return;
    }

    let length_px = params.shutter_params.x;
    let angle = params.shutter_params.y;
    let samples = clamp(i32(round(params.shutter_params.z)), 1, 64);

    var color_lin = srgb_to_linear(src_px.rgb);
    if (samples > 1 && length_px > 1e-6) {
        let dir = vec2<f32>(cos(angle), sin(angle)) * length_px;
        let denom = f32(samples - 1);
        var acc = vec3<f32>(0.0, 0.0, 0.0);
        for (var i = 0; i < samples; i = i + 1) {
            let t = f32(i) / denom - 0.5;
            acc = acc + sample_bilinear_clamped_linear(vec2<f32>(f32(coord.x), f32(coord.y)) + dir * t, dims);
        }
        color_lin = acc / f32(samples);
    }

    let bloom_intensity = params.bloom_tint_intensity.w;
    if (bloom_intensity > 0.0) {
        let glow = eval_bloom_at(coord, dims);
        color_lin = color_lin + glow * params.bloom_tint_intensity.rgb * bloom_intensity;
    }

    textureStore(dst_tex, coord, vec4<f32>(linear_to_srgb(color_lin), src_px.a));
}
