// SPDX-License-Identifier: Apache-2.0
// CapStudio M38.2 — Audio-Reactive Uniform Graph WGSL Compute Pass

struct ReactiveUniforms {
    pulse_scale: f32,
    glow_intensity: f32,
    chroma_shift: f32,
    hue_rotate_rad: f32,
    bypass_flag: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var dst_tex: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(2) var<uniform> u: ReactiveUniforms;

fn rotate_hue(rgb: vec3<f32>, angle: f32) -> vec3<f32> {
    let k = vec3<f32>(0.57735027, 0.57735027, 0.57735027);
    let cos_a = cos(angle);
    let sin_a = sin(angle);
    return clamp(
        rgb * cos_a + cross(k, rgb) * sin_a + k * dot(k, rgb) * (1.0 - cos_a),
        vec3<f32>(0.0),
        vec3<f32>(1.0),
    );
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(src_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let base = textureLoad(src_tex, coord, 0);

    if (u.bypass_flag > 0.5) {
        textureStore(dst_tex, coord, base);
        return;
    }

    let shift_px = i32(round(u.chroma_shift * f32(dims.x)));
    let rx = clamp(coord.x + shift_px, 0, i32(dims.x) - 1);
    let bx = clamp(coord.x - shift_px, 0, i32(dims.x) - 1);
    let r_sample = textureLoad(src_tex, vec2<i32>(rx, coord.y), 0).r;
    let b_sample = textureLoad(src_tex, vec2<i32>(bx, coord.y), 0).b;

    var rgb = vec3<f32>(r_sample, base.g, b_sample);
    rgb = rotate_hue(rgb, u.hue_rotate_rad);
    let glow = rgb * (1.0 + u.glow_intensity * 0.5);
    let out_rgb = clamp(glow, vec3<f32>(0.0), vec3<f32>(1.0));
    textureStore(dst_tex, coord, vec4<f32>(out_rgb, base.a));
}
