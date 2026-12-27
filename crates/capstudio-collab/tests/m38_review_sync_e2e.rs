// SPDX-License-Identifier: Apache-2.0

use capstudio_collab::{
    CollabError, NormalizedPoint, RationalFrameTime, ReviewSyncDoc, ReviewThreadStatus,
    rdp_simplify_polyline,
};

#[test]
fn two_peers_converge_frame_accurate_threads_rdp_annotations_and_receipts() {
    let peer_a = ReviewSyncDoc::with_peer_id(101, "cut_v3").expect("peer_a");
    let peer_b = ReviewSyncDoc::with_peer_id(202, "cut_v3").expect("peer_b");

    let t1 = peer_a
        .add_thread(
            "director",
            "Trim 6 frames off intro hook",
            RationalFrameTime {
                value: 72,
                rate: 24.0,
            },
        )
        .expect("t1");

    // Dense collinear + corner stroke should simplify cleanly via RDP.
    let raw_stroke = vec![
        NormalizedPoint { x: 0.10, y: 0.20 },
        NormalizedPoint { x: 0.20, y: 0.201 },
        NormalizedPoint { x: 0.30, y: 0.20 },
        NormalizedPoint { x: 0.50, y: 0.60 },
        NormalizedPoint { x: 0.70, y: 0.601 },
        NormalizedPoint { x: 0.90, y: 0.60 },
    ];
    let ann = peer_a
        .add_annotation(&t1, "#FF6B00", 0.015, &raw_stroke, 0.01)
        .expect("annotation");
    assert!(ann.points.len() < raw_stroke.len());
    assert_eq!(ann.points.first(), raw_stroke.first());
    assert_eq!(ann.points.last(), raw_stroke.last());

    let t2 = peer_b
        .add_thread(
            "colorist",
            "Lift shadow exposure by +0.2 stops",
            RationalFrameTime {
                value: 24,
                rate: 24.0,
            },
        )
        .expect("t2");

    // Exchange Loro binary snapshots/updates in both directions.
    let snap_a = peer_a.export_snapshot().expect("snap_a");
    let snap_b = peer_b.export_snapshot().expect("snap_b");
    peer_a.import_bytes(&snap_b).expect("import b->a");
    peer_b.import_bytes(&snap_a).expect("import a->b");

    peer_b
        .resolve_thread_with_receipt(&t1, "rcpt_72_deadbeef")
        .expect("resolve");
    let vv_a = peer_a.version_vector();
    let delta_b = peer_b.export_updates_from(&vv_a).expect("delta");
    peer_a.import_bytes(&delta_b).expect("apply delta");

    let mat_a = peer_a.materialize();
    let mat_b = peer_b.materialize();
    assert_eq!(mat_a, mat_b);
    assert_eq!(mat_a.threads.len(), 2);
    // Deterministic time ordering: frame 24 comes before frame 72.
    assert_eq!(mat_a.threads[0].id, t2);
    assert_eq!(mat_a.threads[1].id, t1);
    assert_eq!(mat_a.threads[1].status, ReviewThreadStatus::Resolved);
    assert_eq!(
        mat_a.threads[1].patch_receipt.as_deref(),
        Some("rcpt_72_deadbeef")
    );
}

#[test]
fn review_sync_fails_closed_on_invalid_coords_rate_hex_and_empty_bytes() {
    let doc = ReviewSyncDoc::with_peer_id(1, "main").expect("doc");
    assert!(matches!(
        doc.add_thread(
            "alice",
            "bad rate",
            RationalFrameTime {
                value: 10,
                rate: 0.0
            }
        ),
        Err(CollabError::InvalidOperation(_))
    ));
    assert!(matches!(
        rdp_simplify_polyline(&[NormalizedPoint { x: 1.2, y: 0.5 }], 0.01),
        Err(CollabError::InvalidOperation(_))
    ));
    assert!(matches!(
        ReviewSyncDoc::from_snapshot(&[]),
        Err(CollabError::InvalidPayload(_))
    ));
}
