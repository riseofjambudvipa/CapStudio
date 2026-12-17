// SPDX-License-Identifier: Apache-2.0
// CapStudio 10-bit Linear/HDR Rgba16Float -> Narrow-Range BT.2020 P010 Compute Shader.
// Produces top-aligned 10-bit Y (16-bit LE: val10 << 6) and 4:2:0 interleaved UV planes.

struct HdrP010Params {
    width: u32,
    height: u32,
    // 0 = SdrBt709, 1 = HdrRec2100Pq, 2 = HdrRec2100Hlg
    working_space: u32,
    // 0 = AgX, 1 = AgXPunchy, 2 = Aces2Jmh, 3 = ReinhardExtended, 4 = HableFilmic
    tone_mapper: u32,
    target_peak_nits: f32,
    exposure_ev: f32,
    saturation: f32,
    _pad: f32,
};

@group(0) @binding(0) var<uniform> params: HdrP010Params;
@group(0) @binding(1) var<storage, read> src_rgba16f: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> dst_p010_y: array<u32>;
@group(0) @binding(3) var<storage, read_write> dst_p010_uv: array<u32>;

const PQ_M1: f32 = 0.1593017578125;
const PQ_M2: f32 = 78.84375;
const PQ_C1: f32 = 0.8359375;
const PQ_C2: f32 = 18.8515625;
const PQ_C3: f32 = 18.6875;

const HLG_A: f32 = 0.17883277;
const HLG_B: f32 = 0.28466892;
const HLG_C: f32 = 0.55991073;

fn pq_oetf(linear_norm: f32) -> f32 {
    let l = clamp(linear_norm, 0.0, 1.0);
    let ym = pow(l, PQ_M1);
    let num = PQ_C1 + PQ_C2 * ym;
    let den = 1.0 + PQ_C3 * ym;
    return clamp(pow(num / den, PQ_M2), 0.0, 1.0);
}

fn hlg_oetf(linear_scene: f32) -> f32 {
    let e = clamp(linear_scene, 0.0, 1.0);
    if (e <= 1.0 / 12.0) {
        return sqrt(3.0 * e);
    }
    return clamp(HLG_A * log(12.0 * e - HLG_B) + HLG_C, 0.0, 1.0);
}

fn srgb_oetf(c: f32) -> f32 {
    let x = clamp(c, 0.0, 1.0);
    if (x <= 0.0031308) {
        return 12.92 * x;
    }
    return 1.055 * pow(x, 1.0 / 2.4) - 0.055;
}

fn aces2_jmh_channel(x: f32, peak_scale: f32) -> f32 {
    let v = max(x, 0.0);
    let k = 0.18 * peak_scale;
    return clamp((v * peak_scale) / (v + k + 0.0001), 0.0, 1.0);
}

fn apply_aces2_jmh(rgb: vec3<f32>, peak_nits: f32) -> vec3<f32> {
    let scale = clamp(peak_nits / 100.0, 1.0, 100.0);
    let mapped = vec3<f32>(
        aces2_jmh_channel(rgb.x, scale),
        aces2_jmh_channel(rgb.y, scale),
        aces2_jmh_channel(rgb.z, scale),
    );
    let luma = dot(mapped, vec3<f32>(0.2627, 0.6780, 0.0593));
    let desat = clamp(luma * luma * 0.25, 0.0, 0.35);
    return mix(mapped, vec3<f32>(luma), desat);
}

fn apply_agx_approx(rgb: vec3<f32>, punchy: bool) -> vec3<f32> {
    let v = max(rgb, vec3<f32>(0.0));
    let mapped = (v * (v * 2.51 + 0.03)) / (v * (v * 2.43 + 0.59) + 0.14);
    let clamped = clamp(mapped, vec3<f32>(0.0), vec3<f32>(1.0));
    if (punchy) {
        let p = pow(clamped, vec3<f32>(1.15));
        let luma = dot(p, vec3<f32>(0.2627, 0.6780, 0.0593));
        return clamp(mix(vec3<f32>(luma), p, 1.12), vec3<f32>(0.0), vec3<f32>(1.0));
    }
    return clamped;
}

fn encode_transfer(rgb_linear: vec3<f32>) -> vec3<f32> {
    let gain = exp2(clamp(params.exposure_ev, -6.0, 6.0));
    var c = max(rgb_linear * gain, vec3<f32>(0.0));
    let luma = dot(c, vec3<f32>(0.2627, 0.6780, 0.0593));
    c = max(mix(vec3<f32>(luma), c, clamp(params.saturation, 0.0, 2.0)), vec3<f32>(0.0));

    if (params.working_space == 1u) {
        let norm = c * (params.target_peak_nits / 10000.0);
        return vec3<f32>(pq_oetf(norm.x), pq_oetf(norm.y), pq_oetf(norm.z));
    }
    if (params.working_space == 2u) {
        return vec3<f32>(hlg_oetf(c.x), hlg_oetf(c.y), hlg_oetf(c.z));
    }
    var sdr = c;
    if (params.tone_mapper == 2u) {
        sdr = apply_aces2_jmh(c, params.target_peak_nits);
    } else {
        sdr = apply_agx_approx(c, params.tone_mapper == 1u);
    }
    return vec3<f32>(srgb_oetf(sdr.x), srgb_oetf(sdr.y), srgb_oetf(sdr.z));
}

fn quantize_p010_y(y_norm: f32) -> u32 {
    let q10 = clamp(u32(round(64.0 + 876.0 * clamp(y_norm, 0.0, 1.0))), 64u, 940u);
    return (q10 << 6u) & 0xFFC0u;
}

fn quantize_p010_c(c_signed: f32) -> u32 {
    let q10 = clamp(u32(round(512.0 + 896.0 * clamp(c_signed, -0.5, 0.5))), 64u, 960u);
    return (q10 << 6u) & 0xFFC0u;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;
    if (x >= params.width || y >= params.height) {
        return;
    }

    let idx = y * params.width + x;
    let rgb = encode_transfer(src_rgba16f[idx].xyz);
    let y_ncl = 0.2627 * rgb.x + 0.6780 * rgb.y + 0.0593 * rgb.z;
    dst_p010_y[idx] = quantize_p010_y(y_ncl);

    if ((x & 1u) == 0u && (y & 1u) == 0u && (x + 1u) < params.width && (y + 1u) < params.height) {
        let p00 = rgb;
        let p10 = encode_transfer(src_rgba16f[idx + 1u].xyz);
        let p01 = encode_transfer(src_rgba16f[idx + params.width].xyz);
        let p11 = encode_transfer(src_rgba16f[idx + params.width + 1u].xyz);
        let avg = (p00 + p10 + p01 + p11) * 0.25;
        let y_avg = 0.2627 * avg.x + 0.6780 * avg.y + 0.0593 * avg.z;
        let cb = (avg.z - y_avg) / 1.8814;
        let cr = (avg.x - y_avg) / 1.4746;
        let uv_idx = ((y >> 1u) * (params.width >> 1u) + (x >> 1u)) * 2u;
        dst_p010_uv[uv_idx] = quantize_p010_c(cb);
        dst_p010_uv[uv_idx + 1u] = quantize_p010_c(cr);
    }
}
