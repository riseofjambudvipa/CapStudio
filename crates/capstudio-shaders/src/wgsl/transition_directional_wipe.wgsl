// SPDX-License-Identifier: Apache-2.0
// CapStudio Linear-Light Directional Wipe GPU Transition Compute Shader

struct TransitionUniforms {
    progress: f32,
    dir_x: f32,
    dir_y: f32,
    intensity: f32,
    feather: f32,
    aspect: f32,
};

@group(0) @binding(0) var<uniform> params: TransitionUniforms;
@group(0) @binding(1) var tex_a: texture_2d<f32>;
@group(0) @binding(2) var tex_b: texture_2d<f32>;
@group(0) @binding(3) var out_tex: texture_storage_2d<rgba8unorm, write>;

fn srgb_to_linear_channel(c: f32) -> f32 {
    if (c <= 0.04045) {
        return c / 12.92;
    }
    return pow((c + 0.055) / 1.055, 2.4);
}

fn linear_to_srgb_channel(c: f32) -> f32 {
    let x = clamp(c, 0.0, 1.0);
    if (x <= 0.0031308) {
        return x * 12.92;
    }
    return 1.055 * pow(x, 1.0 / 2.4) - 0.055;
}

fn srgb_to_linear(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        srgb_to_linear_channel(rgb.r),
        srgb_to_linear_channel(rgb.g),
        srgb_to_linear_channel(rgb.b),
    );
}

fn linear_to_srgb(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        linear_to_srgb_channel(rgb.r),
        linear_to_srgb_channel(rgb.g),
        linear_to_srgb_channel(rgb.b),
    );
}

fn safe_direction(dx: f32, dy: f32) -> vec2<f32> {
    let raw = vec2<f32>(dx, dy);
    let len = length(raw);
    if (len <= 1e-6) {
        return vec2<f32>(1.0, 0.0);
    }
    return raw / len;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let a = textureLoad(tex_a, coord, 0);
    let b = textureLoad(tex_b, coord, 0);

    if (params.progress <= 0.0) {
        textureStore(out_tex, coord, a);
        return;
    }
    if (params.progress >= 1.0) {
        textureStore(out_tex, coord, b);
        return;
    }

    let uv = (vec2<f32>(f32(gid.x), f32(gid.y)) + vec2<f32>(0.5, 0.5))
        / vec2<f32>(f32(dims.x), f32(dims.y));
    let dir = safe_direction(params.dir_x, params.dir_y);
    let centered = uv - vec2<f32>(0.5, 0.5);
    let max_proj = max(0.5 * (abs(dir.x) + abs(dir.y)), 1e-5);
    let proj = (dot(centered, dir) / max_proj) * 0.5 + 0.5;

    let f = max(params.feather, 1e-4);
    let edge = params.progress * (1.0 + f) - 0.5 * f;
    let mask = 1.0 - smoothstep(edge - 0.5 * f, edge + 0.5 * f, proj);

    let lin_rgb = mix(srgb_to_linear(a.rgb), srgb_to_linear(b.rgb), mask);
    let out_alpha = mix(a.a, b.a, mask);
    textureStore(out_tex, coord, vec4<f32>(linear_to_srgb(lin_rgb), out_alpha));
}
