// SPDX-License-Identifier: Apache-2.0

use capstudio_shaders::tetrahedral_lut::{
    TetrahedralLut3D, TetrahedralLutConfig, apply_tetrahedral_lut_rgba8,
};

#[test]
fn tetrahedral_lut_rejects_malformed_size_and_truncated_table() {
    let rgba = [120_u8, 80, 200, 255];
    let cfg = TetrahedralLutConfig::default();

    // Positive: valid 2x2x2 identity LUT succeeds.
    let valid_lut = TetrahedralLut3D::identity(2).expect("2x2x2 identity LUT");
    let ok = apply_tetrahedral_lut_rgba8(&rgba, &valid_lut, cfg).expect("valid LUT should succeed");
    assert_eq!(ok.len(), 4);

    // Negative 1: size == 0 must return Err instead of underflow panic.
    let zero_lut = TetrahedralLut3D {
        title: "bad-zero".to_owned(),
        size: 0,
        domain_min: [0.0; 3],
        domain_max: [1.0; 3],
        shaper_1d: vec![],
        table: vec![],
    };
    assert!(apply_tetrahedral_lut_rgba8(&rgba, &zero_lut, cfg).is_err());

    // Negative 2: truncated table must return Err instead of OOB panic.
    let truncated = TetrahedralLut3D {
        title: "bad-trunc".to_owned(),
        size: 4,
        domain_min: [0.0; 3],
        domain_max: [1.0; 3],
        shaper_1d: vec![],
        table: vec![[0.0; 3]; 3],
    };
    assert!(apply_tetrahedral_lut_rgba8(&rgba, &truncated, cfg).is_err());
}
