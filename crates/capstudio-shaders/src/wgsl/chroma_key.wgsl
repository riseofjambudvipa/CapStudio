// SPDX-License-Identifier: Apache-2.0
// CapStudio Broadcast Single-Pass Chroma Key + Luma-Preserving Despill + Light-Wrap Compute Shader

struct ChromaKeyUniforms {
    key_rgb: vec3<f32>,
    similarity: f32,
    smoothness: f32,
    despill_strength: f32,
    light_wrap_strength: f32,
    edge_gamma: f32,
};

@group(0) @binding(0) var<uniform> params: ChromaKeyUniforms;
@group(0) @binding(1) var fg_tex: texture_2d<f32>;
@group(0) @binding(2) var bg_tex: texture_2d<f32>;
@group(0) @binding(3) var out_tex: texture_storage_2d<rgba8unorm, write>;

fn rgb_to_cbcr(rgb: vec3<f32>) -> vec2<f32> {
    let cb = -0.168736 * rgb.x - 0.331264 * rgb.y + 0.5 * rgb.z;
    let cr = 0.5 * rgb.x - 0.418688 * rgb.y - 0.081312 * rgb.z;
    return vec2<f32>(cb, cr);
}

fn bt709_luma(rgb: vec3<f32>) -> f32 {
    return dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn despill_preserve_luma(fg_rgb: vec3<f32>, key_rgb: vec3<f32>, strength: f32) -> vec3<f32> {
    if (strength <= 0.0) {
        return fg_rgb;
    }
    let luma_orig = bt709_luma(fg_rgb);
    var despilled = fg_rgb;

    if (key_rgb.y >= key_rgb.z && key_rgb.y >= key_rgb.x) {
        let rb_avg = 0.5 * (fg_rgb.x + fg_rgb.z);
        let spill = max(0.0, fg_rgb.y - rb_avg);
        despilled.y = fg_rgb.y - spill * strength;
    } else if (key_rgb.z > key_rgb.y && key_rgb.z >= key_rgb.x) {
        let rg_avg = 0.5 * (fg_rgb.x + fg_rgb.y);
        let spill = max(0.0, fg_rgb.z - rg_avg);
        despilled.z = fg_rgb.z - spill * strength;
    } else {
        let gb_avg = 0.5 * (fg_rgb.y + fg_rgb.z);
        let spill = max(0.0, fg_rgb.x - gb_avg);
        despilled.x = fg_rgb.x - spill * strength;
    }

    let luma_new = bt709_luma(despilled);
    let luma_delta = luma_orig - luma_new;
    return clamp(despilled + vec3<f32>(luma_delta), vec3<f32>(0.0), vec3<f32>(1.0));
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let fg = textureLoad(fg_tex, coord, 0);
    let bg = textureLoad(bg_tex, coord, 0);

    // 1. YCbCr chroma-distance matte extraction with gamma-shaped feathering
    let fg_cbcr = rgb_to_cbcr(fg.rgb);
    let key_cbcr = rgb_to_cbcr(params.key_rgb);
    let dist = distance(fg_cbcr, key_cbcr);
    let raw_alpha = smoothstep(
        params.similarity,
        params.similarity + max(params.smoothness, 0.001),
        dist
    );
    var shaped_alpha = 0.0;
    if (raw_alpha >= 1.0) {
        shaped_alpha = 1.0;
    } else if (raw_alpha > 0.0) {
        shaped_alpha = pow(raw_alpha, params.edge_gamma);
    }
    let alpha = clamp(shaped_alpha * fg.a, 0.0, 1.0);

    // 2. Green/Blue/Custom spill suppression preserving BT.709 foreground luma
    let despilled = despill_preserve_luma(fg.rgb, params.key_rgb, params.despill_strength);

    // 3. Background light-wrap blending along semi-transparent edges
    let edge_band = 4.0 * alpha * (1.0 - alpha);
    let wrap_factor = clamp(edge_band * params.light_wrap_strength * 0.5, 0.0, 1.0);
    let wrapped_fg = mix(despilled, bg.rgb, wrap_factor);

    // 4. Composite over background
    let composited = clamp(mix(bg.rgb, wrapped_fg, alpha), vec3<f32>(0.0), vec3<f32>(1.0));
    let out_alpha = clamp(max(alpha, bg.a), 0.0, 1.0);
    textureStore(out_tex, coord, vec4<f32>(composited, out_alpha));
}
