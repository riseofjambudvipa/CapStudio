// SPDX-License-Identifier: Apache-2.0
// CapStudio Linear-Light Whip Pan GPU Transition Compute Shader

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

const PI: f32 = 3.14159265359;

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

fn sample_linear_bilinear(tex: texture_2d<f32>, uv: vec2<f32>, dims: vec2<u32>) -> vec4<f32> {
    let clamped = clamp(uv, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    let fx = clamped.x * f32(dims.x) - 0.5;
    let fy = clamped.y * f32(dims.y) - 0.5;
    let max_x = i32(dims.x) - 1;
    let max_y = i32(dims.y) - 1;

    let x0 = clamp(i32(floor(fx)), 0, max_x);
    let y0 = clamp(i32(floor(fy)), 0, max_y);
    let x1 = clamp(x0 + 1, 0, max_x);
    let y1 = clamp(y0 + 1, 0, max_y);

    let tx = clamp(fx - floor(fx), 0.0, 1.0);
    let ty = clamp(fy - floor(fy), 0.0, 1.0);

    let c00 = textureLoad(tex, vec2<i32>(x0, y0), 0);
    let c10 = textureLoad(tex, vec2<i32>(x1, y0), 0);
    let c01 = textureLoad(tex, vec2<i32>(x0, y1), 0);
    let c11 = textureLoad(tex, vec2<i32>(x1, y1), 0);

    let l00 = vec4<f32>(srgb_to_linear(c00.rgb), c00.a);
    let l10 = vec4<f32>(srgb_to_linear(c10.rgb), c10.a);
    let l01 = vec4<f32>(srgb_to_linear(c01.rgb), c01.a);
    let l11 = vec4<f32>(srgb_to_linear(c11.rgb), c11.a);

    let top = mix(l00, l10, tx);
    let bot = mix(l01, l11, tx);
    return mix(top, bot, ty);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    if (params.progress <= 0.0) {
        textureStore(out_tex, coord, textureLoad(tex_a, coord, 0));
        return;
    }
    if (params.progress >= 1.0) {
        textureStore(out_tex, coord, textureLoad(tex_b, coord, 0));
        return;
    }

    let uv = (vec2<f32>(f32(gid.x), f32(gid.y)) + vec2<f32>(0.5, 0.5))
        / vec2<f32>(f32(dims.x), f32(dims.y));
    let dir = safe_direction(params.dir_x, params.dir_y);
    let t = clamp(params.progress, 0.0, 1.0);
    let env = sin(t * PI);
    let blur_span = clamp(params.intensity, 0.0, 2.0) * 0.08 * env;

    var acc_a = vec4<f32>(0.0);
    var acc_b = vec4<f32>(0.0);
    for (var i: i32 = 0; i < 9; i = i + 1) {
        let tap = (f32(i) / 8.0) - 0.5;
        let offset = dir * (tap * blur_span);
        let uv_a = uv + dir * t + offset;
        let uv_b = uv - dir * (1.0 - t) + offset;
        acc_a = acc_a + sample_linear_bilinear(tex_a, uv_a, dims);
        acc_b = acc_b + sample_linear_bilinear(tex_b, uv_b, dims);
    }

    let avg_a = acc_a / 9.0;
    let avg_b = acc_b / 9.0;
    let blend = smoothstep(0.0, 1.0, t);
    let mixed = mix(avg_a, avg_b, blend);
    textureStore(out_tex, coord, vec4<f32>(linear_to_srgb(mixed.rgb), mixed.a));
}
