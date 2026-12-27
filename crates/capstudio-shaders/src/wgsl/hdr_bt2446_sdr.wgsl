// SPDX-License-Identifier: Apache-2.0
// CapStudio M38.4 — ITU-R BT.2446-1 / BT.2408-9 (203 -> 100 cd/m^2) HDR-to-SDR WGSL

struct HdrBt2446Uniforms {
    hdr_peak_nits: f32,
    hdr_ref_white_nits: f32,
    sdr_peak_nits: f32,
    saturation_preserve: f32,
    bypass_flag: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var dst_tex: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(2) var<uniform> u: HdrBt2446Uniforms;

fn pq_eotf(v: f32) -> f32 {
    let m1 = 0.1593017578125;
    let m2 = 78.84375;
    let c1 = 0.8359375;
    let c2 = 18.8515625;
    let c3 = 18.6875;
    let p = pow(max(v, 0.0), 1.0 / m2);
    let num = max(p - c1, 0.0);
    let den = max(c2 - c3 * p, 1e-6);
    return pow(num / den, 1.0 / m1) * 10000.0;
}

fn bt709_oetf(l: f32) -> f32 {
    let x = clamp(l, 0.0, 1.0);
    if (x < 0.018) {
        return 4.5 * x;
    }
    return 1.099 * pow(x, 0.45) - 0.099;
}

fn bt2020_to_bt709(c: vec3<f32>) -> vec3<f32> {
    let r =  1.6604910 * c.r - 0.5876411 * c.g - 0.0728499 * c.b;
    let g = -0.1245505 * c.r + 1.1328999 * c.g - 0.0083494 * c.b;
    let b = -0.0181508 * c.r - 0.1005789 * c.g + 1.1187297 * c.b;
    return max(vec3<f32>(r, g, b), vec3<f32>(0.0));
}

fn bt2446_compress_y(y_nits: f32) -> f32 {
    let y_norm = clamp(y_nits / max(u.hdr_peak_nits, 100.0), 0.0, 1.0);
    let p_hdr = 1.0 + 32.0 * pow(u.hdr_peak_nits / 10000.0, 1.0 / 2.4);
    let p_sdr = 1.0 + 32.0 * pow(u.sdr_peak_nits / 10000.0, 1.0 / 2.4);
    let y_p = log(1.0 + (p_hdr - 1.0) * y_norm) / log(p_hdr);
    var y_c: f32;
    if (y_p <= 0.7399) {
        y_c = 1.0770 * y_p;
    } else if (y_p < 0.9909) {
        y_c = -1.1510 * y_p * y_p + 2.7811 * y_p - 0.6302;
    } else {
        y_c = 0.5 * y_p + 0.5;
    }
    let y_sdr = (pow(p_sdr, y_c) - 1.0) / (p_sdr - 1.0);
    return clamp(y_sdr, 0.0, 1.0);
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

    let lin_nits = vec3<f32>(pq_eotf(base.r), pq_eotf(base.g), pq_eotf(base.b));
    let y_hdr = dot(lin_nits, vec3<f32>(0.2627, 0.6780, 0.0593));
    let y_sdr = bt2446_compress_y(y_hdr);
    let scale = y_sdr / max(y_hdr / max(u.hdr_ref_white_nits, 1.0), 1e-5);
    let mapped_2020 = (lin_nits / max(u.hdr_ref_white_nits, 1.0)) * mix(1.0, scale, u.saturation_preserve);
    let mapped_709 = bt2020_to_bt709(mapped_2020);
    let out_rgb = vec3<f32>(
        bt709_oetf(mapped_709.r),
        bt709_oetf(mapped_709.g),
        bt709_oetf(mapped_709.b),
    );
    textureStore(dst_tex, coord, vec4<f32>(out_rgb, base.a));
}
