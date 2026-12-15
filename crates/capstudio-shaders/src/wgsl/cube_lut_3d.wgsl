// SPDX-License-Identifier: Apache-2.0
// CapStudio 3D Adobe `.cube` LUT Color Grading Compute Shader

struct CubeLutUniforms {
    domain_min: vec3<f32>,
    lut_size: f32,
    domain_max: vec3<f32>,
    lut_intensity: f32,
};

@group(0) @binding(0) var<uniform> params: CubeLutUniforms;
@group(0) @binding(1) var src_tex: texture_2d<f32>;
@group(0) @binding(2) var lut_tex: texture_3d<f32>;
@group(0) @binding(3) var lut_sampler: sampler;
@group(0) @binding(4) var out_tex: texture_storage_2d<rgba8unorm, write>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let src = textureLoad(src_tex, coord, 0);

    let intensity = clamp(params.lut_intensity, 0.0, 1.0);
    if (intensity <= 0.0) {
        textureStore(out_tex, coord, src);
        return;
    }

    let span = max(params.domain_max - params.domain_min, vec3<f32>(1e-6));
    let rgb_clamped = clamp((src.rgb - params.domain_min) / span, vec3<f32>(0.0), vec3<f32>(1.0));
    let n = max(params.lut_size, 2.0);
    let lut_uvw = (rgb_clamped * (n - 1.0) + vec3<f32>(0.5)) / n;

    let graded = textureSampleLevel(lut_tex, lut_sampler, lut_uvw, 0.0).rgb;
    let out_rgb = mix(src.rgb, clamp(graded, vec3<f32>(0.0), vec3<f32>(1.0)), intensity);
    textureStore(out_tex, coord, vec4<f32>(out_rgb, src.a));
}
