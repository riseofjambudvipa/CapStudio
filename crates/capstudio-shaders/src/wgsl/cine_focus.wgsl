// SPDX-License-Identifier: Apache-2.0
// CineFocus: Temporally-stabilized physical CoC rack-focus bokeh + 3x3 Sobel depth-normal
// GGX / Blinn-Phong virtual relighting in linear light with exact 0-LSB bypass.

struct CineFocusUniforms {
    // 0..16: Optical rack-focus & physical CoC
    focus_depth: f32,
    aperture_fstop: f32,
    focal_length_mm: f32,
    max_coc_px: f32,
    // 16..32: Temporal depth stabilization & occlusion gating
    depth_ema_alpha: f32,
    occlusion_thresh: f32,
    max_flow_px: f32,
    depth_scale: f32,
    // 32..48: Key light direction (xyz normalized, w: 0.0 = GGX, 1.0 = Blinn-Phong)
    light_dir: vec4<f32>,
    // 48..64: Key light linear RGB (xyz) + relight_intensity (w)
    light_color_intensity: vec4<f32>,
    // 64..80: BRDF parameters
    roughness: f32,
    ambient_intensity: f32,
    rim_intensity: f32,
    specular_power: f32,
    // 80..96: Control flags & dimensions
    flags: u32,
    width: u32,
    height: u32,
    _pad0: u32,
};

@group(0) @binding(0) var<uniform> params: CineFocusUniforms;
@group(0) @binding(1) var color_tex: texture_2d<f32>;
@group(0) @binding(2) var depth_curr_tex: texture_2d<f32>;
@group(0) @binding(3) var depth_prev_tex: texture_2d<f32>;
@group(0) @binding(4) var flow_tex: texture_2d<f32>;
@group(0) @binding(5) var out_tex: texture_storage_2d<rgba8unorm, write>;

const PI: f32 = 3.14159265359;

fn srgb_to_linear_ch(c: f32) -> f32 {
    if c <= 0.04045 {
        return c / 12.92;
    }
    return pow((c + 0.055) / 1.055, 2.4);
}

fn linear_to_srgb_ch(c: f32) -> f32 {
    let cl = clamp(c, 0.0, 1.0);
    if cl <= 0.0031308 {
        return cl * 12.92;
    }
    return 1.055 * pow(cl, 1.0 / 2.4) - 0.055;
}

fn srgb_to_linear(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        srgb_to_linear_ch(rgb.x),
        srgb_to_linear_ch(rgb.y),
        srgb_to_linear_ch(rgb.z),
    );
}

fn linear_to_srgb(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        linear_to_srgb_ch(rgb.x),
        linear_to_srgb_ch(rgb.y),
        linear_to_srgb_ch(rgb.z),
    );
}

fn clamp_coord(x: i32, y: i32, w: i32, h: i32) -> vec2<i32> {
    return vec2<i32>(clamp(x, 0, w - 1), clamp(y, 0, h - 1));
}

fn stabilized_depth_at(x: i32, y: i32, w: i32, h: i32) -> f32 {
    let c = clamp_coord(x, y, w, h);
    let z_curr = textureLoad(depth_curr_tex, c, 0).x;
    let reset = (params.flags & 2u) != 0u;
    let has_prev = (params.flags & 4u) != 0u;
    if reset || !has_prev {
        return z_curr;
    }
    var prev_x = f32(c.x);
    var prev_y = f32(c.y);
    if (params.flags & 8u) != 0u {
        let mv = textureLoad(flow_tex, c, 0).xy;
        let dx = clamp(mv.x, -params.max_flow_px, params.max_flow_px);
        let dy = clamp(mv.y, -params.max_flow_px, params.max_flow_px);
        prev_x = prev_x - dx;
        prev_y = prev_y - dy;
    }
    if prev_x < 0.0 || prev_y < 0.0 || prev_x >= f32(w) || prev_y >= f32(h) {
        return z_curr;
    }
    let pc = clamp_coord(i32(round(prev_x)), i32(round(prev_y)), w, h);
    let z_prev = textureLoad(depth_prev_tex, pc, 0).x;
    if abs(z_curr - z_prev) > params.occlusion_thresh {
        return z_curr;
    }
    return mix(z_prev, z_curr, params.depth_ema_alpha);
}

fn compute_coc_px(z: f32) -> f32 {
    if params.aperture_fstop >= 32.0 || params.max_coc_px <= 0.0 {
        return 0.0;
    }
    let raw = (abs(z - params.focus_depth) * params.focal_length_mm)
        / max(params.aperture_fstop, 0.7);
    return clamp(raw * 0.25, 0.0, params.max_coc_px);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if gid.x >= params.width || gid.y >= params.height {
        return;
    }
    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let w = i32(params.width);
    let h = i32(params.height);

    let bypass_flag = (params.flags & 1u) != 0u;
    let infinite_dof = params.aperture_fstop >= 32.0 || params.max_coc_px <= 0.0;
    let no_relight = params.light_color_intensity.w <= 0.0;
    if bypass_flag || (infinite_dof && no_relight) {
        let verbatim = textureLoad(color_tex, coord, 0);
        textureStore(out_tex, coord, verbatim);
        return;
    }

    let center_srgb = textureLoad(color_tex, coord, 0);
    let center_lin = srgb_to_linear(center_srgb.xyz);
    let z_p = stabilized_depth_at(coord.x, coord.y, w, h);
    let coc_p = compute_coc_px(z_p);

    // Physical CoC 12-tap 2-ring concentric disk gather with foreground edge-bleed suppression.
    var accum_lin = center_lin;
    var w_sum = 1.0;
    if coc_p > 0.25 {
        let offsets = array<vec2<f32>, 12>(
            vec2<f32>(0.204124, 0.0),
            vec2<f32>(-0.260699, 0.238822),
            vec2<f32>(0.039904, -0.454688),
            vec2<f32>(0.328595, 0.428593),
            vec2<f32>(-0.603011, -0.106664),
            vec2<f32>(0.571225, -0.363367),
            vec2<f32>(-0.191064, 0.710747),
            vec2<f32>(-0.364379, -0.70159),
            vec2<f32>(0.790557, 0.28871),
            vec2<f32>(-0.822442, 0.339492),
            vec2<f32>(0.396472, -0.847237),
            vec2<f32>(0.292982, 0.934074),
        );
        for (var i = 0u; i < 12u; i = i + 1u) {
            let ox = i32(round(offsets[i].x * coc_p));
            let oy = i32(round(offsets[i].y * coc_p));
            let nc = clamp_coord(coord.x + ox, coord.y + oy, w, h);
            let z_q = stabilized_depth_at(nc.x, nc.y, w, h);
            let coc_q = compute_coc_px(z_q);
            var w_q = 1.0;
            if z_q < z_p && coc_q < coc_p * 0.5 {
                let dz = (z_p - z_q) * 4.0;
                w_q = exp(-(dz * dz));
            }
            let sample_lin = srgb_to_linear(textureLoad(color_tex, nc, 0).xyz);
            accum_lin = accum_lin + sample_lin * w_q;
            w_sum = w_sum + w_q;
        }
    }
    var out_lin = accum_lin / max(w_sum, 1e-4);

    // 3x3 Sobel depth-normal + GGX / Blinn-Phong virtual relighting in linear space.
    let relight_intensity = params.light_color_intensity.w;
    if relight_intensity > 0.0 {
        let z_tl = stabilized_depth_at(coord.x - 1, coord.y - 1, w, h);
        let z_tc = stabilized_depth_at(coord.x,     coord.y - 1, w, h);
        let z_tr = stabilized_depth_at(coord.x + 1, coord.y - 1, w, h);
        let z_ml = stabilized_depth_at(coord.x - 1, coord.y,     w, h);
        let z_mr = stabilized_depth_at(coord.x + 1, coord.y,     w, h);
        let z_bl = stabilized_depth_at(coord.x - 1, coord.y + 1, w, h);
        let z_bc = stabilized_depth_at(coord.x,     coord.y + 1, w, h);
        let z_br = stabilized_depth_at(coord.x + 1, coord.y + 1, w, h);

        let gx = (-z_tl + z_tr - 2.0 * z_ml + 2.0 * z_mr - z_bl + z_br) * 0.25 * params.depth_scale;
        let gy = (-z_tl - 2.0 * z_tc - z_tr + z_bl + 2.0 * z_bc + z_br) * 0.25 * params.depth_scale;
        let n_vec = normalize(vec3<f32>(-gx, -gy, 1.0));
        let v_vec = vec3<f32>(0.0, 0.0, 1.0);
        let l_vec = normalize(params.light_dir.xyz);
        let h_vec = normalize(l_vec + v_vec);

        let n_dot_l = max(dot(n_vec, l_vec), 0.0);
        let n_dot_v = max(dot(n_vec, v_vec), 1e-4);
        let n_dot_h = max(dot(n_vec, h_vec), 0.0);

        var spec = 0.0;
        if params.light_dir.w < 0.5 {
            let alpha = params.roughness * params.roughness;
            let a2 = alpha * alpha;
            let denom = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
            let d_term = a2 / max(PI * denom * denom, 1e-4);
            let k_term = ((params.roughness + 1.0) * (params.roughness + 1.0)) / 8.0;
            let g_l = n_dot_l / max(n_dot_l * (1.0 - k_term) + k_term, 1e-4);
            let g_v = n_dot_v / max(n_dot_v * (1.0 - k_term) + k_term, 1e-4);
            let h_dot_v = max(dot(h_vec, v_vec), 0.0);
            let f_term = 0.04 + 0.96 * pow(1.0 - h_dot_v, 5.0);
            spec = (d_term * g_l * g_v * f_term) / max(4.0 * n_dot_l * n_dot_v, 1e-4);
        } else {
            spec = pow(n_dot_h, max(params.specular_power, 1.0)) * 0.25;
        }
        let rim = pow(1.0 - n_dot_v, 2.5) * params.rim_intensity;
        let lit = out_lin * (
            vec3<f32>(params.ambient_intensity)
            + params.light_color_intensity.xyz * (n_dot_l + spec + rim)
        );
        out_lin = mix(out_lin, lit, clamp(relight_intensity, 0.0, 2.0));
    }

    let out_srgb = linear_to_srgb(out_lin);
    textureStore(out_tex, coord, vec4<f32>(out_srgb, center_srgb.w));
}
