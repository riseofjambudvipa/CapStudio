// SPDX-License-Identifier: Apache-2.0

//! E2E tests for M38.4 ITU-R BT.2124 `ICtCp` `ΔE_ITP` skin-tone QC gate.

use capstudio_qa::{
    SKIN_TONE_DELTA_E_ITP_MAX, audit_delta_e_itp_rgba8, compute_delta_e_itp, is_skin_tone_srgb,
    linear_bt2020_to_ictcp,
};

#[test]
fn m38_4_delta_e_itp_zero_for_identical_and_flags_skin_drift() {
    let c1 = linear_bt2020_to_ictcp([120.0, 90.0, 70.0]);
    assert!(compute_delta_e_itp(c1, c1).abs() < 1e-12);

    let skin = [210_u8, 158, 128];
    assert!(is_skin_tone_srgb(skin));
    assert!(!is_skin_tone_srgb([20, 80, 220]));

    let mut ref_img = Vec::with_capacity(16);
    for _ in 0..4 {
        ref_img.extend_from_slice(&[skin[0], skin[1], skin[2], 255]);
    }

    let ok_rep = audit_delta_e_itp_rgba8(
        &ref_img,
        &ref_img,
        2,
        2,
        100.0,
        SKIN_TONE_DELTA_E_ITP_MAX,
    )
    .expect("identical frame");
    assert!(ok_rep.passed);
    assert_eq!(ok_rep.skin_pixel_count, 4);
    assert_eq!(ok_rep.skin_drift_violations, 0);
    assert!(ok_rep.max_skin_delta_e_itp < 1e-9);

    // Shift skin tone heavily toward green -> ΔE_ITP > 3.0 violation
    let mut drifted = ref_img.clone();
    for px in drifted.as_chunks_mut::<4>().0 {
        px[0] = 180;
        px[1] = 190;
        px[2] = 128;
    }
    let bad_rep = audit_delta_e_itp_rgba8(
        &ref_img,
        &drifted,
        2,
        2,
        100.0,
        SKIN_TONE_DELTA_E_ITP_MAX,
    )
    .expect("drifted frame");
    assert!(!bad_rep.passed);
    assert_eq!(bad_rep.skin_drift_violations, 4);
    assert!(bad_rep.max_skin_delta_e_itp > SKIN_TONE_DELTA_E_ITP_MAX);
}
