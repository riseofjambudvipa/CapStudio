// SPDX-License-Identifier: Apache-2.0
// Real-Time 3D/4D Gaussian Splatting & Virtual Studio Relighting (gsplat Apache-2.0 WGSL)

struct SplatUniforms {
    cam_pos_focal: vec4<f32>,
    light_dir_intensity: vec4<f32>,
    time_opacity_rim_near: vec4<f32>,
    dims_count_flags: vec4<u32>,
};

struct SplatGpu {
    pos_opacity: vec4<f32>,
    vel_time_pad: vec4<f32>,
    scale_pad: vec4<f32>,
    color_pad: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: SplatUniforms;
@group(0) @binding(1) var<storage, read> splats: array<SplatGpu>;
@group(0) @binding(2) var bg_tex: texture_2d<f32>;
@group(0) @binding(3) var out_tex: texture_storage_2d<rgba8unorm, write>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let width = u.dims_count_flags.x;
    let height = u.dims_count_flags.y;
    if (gid.x >= width || gid.y >= height) {
        return;
    }

    let bg = textureLoad(bg_tex, vec2<i32>(i32(gid.x), i32(gid.y)), 0);
    let splat_count = u.dims_count_flags.z;
    let opacity_scale = u.time_opacity_rim_near.y;
    if (splat_count == 0u || opacity_scale <= 0.0) {
        textureStore(out_tex, vec2<i32>(i32(gid.x), i32(gid.y)), bg);
        return;
    }

    let px = f32(gid.x) + 0.5;
    let py = f32(gid.y) + 0.5;
    let cx = f32(width) * 0.5;
    let cy = f32(height) * 0.5;
    let focal = u.cam_pos_focal.w;
    let time_sec = u.time_opacity_rim_near.x;
    let rim_intensity = u.time_opacity_rim_near.z;
    let near_plane = u.time_opacity_rim_near.w;
    let key_dir = normalize(u.light_dir_intensity.xyz);
    let key_intensity = u.light_dir_intensity.w;

    var accum_rgb = bg.rgb;
    var i: u32 = 0u;
    loop {
        if (i >= splat_count) {
            break;
        }
        let s = splats[i];
        let world_pos = s.pos_opacity.xyz + s.vel_time_pad.xyz * time_sec;
        let rel = world_pos - u.cam_pos_focal.xyz;
        if (rel.z > near_plane) {
            let inv_z = focal / rel.z;
            let sx = cx + rel.x * inv_z;
            let sy = cy - rel.y * inv_z;
            let rx = max(1.0, s.scale_pad.x * inv_z);
            let ry = max(1.0, s.scale_pad.y * inv_z);
            let dx = (px - sx) / rx;
            let dy = (py - sy) / ry;
            let d2 = dx * dx + dy * dy;
            if (d2 <= 9.0) {
                let gauss = exp(-0.5 * d2);
                let alpha = clamp(s.pos_opacity.w * opacity_scale * gauss, 0.0, 1.0);
                let n = normalize(vec3<f32>(dx, -dy, sqrt(max(0.05, 1.0 - min(1.0, d2 * 0.11)))));
                let ndotl = max(0.0, dot(n, key_dir));
                let rim = pow(max(0.0, 1.0 - n.z), 2.0) * rim_intensity;
                let lit = s.color_pad.rgb * (0.35 + key_intensity * ndotl + rim);
                accum_rgb = lit * alpha + accum_rgb * (1.0 - alpha);
            }
        }
        i = i + 1u;
    }

    textureStore(out_tex, vec2<i32>(i32(gid.x), i32(gid.y)), vec4<f32>(clamp(accum_rgb, vec3<f32>(0.0), vec3<f32>(1.0)), bg.a));
}
