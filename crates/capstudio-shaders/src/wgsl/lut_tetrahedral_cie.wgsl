// SPDX-License-Identifier: Apache-2.0
// CapStudio 6-Simplex Tetrahedral 3D/1D LUT + CIE 1931 xy / 1976 u'v' Gamut Check

struct LutTetrahedralCieUniforms {
    domain_min: vec3<f32>,
    lut_size: f32,
    domain_max: vec3<f32>,
    mode: u32,
    intensity: f32,
    gamut_target: u32,
    show_gamut_warning: u32,
    _pad: f32,
};

@group(0) @binding(0) var<uniform> params: LutTetrahedralCieUniforms;
@group(0) @binding(1) var src_tex: texture_2d<f32>;
@group(0) @binding(2) var lut_3d: texture_3d<f32>;
@group(0) @binding(3) var lut_1d: texture_2d<f32>;
@group(0) @binding(4) var out_tex: texture_storage_2d<rgba8unorm, write>;

fn srgb_to_linear_ch(v: f32) -> f32 {
    let x = max(v, 0.0);
    if (x <= 0.04045) {
        return x / 12.92;
    }
    return pow((x + 0.055) / 1.055, 2.4);
}

fn srgb_to_linear(rgb: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        srgb_to_linear_ch(rgb.r),
        srgb_to_linear_ch(rgb.g),
        srgb_to_linear_ch(rgb.b)
    );
}

fn linear_rec709_to_xyz(rgb: vec3<f32>) -> vec3<f32> {
    let x = 0.4124564 * rgb.r + 0.3575761 * rgb.g + 0.1804375 * rgb.b;
    let y = 0.2126729 * rgb.r + 0.7151522 * rgb.g + 0.0721750 * rgb.b;
    let z = 0.0193339 * rgb.r + 0.1191920 * rgb.g + 0.9503041 * rgb.b;
    return vec3<f32>(x, y, z);
}

fn xyz_to_target_linear(xyz: vec3<f32>, gamut_id: u32) -> vec3<f32> {
    if (gamut_id == 1u) {
        // XYZ (D65) -> Display-P3 linear
        let r =  2.4934969 * xyz.x - 0.9313836 * xyz.y - 0.4027108 * xyz.z;
        let g = -0.8294890 * xyz.x + 1.7626641 * xyz.y + 0.0236247 * xyz.z;
        let b =  0.0358458 * xyz.x - 0.0761724 * xyz.y + 0.9568845 * xyz.z;
        return vec3<f32>(r, g, b);
    }
    if (gamut_id == 2u) {
        // XYZ (D65) -> Rec.2020 linear
        let r =  1.7166512 * xyz.x - 0.3556708 * xyz.y - 0.2533663 * xyz.z;
        let g = -0.6666844 * xyz.x + 1.6164812 * xyz.y + 0.0157685 * xyz.z;
        let b =  0.0176399 * xyz.x - 0.0427706 * xyz.y + 0.9421031 * xyz.z;
        return vec3<f32>(r, g, b);
    }
    // XYZ (D65) -> Rec.709 linear
    let r =  3.2404542 * xyz.x - 1.5371385 * xyz.y - 0.4985314 * xyz.z;
    let g = -0.9692660 * xyz.x + 1.8760108 * xyz.y + 0.0415560 * xyz.z;
    let b =  0.0556434 * xyz.x - 0.2040259 * xyz.y + 1.0572252 * xyz.z;
    return vec3<f32>(r, g, b);
}

fn sample_lut_1d(rgb: vec3<f32>, lut_size: f32) -> vec3<f32> {
    let span = max(params.domain_max - params.domain_min, vec3<f32>(1e-6));
    let norm = clamp((rgb - params.domain_min) / span, vec3<f32>(0.0), vec3<f32>(1.0));
    let n = i32(max(lut_size, 2.0));
    let u = norm * f32(n - 1);

    let ir0 = min(i32(floor(u.r)), n - 1);
    let ig0 = min(i32(floor(u.g)), n - 1);
    let ib0 = min(i32(floor(u.b)), n - 1);
    let ir1 = min(ir0 + 1, n - 1);
    let ig1 = min(ig0 + 1, n - 1);
    let ib1 = min(ib0 + 1, n - 1);

    let r = mix(textureLoad(lut_1d, vec2<i32>(ir0, 0), 0).r, textureLoad(lut_1d, vec2<i32>(ir1, 0), 0).r, u.r - f32(ir0));
    let g = mix(textureLoad(lut_1d, vec2<i32>(ig0, 0), 0).g, textureLoad(lut_1d, vec2<i32>(ig1, 0), 0).g, u.g - f32(ig0));
    let b = mix(textureLoad(lut_1d, vec2<i32>(ib0, 0), 0).b, textureLoad(lut_1d, vec2<i32>(ib1, 0), 0).b, u.b - f32(ib0));
    return vec3<f32>(r, g, b);
}

fn sample_tetrahedral_3d(rgb: vec3<f32>, lut_size: f32) -> vec3<f32> {
    let span = max(params.domain_max - params.domain_min, vec3<f32>(1e-6));
    let norm = clamp((rgb - params.domain_min) / span, vec3<f32>(0.0), vec3<f32>(1.0));
    let n = i32(max(lut_size, 2.0));
    let u = norm * f32(n - 1);

    let r0 = min(i32(floor(u.r)), n - 1);
    let g0 = min(i32(floor(u.g)), n - 1);
    let b0 = min(i32(floor(u.b)), n - 1);
    let r1 = min(r0 + 1, n - 1);
    let g1 = min(g0 + 1, n - 1);
    let b1 = min(b0 + 1, n - 1);

    let fr = u.r - f32(r0);
    let fg = u.g - f32(g0);
    let fb = u.b - f32(b0);

    let c000 = textureLoad(lut_3d, vec3<i32>(r0, g0, b0), 0).rgb;
    let c111 = textureLoad(lut_3d, vec3<i32>(r1, g1, b1), 0).rgb;

    if (fr > fg) {
        let c100 = textureLoad(lut_3d, vec3<i32>(r1, g0, b0), 0).rgb;
        if (fg > fb) {
            let c110 = textureLoad(lut_3d, vec3<i32>(r1, g1, b0), 0).rgb;
            return c000 + fr * (c100 - c000) + fg * (c110 - c100) + fb * (c111 - c110);
        }
        if (fr > fb) {
            let c101 = textureLoad(lut_3d, vec3<i32>(r1, g0, b1), 0).rgb;
            return c000 + fr * (c100 - c000) + fb * (c101 - c100) + fg * (c111 - c101);
        }
        let c001 = textureLoad(lut_3d, vec3<i32>(r0, g0, b1), 0).rgb;
        let c101 = textureLoad(lut_3d, vec3<i32>(r1, g0, b1), 0).rgb;
        return c000 + fb * (c001 - c000) + fr * (c101 - c001) + fg * (c111 - c101);
    }

    let c010 = textureLoad(lut_3d, vec3<i32>(r0, g1, b0), 0).rgb;
    if (fr > fb) {
        let c110 = textureLoad(lut_3d, vec3<i32>(r1, g1, b0), 0).rgb;
        return c000 + fg * (c010 - c000) + fr * (c110 - c010) + fb * (c111 - c110);
    }
    if (fg > fb) {
        let c011 = textureLoad(lut_3d, vec3<i32>(r0, g1, b1), 0).rgb;
        return c000 + fg * (c010 - c000) + fb * (c011 - c010) + fr * (c111 - c011);
    }
    let c001 = textureLoad(lut_3d, vec3<i32>(r0, g0, b1), 0).rgb;
    let c011 = textureLoad(lut_3d, vec3<i32>(r0, g1, b1), 0).rgb;
    return c000 + fb * (c001 - c000) + fg * (c011 - c001) + fr * (c111 - c011);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let src = textureLoad(src_tex, coord, 0);
    var graded = src.rgb;
    if (params.mode == 0u) {
        graded = sample_tetrahedral_3d(src.rgb, params.lut_size);
    } else if (params.mode == 1u) {
        graded = sample_lut_1d(src.rgb, params.lut_size);
    }

    let intensity = clamp(params.intensity, 0.0, 1.0);
    var out_rgb = mix(src.rgb, graded, intensity);

    if (params.show_gamut_warning != 0u) {
        let xyz = linear_rec709_to_xyz(srgb_to_linear(out_rgb));
        let target_rgb = xyz_to_target_linear(xyz, params.gamut_target);
        let out_of_gamut =
            target_rgb.r < -1e-4 || target_rgb.g < -1e-4 || target_rgb.b < -1e-4 ||
            target_rgb.r > 1.0001 || target_rgb.g > 1.0001 || target_rgb.b > 1.0001;
        if (out_of_gamut) {
            out_rgb = vec3<f32>(1.0, 0.0, 1.0);
        }
    }

    textureStore(out_tex, coord, vec4<f32>(clamp(out_rgb, vec3<f32>(0.0), vec3<f32>(1.0)), src.a));
}
