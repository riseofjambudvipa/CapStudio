// SPDX-License-Identifier: Apache-2.0

use capstudio_collab::review_sync::{RationalFrameTime, ReviewSyncDoc};

#[test]
fn review_sync_snapshot_reload_preserves_threads_without_id_collision() {
    let doc = ReviewSyncDoc::with_peer_id(42, "main").expect("doc");
    let t1 = doc
        .add_thread("Alice", "First review note", RationalFrameTime { value: 1, rate: 24.0 })
        .expect("t1");
    let snap = doc.export_snapshot().expect("snapshot");

    let reloaded = ReviewSyncDoc::from_snapshot(&snap).expect("reload");
    let t2 = reloaded
        .add_thread("Alice", "Second review note", RationalFrameTime { value: 2, rate: 24.0 })
        .expect("t2");

    assert_ne!(t1, t2);
    assert_eq!(reloaded.materialize().threads.len(), 2);
}
