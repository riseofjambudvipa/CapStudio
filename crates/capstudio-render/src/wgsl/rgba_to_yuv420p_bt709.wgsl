// SPDX-License-Identifier: Apache-2.0
// CapStudio TV-Range BT.709 RGBA8 -> Planar YUV420p (I420) Compute Shader
// Luma Y in [16, 235], Chroma Cb/Cr in [16, 240] (ITU-R BT.709 studio swing).

struct Yuv420Params {
    width: u32,
    height: u32,
    chroma_width: u32,
    chroma_height: u32,
};

@group(0) @binding(0) var<uniform> params: Yuv420Params;
@group(0) @binding(1) var<storage, read> rgba_pixels: array<u32>;
@group(0) @binding(2) var<storage, read_write> y_plane: array<u32>;
@group(0) @binding(3) var<storage, read_write> u_plane: array<u32>;
@group(0) @binding(4) var<storage, read_write> v_plane: array<u32>;

fn unpack_rgba8_rgb(packed: u32) -> vec3<f32> {
    let r = f32(packed & 0xffu) / 255.0;
    let g = f32((packed >> 8u) & 0xffu) / 255.0;
    let b = f32((packed >> 16u) & 0xffu) / 255.0;
    return vec3<f32>(r, g, b);
}

fn rgb_to_bt709_y_tv(rgb: vec3<f32>) -> u32 {
    let y_norm = 0.2126 * rgb.x + 0.7152 * rgb.y + 0.0722 * rgb.z;
    let y_tv = clamp(round(16.0 + 219.0 * y_norm), 16.0, 235.0);
    return u32(y_tv);
}

fn rgb_to_bt709_cbcr_tv(rgb: vec3<f32>) -> vec2<u32> {
    let cb_norm = -0.1145721 * rgb.x - 0.3854279 * rgb.y + 0.5 * rgb.z;
    let cr_norm = 0.5 * rgb.x - 0.4541529 * rgb.y - 0.0458471 * rgb.z;
    let cb_tv = clamp(round(128.0 + 224.0 * cb_norm), 16.0, 240.0);
    let cr_tv = clamp(round(128.0 + 224.0 * cr_norm), 16.0, 240.0);
    return vec2<u32>(u32(cb_tv), u32(cr_tv));
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.chroma_width || gid.y >= params.chroma_height) {
        return;
    }

    let x0 = gid.x * 2u;
    let y0 = gid.y * 2u;
    let x1 = x0 + 1u;
    let y1 = y0 + 1u;

    let idx00 = y0 * params.width + x0;
    let idx10 = y0 * params.width + x1;
    let idx01 = y1 * params.width + x0;
    let idx11 = y1 * params.width + x1;

    let rgb00 = unpack_rgba8_rgb(rgba_pixels[idx00]);
    let rgb10 = unpack_rgba8_rgb(rgba_pixels[idx10]);
    let rgb01 = unpack_rgba8_rgb(rgba_pixels[idx01]);
    let rgb11 = unpack_rgba8_rgb(rgba_pixels[idx11]);

    y_plane[idx00] = rgb_to_bt709_y_tv(rgb00);
    y_plane[idx10] = rgb_to_bt709_y_tv(rgb10);
    y_plane[idx01] = rgb_to_bt709_y_tv(rgb01);
    y_plane[idx11] = rgb_to_bt709_y_tv(rgb11);

    let avg_rgb = (rgb00 + rgb10 + rgb01 + rgb11) * 0.25;
    let cbcr = rgb_to_bt709_cbcr_tv(avg_rgb);
    let c_idx = gid.y * params.chroma_width + gid.x;
    u_plane[c_idx] = cbcr.x;
    v_plane[c_idx] = cbcr.y;
}
