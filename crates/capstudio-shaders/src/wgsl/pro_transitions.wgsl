// SPDX-License-Identifier: Apache-2.0
// CapStudio M30.1 — 8 Pro Linear-Light GPU Transitions (48-byte uniform layout).

struct ProTransitionUniforms {
    progress: f32,
    dir_x: f32,
    dir_y: f32,
    intensity: f32,
    feather: f32,
    aspect: f32,
    seed: f32,
    softness: f32,
    param0: f32,
    param1: f32,
    kind: u32,
    _pad: u32,
};

@group(0) @binding(0) var<uniform> params: ProTransitionUniforms;
@group(0) @binding(1) var tex_a: texture_2d<f32>;
@group(0) @binding(2) var tex_b: texture_2d<f32>;
@group(0) @binding(3) var out_tex: texture_storage_2d<rgba8unorm, write>;

const PI: f32 = 3.14159265359;

fn srgb_to_linear_channel(c: f32) -> f32 {
    let x = clamp(c, 0.0, 1.0);
    if (x <= 0.04045) {
        return x / 12.92;
    }
    return pow((x + 0.055) / 1.055, 2.4);
}

fn linear_to_srgb_channel(c: f32) -> f32 {
    let x = clamp(c, 0.0, 1.0);
    if (x <= 0.0031308) {
        return x * 12.92;
    }
    return 1.055 * pow(x, 1.0 / 2.4) - 0.055;
}

fn srgb_to_linear_rgba(c: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(
        srgb_to_linear_channel(c.r),
        srgb_to_linear_channel(c.g),
        srgb_to_linear_channel(c.b),
        clamp(c.a, 0.0, 1.0),
    );
}

fn linear_to_srgb_rgba(c: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(
        linear_to_srgb_channel(c.r),
        linear_to_srgb_channel(c.g),
        linear_to_srgb_channel(c.b),
        clamp(c.a, 0.0, 1.0),
    );
}

fn luma_bt709(c: vec4<f32>) -> f32 {
    return 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
}

fn hash21(p: vec2<f32>) -> f32 {
    let h = dot(p, vec2<f32>(127.1, 311.7));
    return fract(sin(h) * 43758.5453123);
}

fn value_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (vec2<f32>(3.0, 3.0) - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn sample_linear_a(uv: vec2<f32>, dims: vec2<i32>) -> vec4<f32> {
    let cu = clamp(uv.x, 0.0, 1.0) * f32(dims.x - 1);
    let cv = clamp(uv.y, 0.0, 1.0) * f32(dims.y - 1);
    let x0 = i32(floor(cu));
    let y0 = i32(floor(cv));
    let x1 = min(x0 + 1, dims.x - 1);
    let y1 = min(y0 + 1, dims.y - 1);
    let fx = cu - f32(x0);
    let fy = cv - f32(y0);
    let c00 = srgb_to_linear_rgba(textureLoad(tex_a, vec2<i32>(x0, y0), 0));
    let c10 = srgb_to_linear_rgba(textureLoad(tex_a, vec2<i32>(x1, y0), 0));
    let c01 = srgb_to_linear_rgba(textureLoad(tex_a, vec2<i32>(x0, y1), 0));
    let c11 = srgb_to_linear_rgba(textureLoad(tex_a, vec2<i32>(x1, y1), 0));
    return mix(mix(c00, c10, fx), mix(c01, c11, fx), fy);
}

fn sample_linear_b(uv: vec2<f32>, dims: vec2<i32>) -> vec4<f32> {
    let cu = clamp(uv.x, 0.0, 1.0) * f32(dims.x - 1);
    let cv = clamp(uv.y, 0.0, 1.0) * f32(dims.y - 1);
    let x0 = i32(floor(cu));
    let y0 = i32(floor(cv));
    let x1 = min(x0 + 1, dims.x - 1);
    let y1 = min(y0 + 1, dims.y - 1);
    let fx = cu - f32(x0);
    let fy = cv - f32(y0);
    let c00 = srgb_to_linear_rgba(textureLoad(tex_b, vec2<i32>(x0, y0), 0));
    let c10 = srgb_to_linear_rgba(textureLoad(tex_b, vec2<i32>(x1, y0), 0));
    let c01 = srgb_to_linear_rgba(textureLoad(tex_b, vec2<i32>(x0, y1), 0));
    let c11 = srgb_to_linear_rgba(textureLoad(tex_b, vec2<i32>(x1, y1), 0));
    return mix(mix(c00, c10, fx), mix(c01, c11, fx), fy);
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let udims = textureDimensions(tex_a);
    if (gid.x >= udims.x || gid.y >= udims.y) {
        return;
    }
    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    let dims = vec2<i32>(i32(udims.x), i32(udims.y));

    if (params.progress <= 0.0) {
        textureStore(out_tex, coord, textureLoad(tex_a, coord, 0));
        return;
    }
    if (params.progress >= 1.0) {
        textureStore(out_tex, coord, textureLoad(tex_b, coord, 0));
        return;
    }

    let t = clamp(params.progress, 0.0, 1.0);
    let uv = vec2<f32>(
        (f32(gid.x) + 0.5) / f32(udims.x),
        (f32(gid.y) + 0.5) / f32(udims.y),
    );
    let center = vec2<f32>(0.5, 0.5);
    var out_lin = vec4<f32>(0.0, 0.0, 0.0, 1.0);

    switch (params.kind) {
        case 0u: {
            // ZoomThrough
            let scale_a = 1.0 + t * t * 3.0 * params.intensity;
            let scale_b = mix(0.35, 1.0, smoothstep(0.0, 1.0, t));
            let uv_a = (uv - center) / scale_a + center;
            let uv_b = (uv - center) / max(scale_b, 0.05) + center;
            let ca = sample_linear_a(uv_a, dims);
            let cb = sample_linear_b(uv_b, dims);
            out_lin = mix(ca, cb, smoothstep(0.25, 0.85, t));
        }
        case 1u: {
            // GlitchCut
            let env = sin(t * PI) * params.intensity;
            let band = floor(uv.y * 24.0);
            let jitter = (hash21(vec2<f32>(band, params.seed + floor(t * 16.0))) - 0.5) * 0.14 * env;
            let shift = 0.025 * env;
            let uv_base = vec2<f32>(uv.x + jitter, uv.y);
            if (t < 0.5) {
                let r = sample_linear_a(uv_base + vec2<f32>(shift, 0.0), dims).r;
                let g = sample_linear_a(uv_base, dims).g;
                let b = sample_linear_a(uv_base - vec2<f32>(shift, 0.0), dims).b;
                let a = sample_linear_a(uv_base, dims).a;
                out_lin = vec4<f32>(r, g, b, a);
            } else {
                let r = sample_linear_b(uv_base + vec2<f32>(shift, 0.0), dims).r;
                let g = sample_linear_b(uv_base, dims).g;
                let b = sample_linear_b(uv_base - vec2<f32>(shift, 0.0), dims).b;
                let a = sample_linear_b(uv_base, dims).a;
                out_lin = vec4<f32>(r, g, b, a);
            }
        }
        case 2u: {
            // LumaMatteWipe
            let ca = sample_linear_a(uv, dims);
            let cb = sample_linear_b(uv, dims);
            let luma = luma_bt709(ca);
            let f = max(params.feather + params.softness * 0.15, 0.0001);
            let mask = smoothstep(t - f, t + f, luma);
            out_lin = mix(cb, ca, mask);
        }
        case 3u: {
            // LightLeakFlash
            let ca = sample_linear_a(uv, dims);
            let cb = sample_linear_b(uv, dims);
            let base = mix(ca, cb, smoothstep(0.3, 0.7, t));
            let s = sin(t * PI);
            let env = s * s * params.intensity;
            let warm = vec3<f32>(1.0, 0.62 + 0.25 * clamp(params.param0, 0.0, 1.0), 0.22);
            let grad = 0.55 + 0.45 * (1.0 - uv.x);
            out_lin = vec4<f32>(base.rgb + warm * env * grad, base.a);
        }
        case 4u: {
            // SpinSwirl
            let d = uv - center;
            let ad = vec2<f32>(d.x * params.aspect, d.y);
            let r = clamp(length(ad), 0.0, 1.0);
            let max_ang = max(params.param0, PI);
            let theta = (1.0 - r) * sin(t * PI) * max_ang * params.intensity;
            let ca_ang = cos(theta);
            let sa_ang = sin(theta);
            let rot_a = vec2<f32>((ad.x * ca_ang - ad.y * sa_ang) / params.aspect, ad.x * sa_ang + ad.y * ca_ang) + center;
            let rot_b = vec2<f32>((ad.x * ca_ang + ad.y * sa_ang) / params.aspect, -ad.x * sa_ang + ad.y * ca_ang) + center;
            out_lin = mix(sample_linear_a(rot_a, dims), sample_linear_b(rot_b, dims), smoothstep(0.0, 1.0, t));
        }
        case 5u: {
            // SplitSlide
            let bands = max(2.0, floor(params.param1 + 0.5));
            let idx = floor(uv.y * bands);
            let sign_dir = select(-1.0, 1.0, (u32(idx) % 2u) == 0u);
            let ease = smoothstep(0.0, 1.0, t);
            let uv_a = vec2<f32>(uv.x + sign_dir * ease, uv.y);
            let uv_b = vec2<f32>(uv.x - sign_dir * (1.0 - ease), uv.y);
            if (uv_a.x >= 0.0 && uv_a.x <= 1.0) {
                out_lin = sample_linear_a(uv_a, dims);
            } else {
                out_lin = sample_linear_b(uv_b, dims);
            }
        }
        case 6u: {
            // InkBleed
            let ca = sample_linear_a(uv, dims);
            let cb = sample_linear_b(uv, dims);
            let n = value_noise(uv * 6.0 + vec2<f32>(params.seed, params.seed * 0.5));
            let dist = length(uv - center) * 1.4142135;
            let field = 0.55 * dist + 0.45 * n;
            let f = max(params.feather + 0.05 * params.softness, 0.0001);
            let edge = t * 1.15;
            let m = smoothstep(edge - f, edge + f, field);
            let rim = 1.0 - abs(2.0 * m - 1.0);
            let blended = mix(cb, ca, m);
            out_lin = vec4<f32>(blended.rgb * (1.0 - 0.18 * rim * params.intensity), blended.a);
        }
        default: {
            // MatchCut (7u)
            let env = sin(t * PI) * 0.08 * params.intensity;
            let uv_z = (uv - center) / (1.0 + env) + center;
            let ca = sample_linear_a(uv_z, dims);
            let cb = sample_linear_b(uv_z, dims);
            let diff = abs(luma_bt709(ca) - luma_bt709(cb));
            let weight = clamp(smoothstep(0.0, 1.0, t) + (0.5 - diff) * 0.15 * sin(t * PI), 0.0, 1.0);
            out_lin = mix(ca, cb, weight);
        }
    }

    textureStore(out_tex, coord, linear_to_srgb_rgba(out_lin));
}
