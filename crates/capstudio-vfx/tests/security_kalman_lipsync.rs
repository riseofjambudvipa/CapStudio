// SPDX-License-Identifier: Apache-2.0
// Positive & negative regression tests for Kalman histogram overflow and MuseTalk license allowlist.

use capstudio_vfx::kalman_math::extract_luma_hist16;
use capstudio_vfx::validate_musetalk_license;

#[test]
fn luma_hist16_computes_valid_frame_and_guards_dimension_overflow() {
    // Positive: 2x2 RGBA8 mid-gray frame.
    let rgba = vec![128_u8; 2 * 2 * 4];
    let hist = extract_luma_hist16(&rgba, 2, 2, 0, 0, 2, 2);
    let sum: f64 = hist.iter().sum();
    assert!((sum - 1.0).abs() < 1e-6);

    // Negative: u32::MAX x u32::MAX must not overflow or panic.
    let overflow_hist = extract_luma_hist16(&rgba, u32::MAX, u32::MAX, 0, 0, 2, 2);
    assert_eq!(overflow_hist, [0.0_f64; 16]);
}

#[test]
fn musetalk_license_allows_approved_family_and_blocks_unlisted_or_copyleft() {
    // Positive: approved MuseTalk model under MIT.
    let ok = validate_musetalk_license("musetalk-v1.5", "MIT");
    assert!(ok.is_ok());

    // Negative 1: unlisted third-party model claiming MIT must be rejected.
    assert!(validate_musetalk_license("mystery-lipsync-v2", "MIT").is_err());
    // Negative 2: copyleft token embedded in model_id must be rejected.
    assert!(validate_musetalk_license("musetalk-gpl-fork", "MIT").is_err());
}
