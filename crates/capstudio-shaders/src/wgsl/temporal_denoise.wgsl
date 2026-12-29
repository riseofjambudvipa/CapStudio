// SPDX-License-Identifier: Apache-2.0
// CapStudio M40.1 — Motion-Compensated Variance-Clipped Temporal Denoise & Film-Safe Degrain

struct TemporalDenoiseParams {
    dims_inv: vec2<f32>,
    alpha_min: f32,
    gamma_vc: f32,
    grain_preserve: f32,
    grain_clamp: f32,
    spatial_sigma_l: f32,
    scene_cut_thresh: f32,
    width: u32,
    height: u32,
    max_history: u32,
    flags: u32,
    luma_weights: vec3<f32>,
    _pad0: f32,
}

@group(0) @binding(0) var<uniform> params: TemporalDenoiseParams;
@group(0) @binding(1) var<storage, read> curr_frame: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> prev_history: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read> motion_vectors: array<vec2<f32>>;
@group(0) @binding(4) var<storage, read_write> out_frame: array<vec4<f32>>;

fn pixel_idx(x: i32, y: i32) -> u32 {
    let cx = clamp(x, 0, i32(params.width) - 1);
    let cy = clamp(y, 0, i32(params.height) - 1);
    return u32(cy) * params.width + u32(cx);
}

fn sanitize_rgb(c: vec3<f32>) -> vec3<f32> {
    let r = select(c.x, 0.0, !(c.x == c.x) || abs(c.x) > 1e6);
    let g = select(c.y, 0.0, !(c.y == c.y) || abs(c.y) > 1e6);
    let b = select(c.z, 0.0, !(c.z == c.z) || abs(c.z) > 1e6);
    return vec3<f32>(r, g, b);
}

@compute @workgroup_size(8, 8, 1)
fn cs_temporal_denoise(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.width || gid.y >= params.height) {
        return;
    }
    let idx = gid.y * params.width + gid.x;
    let curr = curr_frame[idx];

    // Bit 0 = 0-LSB bit-exact bypass.
    if ((params.flags & 1u) != 0u || (params.alpha_min >= 1.0 && params.grain_preserve <= 0.0)) {
        out_frame[idx] = curr;
        return;
    }

    let c_curr = sanitize_rgb(curr.rgb);
    let ix = i32(gid.x);
    let iy = i32(gid.y);

    // 3x3 spatial moments strictly in f32 registers (prevents fp16 variance cancellation).
    var m1 = vec3<f32>(0.0);
    var m2 = vec3<f32>(0.0);
    var spatial_sum = vec3<f32>(0.0);
    var weight_sum: f32 = 0.0;
    let curr_luma = dot(c_curr, params.luma_weights);
    let inv_sigma2 = 1.0 / max(params.spatial_sigma_l * params.spatial_sigma_l, 1e-4);

    for (var dy: i32 = -1; dy <= 1; dy = dy + 1) {
        for (var dx: i32 = -1; dx <= 1; dx = dx + 1) {
            let n = sanitize_rgb(curr_frame[pixel_idx(ix + dx, iy + dy)].rgb);
            m1 = m1 + n;
            m2 = m2 + n * n;
            let nl = dot(n, params.luma_weights);
            let dl = nl - curr_luma;
            let w = exp(-0.5 * dl * dl * inv_sigma2);
            spatial_sum = spatial_sum + n * w;
            weight_sum = weight_sum + w;
        }
    }

    let mean = m1 / 9.0;
    let variance = max(m2 / 9.0 - mean * mean, vec3<f32>(0.0));
    let sigma = sqrt(variance);
    let c_min = mean - params.gamma_vc * sigma;
    let c_max = mean + params.gamma_vc * sigma;
    let bilateral = spatial_sum / max(weight_sum, 1e-4);

    // Bit 1 = scene-cut / forced reset.
    let reset = (params.flags & 2u) != 0u;
    var mv = vec2<f32>(0.0);
    if ((params.flags & 4u) != 0u) {
        mv = motion_vectors[idx];
    }

    let prev_x = i32(round(f32(gid.x) - mv.x));
    let prev_y = i32(round(f32(gid.y) - mv.y));
    let in_bounds = prev_x >= 0 && prev_x < i32(params.width) && prev_y >= 0 && prev_y < i32(params.height);

    var accum = bilateral;
    var next_hist: f32 = 1.0;

    if (!reset && in_bounds) {
        let prev_raw = prev_history[u32(prev_y) * params.width + u32(prev_x)];
        let prev_rgb = clamp(sanitize_rgb(prev_raw.rgb), c_min, c_max);
        let prev_n = clamp(prev_raw.a, 0.0, f32(params.max_history));
        next_hist = min(prev_n + 1.0, f32(params.max_history));
        let alpha = max(1.0 / next_hist, params.alpha_min);
        let base_curr = select(bilateral, c_curr, next_hist >= 4.0);
        accum = mix(prev_rgb, base_curr, alpha);
    }

    let residual = clamp(c_curr - accum, vec3<f32>(-params.grain_clamp), vec3<f32>(params.grain_clamp));
    let final_rgb = clamp(accum + params.grain_preserve * residual, vec3<f32>(0.0), vec3<f32>(1.0));
    out_frame[idx] = vec4<f32>(final_rgb, next_hist);
}
