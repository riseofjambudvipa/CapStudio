// SPDX-License-Identifier: Apache-2.0
// CapStudio 2.5D Parallax Camera Plane Reprojection + CoC Blur + Alpha-Over

struct ParallaxCameraUniforms {
    offset_x: f32,
    offset_y: f32,
    dolly_z: f32,
    focal_length_mm: f32,
    focus_distance: f32,
    aperture_strength: f32,
    layer_z_depth: f32,
    layer_opacity: f32,
};

@group(0) @binding(0) var<uniform> cam: ParallaxCameraUniforms;
@group(0) @binding(1) var layer_tex: texture_2d<f32>;
@group(0) @binding(2) var layer_sampler: sampler;
@group(0) @binding(3) var dst_in_tex: texture_2d<f32>;
@group(0) @binding(4) var dst_out_tex: texture_storage_2d<rgba8unorm, write>;

fn compute_coc_radius_px(z_rel: f32) -> f32 {
    let f = max(cam.focal_length_mm, 1.0) / 50.0;
    let delta = abs(z_rel - max(cam.focus_distance - cam.dolly_z, 0.05));
    let raw = (delta / max(z_rel, 0.05)) * cam.aperture_strength * f;
    return clamp(raw, 0.0, 12.0);
}

fn alpha_over(src: vec4<f32>, dst: vec4<f32>) -> vec4<f32> {
    let out_a = src.a + dst.a * (1.0 - src.a);
    if (out_a <= 1e-6) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }
    let out_rgb = (src.rgb * src.a + dst.rgb * dst.a * (1.0 - src.a)) / out_a;
    return vec4<f32>(out_rgb, out_a);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(dst_out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let dst = textureLoad(dst_in_tex, coord, 0);
    let z_rel = cam.layer_z_depth - cam.dolly_z;
    if (z_rel <= 0.05) {
        textureStore(dst_out_tex, coord, dst);
        return;
    }

    let fdims = vec2<f32>(f32(dims.x), f32(dims.y));
    let uv = (vec2<f32>(f32(gid.x) + 0.5, f32(gid.y) + 0.5)) / fdims;
    let proj_scale = max(cam.focal_length_mm, 1.0) / 50.0;
    let shift = vec2<f32>(cam.offset_x, cam.offset_y) * (proj_scale / z_rel);
    let src_uv = uv - shift;

    if (src_uv.x < 0.0 || src_uv.x > 1.0 || src_uv.y < 0.0 || src_uv.y > 1.0) {
        textureStore(dst_out_tex, coord, dst);
        return;
    }

    let coc = compute_coc_radius_px(z_rel);
    let texel = vec2<f32>(1.0 / fdims.x, 1.0 / fdims.y);
    var sampled = textureSampleLevel(layer_tex, layer_sampler, src_uv, 0.0);
    if (coc >= 0.5) {
        let off = texel * coc;
        let s1 = textureSampleLevel(layer_tex, layer_sampler, src_uv + vec2<f32>(off.x, 0.0), 0.0);
        let s2 = textureSampleLevel(layer_tex, layer_sampler, src_uv - vec2<f32>(off.x, 0.0), 0.0);
        let s3 = textureSampleLevel(layer_tex, layer_sampler, src_uv + vec2<f32>(0.0, off.y), 0.0);
        let s4 = textureSampleLevel(layer_tex, layer_sampler, src_uv - vec2<f32>(0.0, off.y), 0.0);
        sampled = (sampled * 2.0 + s1 + s2 + s3 + s4) / 6.0;
    }

    let src = vec4<f32>(sampled.rgb, sampled.a * clamp(cam.layer_opacity, 0.0, 1.0));
    textureStore(dst_out_tex, coord, alpha_over(src, dst));
}
