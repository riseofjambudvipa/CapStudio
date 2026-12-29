// SPDX-License-Identifier: Apache-2.0
// CapStudio M40.1 — 6-Simplex Tetrahedral 3D LUT + 1D Shaper + Oklab Highlight Roll-Off

struct LutEngineParams {
    domain_min: vec3<f32>,
    lut_size: u32,
    domain_max_inv: vec3<f32>,
    shaper_size: u32,
    mix_amount: f32,
    shoulder_knee: f32,
    flags: u32,
    _pad0: u32,
    width: u32,
    height: u32,
    _pad1: u32,
    _pad2: u32,
}

@group(0) @binding(0) var<uniform> params: LutEngineParams;
@group(0) @binding(1) var<storage, read> input_frame: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> lut_3d: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read> shaper_1d: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read_write> output_frame: array<vec4<f32>>;

fn lut_fetch(r: u32, g: u32, b: u32) -> vec3<f32> {
    let n = params.lut_size;
    let idx = r + n * g + n * n * b;
    return lut_3d[idx].rgb;
}

fn eval_shaper(rgb: vec3<f32>) -> vec3<f32> {
    if (params.shaper_size < 2u) {
        return rgb;
    }
    let last = f32(params.shaper_size - 1u);
    let sx = clamp(rgb.x, 0.0, 1.0) * last;
    let sy = clamp(rgb.y, 0.0, 1.0) * last;
    let sz = clamp(rgb.z, 0.0, 1.0) * last;

    let ix = u32(floor(sx));
    let iy = u32(floor(sy));
    let iz = u32(floor(sz));
    let ix1 = min(ix + 1u, params.shaper_size - 1u);
    let iy1 = min(iy + 1u, params.shaper_size - 1u);
    let iz1 = min(iz + 1u, params.shaper_size - 1u);

    let rx = mix(shaper_1d[ix].x, shaper_1d[ix1].x, fract(sx));
    let gy = mix(shaper_1d[iy].y, shaper_1d[iy1].y, fract(sy));
    let bz = mix(shaper_1d[iz].z, shaper_1d[iz1].z, fract(sz));
    return vec3<f32>(rx, gy, bz);
}

fn eval_tetrahedral(u: vec3<f32>) -> vec3<f32> {
    let n = params.lut_size;
    let scaled = clamp(u, vec3<f32>(0.0), vec3<f32>(1.0)) * f32(n - 1u);
    let r0 = u32(floor(scaled.x));
    let g0 = u32(floor(scaled.y));
    let b0 = u32(floor(scaled.z));
    let r1 = min(r0 + 1u, n - 1u);
    let g1 = min(g0 + 1u, n - 1u);
    let b1 = min(b0 + 1u, n - 1u);

    let dr = scaled.x - f32(r0);
    let dg = scaled.y - f32(g0);
    let db = scaled.z - f32(b0);

    let c000 = lut_fetch(r0, g0, b0);
    let c111 = lut_fetch(r1, g1, b1);

    if (dr >= dg) {
        if (dg >= db) {
            return (1.0 - dr) * c000 + (dr - dg) * lut_fetch(r1, g0, b0)
                + (dg - db) * lut_fetch(r1, g1, b0) + db * c111;
        } else if (dr >= db) {
            return (1.0 - dr) * c000 + (dr - db) * lut_fetch(r1, g0, b0)
                + (db - dg) * lut_fetch(r1, g0, b1) + dg * c111;
        } else {
            return (1.0 - db) * c000 + (db - dr) * lut_fetch(r0, g0, b1)
                + (dr - dg) * lut_fetch(r1, g0, b1) + dg * c111;
        }
    } else {
        if (db >= dg) {
            return (1.0 - db) * c000 + (db - dg) * lut_fetch(r0, g0, b1)
                + (dg - dr) * lut_fetch(r0, g1, b1) + dr * c111;
        } else if (db >= dr) {
            return (1.0 - dg) * c000 + (dg - db) * lut_fetch(r0, g1, b0)
                + (db - dr) * lut_fetch(r0, g1, b1) + dr * c111;
        } else {
            return (1.0 - dg) * c000 + (dg - dr) * lut_fetch(r0, g1, b0)
                + (dr - db) * lut_fetch(r1, g1, b0) + db * c111;
        }
    }
}

fn oklab_highlight_rolloff(rgb: vec3<f32>, knee: f32) -> vec3<f32> {
    let c = max(rgb, vec3<f32>(0.0));
    let l = 0.41222147 * c.x + 0.53633254 * c.y + 0.05144599 * c.z;
    let m = 0.21190350 * c.x + 0.68069955 * c.y + 0.10739696 * c.z;
    let s = 0.08830246 * c.x + 0.28171884 * c.y + 0.62997870 * c.z;

    let lc = pow(max(l, 0.0), 1.0 / 3.0);
    let mc = pow(max(m, 0.0), 1.0 / 3.0);
    let sc = pow(max(s, 0.0), 1.0 / 3.0);

    var L = 0.21045426 * lc + 0.79361779 * mc - 0.00407205 * sc;
    var a = 1.97799850 * lc - 2.42859221 * mc + 0.45059371 * sc;
    var b = 0.02590404 * lc + 0.78277177 * mc - 0.80867577 * sc;

    if (L > knee && knee < 0.999) {
        let span = 1.0 - knee;
        let excess = L - knee;
        let L_new = knee + (span * excess) / (span + excess);
        let chroma_scale = clamp((1.0 - L_new) / max(1.0 - knee, 1e-4), 0.15, 1.0);
        L = L_new;
        a = a * chroma_scale;
        b = b * chroma_scale;
    }

    let l2 = L + 0.39633778 * a + 0.21580376 * b;
    let m2 = L - 0.10556135 * a - 0.06385417 * b;
    let s2 = L - 0.08948418 * a - 1.29148555 * b;

    let l3 = l2 * l2 * l2;
    let m3 = m2 * m2 * m2;
    let s3 = s2 * s2 * s2;

    return clamp(
        vec3<f32>(
            4.07674166 * l3 - 3.30771159 * m3 + 0.23096993 * s3,
            -1.26843800 * l3 + 2.60975740 * m3 - 0.34131940 * s3,
            -0.00419609 * l3 - 0.70341861 * m3 + 1.70761470 * s3
        ),
        vec3<f32>(0.0),
        vec3<f32>(1.0)
    );
}

@compute @workgroup_size(8, 8, 1)
fn cs_tetrahedral_lut(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= params.width || gid.y >= params.height) {
        return;
    }
    let idx = gid.y * params.width + gid.x;
    let src = input_frame[idx];

    if ((params.flags & 1u) != 0u || params.mix_amount <= 0.0) {
        output_frame[idx] = src;
        return;
    }

    let shaped = eval_shaper(src.rgb);
    let u = (shaped - params.domain_min) * params.domain_max_inv;
    var graded = eval_tetrahedral(u);
    if ((params.flags & 2u) != 0u) {
        graded = oklab_highlight_rolloff(graded, params.shoulder_knee);
    }
    let blended = mix(src.rgb, graded, clamp(params.mix_amount, 0.0, 1.0));
    output_frame[idx] = vec4<f32>(blended, src.a);
}
