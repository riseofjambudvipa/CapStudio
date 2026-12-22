// SPDX-License-Identifier: Apache-2.0

//! E2E tests for dynamic HDR10+ (SMPTE ST 2094-40) ITU-T T.35 metadata framing.

use capstudio_container::{
    ContainerError, HDR10PLUS_APP_ID, HDR10PLUS_APP_VERSION, HDR10PLUS_COUNTRY_CODE,
    HDR10PLUS_PROVIDER_CODE, HDR10PLUS_PROVIDER_ORIENTED_CODE, Hdr10PlusMetadata,
    MAX_HDR10PLUS_BEZIER_ANCHORS, MAX_HDR10PLUS_NITS,
};

fn sample_metadata() -> Hdr10PlusMetadata {
    Hdr10PlusMetadata {
        target_display_max_luminance_nits: 1_000.0,
        max_rgb_nits: [950.25, 1_120.5, 880.75],
        percentile_values_nits: vec![1.5, 12.0, 120.25, 450.0, 800.0, 1_000.0],
        knee_point_x: 512,
        knee_point_y: 1_024,
        bezier_curve_anchors: vec![128, 256, 384, 512, 640, 768, 896, 1_023],
    }
}

#[test]
fn t35_header_constants_and_exact_binary_roundtrip() {
    let meta = sample_metadata();
    let bytes = meta.to_t35_bytes().expect("encode HDR10+ T.35");

    assert_eq!(bytes[0], HDR10PLUS_COUNTRY_CODE);
    assert_eq!(u16::from_be_bytes([bytes[1], bytes[2]]), HDR10PLUS_PROVIDER_CODE);
    assert_eq!(
        u16::from_be_bytes([bytes[3], bytes[4]]),
        HDR10PLUS_PROVIDER_ORIENTED_CODE
    );
    assert_eq!(bytes[5], HDR10PLUS_APP_ID);
    assert_eq!(bytes[6], HDR10PLUS_APP_VERSION);

    let decoded = Hdr10PlusMetadata::from_t35_bytes(&bytes).expect("decode HDR10+ T.35");
    assert_eq!(decoded, meta);

    let reencoded = decoded.to_t35_bytes().expect("re-encode HDR10+ T.35");
    assert_eq!(reencoded, bytes);
}

#[test]
fn t35_supports_boundary_values_and_max_anchors() {
    let boundary = Hdr10PlusMetadata {
        target_display_max_luminance_nits: MAX_HDR10PLUS_NITS,
        max_rgb_nits: [0.0001, 5_000.0, MAX_HDR10PLUS_NITS],
        percentile_values_nits: Vec::new(),
        knee_point_x: 0,
        knee_point_y: 4_095,
        bezier_curve_anchors: (0..MAX_HDR10PLUS_BEZIER_ANCHORS as u16).collect(),
    };
    let bytes = boundary.to_t35_bytes().expect("encode boundary HDR10+ T.35");
    let decoded = Hdr10PlusMetadata::from_t35_bytes(&bytes).expect("decode boundary HDR10+ T.35");
    assert_eq!(decoded, boundary);
}

#[test]
fn validation_rejects_invalid_luminance_knee_points_and_anchors() {
    let mut bad_lum = sample_metadata();
    for val in [0.0, -10.0, 10_000.1, f64::NAN, f64::INFINITY] {
        bad_lum.target_display_max_luminance_nits = val;
        assert!(matches!(
            bad_lum.validate(),
            Err(ContainerError::InvalidArgument(_))
        ));
    }

    let mut bad_rgb = sample_metadata();
    bad_rgb.max_rgb_nits[1] = f64::NEG_INFINITY;
    assert!(matches!(
        bad_rgb.to_t35_bytes(),
        Err(ContainerError::InvalidArgument(_))
    ));

    let mut bad_pct = sample_metadata();
    bad_pct.percentile_values_nits[2] = 0.0;
    assert!(matches!(
        bad_pct.validate(),
        Err(ContainerError::InvalidArgument(_))
    ));

    let mut bad_knee_x = sample_metadata();
    bad_knee_x.knee_point_x = 4_096;
    assert!(matches!(
        bad_knee_x.validate(),
        Err(ContainerError::InvalidArgument(_))
    ));

    let mut bad_knee_y = sample_metadata();
    bad_knee_y.knee_point_y = 4_096;
    assert!(matches!(
        bad_knee_y.validate(),
        Err(ContainerError::InvalidArgument(_))
    ));

    let mut too_many_anchors = sample_metadata();
    too_many_anchors.bezier_curve_anchors = vec![10; MAX_HDR10PLUS_BEZIER_ANCHORS + 1];
    assert!(matches!(
        too_many_anchors.validate(),
        Err(ContainerError::InvalidArgument(_))
    ));
}

#[test]
fn decoder_rejects_truncated_bad_header_and_trailing_bytes() {
    let valid = sample_metadata().to_t35_bytes().expect("encode valid T.35");

    // Truncated header & body.
    assert!(matches!(
        Hdr10PlusMetadata::from_t35_bytes(&valid[..4]),
        Err(ContainerError::InvalidArgument(_))
    ));
    assert!(matches!(
        Hdr10PlusMetadata::from_t35_bytes(&valid[..valid.len() - 1]),
        Err(ContainerError::InvalidArgument(_))
    ));

    // Corrupt each header byte.
    for idx in 0..7 {
        let mut corrupted = valid.clone();
        corrupted[idx] ^= 0xFF;
        assert!(matches!(
            Hdr10PlusMetadata::from_t35_bytes(&corrupted),
            Err(ContainerError::InvalidArgument(_))
        ));
    }

    // Trailing unexpected byte.
    let mut extra = valid;
    extra.push(0x00);
    assert!(matches!(
        Hdr10PlusMetadata::from_t35_bytes(&extra),
        Err(ContainerError::InvalidArgument(_))
    ));
}
