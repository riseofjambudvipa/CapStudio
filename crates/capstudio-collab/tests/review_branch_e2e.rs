// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Loro 1.0 CRDT-backed [`ReviewBranchDoc`] live review branch sync,
//! verifying conflict-free concurrent comment convergence and fail-closed validation.

use capstudio_collab::{CollabError, ReviewBranchDoc};

#[test]
fn two_offline_peers_concurrent_review_comments_and_resolutions_converge_identically() {
    // Shared baseline review branch created by Peer 1.
    let base = ReviewBranchDoc::with_peer_id(101, "review/v1-cut").expect("create base doc");
    let shared_comment_id = base
        .add_comment(1_250, "director_ananya", "Tighten intro cut by 4 frames")
        .expect("add baseline comment");
    let base_snapshot = base.export_snapshot();
    let base_vv = base.version_vector();

    // Fork three offline peers from the exact same baseline snapshot.
    let peer_a =
        ReviewBranchDoc::from_snapshot_with_peer_id(201, &base_snapshot).expect("fork peer_a");
    let peer_b =
        ReviewBranchDoc::from_snapshot_with_peer_id(202, &base_snapshot).expect("fork peer_b");
    let peer_c =
        ReviewBranchDoc::from_snapshot_with_peer_id(203, &base_snapshot).expect("fork peer_c");

    // Peer A offline edits: adds two frame-accurate comments and resolves the shared comment.
    let a_c1 = peer_a
        .add_comment(4_833, "colorist_dev", "Lift shadows +0.15 on HDR grade")
        .expect("peer_a comment 1");
    let _a_c2 = peer_a
        .add_comment(12_000, "colorist_dev", "Check skin tone vectorscope")
        .expect("peer_a comment 2");
    peer_a
        .set_resolved(&shared_comment_id, true)
        .expect("peer_a resolves shared comment");

    // Peer B offline edits: adds concurrent comments (including same timestamp as Peer A)
    // and edits the body of the shared comment concurrently with Peer A resolving it.
    let b_c1 = peer_b
        .add_comment(4_833, "sound_maya", "Normalize VO to -14 LUFS here")
        .expect("peer_b comment 1");
    let _b_c2 = peer_b
        .add_comment_on_branch(
            "review/v1-audio",
            8_400,
            "sound_maya",
            "Duck music stem -6 dB under dialogue",
        )
        .expect("peer_b audio branch comment");
    peer_b
        .update_comment_body(
            &shared_comment_id,
            "Tighten intro cut by 4 frames (confirmed on 60fps master)",
        )
        .expect("peer_b updates shared comment body");
    peer_b
        .set_resolved(&b_c1, true)
        .expect("peer_b resolves its own comment");

    // Export compact binary deltas since the shared baseline version vector.
    let delta_a = peer_a.export_delta(&base_vv);
    let delta_b = peer_b.export_delta(&base_vv);
    assert!(!delta_a.is_empty());
    assert!(!delta_b.is_empty());

    // Exchange deltas in opposite orders across Peer A, Peer B, and Peer C.
    peer_a.import_delta(&delta_b).expect("peer_a imports delta_b");
    peer_b.import_delta(&delta_a).expect("peer_b imports delta_a");

    // Peer C imports B then A (reverse order) and must still converge byte-for-byte.
    peer_c.import_delta(&delta_b).expect("peer_c imports delta_b");
    peer_c.import_delta(&delta_a).expect("peer_c imports delta_a");

    let snap_a = peer_a.snapshot();
    let snap_b = peer_b.snapshot();
    let snap_c = peer_c.snapshot();

    assert_eq!(snap_a, snap_b);
    assert_eq!(snap_b, snap_c);

    let json_a = serde_json::to_string(&snap_a).expect("serialize snap_a");
    let json_b = serde_json::to_string(&snap_b).expect("serialize snap_b");
    let json_c = serde_json::to_string(&snap_c).expect("serialize snap_c");
    assert_eq!(json_a, json_b);
    assert_eq!(json_b, json_c);

    // Verify all 5 comments exist, are deterministically sorted by (timeline_ms, id),
    // and preserve both concurrent mutations on the shared comment (resolved + updated body).
    assert_eq!(snap_a.branch_name, "review/v1-cut");
    assert_eq!(snap_a.comments.len(), 5);
    assert_eq!(snap_a.comments[0].id, shared_comment_id);
    assert!(snap_a.comments[0].resolved);
    assert_eq!(
        snap_a.comments[0].body,
        "Tighten intro cut by 4 frames (confirmed on 60fps master)"
    );

    // Concurrent comments at identical 4833ms timestamp are both retained in deterministic order.
    let at_4833: Vec<_> = snap_a
        .comments
        .iter()
        .filter(|c| c.timeline_ms == 4_833)
        .collect();
    assert_eq!(at_4833.len(), 2);
    assert!(at_4833.iter().any(|c| c.id == a_c1 && !c.resolved));
    assert!(at_4833.iter().any(|c| c.id == b_c1 && c.resolved));

    // Branch-scoped comment preserves its explicit branch name.
    assert!(
        snap_a
            .comments
            .iter()
            .any(|c| c.timeline_ms == 8_400 && c.branch_name == "review/v1-audio")
    );
}

#[test]
fn review_branch_rejects_empty_fields_unknown_ids_and_corrupt_binary_deltas() {
    // Empty or whitespace branch name fails closed.
    assert!(matches!(
        ReviewBranchDoc::new(""),
        Err(CollabError::InvalidOperation(_))
    ));
    assert!(matches!(
        ReviewBranchDoc::with_peer_id(1, "   "),
        Err(CollabError::InvalidOperation(_))
    ));

    let doc = ReviewBranchDoc::with_peer_id(77, "review/main").expect("valid doc");

    // Empty or whitespace author/body/branch fails closed.
    assert!(matches!(
        doc.add_comment(500, "", "Fix audio pop"),
        Err(CollabError::InvalidOperation(_))
    ));
    assert!(matches!(
        doc.add_comment(500, "   ", "Fix audio pop"),
        Err(CollabError::InvalidOperation(_))
    ));
    assert!(matches!(
        doc.add_comment(500, "editor_sam", ""),
        Err(CollabError::InvalidOperation(_))
    ));
    assert!(matches!(
        doc.add_comment(500, "editor_sam", "\n\t  "),
        Err(CollabError::InvalidOperation(_))
    ));
    assert!(matches!(
        doc.add_comment_on_branch("   ", 500, "editor_sam", "Valid body"),
        Err(CollabError::InvalidOperation(_))
    ));

    // Unknown comment ID fails closed on resolve and body update.
    assert!(matches!(
        doc.set_resolved("rc:999:0:0", true),
        Err(CollabError::NodeNotFound(_))
    ));
    assert!(matches!(
        doc.update_comment_body("rc:999:0:0", "Updated text"),
        Err(CollabError::NodeNotFound(_))
    ));

    // Empty and corrupt binary deltas / snapshots fail closed.
    assert!(matches!(
        doc.import_delta(&[]),
        Err(CollabError::InvalidPayload(_))
    ));
    assert!(matches!(
        doc.import_delta(b"not-a-valid-loro-binary-delta-0xDEADBEEF"),
        Err(CollabError::InvalidPayload(_))
    ));
    assert!(matches!(
        ReviewBranchDoc::from_snapshot(&[]),
        Err(CollabError::InvalidPayload(_))
    ));
    assert!(matches!(
        ReviewBranchDoc::from_snapshot(b"\x00\xFF\x13\x37corrupt"),
        Err(CollabError::InvalidPayload(_))
    ));

    // State remains cleanly empty after all rejected operations.
    assert!(doc.list_comments().is_empty());
}
