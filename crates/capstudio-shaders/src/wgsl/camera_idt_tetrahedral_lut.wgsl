// SPDX-License-Identifier: Apache-2.0
// CapStudio Camera Log-to-Linear IDT + Exposure EV + 6-Simplex Tetrahedral 3D LUT

struct CameraIdtLutUniforms {
    domain_min: vec3<f32>,
    lut_size: f32,
    domain_max: vec3<f32>,
    exposure_ev: f32,
    log_profile: u32,
    has_lut: u32,
    intensity: f32,
    _pad: f32,
};

@group(0) @binding(0) var<uniform> params: CameraIdtLutUniforms;
@group(0) @binding(1) var src_tex: texture_2d<f32>;
@group(0) @binding(2) var lut_tex: texture_3d<f32>;
@group(0) @binding(3) var out_tex: texture_storage_2d<rgba8unorm, write>;

fn decode_slog3_ch(x: f32) -> f32 {
    let bp = 171.2102946929 / 1023.0;
    if (x >= bp) {
        return pow(10.0, (x * 1023.0 - 420.0) / 261.5) * 0.19 - 0.01;
    }
    return (x * 1023.0 - 95.0) * 0.01125 / (171.2102946929 - 95.0);
}

fn decode_logc4_ch(x: f32) -> f32 {
    let a = 2231.8263090676883;
    let b = 928.0 / 1023.0;
    let c = 95.0 / 1023.0;
    if (x >= 0.0) {
        return (pow(2.0, 14.0 * ((x - c) / b) + 6.0) - 64.0) / a;
    }
    let s = (7.0 * log(2.0) * pow(2.0, 7.0 - 14.0 * c / b)) / (a * b);
    let t = (pow(2.0, 14.0 * (-c / b) + 6.0) - 64.0) / a;
    return x * s + t;
}

fn decode_vlog_ch(x: f32) -> f32 {
    if (x >= 0.181) {
        return pow(10.0, (x - 0.598206) / 0.241514) - 0.00873;
    }
    return (x - 0.125) / 5.6;
}

fn decode_profile(rgb: vec3<f32>, profile: u32) -> vec3<f32> {
    if (profile == 1u) {
        return vec3<f32>(decode_slog3_ch(rgb.r), decode_slog3_ch(rgb.g), decode_slog3_ch(rgb.b));
    }
    if (profile == 2u) {
        return vec3<f32>(decode_logc4_ch(rgb.r), decode_logc4_ch(rgb.g), decode_logc4_ch(rgb.b));
    }
    if (profile == 3u) {
        return vec3<f32>(decode_vlog_ch(rgb.r), decode_vlog_ch(rgb.g), decode_vlog_ch(rgb.b));
    }
    return rgb;
}

fn sample_tetrahedral_3d(rgb: vec3<f32>, lut_size: f32) -> vec3<f32> {
    let span = max(params.domain_max - params.domain_min, vec3<f32>(1e-6));
    let norm = clamp((rgb - params.domain_min) / span, vec3<f32>(0.0), vec3<f32>(1.0));
    let n = i32(max(lut_size, 2.0));
    let max_idx = f32(n - 1);
    let u = norm * max_idx;

    let r0 = min(i32(floor(u.r)), n - 1);
    let g0 = min(i32(floor(u.g)), n - 1);
    let b0 = min(i32(floor(u.b)), n - 1);
    let r1 = min(r0 + 1, n - 1);
    let g1 = min(g0 + 1, n - 1);
    let b1 = min(b0 + 1, n - 1);

    let fr = u.r - f32(r0);
    let fg = u.g - f32(g0);
    let fb = u.b - f32(b0);

    let c000 = textureLoad(lut_tex, vec3<i32>(r0, g0, b0), 0).rgb;
    let c111 = textureLoad(lut_tex, vec3<i32>(r1, g1, b1), 0).rgb;

    if (fr > fg) {
        let c100 = textureLoad(lut_tex, vec3<i32>(r1, g0, b0), 0).rgb;
        if (fg > fb) {
            let c110 = textureLoad(lut_tex, vec3<i32>(r1, g1, b0), 0).rgb;
            return c000 + fr * (c100 - c000) + fg * (c110 - c100) + fb * (c111 - c110);
        }
        if (fr > fb) {
            let c101 = textureLoad(lut_tex, vec3<i32>(r1, g0, b1), 0).rgb;
            return c000 + fr * (c100 - c000) + fb * (c101 - c100) + fg * (c111 - c101);
        }
        let c001 = textureLoad(lut_tex, vec3<i32>(r0, g0, b1), 0).rgb;
        let c101 = textureLoad(lut_tex, vec3<i32>(r1, g0, b1), 0).rgb;
        return c000 + fb * (c001 - c000) + fr * (c101 - c001) + fg * (c111 - c101);
    }

    let c010 = textureLoad(lut_tex, vec3<i32>(r0, g1, b0), 0).rgb;
    if (fr > fb) {
        let c110 = textureLoad(lut_tex, vec3<i32>(r1, g1, b0), 0).rgb;
        return c000 + fg * (c010 - c000) + fr * (c110 - c010) + fb * (c111 - c110);
    }
    if (fg > fb) {
        let c011 = textureLoad(lut_tex, vec3<i32>(r0, g1, b1), 0).rgb;
        return c000 + fg * (c010 - c000) + fb * (c011 - c010) + fr * (c111 - c011);
    }
    let c001 = textureLoad(lut_tex, vec3<i32>(r0, g0, b1), 0).rgb;
    let c011 = textureLoad(lut_tex, vec3<i32>(r0, g1, b1), 0).rgb;
    return c000 + fb * (c001 - c000) + fg * (c011 - c001) + fr * (c111 - c011);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let src = textureLoad(src_tex, coord, 0);
    let intensity = clamp(params.intensity, 0.0, 1.0);
    if (intensity <= 0.0) {
        textureStore(out_tex, coord, src);
        return;
    }

    let lin = decode_profile(src.rgb, params.log_profile) * pow(2.0, params.exposure_ev);
    var graded = lin;
    if (params.has_lut != 0u) {
        graded = sample_tetrahedral_3d(lin, params.lut_size);
    }

    let out_rgb = mix(src.rgb, clamp(graded, vec3<f32>(0.0), vec3<f32>(1.0)), intensity);
    textureStore(out_tex, coord, vec4<f32>(out_rgb, src.a));
}
