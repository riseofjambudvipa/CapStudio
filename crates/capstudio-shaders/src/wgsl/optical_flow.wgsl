// SPDX-License-Identifier: Apache-2.0
// CapStudio Clean-Room Horn-Schunck Optical Flow Bidirectional Backward Warp Compute Shader
// Performs (1 - t) * A(p - t * v) + t * B(p + (1 - t) * v) with photometric occlusion
// detection and scene-cut fallback to linear FrameBlend.

struct OpticalFlowUniforms {
    alpha: f32,
    blend_t: f32,
    occlusion_threshold: f32,
    max_flow_px: f32,
    mode: u32,
    scene_cut_fallback: u32,
    _pad0: u32,
    _pad1: u32,
};

@group(0) @binding(0) var<uniform> params: OpticalFlowUniforms;
@group(0) @binding(1) var frame_a: texture_2d<f32>;
@group(0) @binding(2) var frame_b: texture_2d<f32>;
@group(0) @binding(3) var flow_tex: texture_2d<f32>;
@group(0) @binding(4) var out_tex: texture_storage_2d<rgba8unorm, write>;

fn luma_bt709(rgb: vec3<f32>) -> f32 {
    return dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn srgb_to_linear_channel(c: f32) -> f32 {
    let x = clamp(c, 0.0, 1.0);
    if (x <= 0.04045) {
        return x / 12.92;
    }
    return pow((x + 0.055) / 1.055, 2.4);
}

fn linear_to_srgb_channel(c: f32) -> f32 {
    let x = clamp(c, 0.0, 1.0);
    if (x <= 0.0031308) {
        return x * 12.92;
    }
    return 1.055 * pow(x, 1.0 / 2.4) - 0.055;
}

fn srgb_to_linear_rgba(c: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(
        srgb_to_linear_channel(c.r),
        srgb_to_linear_channel(c.g),
        srgb_to_linear_channel(c.b),
        clamp(c.a, 0.0, 1.0),
    );
}

fn linear_to_srgb_rgba(c: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(
        linear_to_srgb_channel(c.r),
        linear_to_srgb_channel(c.g),
        linear_to_srgb_channel(c.b),
        clamp(c.a, 0.0, 1.0),
    );
}


fn clamp_coord(p: vec2<i32>, dims: vec2<u32>) -> vec2<i32> {
    let max_x = i32(dims.x) - 1;
    let max_y = i32(dims.y) - 1;
    return vec2<i32>(clamp(p.x, 0, max_x), clamp(p.y, 0, max_y));
}

fn sample_bilinear_a(pos: vec2<f32>, dims: vec2<u32>) -> vec4<f32> {
    let p_clamped = vec2<f32>(
        clamp(pos.x, 0.0, f32(dims.x) - 1.0),
        clamp(pos.y, 0.0, f32(dims.y) - 1.0),
    );
    let p0 = vec2<i32>(i32(floor(p_clamped.x)), i32(floor(p_clamped.y)));
    let frac = p_clamped - floor(p_clamped);
    let c00 = srgb_to_linear_rgba(textureLoad(frame_a, clamp_coord(p0, dims), 0));
    let c10 = srgb_to_linear_rgba(textureLoad(frame_a, clamp_coord(p0 + vec2<i32>(1, 0), dims), 0));
    let c01 = srgb_to_linear_rgba(textureLoad(frame_a, clamp_coord(p0 + vec2<i32>(0, 1), dims), 0));
    let c11 = srgb_to_linear_rgba(textureLoad(frame_a, clamp_coord(p0 + vec2<i32>(1, 1), dims), 0));
    let top = mix(c00, c10, frac.x);
    let bot = mix(c01, c11, frac.x);
    return mix(top, bot, frac.y);
}

fn sample_bilinear_b(pos: vec2<f32>, dims: vec2<u32>) -> vec4<f32> {
    let p_clamped = vec2<f32>(
        clamp(pos.x, 0.0, f32(dims.x) - 1.0),
        clamp(pos.y, 0.0, f32(dims.y) - 1.0),
    );
    let p0 = vec2<i32>(i32(floor(p_clamped.x)), i32(floor(p_clamped.y)));
    let frac = p_clamped - floor(p_clamped);
    let c00 = srgb_to_linear_rgba(textureLoad(frame_b, clamp_coord(p0, dims), 0));
    let c10 = srgb_to_linear_rgba(textureLoad(frame_b, clamp_coord(p0 + vec2<i32>(1, 0), dims), 0));
    let c01 = srgb_to_linear_rgba(textureLoad(frame_b, clamp_coord(p0 + vec2<i32>(0, 1), dims), 0));
    let c11 = srgb_to_linear_rgba(textureLoad(frame_b, clamp_coord(p0 + vec2<i32>(1, 1), dims), 0));
    let top = mix(c00, c10, frac.x);
    let bot = mix(c01, c11, frac.x);
    return mix(top, bot, frac.y);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let t = clamp(params.blend_t, 0.0, 1.0);
    let a_lin = srgb_to_linear_rgba(textureLoad(frame_a, coord, 0));
    let b_lin = srgb_to_linear_rgba(textureLoad(frame_b, coord, 0));
    let blend_rgba = mix(a_lin, b_lin, t);

    if (params.mode == 1u || params.scene_cut_fallback != 0u) {
        textureStore(out_tex, coord, linear_to_srgb_rgba(clamp(blend_rgba, vec4<f32>(0.0), vec4<f32>(1.0))));
        return;
    }

    let raw_flow = textureLoad(flow_tex, coord, 0).xy;
    let max_f = max(params.max_flow_px, 1.0);
    let flow = clamp(raw_flow, vec2<f32>(-max_f, -max_f), vec2<f32>(max_f, max_f));

    let p = vec2<f32>(f32(gid.x), f32(gid.y));
    let pos_a = p - flow * t;
    let pos_b = p + flow * (1.0 - t);

    let a_warp = sample_bilinear_a(pos_a, dims);
    let b_warp = sample_bilinear_b(pos_b, dims);
    let photo_diff = abs(luma_bt709(a_warp.rgb) - luma_bt709(b_warp.rgb));

    var out_rgba = mix(a_warp, b_warp, t);
    if (photo_diff > params.occlusion_threshold) {
        out_rgba = blend_rgba;
    }

    textureStore(out_tex, coord, linear_to_srgb_rgba(clamp(out_rgba, vec4<f32>(0.0), vec4<f32>(1.0))));
}
