// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_interchange::review_markers::import_otio_markers_json;

#[test]
fn otio_marker_import_rejects_overflow_and_mismatched_rates() {
    let valid = r#"[{
        "OTIO_SCHEMA": "Marker.2",
        "name": "OK",
        "color": "GREEN",
        "marked_range": {
            "OTIO_SCHEMA": "TimeRange.1",
            "start_time": {"OTIO_SCHEMA": "RationalTime.1", "value": 10.0, "rate": 24.0},
            "duration": {"OTIO_SCHEMA": "RationalTime.1", "value": 2.0, "rate": 24.0}
        }
    }]"#;
    let parsed = import_otio_markers_json(valid).expect("valid marker must import");
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].start_frame, 10);
    assert_eq!(parsed[0].duration_frames, 2);

    let overflow = r#"[{
        "OTIO_SCHEMA": "Marker.2",
        "name": "Overflow",
        "color": "RED",
        "marked_range": {
            "OTIO_SCHEMA": "TimeRange.1",
            "start_time": {"OTIO_SCHEMA": "RationalTime.1", "value": 1e30, "rate": 24.0},
            "duration": {"OTIO_SCHEMA": "RationalTime.1", "value": 1.0, "rate": 24.0}
        }
    }]"#;
    assert!(import_otio_markers_json(overflow).is_err(), "1e30 frame value must fail closed");

    let rate_mismatch = r#"[{
        "OTIO_SCHEMA": "Marker.2",
        "name": "Mismatch",
        "color": "RED",
        "marked_range": {
            "OTIO_SCHEMA": "TimeRange.1",
            "start_time": {"OTIO_SCHEMA": "RationalTime.1", "value": 10.0, "rate": 24.0},
            "duration": {"OTIO_SCHEMA": "RationalTime.1", "value": 1.0, "rate": 25.0}
        }
    }]"#;
    assert!(import_otio_markers_json(rate_mismatch).is_err(), "mismatched start/duration rates must fail closed");
}
