// SPDX-License-Identifier: Apache-2.0
// CapStudio Brown-Conrady Lens Distortion / Undistortion & Auto-Crop Compute Shader

struct LensDistortionUniforms {
    k1: f32,
    k2: f32,
    k3: f32,
    p1: f32,
    p2: f32,
    fx: f32,
    fy: f32,
    cx: f32,
    cy: f32,
    zoom: f32,
    mode: u32,
    border_mode: u32,
};

@group(0) @binding(0) var<uniform> params: LensDistortionUniforms;
@group(0) @binding(1) var src_tex: texture_2d<f32>;
@group(0) @binding(2) var out_tex: texture_storage_2d<rgba8unorm, write>;

fn forward_distort_norm(xy: vec2<f32>) -> vec2<f32> {
    let x = xy.x;
    let y = xy.y;
    let r2 = x * x + y * y;
    let r4 = r2 * r2;
    let r6 = r4 * r2;
    let radial = 1.0 + params.k1 * r2 + params.k2 * r4 + params.k3 * r6;
    let two_xy = 2.0 * x * y;
    let xd = x * radial + params.p1 * two_xy + params.p2 * (r2 + 2.0 * x * x);
    let yd = y * radial + params.p1 * (r2 + 2.0 * y * y) + params.p2 * two_xy;
    return vec2<f32>(xd, yd);
}

fn inverse_undistort_norm(distorted_xy: vec2<f32>) -> vec2<f32> {
    var x = distorted_xy.x;
    var y = distorted_xy.y;
    for (var iter: u32 = 0u; iter < 12u; iter = iter + 1u) {
        let r2 = x * x + y * y;
        let r4 = r2 * r2;
        let r6 = r4 * r2;
        let radial = 1.0 + params.k1 * r2 + params.k2 * r4 + params.k3 * r6;
        let drad_dr2 = params.k1 + 2.0 * params.k2 * r2 + 3.0 * params.k3 * r4;
        let two_xy = 2.0 * x * y;

        let fx_val = x * radial + params.p1 * two_xy + params.p2 * (r2 + 2.0 * x * x) - distorted_xy.x;
        let fy_val = y * radial + params.p1 * (r2 + 2.0 * y * y) + params.p2 * two_xy - distorted_xy.y;

        if (fx_val * fx_val + fy_val * fy_val < 1e-12) {
            break;
        }

        let j00 = radial + 2.0 * x * x * drad_dr2 + 2.0 * params.p1 * y + 6.0 * params.p2 * x;
        let j01 = 2.0 * x * y * drad_dr2 + 2.0 * params.p1 * x + 2.0 * params.p2 * y;
        let j10 = j01;
        let j11 = radial + 2.0 * y * y * drad_dr2 + 6.0 * params.p1 * y + 2.0 * params.p2 * x;

        let det = j00 * j11 - j01 * j10;
        if (det <= 1e-10 || radial <= 0.05) {
            break;
        }

        let inv_det = 1.0 / det;
        x = x - (j11 * fx_val - j01 * fy_val) * inv_det;
        y = y - (-j10 * fx_val + j00 * fy_val) * inv_det;
    }
    return vec2<f32>(x, y);
}

fn sample_bilinear(uv: vec2<f32>, dims: vec2<u32>) -> vec4<f32> {
    let in_bounds = uv.x >= 0.0 && uv.x <= 1.0 && uv.y >= 0.0 && uv.y <= 1.0;
    if (!in_bounds && params.border_mode == 0u) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }

    let clamped_uv = clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0));
    let max_xf = max(f32(dims.x) - 1.0, 0.0);
    let max_yf = max(f32(dims.y) - 1.0, 0.0);
    let px = clamp(clamped_uv.x * f32(dims.x) - 0.5, 0.0, max_xf);
    let py = clamp(clamped_uv.y * f32(dims.y) - 0.5, 0.0, max_yf);

    let max_x = i32(dims.x) - 1;
    let max_y = i32(dims.y) - 1;
    let x0 = clamp(i32(floor(px)), 0, max_x);
    let y0 = clamp(i32(floor(py)), 0, max_y);
    let x1 = min(x0 + 1, max_x);
    let y1 = min(y0 + 1, max_y);

    let fx_w = clamp(px - floor(px), 0.0, 1.0);
    let fy_w = clamp(py - floor(py), 0.0, 1.0);

    let c00 = textureLoad(src_tex, vec2<i32>(x0, y0), 0);
    let c10 = textureLoad(src_tex, vec2<i32>(x1, y0), 0);
    let c01 = textureLoad(src_tex, vec2<i32>(x0, y1), 0);
    let c11 = textureLoad(src_tex, vec2<i32>(x1, y1), 0);

    let top = mix(c00, c10, fx_w);
    let bot = mix(c01, c11, fx_w);
    return clamp(mix(top, bot, fy_w), vec4<f32>(0.0), vec4<f32>(1.0));
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let u = (f32(gid.x) + 0.5) / f32(dims.x);
    let v = (f32(gid.y) + 0.5) / f32(dims.y);
    let inv_zoom = 1.0 / max(params.zoom, 0.25);
    let norm = vec2<f32>(
        ((u - params.cx) / max(params.fx, 0.1)) * inv_zoom,
        ((v - params.cy) / max(params.fy, 0.1)) * inv_zoom
    );

    var mapped = norm;
    if (params.mode == 0u) {
        mapped = forward_distort_norm(norm);
    } else {
        mapped = inverse_undistort_norm(norm);
    }

    let src_uv = vec2<f32>(
        mapped.x * params.fx + params.cx,
        mapped.y * params.fy + params.cy
    );
    let color = sample_bilinear(src_uv, textureDimensions(src_tex));
    textureStore(out_tex, vec2<i32>(i32(gid.x), i32(gid.y)), color);
}
