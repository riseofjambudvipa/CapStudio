// SPDX-License-Identifier: Apache-2.0
// CapStudio HDR-to-SDR Tone-Mapping Compute Shader (PQ ST 2084 / HLG BT.2100 -> AgX / Reinhard / Hable -> sRGB)

struct HdrToneMapUniforms {
    transfer_mode: u32,
    operator_mode: u32,
    convert_gamut: u32,
    _pad: u32,
    peak_nits: f32,
    target_sdr_nits: f32,
    exposure_ev: f32,
    saturation: f32,
};

@group(0) @binding(0) var hdr_tex: texture_2d<f32>;
@group(0) @binding(1) var out_tex: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(2) var<uniform> params: HdrToneMapUniforms;

fn pq_eotf_scalar(e: f32) -> f32 {
    let m1: f32 = 0.1593017578125;
    let m2: f32 = 78.84375;
    let c1: f32 = 0.8359375;
    let c2: f32 = 18.8515625;
    let c3: f32 = 18.6875;
    let v = clamp(e, 0.0, 1.0);
    if (v <= 0.0) {
        return 0.0;
    }
    let p = pow(v, 1.0 / m2);
    let num = max(p - c1, 0.0);
    let den = max(c2 - c3 * p, 1e-6);
    return pow(num / den, 1.0 / m1) * 10000.0;
}

fn hlg_oetf_inv_scalar(e: f32) -> f32 {
    let a: f32 = 0.17883277;
    let b: f32 = 0.28466892;
    let c: f32 = 0.55991073;
    let v = clamp(e, 0.0, 1.0);
    if (v <= 0.5) {
        return (v * v) / 3.0;
    }
    return (exp((v - c) / a) + b) / 12.0;
}

fn hlg_eotf(rgb: vec3<f32>, peak_nits: f32) -> vec3<f32> {
    let scene = vec3<f32>(
        hlg_oetf_inv_scalar(rgb.x),
        hlg_oetf_inv_scalar(rgb.y),
        hlg_oetf_inv_scalar(rgb.z)
    );
    let ys = dot(scene, vec3<f32>(0.2627, 0.6780, 0.0593));
    if (ys <= 0.0) {
        return vec3<f32>(0.0);
    }
    let gamma = clamp(1.2 + 0.42 * (log(max(peak_nits, 1.0) / 1000.0) / log(10.0)), 1.0, 2.0);
    let scale = peak_nits * pow(max(ys, 1e-6), gamma - 1.0);
    return scene * scale;
}

fn bt2020_to_bt709(rgb: vec3<f32>) -> vec3<f32> {
    let r =  1.6604910 * rgb.x - 0.5876411 * rgb.y - 0.0728499 * rgb.z;
    let g = -0.1245505 * rgb.x + 1.1328999 * rgb.y - 0.0083494 * rgb.z;
    let b = -0.0181508 * rgb.x - 0.1005789 * rgb.y + 1.1187297 * rgb.z;
    return max(vec3<f32>(r, g, b), vec3<f32>(0.0));
}

fn agx_default_contrast(x: vec3<f32>) -> vec3<f32> {
    let x2 = x * x;
    let x4 = x2 * x2;
    return 15.5 * x4 * x2
        - 40.14 * x4 * x
        + 31.96 * x4
        - 6.868 * x2 * x
        + 0.4298 * x2
        + 0.1191 * x
        - 0.00232;
}

fn tonemap_agx(rgb: vec3<f32>) -> vec3<f32> {
    let min_ev: f32 = -12.47393;
    let max_ev: f32 = 4.026069;
    let inset = vec3<f32>(
        0.84247906 * rgb.x + 0.07843360 * rgb.y + 0.07922375 * rgb.z,
        0.04232824 * rgb.x + 0.87846864 * rgb.y + 0.07916613 * rgb.z,
        0.04237565 * rgb.x + 0.07843360 * rgb.y + 0.87914297 * rgb.z
    );
    let safe_in = max(inset, vec3<f32>(1e-10));
    let log_v = clamp((log2(safe_in) - min_ev) / (max_ev - min_ev), vec3<f32>(0.0), vec3<f32>(1.0));
    let curved = clamp(agx_default_contrast(log_v), vec3<f32>(0.0), vec3<f32>(1.0));
    let outset = vec3<f32>(
         1.19687900 * curved.x - 0.09802088 * curved.y - 0.09902974 * curved.z,
        -0.05289685 * curved.x + 1.15190313 * curved.y - 0.09896118 * curved.z,
        -0.05297163 * curved.x - 0.09804345 * curved.y + 1.15107367 * curved.z
    );
    let clamped = clamp(outset, vec3<f32>(0.0), vec3<f32>(1.0));
    return pow(clamped, vec3<f32>(2.2));
}

fn tonemap_reinhard_extended(rgb: vec3<f32>, white_rel: f32) -> vec3<f32> {
    let l_in = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    if (l_in <= 1e-7) {
        return vec3<f32>(0.0);
    }
    let w2 = max(white_rel * white_rel, 1.0);
    let l_out = (l_in * (1.0 + l_in / w2)) / (1.0 + l_in);
    return clamp(rgb * (l_out / l_in), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn hable_partial(x: vec3<f32>) -> vec3<f32> {
    let a: f32 = 0.15;
    let b: f32 = 0.50;
    let c: f32 = 0.10;
    let d: f32 = 0.20;
    let e: f32 = 0.02;
    let f: f32 = 0.30;
    return ((x * (a * x + c * b) + d * e) / (x * (a * x + b) + d * f)) - (e / f);
}

fn tonemap_hable(rgb: vec3<f32>, white_rel: f32) -> vec3<f32> {
    let bias: f32 = 2.0;
    let curr = hable_partial(rgb * bias);
    let white_v = hable_partial(vec3<f32>(max(white_rel, 1.0) * bias)).x;
    let inv_w = 1.0 / max(white_v, 1e-6);
    return clamp(curr * inv_w, vec3<f32>(0.0), vec3<f32>(1.0));
}

fn linear_to_srgb_scalar(c: f32) -> f32 {
    let v = clamp(c, 0.0, 1.0);
    if (v <= 0.0031308) {
        return 12.92 * v;
    }
    return 1.055 * pow(v, 1.0 / 2.4) - 0.055;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }
    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let raw = textureLoad(hdr_tex, coord, 0).rgb;

    var lin: vec3<f32>;
    if (params.transfer_mode == 0u) {
        let nits = vec3<f32>(pq_eotf_scalar(raw.x), pq_eotf_scalar(raw.y), pq_eotf_scalar(raw.z));
        lin = nits / params.target_sdr_nits;
    } else if (params.transfer_mode == 1u) {
        let nits = hlg_eotf(raw, params.peak_nits);
        lin = nits / params.target_sdr_nits;
    } else {
        lin = max(raw, vec3<f32>(0.0));
    }

    if (params.convert_gamut != 0u) {
        lin = bt2020_to_bt709(lin);
    }

    lin = max(lin * exp2(params.exposure_ev), vec3<f32>(0.0));
    let white_rel = max(params.peak_nits / params.target_sdr_nits, 1.0);

    var mapped: vec3<f32>;
    if (params.operator_mode == 0u) {
        mapped = tonemap_agx(lin);
    } else if (params.operator_mode == 1u) {
        mapped = tonemap_reinhard_extended(lin, white_rel);
    } else {
        mapped = tonemap_hable(lin, white_rel);
    }

    let luma = dot(mapped, vec3<f32>(0.2126, 0.7152, 0.0722));
    let sat = clamp(mix(vec3<f32>(luma), mapped, params.saturation), vec3<f32>(0.0), vec3<f32>(1.0));
    let srgb = vec3<f32>(
        linear_to_srgb_scalar(sat.x),
        linear_to_srgb_scalar(sat.y),
        linear_to_srgb_scalar(sat.z)
    );
    textureStore(out_tex, coord, vec4<f32>(srgb, 1.0));
}
