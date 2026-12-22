// SPDX-License-Identifier: Apache-2.0
// CapStudio ASC CDL v1.2 + ACES Reference Gamut Compression (S-2021-002) Compute Shader

struct AscCdlRgcUniforms {
    slope_sat: vec4<f32>,
    offset_rgc_power: vec4<f32>,
    power_pad: vec4<f32>,
    rgc_threshold: vec4<f32>,
    rgc_limit: vec4<f32>,
    flags: vec4<u32>,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var dst_tex: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(2) var<uniform> params: AscCdlRgcUniforms;

fn safe_pow(base: f32, exponent: f32) -> f32 {
    if (base <= 0.0) {
        return 0.0;
    }
    return pow(base, exponent);
}

fn apply_asc_cdl(rgb: vec3<f32>) -> vec3<f32> {
    let slope = params.slope_sat.xyz;
    let sat = params.slope_sat.w;
    let offset = params.offset_rgc_power.xyz;
    let p = params.power_pad.xyz;

    let sop = vec3<f32>(
        safe_pow(max(rgb.x * slope.x + offset.x, 0.0), p.x),
        safe_pow(max(rgb.y * slope.y + offset.y, 0.0), p.y),
        safe_pow(max(rgb.z * slope.z + offset.z, 0.0), p.z)
    );
    let luma = dot(sop, vec3<f32>(0.2126, 0.7152, 0.0722));
    return vec3<f32>(luma) + sat * (sop - vec3<f32>(luma));
}

fn rgc_scale(lim: f32, thr: f32, p: f32) -> f32 {
    let ratio = (1.0 - thr) / max(lim - thr, 1e-6);
    let denom = pow(max(pow(ratio, -p) - 1.0, 1e-6), 1.0 / p);
    return (lim - thr) / max(denom, 1e-6);
}

fn rgc_compress_scalar(dist: f32, lim: f32, thr: f32, p: f32) -> f32 {
    if (dist < thr) {
        return dist;
    }
    let s = rgc_scale(lim, thr, p);
    let u = (dist - thr) / max(s, 1e-6);
    let denom = pow(1.0 + safe_pow(u, p), 1.0 / p);
    return thr + s * (u / max(denom, 1e-6));
}

fn rgc_uncompress_scalar(dist: f32, lim: f32, thr: f32, p: f32) -> f32 {
    if (dist < thr) {
        return dist;
    }
    let s = rgc_scale(lim, thr, p);
    let y = clamp((dist - thr) / max(s, 1e-6), 0.0, 1.0 - 1e-6);
    let yp = safe_pow(y, p);
    let denom = pow(max(1.0 - yp, 1e-6), 1.0 / p);
    return thr + s * (y / max(denom, 1e-6));
}

fn apply_aces_rgc(rgb: vec3<f32>) -> vec3<f32> {
    if (params.flags.x == 0u) {
        return rgb;
    }
    let a = max(rgb.x, max(rgb.y, rgb.z));
    if (a <= 1e-6) {
        return rgb;
    }
    let abs_a = abs(a);
    let thr = params.rgc_threshold.xyz;
    let lim = params.rgc_limit.xyz;
    let p = params.offset_rgc_power.w;
    let is_inverse = params.flags.y != 0u;

    let d = (vec3<f32>(a) - rgb) / abs_a;
    var cd: vec3<f32>;
    if (is_inverse) {
        cd = vec3<f32>(
            rgc_uncompress_scalar(d.x, lim.x, thr.x, p),
            rgc_uncompress_scalar(d.y, lim.y, thr.y, p),
            rgc_uncompress_scalar(d.z, lim.z, thr.z, p)
        );
    } else {
        cd = vec3<f32>(
            rgc_compress_scalar(d.x, lim.x, thr.x, p),
            rgc_compress_scalar(d.y, lim.y, thr.y, p),
            rgc_compress_scalar(d.z, lim.z, thr.z, p)
        );
    }
    return vec3<f32>(a) - cd * abs_a;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(dst_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }
    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let src = textureLoad(src_tex, coord, 0);
    let graded = apply_asc_cdl(src.rgb);
    let compressed = apply_aces_rgc(graded);
    textureStore(dst_tex, coord, vec4<f32>(clamp(compressed, vec3<f32>(0.0), vec3<f32>(1.0)), src.a));
}
