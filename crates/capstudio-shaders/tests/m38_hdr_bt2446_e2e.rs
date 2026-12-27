// SPDX-License-Identifier: Apache-2.0

//! E2E tests for M38.4 ITU-R BT.2446-1 / BT.2408-9 HDR-to-SDR WGSL & CPU oracle.

use capstudio_shaders::{
    BT2408_HDR_REF_WHITE_NITS, HdrBt2446Uniforms, apply_hdr_bt2446_sdr_rgba8,
    bt2446_compress_luma, map_hdr_bt2446_rgb, validate_hdr_bt2446_wgsl,
};

#[test]
fn m38_4_hdr_bt2446_wgsl_validates_and_preserves_0_lsb_bypass() {
    validate_hdr_bt2446_wgsl().expect("naga validate hdr_bt2446_sdr.wgsl");

    let original = vec![
        148, 148, 148, 255, // ~203 nits PQ white
        192, 160, 120, 255, // bright warm highlight
        64, 96, 128, 255,   // midtone
        20, 20, 20, 255,    // shadow
    ];
    let mut bypassed = original.clone();
    let u_bypass = HdrBt2446Uniforms {
        bypass: true,
        ..HdrBt2446Uniforms::default()
    };
    let rep_bypass =
        apply_hdr_bt2446_sdr_rgba8(&mut bypassed, 2, 2, &u_bypass).expect("bypass run");
    assert!(rep_bypass.wgsl_valid);
    assert!(rep_bypass.bypassed);
    assert_eq!(bypassed, original);

    let mut mapped = original.clone();
    let u_active = HdrBt2446Uniforms::default();
    let rep = apply_hdr_bt2446_sdr_rgba8(&mut mapped, 2, 2, &u_active).expect("active run");
    assert!(rep.wgsl_valid);
    assert!(!rep.bypassed);
    assert_eq!(rep.mapped_pixels, 4);
    assert!(rep.peak_sdr_luma > 0.0 && rep.peak_sdr_luma <= 1.0);
    assert!(rep.ref_white_sdr_luma > 0.4 && rep.ref_white_sdr_luma < 0.95);
    assert_ne!(mapped, original);
}

#[test]
fn m38_4_hdr_bt2446_monotonic_luminance_and_bounds() {
    let u = HdrBt2446Uniforms::default();
    let y_dark = bt2446_compress_luma(10.0, &u);
    let y_ref = bt2446_compress_luma(BT2408_HDR_REF_WHITE_NITS, &u);
    let y_peak = bt2446_compress_luma(1000.0, &u);
    assert!(y_dark < y_ref);
    assert!(y_ref < y_peak);
    assert!((y_peak - 1.0).abs() < 1e-4);

    let sdr_white = map_hdr_bt2446_rgb([203.0, 203.0, 203.0], &u);
    assert!((sdr_white[0] - sdr_white[1]).abs() < 0.02);
    assert!((sdr_white[1] - sdr_white[2]).abs() < 0.02);

    let bad = HdrBt2446Uniforms {
        hdr_peak_nits: 50.0,
        ..HdrBt2446Uniforms::default()
    };
    assert!(bad.validate().is_err());
}
