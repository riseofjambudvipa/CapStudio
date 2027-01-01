// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and negative tests for Prompt-to-Mask behind-subject
//! caption & selective grade compositing.

use capstudio_vfx::prompt_mask_composite::{
    PromptMaskCompositeRequest, composite_behind_subject_rgba8, validate_mask_composite_firewall,
};

#[test]
fn positive_behind_subject_occludes_caption_under_foreground_and_grades_bg() {
    let req = PromptMaskCompositeRequest {
        width: 4,
        height: 4,
        bg_desaturate: 1.0,
        bg_gain: 0.5,
        subject_gain: 1.0,
        caption_opacity: 1.0,
        feather_radius: 0,
        bypass: false,
        ..PromptMaskCompositeRequest::default()
    };
    let mut frame = vec![0u8; 4 * 4 * 4];
    for px in frame.as_chunks_mut::<4>().0 {
        px.copy_from_slice(&[200, 40, 40, 255]);
    }
    // Left 2 columns = foreground subject (255), right 2 columns = background (0).
    let mut matte = vec![0u8; 16];
    for y in 0..4 {
        matte[y * 4] = 255;
        matte[y * 4 + 1] = 255;
    }
    // Bright cyan caption plate across entire frame.
    let mut caption = vec![0u8; 4 * 4 * 4];
    for px in caption.as_chunks_mut::<4>().0 {
        px.copy_from_slice(&[0, 240, 240, 255]);
    }

    let report = composite_behind_subject_rgba8(&req, &frame, &matte, &caption)
        .expect("valid composite");
    assert!(!report.is_zero_lsb_bypass);
    assert!(report.ram_within_mobile_cap);
    assert!((report.foreground_coverage_ratio - 0.5).abs() < 1e-4);
    assert_eq!(report.caption_occluded_pixels, 8);
    assert_eq!(report.output_sha256.len(), 64);

    // Foreground pixel (0,0) preserves subject red, occluding cyan caption.
    assert_eq!(&report.output_rgba8[0..4], &[200, 40, 40, 255]);
    // Background pixel (2,0) shows behind-subject cyan caption plate cleanly.
    assert_eq!(&report.output_rgba8[8..12], &[0, 240, 240, 255]);
}

#[test]
fn positive_zero_lsb_bypass_is_bit_exact() {
    let req = PromptMaskCompositeRequest {
        width: 4,
        height: 4,
        bypass: true,
        ..PromptMaskCompositeRequest::default()
    };
    let frame: Vec<u8> = (0..64u8).collect();
    let matte = vec![128u8; 16];
    let caption = vec![255u8; 64];

    let report = composite_behind_subject_rgba8(&req, &frame, &matte, &caption)
        .expect("bypass must succeed");
    assert!(report.is_zero_lsb_bypass);
    assert_eq!(report.output_rgba8, frame);
}

#[test]
fn negative_firewall_blocks_edgesam_gpl_nc_unlisted_homoglyphs_and_ram_overflow() {
    for (m, l, ram) in [
        ("edgesam-3x-int8", "Apache-2.0", 64),
        ("sam-hq-tiny", "Apache-2.0", 64),
        ("sam2.1-hiera-tiny-int8", "S-Lab-1.0", 64),
        ("sam2.1-hiera-tiny-int8", "GPL-3.0", 64),
        ("sam2.1-hiera-tiny-int8", "CC-BY-NC-4.0", 64),
        ("unknown-custom-seg", "Apache-2.0", 64),
        ("sam2.1-hiera-tiny\u{200B}", "Apache-2.0", 64),
        ("sam2.1-hiera-tiny-int8", "Apache-2.0", 256),
    ] {
        assert!(
            validate_mask_composite_firewall(m, l, ram).is_err(),
            "expected firewall block for ({m}, {l}, {ram})"
        );
    }
}

#[test]
fn negative_rejects_bad_buffers_and_out_of_range_grade_params() {
    let bad_gain = PromptMaskCompositeRequest {
        bg_gain: 4.0,
        ..PromptMaskCompositeRequest::default()
    };
    assert!(composite_behind_subject_rgba8(&bad_gain, &[0; 1024], &[0; 256], &[0; 1024]).is_err());

    let ok_req = PromptMaskCompositeRequest {
        width: 4,
        height: 4,
        ..PromptMaskCompositeRequest::default()
    };
    // Mismatched matte length fails closed.
    assert!(composite_behind_subject_rgba8(&ok_req, &[0; 64], &[0; 8], &[0; 64]).is_err());
}
