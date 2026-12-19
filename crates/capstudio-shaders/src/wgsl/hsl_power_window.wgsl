// SPDX-License-Identifier: Apache-2.0
// CapStudio HSL Secondary Color Qualifier & Elliptical/Linear/RoundedRect Power-Window Mask Shader

struct HslPowerWindowUniforms {
    hue_center_deg: f32,
    hue_width_deg: f32,
    hue_softness_deg: f32,
    sat_min: f32,
    sat_max: f32,
    sat_softness: f32,
    luma_min: f32,
    luma_max: f32,
    luma_softness: f32,
    shape: u32,
    center_uv: vec2<f32>,
    radii_uv: vec2<f32>,
    rotation_rad: f32,
    feather: f32,
    corner_radius: f32,
    gain_rgb: vec3<f32>,
    saturation: f32,
    contrast: f32,
    mix_amount: f32,
    invert_matte: u32,
    matte_view: u32,
    qualifier_enabled: u32,
};

@group(0) @binding(0) var<uniform> params: HslPowerWindowUniforms;
@group(0) @binding(1) var src_tex: texture_2d<f32>;
@group(0) @binding(2) var out_tex: texture_storage_2d<rgba8unorm, write>;

fn bt709_luma(rgb: vec3<f32>) -> f32 {
    return dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn rgb_to_hsl(rgb: vec3<f32>) -> vec3<f32> {
    let max_c = max(rgb.r, max(rgb.g, rgb.b));
    let min_c = min(rgb.r, min(rgb.g, rgb.b));
    let delta = max_c - min_c;
    let l = 0.5 * (max_c + min_c);

    var h = 0.0;
    var s = 0.0;

    if (delta > 1e-6) {
        let denom = max(1.0 - abs(2.0 * l - 1.0), 1e-6);
        s = clamp(delta / denom, 0.0, 1.0);

        if (max_c == rgb.r) {
            let raw = (rgb.g - rgb.b) / delta;
            h = 60.0 * (raw - 6.0 * floor(raw / 6.0));
        } else if (max_c == rgb.g) {
            h = 60.0 * (((rgb.b - rgb.r) / delta) + 2.0);
        } else {
            h = 60.0 * (((rgb.r - rgb.g) / delta) + 4.0);
        }
        h = h - 360.0 * floor(h / 360.0);
    }

    return vec3<f32>(h, s, l);
}

fn circular_hue_distance_deg(a: f32, b: f32) -> f32 {
    let diff = abs(a - b);
    let wrapped = diff - 360.0 * floor(diff / 360.0);
    return min(wrapped, 360.0 - wrapped);
}

fn band_mask(value: f32, lo: f32, hi: f32, softness: f32) -> f32 {
    let s = max(softness, 1e-4);
    let lo_edge = smoothstep(lo - s, lo, value);
    let hi_edge = 1.0 - smoothstep(hi, hi + s, value);
    return clamp(lo_edge * hi_edge, 0.0, 1.0);
}

fn eval_qualifier(rgb: vec3<f32>) -> f32 {
    if (params.qualifier_enabled == 0u) {
        return 1.0;
    }

    let hsl = rgb_to_hsl(rgb);
    let luma = bt709_luma(rgb);

    let hue_dist = circular_hue_distance_deg(hsl.x, params.hue_center_deg);
    let hue_soft = max(params.hue_softness_deg, 1e-4);
    let hue_mask = 1.0 - smoothstep(
        params.hue_width_deg,
        params.hue_width_deg + hue_soft,
        hue_dist
    );

    let sat_mask = band_mask(hsl.y, params.sat_min, params.sat_max, params.sat_softness);
    let luma_mask = band_mask(luma, params.luma_min, params.luma_max, params.luma_softness);

    return clamp(hue_mask * sat_mask * luma_mask, 0.0, 1.0);
}

fn eval_power_window(uv: vec2<f32>) -> f32 {
    if (params.shape == 0u) {
        return 1.0;
    }

    let d = uv - params.center_uv;
    let c = cos(-params.rotation_rad);
    let s = sin(-params.rotation_rad);
    let p = vec2<f32>(d.x * c - d.y * s, d.x * s + d.y * c);
    let n = p / params.radii_uv;

    var sdf = -1.0;
    if (params.shape == 1u) {
        // Ellipse SDF in normalized UV space (<= 0 inside)
        sdf = length(n) - 1.0;
    } else if (params.shape == 2u) {
        // LinearGradient half-plane SDF along rotated local X axis (<= 0 inside)
        sdf = n.x;
    } else {
        // RoundedRect SDF in normalized UV space (<= 0 inside)
        let r = clamp(params.corner_radius, 0.0, 1.0);
        let q = abs(n) - vec2<f32>(1.0 - r, 1.0 - r);
        sdf = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
    }

    let half_f = max(params.feather, 1e-4) * 0.5;
    return clamp(1.0 - smoothstep(-half_f, half_f, sdf), 0.0, 1.0);
}

fn apply_secondary_grade(rgb: vec3<f32>) -> vec3<f32> {
    var graded = rgb * params.gain_rgb;
    graded = (graded - vec3<f32>(0.5)) * params.contrast + vec3<f32>(0.5);
    let y = bt709_luma(graded);
    graded = mix(vec3<f32>(y), graded, params.saturation);
    return clamp(graded, vec3<f32>(0.0), vec3<f32>(1.0));
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let uv = (vec2<f32>(f32(gid.x), f32(gid.y)) + vec2<f32>(0.5)) / vec2<f32>(f32(dims.x), f32(dims.y));
    let src = textureLoad(src_tex, coord, 0);

    let qual_mask = eval_qualifier(src.rgb);
    let win_mask = eval_power_window(uv);
    var matte = clamp(qual_mask * win_mask, 0.0, 1.0);
    if (params.invert_matte != 0u) {
        matte = 1.0 - matte;
    }

    let graded = apply_secondary_grade(src.rgb);
    let blend = clamp(matte * params.mix_amount, 0.0, 1.0);
    let blended_rgb = clamp(mix(src.rgb, graded, blend), vec3<f32>(0.0), vec3<f32>(1.0));
    let out_rgb = select(blended_rgb, vec3<f32>(matte), params.matte_view != 0u);

    textureStore(out_tex, coord, vec4<f32>(out_rgb, src.a));
}
