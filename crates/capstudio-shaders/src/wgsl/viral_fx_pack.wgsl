// SPDX-License-Identifier: Apache-2.0
//
// CapStudio Viral Effects FX Pack Compute Shader (M29.3)
// Single-pass integer-coord textureLoad shader covering 10 missing viral creator FX:
// 1) VHS/CRT scanlines + tracking noise   6) Prism / Kaleidoscope fold
// 2) Digital glitch block shift           7) Pixelate / Mosaic censor
// 3) Handheld camera shake (trauma^2)     8) Dreamy soft-focus (Orton)
// 4) Ghost / Echo directional trail       9) Directional RGB chromatic split
// 5) Neon Sobel edge glow                10) Duotone / Posterize + CRT grille

struct ViralFxPackUniforms {
    // x = width, y = height, z = time_sec, w = identity_flag (>0.5 => 0-LSB bypass)
    frame_info: vec4<f32>,
    // x = vhs_amount, y = glitch_amount, z = shake_trauma, w = echo_amount
    fx_a: vec4<f32>,
    // x = neon_amount, y = kaleidoscope_sectors, z = pixelate_block_px, w = dreamy_amount
    fx_b: vec4<f32>,
    // x = rgb_split_px, y = rgb_split_angle_rad, z = posterize_levels, w = seed
    fx_c: vec4<f32>,
    // xyz = neon_tint_rgb, w = crt_grille_amount
    tint_neon: vec4<f32>,
    // xyz = duotone_shadow_rgb, w = unused
    duotone_lo: vec4<f32>,
    // xyz = duotone_highlight_rgb, w = unused
    duotone_hi: vec4<f32>,
}

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var dst_tex: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(2) var<uniform> params: ViralFxPackUniforms;

const PI: f32 = 3.14159265359;
const TAU: f32 = 6.28318530718;

fn pcg_hash_f32(x: u32, y: u32, s: u32) -> f32 {
    var state: u32 = x * 747796405u + y * 2891336453u + s * 1664525u + 2891336453u;
    let word: u32 = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    let h: u32 = (word >> 22u) ^ word;
    return f32(h & 0x00ffffffu) / 16777215.0;
}

fn load_clamped(px: i32, py: i32, w: i32, h: i32) -> vec4<f32> {
    let cx = clamp(px, 0, w - 1);
    let cy = clamp(py, 0, h - 1);
    return textureLoad(src_tex, vec2<i32>(cx, cy), 0);
}

fn sample_bilinear(p: vec2<f32>, w: i32, h: i32) -> vec4<f32> {
    let fx = clamp(p.x, 0.0, f32(w - 1));
    let fy = clamp(p.y, 0.0, f32(h - 1));
    let x0 = i32(floor(fx));
    let y0 = i32(floor(fy));
    let x1 = min(x0 + 1, w - 1);
    let y1 = min(y0 + 1, h - 1);
    let tx = fx - f32(x0);
    let ty = fy - f32(y0);
    let c00 = load_clamped(x0, y0, w, h);
    let c10 = load_clamped(x1, y0, w, h);
    let c01 = load_clamped(x0, y1, w, h);
    let c11 = load_clamped(x1, y1, w, h);
    return mix(mix(c00, c10, tx), mix(c01, c11, tx), ty);
}

fn luma709(rgb: vec3<f32>) -> f32 {
    return dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = i32(params.frame_info.x);
    let h = i32(params.frame_info.y);
    if (i32(gid.x) >= w || i32(gid.y) >= h) {
        return;
    }

    let base_px = textureLoad(src_tex, vec2<i32>(i32(gid.x), i32(gid.y)), 0);
    if (params.frame_info.w > 0.5) {
        textureStore(dst_tex, vec2<i32>(i32(gid.x), i32(gid.y)), base_px);
        return;
    }

    let wf = params.frame_info.x;
    let hf = params.frame_info.y;
    let t = params.frame_info.z;
    let seed = u32(max(params.fx_c.w, 0.0));
    var uv = (vec2<f32>(f32(gid.x), f32(gid.y)) + vec2<f32>(0.5, 0.5)) / vec2<f32>(wf, hf);

    // 3) Camera Shake (Eiserloh trauma^2)
    let trauma = clamp(params.fx_a.z, 0.0, 1.0);
    if (trauma > 0.0) {
        let shake = trauma * trauma;
        let tick = u32(floor(t * 24.0)) + seed;
        let nx = pcg_hash_f32(tick, 11u, seed) * 2.0 - 1.0;
        let ny = pcg_hash_f32(tick, 29u, seed) * 2.0 - 1.0;
        let nr = pcg_hash_f32(tick, 53u, seed) * 2.0 - 1.0;
        let ang = nr * 0.06 * shake;
        let ca = cos(ang);
        let sa = sin(ang);
        let zoom = 1.0 + 0.08 * shake;
        let d = (uv - vec2<f32>(0.5, 0.5)) / zoom;
        uv = vec2<f32>(0.5, 0.5) + vec2<f32>(d.x * ca - d.y * sa, d.x * sa + d.y * ca)
            + vec2<f32>(nx * 0.03 * shake, ny * 0.03 * shake);
    }

    // 6) Prism / Kaleidoscope polar fold
    let sectors = params.fx_b.y;
    if (sectors >= 2.0) {
        let d = uv - vec2<f32>(0.5, 0.5);
        let r = length(d);
        var a = atan2(d.y, d.x) + t * 0.25;
        let wedge = TAU / sectors;
        a = abs(a - wedge * floor(a / wedge) - 0.5 * wedge);
        uv = clamp(vec2<f32>(0.5, 0.5) + vec2<f32>(cos(a), sin(a)) * r, vec2<f32>(0.0), vec2<f32>(1.0));
    }

    // 7) Pixelate / Mosaic censor
    let block_px = params.fx_b.z;
    var p = uv * vec2<f32>(wf, hf) - vec2<f32>(0.5, 0.5);
    if (block_px > 1.0) {
        p = (floor(p / block_px) + vec2<f32>(0.5, 0.5)) * block_px;
    }

    // 2) Digital Glitch block shift
    let glitch = clamp(params.fx_a.y, 0.0, 1.0);
    if (glitch > 0.0) {
        let cell_y = u32(floor(max(p.y, 0.0) / 8.0));
        let t_bucket = u32(floor(t * 15.0)) + seed;
        let h_trig = pcg_hash_f32(cell_y, t_bucket, 7u);
        if (h_trig > 1.0 - glitch * 0.55) {
            let shift = (pcg_hash_f32(cell_y, t_bucket, 19u) * 2.0 - 1.0) * 18.0 * glitch;
            p.x = p.x + shift;
        }
    }

    // 1) VHS / CRT horizontal wave + tracking bar
    let vhs = clamp(params.fx_a.x, 0.0, 1.0);
    if (vhs > 0.0) {
        let wave = sin(uv.y * 40.0 + t * 6.0) * 3.0 * vhs;
        let bar_pos = fract(uv.y + t * 0.2);
        let bar = smoothstep(0.0, 0.08, 1.0 - abs(bar_pos - 0.5) * 2.0);
        let jitter = (pcg_hash_f32(gid.y, u32(floor(t * 30.0)), seed) * 2.0 - 1.0) * 8.0 * bar * vhs;
        p.x = p.x + wave + jitter;
    }

    // 9) Directional RGB Chromatic Split (+ VHS chroma bleed)
    let split_px = max(params.fx_c.x, 0.0) + vhs * 2.5 + glitch * 3.0;
    let split_dir = vec2<f32>(cos(params.fx_c.y), sin(params.fx_c.y));
    var rgb: vec3<f32>;
    if (split_px > 0.0) {
        let r = sample_bilinear(p + split_dir * split_px, w, h).r;
        let g = sample_bilinear(p, w, h).g;
        let b = sample_bilinear(p - split_dir * split_px, w, h).b;
        rgb = vec3<f32>(r, g, b);
    } else {
        rgb = sample_bilinear(p, w, h).rgb;
    }

    // 4) Ghost / Echo directional trail
    let echo = clamp(params.fx_a.w, 0.0, 1.0);
    if (echo > 0.0) {
        var acc = rgb;
        var wsum = 1.0;
        var decay = 0.65 * echo;
        for (var i: i32 = 1; i <= 4; i = i + 1) {
            let tap = sample_bilinear(p - vec2<f32>(f32(i) * 5.0 * echo, 0.0), w, h).rgb;
            acc = acc + tap * decay;
            wsum = wsum + decay;
            decay = decay * 0.65;
        }
        rgb = acc / wsum;
    }

    // 8) Dreamy Soft Focus (Orton screen blend)
    let dreamy = clamp(params.fx_b.w, 0.0, 1.0);
    if (dreamy > 0.0) {
        let r_b = 2.0;
        let blur = (
            sample_bilinear(p + vec2<f32>(-r_b, 0.0), w, h).rgb +
            sample_bilinear(p + vec2<f32>(r_b, 0.0), w, h).rgb +
            sample_bilinear(p + vec2<f32>(0.0, -r_b), w, h).rgb +
            sample_bilinear(p + vec2<f32>(0.0, r_b), w, h).rgb +
            rgb
        ) * 0.2;
        let screened = vec3<f32>(1.0) - (vec3<f32>(1.0) - rgb) * (vec3<f32>(1.0) - blur);
        rgb = mix(rgb, screened, dreamy);
    }

    // 5) Neon Sobel Edge Glow
    let neon = clamp(params.fx_b.x, 0.0, 1.0);
    if (neon > 0.0) {
        let ix = i32(round(p.x));
        let iy = i32(round(p.y));
        let tl = luma709(load_clamped(ix - 1, iy - 1, w, h).rgb);
        let tc = luma709(load_clamped(ix, iy - 1, w, h).rgb);
        let tr = luma709(load_clamped(ix + 1, iy - 1, w, h).rgb);
        let ml = luma709(load_clamped(ix - 1, iy, w, h).rgb);
        let mr = luma709(load_clamped(ix + 1, iy, w, h).rgb);
        let bl = luma709(load_clamped(ix - 1, iy + 1, w, h).rgb);
        let bc = luma709(load_clamped(ix, iy + 1, w, h).rgb);
        let br = luma709(load_clamped(ix + 1, iy + 1, w, h).rgb);
        let gx = -tl + tr - 2.0 * ml + 2.0 * mr - bl + br;
        let gy = tl + 2.0 * tc + tr - bl - 2.0 * bc - br;
        let mag = sqrt(gx * gx + gy * gy);
        let edge = smoothstep(0.15, 0.75, mag);
        rgb = clamp(rgb + params.tint_neon.rgb * (edge * neon), vec3<f32>(0.0), vec3<f32>(1.0));
    }

    // 1b) VHS scanline modulation
    if (vhs > 0.0) {
        let scan = 1.0 - 0.28 * vhs * (0.5 + 0.5 * sin(f32(gid.y) * PI));
        rgb = rgb * scan;
    }

    // 10) Duotone / Posterize + CRT aperture grille
    let levels = params.fx_c.z;
    if (levels >= 2.0) {
        let y_l = luma709(rgb);
        let q = floor(y_l * (levels - 1.0) + 0.5) / (levels - 1.0);
        rgb = mix(params.duotone_lo.rgb, params.duotone_hi.rgb, clamp(q, 0.0, 1.0));
    }
    let grille = clamp(params.tint_neon.w, 0.0, 1.0);
    if (grille > 0.0) {
        let dim = 1.0 - 0.35 * grille;
        let col = gid.x % 3u;
        var gmask = vec3<f32>(dim, dim, 1.0);
        if (col == 0u) {
            gmask = vec3<f32>(1.0, dim, dim);
        } else if (col == 1u) {
            gmask = vec3<f32>(dim, 1.0, dim);
        }
        rgb = rgb * gmask;
    }

    textureStore(
        dst_tex,
        vec2<i32>(i32(gid.x), i32(gid.y)),
        vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), base_px.a),
    );
}
