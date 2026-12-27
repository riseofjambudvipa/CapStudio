// SPDX-License-Identifier: Apache-2.0

use capstudio_interchange::{
    InterchangeError, ReviewMarkerRecord, export_frameio_v4_json, export_otio_markers_json,
    import_frameio_v4_json, import_otio_markers_json,
};

#[test]
fn bidirectional_otio_0181_and_frameio_v4_review_markers_roundtrip() {
    let markers = vec![
        ReviewMarkerRecord {
            id: "rev_001".into(),
            name: "Hook Trim".into(),
            comment: "Cut 12 frames before beat drop".into(),
            color: "RED".into(),
            start_frame: 120,
            duration_frames: 12,
            rate: 24.0,
            author: "director".into(),
            resolved: false,
            annotation_points: vec![[0.1, 0.2], [0.8, 0.7]],
        },
        ReviewMarkerRecord {
            id: "rev_002".into(),
            name: "Caption Safe Zone".into(),
            comment: "Raise lower-third by 40px".into(),
            color: "CYAN".into(),
            start_frame: 480,
            duration_frames: 0,
            rate: 24.0,
            author: "producer".into(),
            resolved: true,
            annotation_points: vec![],
        },
    ];

    let otio_json = export_otio_markers_json(&markers).expect("export otio");
    assert!(otio_json.contains("\"Marker.2\""));
    let from_otio = import_otio_markers_json(&otio_json).expect("import otio");
    assert_eq!(from_otio, markers);

    let fio_json = export_frameio_v4_json(&from_otio).expect("export frame.io v4");
    assert!(fio_json.contains("frameio.v4.comments"));
    let from_fio = import_frameio_v4_json(&fio_json).expect("import frame.io v4");
    assert_eq!(from_fio.len(), 2);
    assert_eq!(from_fio[0].id, "rev_001");
    assert_eq!(from_fio[0].start_frame, 120);
    assert_eq!(from_fio[0].annotation_points, vec![[0.1, 0.2], [0.8, 0.7]]);
    assert!(from_fio[1].resolved);
}

#[test]
fn review_markers_fail_closed_on_bad_schema_and_oob_annotation() {
    let bad_schema = r#"[{"OTIO_SCHEMA":"Clip.2","name":"x","color":"RED","marked_range":{"OTIO_SCHEMA":"TimeRange.1","start_time":{"OTIO_SCHEMA":"RationalTime.1","value":0,"rate":24},"duration":{"OTIO_SCHEMA":"RationalTime.1","value":1,"rate":24}}}]"#;
    assert!(matches!(
        import_otio_markers_json(bad_schema),
        Err(InterchangeError::OtioSchemaMismatch { .. })
    ));

    let bad_rec = ReviewMarkerRecord {
        id: "bad".into(),
        name: "bad".into(),
        comment: "oob".into(),
        color: "RED".into(),
        start_frame: 0,
        duration_frames: 0,
        rate: 24.0,
        author: "a".into(),
        resolved: false,
        annotation_points: vec![[1.5, 0.2]],
    };
    assert!(export_otio_markers_json(&[bad_rec]).is_err());
}
