// SPDX-License-Identifier: Apache-2.0

struct Aces2Uniforms {
    exposure_scale: f32,
    peak_nits: f32,
    chroma_preserve: f32,
    bypass: u32,
}

@group(0) @binding(0)
var<uniform> u_aces2: Aces2Uniforms;

fn aces2_tonescale(x: f32, peak_nits: f32) -> f32 {
    let clamped = max(x, 0.0);
    let m = max(peak_nits / 100.0, 1.0);
    let num = clamped * (clamped + 0.0245786) - 0.000090537;
    let den = clamped * (0.983729 * clamped + 0.4329510) + 0.238081;
    let mapped = clamp(num / max(den, 1e-6), 0.0, 1.0);
    return clamp(mapped * m / (1.0 + mapped * (m - 1.0)), 0.0, 1.0);
}

@fragment
fn fs_aces2_output(@location(0) rgb_in: vec3<f32>) -> @location(0) vec4<f32> {
    if (u_aces2.bypass != 0u) {
        return vec4<f32>(rgb_in, 1.0);
    }
    let scaled = max(rgb_in * u_aces2.exposure_scale, vec3<f32>(0.0));
    let luma = dot(scaled, vec3<f32>(0.2126, 0.7152, 0.0722));
    let mapped_luma = aces2_tonescale(luma, u_aces2.peak_nits);
    let ratio = mapped_luma / max(luma, 1e-6);
    let per_channel = vec3<f32>(
        aces2_tonescale(scaled.r, u_aces2.peak_nits),
        aces2_tonescale(scaled.g, u_aces2.peak_nits),
        aces2_tonescale(scaled.b, u_aces2.peak_nits),
    );
    let luma_preserved = clamp(scaled * ratio, vec3<f32>(0.0), vec3<f32>(1.0));
    let out_rgb = mix(per_channel, luma_preserved, clamp(u_aces2.chroma_preserve, 0.0, 1.0));
    return vec4<f32>(out_rgb, 1.0);
}
