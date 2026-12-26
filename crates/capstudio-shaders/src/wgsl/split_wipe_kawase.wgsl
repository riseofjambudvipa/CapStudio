// SPDX-License-Identifier: Apache-2.0
// Milestone 32.1 — Dual-Kawase Blur + Split-Screen A/B Wipe & Exposure Assist WGSL.
// Uses explicit numeric casts and uniform control flow for strict naga 31 WebGPU compliance.

struct SplitWipeKawaseUniforms {
    dims_and_mode: vec4<u32>,     // x: width, y: height, z: overlay_mode (0=None,1=FalseColor,2=Zebra), w: export_guard (0=Preview,1=Export)
    wipe_line: vec4<f32>,         // x: origin_x_norm, y: origin_y_norm, z: normal_x, w: normal_y
    overlay_params: vec4<f32>,    // x: divider_px, y: zebra_hi, z: zebra_lo, w: kawase_offset
};

@group(0) @binding(0) var<uniform> u: SplitWipeKawaseUniforms;
@group(0) @binding(1) var tex_before: texture_2d<f32>;
@group(0) @binding(2) var tex_after: texture_2d<f32>;
@group(0) @binding(3) var tex_out: texture_storage_2d<rgba8unorm, write>;

fn load_clamped(tex: texture_2d<f32>, p: vec2<i32>, max_xy: vec2<i32>) -> vec4<f32> {
    let c = clamp(p, vec2<i32>(0, 0), max_xy);
    return textureLoad(tex, c, 0);
}

fn dual_kawase_5tap(tex: texture_2d<f32>, p: vec2<i32>, max_xy: vec2<i32>, off: i32) -> vec4<f32> {
    let center = load_clamped(tex, p, max_xy) * 4.0;
    let c0 = load_clamped(tex, p + vec2<i32>(-off, -off), max_xy);
    let c1 = load_clamped(tex, p + vec2<i32>(off, -off), max_xy);
    let c2 = load_clamped(tex, p + vec2<i32>(-off, off), max_xy);
    let c3 = load_clamped(tex, p + vec2<i32>(off, off), max_xy);
    return (center + c0 + c1 + c2 + c3) * 0.125;
}

fn false_color_ire(luma: f32) -> vec3<f32> {
    if (luma < 0.05) {
        return vec3<f32>(0.28, 0.05, 0.55); // Deep shadows (purple)
    } else if (luma < 0.18) {
        return vec3<f32>(0.05, 0.32, 0.85); // Low shadows (blue)
    } else if (luma < 0.45) {
        return vec3<f32>(0.10, 0.72, 0.25); // Mid-gray (green)
    } else if (luma < 0.72) {
        return vec3<f32>(0.92, 0.62, 0.68); // Skin-tone band (pink)
    } else if (luma < 0.92) {
        return vec3<f32>(0.96, 0.84, 0.12); // Highs (yellow)
    }
    return vec3<f32>(0.95, 0.10, 0.10); // Clipping warning (red)
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = u.dims_and_mode.x;
    let h = u.dims_and_mode.y;
    if (gid.x >= w || gid.y >= h) {
        return;
    }

    let p = vec2<i32>(i32(gid.x), i32(gid.y));
    let max_xy = vec2<i32>(i32(w) - 1, i32(h) - 1);

    let before_px = load_clamped(tex_before, p, max_xy);
    let kawase_off = i32(round(u.overlay_params.w));
    var after_px = load_clamped(tex_after, p, max_xy);
    if (kawase_off > 0) {
        after_px = dual_kawase_5tap(tex_after, p, max_xy, kawase_off);
    }

    let origin_px = vec2<f32>(u.wipe_line.x * f32(w), u.wipe_line.y * f32(h));
    let normal = vec2<f32>(u.wipe_line.z, u.wipe_line.w);
    let pos_px = vec2<f32>(f32(gid.x) + 0.5, f32(gid.y) + 0.5);
    let dist = dot(pos_px - origin_px, normal);

    let mask_b = smoothstep(-0.5, 0.5, dist);
    var out_px = mix(before_px, after_px, mask_b);

    // Export isolation guard: overlays & divider line are strictly preview-only.
    let is_preview = u.dims_and_mode.w == 0u;
    if (is_preview) {
        let overlay_mode = u.dims_and_mode.z;
        let luma = dot(out_px.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
        if (overlay_mode == 1u) {
            out_px = vec4<f32>(false_color_ire(luma), out_px.a);
        } else if (overlay_mode == 2u) {
            let hi = luma >= u.overlay_params.y;
            let lo = luma <= u.overlay_params.z;
            if (hi || lo) {
                let diag = (gid.x + gid.y) % 8u;
                if (diag < 4u) {
                    let stripe_col = select(vec3<f32>(0.10, 0.55, 1.0), vec3<f32>(1.0, 0.15, 0.15), hi);
                    out_px = vec4<f32>(stripe_col, out_px.a);
                }
            }
        }

        let div_half = max(0.0, u.overlay_params.x * 0.5);
        if (div_half > 0.0 && abs(dist) <= div_half + 0.5) {
            let line_alpha = 1.0 - smoothstep(div_half - 0.5, div_half + 0.5, abs(dist));
            out_px = vec4<f32>(mix(out_px.rgb, vec3<f32>(1.0, 1.0, 1.0), line_alpha), out_px.a);
        }
    }

    textureStore(tex_out, p, clamp(out_px, vec4<f32>(0.0), vec4<f32>(1.0)));
}
