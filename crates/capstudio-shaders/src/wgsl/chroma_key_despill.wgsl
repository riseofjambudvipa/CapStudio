// SPDX-License-Identifier: Apache-2.0
// CapStudio Single-Pass Chroma Key + Despill + Light-Wrap Compute Shader

struct ChromaKeyUniforms {
    key_rgb: vec3<f32>,
    similarity: f32,
    smoothness: f32,
    despill_strength: f32,
    light_wrap_strength: f32,
    edge_softness: f32,
};

@group(0) @binding(0) var<uniform> params: ChromaKeyUniforms;
@group(0) @binding(1) var fg_tex: texture_2d<f32>;
@group(0) @binding(2) var bg_tex: texture_2d<f32>;
@group(0) @binding(3) var out_tex: texture_storage_2d<rgba8unorm, write>;

fn rgb_to_cbcr(rgb: vec3<f32>) -> vec2<f32> {
    let cb = -0.168736 * rgb.r - 0.331264 * rgb.g + 0.5 * rgb.b;
    let cr = 0.5 * rgb.r - 0.418688 * rgb.g - 0.081312 * rgb.b;
    return vec2<f32>(cb, cr);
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

    // 1. Chroma distance matte
    let fg_cbcr = rgb_to_cbcr(fg.rgb);
    let key_cbcr = rgb_to_cbcr(params.key_rgb);
    let dist = distance(fg_cbcr, key_cbcr);
    let raw_alpha = smoothstep(params.similarity, params.similarity + max(params.smoothness, 0.001), dist);
    let alpha = clamp(raw_alpha * fg.a, 0.0, 1.0);

    // 2. Despill (suppress dominant green/blue spill against opponent channels)
    let rb_avg = 0.5 * (fg.r + fg.b);
    let spill = max(0.0, fg.g - rb_avg);
    let despilled_g = fg.g - spill * params.despill_strength;
    let despilled = vec3<f32>(fg.r, clamp(despilled_g, 0.0, 1.0), fg.b);

    // 3. Light-wrap edge halo from background luminance
    let edge_weight = (1.0 - alpha) * alpha * 4.0 * params.edge_softness;
    let wrapped_fg = mix(despilled, clamp(despilled + bg.rgb * params.light_wrap_strength, vec3<f32>(0.0), vec3<f32>(1.0)), clamp(edge_weight, 0.0, 1.0));

    let composited = mix(bg.rgb, wrapped_fg, alpha);
    textureStore(out_tex, coord, vec4<f32>(composited, max(alpha, bg.a)));
}
