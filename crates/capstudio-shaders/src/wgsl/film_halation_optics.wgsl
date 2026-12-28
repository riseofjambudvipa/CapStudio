// SPDX-License-Identifier: Apache-2.0
// CapStudio M39.1 — Film Halation, Brown-Conrady Distortion, Breathing, CA & PCG Grain WGSL

struct FilmHalationOpticsUniforms {
    k1_k2_k3_breath: vec4<f32>,
    p1_p2_ca_r_ca_b: vec4<f32>,
    center_inv_size: vec4<f32>,
    halation_params: vec4<f32>,
    grain_params: vec4<f32>,
    flags: vec4<u32>,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var src_sampler: sampler;
@group(0) @binding(2) var dst_tex: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(3) var<uniform> u: FilmHalationOpticsUniforms;

fn srgb_to_linear_ch(c: f32) -> f32 {
    let x = clamp(c, 0.0, 1.0);
    if (x <= 0.04045) { return x / 12.92; }
    return pow((x + 0.055) / 1.055, 2.4);
}

fn linear_to_srgb_ch(c: f32) -> f32 {
    let x = clamp(c, 0.0, 1.0);
    if (x <= 0.0031308) { return x * 12.92; }
    return 1.055 * pow(x, 1.0 / 2.4) - 0.055;
}

fn srgb_to_linear(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(srgb_to_linear_ch(rgb.r), srgb_to_linear_ch(rgb.g), srgb_to_linear_ch(rgb.b));
}

fn linear_to_srgb(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(linear_to_srgb_ch(rgb.r), linear_to_srgb_ch(rgb.g), linear_to_srgb_ch(rgb.b));
}

fn pcg_hash(input: u32) -> u32 {
    let state = input * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

fn pcg_signed_noise(px: u32, py: u32, seed: u32) -> f32 {
    let h = pcg_hash(px ^ pcg_hash(py ^ pcg_hash(seed)));
    return (f32(h) / 4294967295.0) * 2.0 - 1.0;
}

fn brown_conrady_uv(uv: vec2<f32>, ca_scale: f32) -> vec2<f32> {
    let center = u.center_inv_size.xy;
    let breath = 1.0 + u.k1_k2_k3_breath.w;
    let p = (uv - center) * breath * ca_scale;
    let r2 = dot(p, p);
    let r4 = r2 * r2;
    let r6 = r4 * r2;
    let radial = 1.0 + u.k1_k2_k3_breath.x * r2 + u.k1_k2_k3_breath.y * r4 + u.k1_k2_k3_breath.z * r6;
    let p1 = u.p1_p2_ca_r_ca_b.x;
    let p2 = u.p1_p2_ca_r_ca_b.y;
    let tx = 2.0 * p1 * p.x * p.y + p2 * (r2 + 2.0 * p.x * p.x);
    let ty = p1 * (r2 + 2.0 * p.y * p.y) + 2.0 * p2 * p.x * p.y;
    return clamp(center + p * radial + vec2<f32>(tx, ty), vec2<f32>(0.0), vec2<f32>(1.0));
}

fn sample_halation(uv: vec2<f32>) -> vec3<f32> {
    let threshold = u.halation_params.x;
    let strength = u.halation_params.y;
    let max_excess = u.halation_params.z;
    if (strength <= 0.0) { return vec3<f32>(0.0); }
    var acc = 0.0;
    var wsum = 0.0;
    for (var dy: i32 = -2; dy <= 2; dy = dy + 1) {
        for (var dx: i32 = -2; dx <= 2; dx = dx + 1) {
            let sample_uv = clamp(uv + vec2<f32>(f32(dx), f32(dy)) * u.center_inv_size.zw * 2.0, vec2<f32>(0.0), vec2<f32>(1.0));
            let lin = srgb_to_linear(textureSampleLevel(src_tex, src_sampler, sample_uv, 0.0).rgb);
            let excess = clamp(dot(lin, vec3<f32>(0.2126, 0.7152, 0.0722)) - threshold, 0.0, max_excess);
            let w = exp(-f32(dx * dx + dy * dy) / 4.5);
            acc = acc + excess * w;
            wsum = wsum + w;
        }
    }
    return vec3<f32>(1.0, 0.18, 0.02) * (acc / max(wsum, 1e-6)) * strength;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(dst_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) { return; }
    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    if (u.flags.x == 1u) {
        textureStore(dst_tex, coord, textureLoad(src_tex, coord, 0));
        return;
    }
    let uv = (vec2<f32>(gid.xy) + vec2<f32>(0.5)) * u.center_inv_size.zw;
    let uv_r = brown_conrady_uv(uv, u.p1_p2_ca_r_ca_b.z);
    let uv_g = brown_conrady_uv(uv, 1.0);
    let uv_b = brown_conrady_uv(uv, u.p1_p2_ca_r_ca_b.w);
    let sr = textureSampleLevel(src_tex, src_sampler, uv_r, 0.0);
    let sg = textureSampleLevel(src_tex, src_sampler, uv_g, 0.0);
    let sb = textureSampleLevel(src_tex, src_sampler, uv_b, 0.0);
    var lin = srgb_to_linear(vec3<f32>(sr.r, sg.g, sb.b)) + sample_halation(uv_g);
    let luma = dot(lin, vec3<f32>(0.2126, 0.7152, 0.0722));
    let exposure_weight = clamp(sqrt(max(luma, 0.0)) * (1.0 - 0.35 * luma), 0.15, 1.0);
    let grain = pcg_signed_noise(gid.x, gid.y, u.flags.y) * u.grain_params.x * exposure_weight;
    lin = clamp(lin + vec3<f32>(grain), vec3<f32>(0.0), vec3<f32>(1.0));
    textureStore(dst_tex, coord, vec4<f32>(linear_to_srgb(lin), sg.a));
}
