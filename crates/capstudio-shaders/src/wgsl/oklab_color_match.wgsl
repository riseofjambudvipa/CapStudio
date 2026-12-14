// SPDX-License-Identifier: Apache-2.0
// CapStudio Oklab Monge-Kantorovich Linear (MKL) Color Match Compute Shader

struct OklabColorMatchUniforms {
    src_mean: vec4<f32>,
    dst_mean: vec4<f32>,
    mkl_row0: vec4<f32>,
    mkl_row1: vec4<f32>,
    mkl_row2: vec4<f32>,
    strength: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
};

@group(0) @binding(0) var<uniform> params: OklabColorMatchUniforms;
@group(0) @binding(1) var src_tex: texture_2d<f32>;
@group(0) @binding(2) var out_tex: texture_storage_2d<rgba8unorm, write>;

fn linear_srgb_to_oklab(c: vec3<f32>) -> vec3<f32> {
    let l = 0.4122214708 * c.r + 0.5363325363 * c.g + 0.0514459929 * c.b;
    let m = 0.2119034982 * c.r + 0.6806995451 * c.g + 0.1073969566 * c.b;
    let s = 0.0883024619 * c.r + 0.2817188376 * c.g + 0.6299787005 * c.b;

    let l_ = pow(max(l, 0.0), 1.0 / 3.0);
    let m_ = pow(max(m, 0.0), 1.0 / 3.0);
    let s_ = pow(max(s, 0.0), 1.0 / 3.0);

    return vec3<f32>(
        0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
        1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
        0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_,
    );
}

fn oklab_to_linear_srgb(lab: vec3<f32>) -> vec3<f32> {
    let l_ = lab.x + 0.3963377774 * lab.y + 0.2158037573 * lab.z;
    let m_ = lab.x - 0.1055613458 * lab.y - 0.0638541728 * lab.z;
    let s_ = lab.x - 0.0894841775 * lab.y - 1.2914855480 * lab.z;

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    return vec3<f32>(
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
    );
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = textureDimensions(out_tex);
    if (gid.x >= dims.x || gid.y >= dims.y) {
        return;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let px = textureLoad(src_tex, coord, 0);
    let lab = linear_srgb_to_oklab(px.rgb);

    let centered = lab - params.src_mean.xyz;
    let transferred = vec3<f32>(
        dot(params.mkl_row0.xyz, centered),
        dot(params.mkl_row1.xyz, centered),
        dot(params.mkl_row2.xyz, centered),
    ) + params.dst_mean.xyz;

    let blended_lab = mix(lab, transferred, clamp(params.strength, 0.0, 1.0));
    let out_rgb = clamp(oklab_to_linear_srgb(blended_lab), vec3<f32>(0.0), vec3<f32>(1.0));
    textureStore(out_tex, coord, vec4<f32>(out_rgb, px.a));
}
