// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_publish::{
    AbrLadderRung, CicpColorTag, DeliveryAuditInput, DeliveryPlatform2026, RetentionHeatmap,
    audit_delivery_2026,
};

#[test]
fn retention_csv_rejects_oversized_payload_and_accepts_valid() {
    let ok = RetentionHeatmap::from_csv("t,r\n0,100\n10,80", 15.0);
    assert!(ok.is_ok());

    let oversized = "a".repeat(8 * 1024 * 1024 + 1);
    assert!(RetentionHeatmap::from_csv(&oversized, 15.0).is_err());
}

#[test]
fn delivery_audit_rejects_nan_loudness_and_nan_keyframe_intervals() {
    let input = DeliveryAuditInput {
        platform: DeliveryPlatform2026::BroadcastEbuR128,
        codec: "h264".to_owned(),
        container_moov_first: true,
        has_edit_lists: false,
        cicp: CicpColorTag { primaries: 1, transfer: 1, matrix: 1, bit_depth: 8, full_range: false },
        file_size_bytes: 1024,
        integrated_lufs: f32::NAN,
        true_peak_dbtp: f32::NAN,
        ladder: vec![AbrLadderRung {
            width: 1920,
            height: 1080,
            fps: 30.0,
            declared_avg_bps: 4_000_000,
            measured_avg_bps: 4_000_000,
            measured_peak_bps: 5_000_000,
            keyframe_interval_sec: f32::NAN,
            segment_duration_sec: 2.0,
        }],
    };
    let report = audit_delivery_2026(&input).expect("audit completes");
    assert!(!report.passed);
    assert!(report.violations.len() >= 3);
}
