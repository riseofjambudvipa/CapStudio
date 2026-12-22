// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for M23.2: bidirectional Adobe `.cube` v1.0 parser/serializer,
//! 6-tetrahedra simplex 3D LUT interpolation, WGSL naga validation, and CIE xy/u'v'
//! 64x64 histogram + Rec.709 / Display-P3 / Rec.2020 gamut violation checks.

use capstudio_shaders::{
    CIE_HIST_DIM, CubeLutDocument, CubeLutKind, GamutSpace, LutCubeCieRequest,
    compute_cie_histogram, is_xyz_out_of_gamut, lut_cube_cie_report_to_json, run_lut_cube_cie,
    validate_lut_tetrahedral_cie_wgsl,
};

fn build_linear_gain_3d_cube(size: usize, gain: [f32; 3], title: &str) -> String {
    let mut s = format!("TITLE \"{title}\"\nLUT_3D_SIZE {size}\nDOMAIN_MIN 0.0 0.0 0.0\nDOMAIN_MAX 1.0 1.0 1.0\n");
    let denom = (size - 1) as f32;
    for b in 0..size {
        for g in 0..size {
            for r in 0..size {
                let rv = (r as f32 / denom) * gain[0];
                let gv = (g as f32 / denom) * gain[1];
                let bv = (b as f32 / denom) * gain[2];
                s.push_str(&format!("{rv:.6} {gv:.6} {bv:.6}\n"));
            }
        }
    }
    s
}

#[test]
fn wgsl_lut_tetrahedral_cie_validates_in_naga() {
    validate_lut_tetrahedral_cie_wgsl().expect("naga validation must pass");
}

#[test]
fn cube_1d_and_3d_roundtrip_parse_serialize_reparse() {
    // 1D LUT roundtrip
    let cube_1d = "\
# Comment line
TITLE \"Warm 1D\"
LUT_1D_SIZE 4
DOMAIN_MIN 0.0 0.0 0.0
DOMAIN_MAX 1.0 1.0 1.0
0.000000 0.000000 0.000000
0.350000 0.320000 0.280000
0.700000 0.650000 0.600000
1.000000 0.960000 0.900000
";
    let parsed_1d = CubeLutDocument::parse_cube(cube_1d).expect("parse 1D cube");
    assert_eq!(parsed_1d.kind, CubeLutKind::Lut1D);
    assert_eq!(parsed_1d.size, 4);
    assert_eq!(parsed_1d.title.as_deref(), Some("Warm 1D"));
    let ser_1d = parsed_1d.to_cube_string().expect("serialize 1D");
    let reparsed_1d = CubeLutDocument::parse_cube(&ser_1d).expect("reparse 1D");
    assert_eq!(parsed_1d, reparsed_1d);

    // 3D LUT roundtrip
    let cube_3d = build_linear_gain_3d_cube(5, [1.0, 1.0, 1.0], "Identity 5");
    let parsed_3d = CubeLutDocument::parse_cube(&cube_3d).expect("parse 3D cube");
    assert_eq!(parsed_3d.kind, CubeLutKind::Lut3D);
    assert_eq!(parsed_3d.size, 5);
    assert_eq!(parsed_3d.data.len(), 125);
    let ser_3d = parsed_3d.to_cube_string().expect("serialize 3D");
    let reparsed_3d = CubeLutDocument::parse_cube(&ser_3d).expect("reparse 3D");
    assert_eq!(parsed_3d, reparsed_3d);
}

#[test]
fn tetrahedral_3d_interpolation_is_exact_on_identity_and_linear_gain() {
    let identity_text = build_linear_gain_3d_cube(4, [1.0, 1.0, 1.0], "Identity");
    let identity = CubeLutDocument::parse_cube(&identity_text).expect("parse identity");
    let gain = [0.85, 1.10, 0.65];
    let gain_text = build_linear_gain_3d_cube(4, gain, "Linear Gain");
    let gain_lut = CubeLutDocument::parse_cube(&gain_text).expect("parse gain");

    // Probe all 6 simplex orderings of (fr, fg, fb).
    let probes = [
        [0.80, 0.45, 0.15], // r > g > b
        [0.80, 0.15, 0.45], // r > b > g
        [0.45, 0.15, 0.80], // b > r > g
        [0.45, 0.80, 0.15], // g > r > b
        [0.15, 0.80, 0.45], // g > b > r
        [0.15, 0.45, 0.80], // b > g > r
    ];
    for p in probes {
        let out_id = identity.sample_tetrahedral_3d(p);
        let out_g = gain_lut.sample_tetrahedral_3d(p);
        for c in 0..3 {
            assert!((out_id[c] - p[c]).abs() <= 1e-5, "identity err at {p:?}");
            assert!((out_g[c] - p[c] * gain[c]).abs() <= 1e-5, "gain err at {p:?}");
        }
    }
}

#[test]
fn cie_histograms_sum_correctly_and_detect_gamut_violations() {
    let samples = vec![
        [0.5, 0.5, 0.5],
        [0.2, 0.8, 0.3],
        [0.9, 0.1, 0.1],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 0.0],
    ];
    let hist = compute_cie_histogram(&samples, true);
    assert_eq!(hist.bins, CIE_HIST_DIM);
    assert_eq!(hist.xy_bins.len(), CIE_HIST_DIM * CIE_HIST_DIM);
    assert_eq!(hist.uv_prime_bins.len(), CIE_HIST_DIM * CIE_HIST_DIM);
    let xy_sum: u64 = hist.xy_bins.iter().map(|&v| u64::from(v)).sum();
    let uv_sum: u64 = hist.uv_prime_bins.iter().map(|&v| u64::from(v)).sum();
    assert_eq!(xy_sum, samples.len() as u64);
    assert_eq!(uv_sum, samples.len() as u64);
    assert_eq!(hist.rec709_violations, 0);
    assert_eq!(hist.rec2020_violations, 0);

    // Wide-gamut XYZ sample inside Rec.2020 but outside Rec.709 (pure Rec.2020 red primary).
    let rec2020_red_xyz = [0.636958, 0.262700, 0.0];
    assert!(is_xyz_out_of_gamut(rec2020_red_xyz, GamutSpace::Rec709));
    assert!(!is_xyz_out_of_gamut(rec2020_red_xyz, GamutSpace::Rec2020));

    // Negative channel sample triggers Rec.709 violation via linear matrix check.
    let wide_hist = compute_cie_histogram(&[[1.2, -0.05, 0.2]], false);
    assert_eq!(wide_hist.rec709_violations, 1);
}

#[test]
fn malformed_cube_inputs_are_rejected() {
    // Missing size header
    assert!(CubeLutDocument::parse_cube("0.0 0.0 0.0\n").is_err());
    // Sample count mismatch
    assert!(CubeLutDocument::parse_cube("LUT_1D_SIZE 3\n0.0 0.0 0.0\n1.0 1.0 1.0\n").is_err());
    // Conflicting 1D and 3D headers
    assert!(CubeLutDocument::parse_cube("LUT_1D_SIZE 2\nLUT_3D_SIZE 2\n").is_err());
    // Invalid domain min >= max
    assert!(CubeLutDocument::parse_cube(
        "LUT_1D_SIZE 2\nDOMAIN_MIN 1.0 0.0 0.0\nDOMAIN_MAX 0.0 1.0 1.0\n0 0 0\n1 1 1\n"
    ).is_err());
    // Out-of-range sizes
    assert!(CubeLutDocument::parse_cube("LUT_1D_SIZE 1\n0 0 0\n").is_err());
    assert!(CubeLutDocument::parse_cube("LUT_3D_SIZE 1\n0 0 0\n").is_err());
    // Bad row arity
    assert!(CubeLutDocument::parse_cube("LUT_1D_SIZE 2\n0.0 0.0\n1.0 1.0 1.0\n").is_err());
}

#[test]
fn run_lut_cube_cie_and_json_export_work() {
    let req = LutCubeCieRequest {
        cube_text: build_linear_gain_3d_cube(2, [1.0, 1.0, 1.0], "FFI Test"),
        samples: vec![[0.25, 0.5, 0.75]],
        input_is_srgb: true,
    };
    let report = run_lut_cube_cie(&req).expect("run_lut_cube_cie");
    let json = lut_cube_cie_report_to_json(&report);
    assert!(json.contains("\"title\":\"FFI Test\""));
    assert!(json.contains("\"kind\":\"lut3d\""));
    assert!(json.contains("\"total_samples\":1"));
}
