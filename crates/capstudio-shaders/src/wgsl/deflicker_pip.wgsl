// SPDX-License-Identifier: Apache-2.0
// Milestone 33.4 — Temporal Luma Deflicker & Rounded-Border PiP Drop-Shadow WGSL (naga 31)

struct PipShadowParams {
    // (center_x, center_y, half_w, half_h) in pixels
    rect: vec4<f32>,
    // (corner_radius, border_width, shadow_sigma, shadow_alpha)
    style: vec4<f32>,
    // (shadow_offset_x, shadow_offset_y, aa_width, enabled)
    shadow_cfg: vec4<f32>,
    // linear RGBA border color
    border_color: vec4<f32>,
    // linear RGBA shadow color
    shadow_color: vec4<f32>,
    // (deflicker_gain, highlight_knee, rolloff_enabled, _pad)
    deflicker: vec4<f32>,
};

@group(0) @binding(0) var<uniform> params: PipShadowParams;
@group(0) @binding(1) var bg_tex: texture_2d<f32>;
@group(0) @binding(2) var pip_tex: texture_2d<f32>;
@group(0) @binding(3) var out_tex: texture_storage_2d<rgba8unorm, write>;

fn sd_rounded_box(p: vec2<f32>, b: vec2<f32>, r_in: f32) -> f32 {
    let r = clamp(r_in, 0.0, min(b.x, b.y));
    let q = abs(p) - b + vec2<f32>(r, r);
    return length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// Abramowitz & Stegun erf approximation (max abs error < 5e-4)
fn approx_erf_vec4(x: vec4<f32>) -> vec4<f32> {
    let s = sign(x);
    let a = abs(x);
    var t = 1.0 + (0.278393 + (0.230389 + 0.078108 * (a * a)) * a) * a;
    t = t * t;
    return s - s / (t * t);
}

fn rounded_box_shadow_alpha(p: vec2<f32>, half_size: vec2<f32>, corner: f32, sigma: f32) -> f32 {
    if (sigma <= 0.0001) {
        let d = sd_rounded_box(p, half_size, corner);
        return 1.0 - smoothstep(-0.5, 0.5, d);
    }
    let r = clamp(corner, 0.0, min(half_size.x, half_size.y));
    let y_abs = abs(p.y);
    let dy = max(y_abs - (half_size.y - r), 0.0);
    let x_half = (half_size.x - r) + sqrt(max(r * r - dy * dy, 0.0));
    let inv_s = 1.0 / (sigma * 1.41421356);
    let ex = approx_erf_vec4(vec4<f32>((p.x - x_half) * inv_s, (p.x + x_half) * inv_s, 0.0, 0.0));
    let cov_x = 0.5 * (ex.y - ex.x);
    let ey = approx_erf_vec4(vec4<f32>((p.y - half_size.y) * inv_s, (p.y + half_size.y) * inv_s, 0.0, 0.0));
    let cov_y = 0.5 * (ey.y - ey.x);
    return clamp(cov_x * cov_y, 0.0, 1.0);
}

fn soft_knee_rolloff(v: f32, knee: f32) -> f32 {
    if (v <= knee) {
        return v;
    }
    let span = max(1.0 - knee, 0.0001);
    return knee + span * tanh((v - knee) / span);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }
    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let bg_in = textureLoad(bg_tex, coord, 0);

    // Exact 0-LSB bypass when disabled
    if (params.shadow_cfg.w < 0.5) {
        textureStore(out_tex, coord, bg_in);
        return;
    }

    var rgb = bg_in.rgb;
    let gain = params.deflicker.x;
    if (abs(gain - 1.0) >= 0.000001) {
        rgb = rgb * gain;
        if (params.deflicker.z >= 0.5 && gain > 1.0) {
            let knee = params.deflicker.y;
            rgb = vec3<f32>(
                soft_knee_rolloff(rgb.r, knee),
                soft_knee_rolloff(rgb.g, knee),
                soft_knee_rolloff(rgb.b, knee),
            );
        }
    }

    let p = vec2<f32>(f32(gid.x) + 0.5, f32(gid.y) + 0.5) - params.rect.xy;
    let half_size = params.rect.zw;
    let radius = params.style.x;
    let border_w = params.style.y;
    let sigma = params.style.z;
    let shadow_a = params.style.w;
    let aa = max(params.shadow_cfg.z, 0.5);

    if (shadow_a > 0.0) {
        let p_sh = p - params.shadow_cfg.xy;
        let sh = rounded_box_shadow_alpha(p_sh, half_size, radius, sigma) * shadow_a * params.shadow_color.a;
        rgb = mix(rgb, params.shadow_color.rgb, clamp(sh, 0.0, 1.0));
    }

    let d = sd_rounded_box(p, half_size, radius);
    let fill_alpha = 1.0 - smoothstep(-aa, aa, d);
    if (fill_alpha > 0.0) {
        let pip_in = textureLoad(pip_tex, coord, 0);
        let inner_alpha = 1.0 - smoothstep(-aa, aa, d + border_w);
        let border_alpha = clamp(fill_alpha - inner_alpha, 0.0, 1.0);
        rgb = mix(rgb, pip_in.rgb, inner_alpha);
        rgb = mix(rgb, params.border_color.rgb, border_alpha * params.border_color.a);
    }

    textureStore(out_tex, coord, vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), bg_in.a));
}
