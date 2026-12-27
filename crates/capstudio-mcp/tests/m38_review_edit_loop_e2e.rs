// SPDX-License-Identifier: Apache-2.0

use capstudio_mcp::{McpError, ReviewEditLoop, ReviewLoopItem};
use json_patch::Patch;
use serde_json::json;

#[test]
fn mcp_review_edit_loop_lists_proposes_dry_run_and_resolves_with_receipt() {
    let timeline = json!({
        "clips": [
            {"id": "clip_1", "duration_frames": 120, "gain_db": 0.0}
        ]
    });
    let items = vec![
        ReviewLoopItem {
            id: "rev_b".into(),
            author: "colorist".into(),
            comment: "Trim 12 frames".into(),
            frame_index: 96,
            fps: 24.0,
            resolved: false,
            patch_receipt: None,
        },
        ReviewLoopItem {
            id: "rev_a".into(),
            author: "editor".into(),
            comment: "Lower gain -2 dB".into(),
            frame_index: 24,
            fps: 24.0,
            resolved: false,
            patch_receipt: None,
        },
    ];

    let mut loop_state = ReviewEditLoop::new(timeline.clone(), items).expect("init loop");
    let open = loop_state.list_unresolved();
    assert_eq!(open.len(), 2);
    assert_eq!(open[0].id, "rev_a");
    assert_eq!(open[1].id, "rev_b");

    let patch: Patch = serde_json::from_value(json!([
        {"op": "replace", "path": "/clips/0/gain_db", "value": -2.0}
    ]))
    .expect("patch");

    // Dry-run proposal must NOT mutate live state.
    let proposal = loop_state.propose_patch("rev_a", &patch).expect("propose");
    assert_eq!(proposal.operation_count, 1);
    assert_eq!(proposal.changed_paths, vec!["/clips/0/gain_db"]);
    assert_eq!(loop_state.live_timeline(), &timeline);

    // Resolve with receipt commits atomically.
    let receipt = loop_state
        .resolve_with_receipt("rev_a", &patch, "verified gain -2 dB")
        .expect("resolve");
    assert!(receipt.receipt_id.starts_with("rcpt_24_"));
    assert_eq!(loop_state.live_timeline()["clips"][0]["gain_db"], -2.0);
    assert_eq!(loop_state.list_unresolved().len(), 1);

    // Re-resolving an already resolved item fails closed.
    assert!(matches!(
        loop_state.resolve_with_receipt("rev_a", &patch, "duplicate"),
        Err(McpError::InvalidArgument(_))
    ));
}
