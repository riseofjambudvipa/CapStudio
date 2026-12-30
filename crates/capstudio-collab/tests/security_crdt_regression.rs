// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_collab::{ReviewBranchDoc, ReviewSyncDoc};

#[test]
fn collab_rejects_oversized_crdt_payloads_and_accepts_valid_snapshot() {
    let huge = vec![0_u8; 16 * 1024 * 1024 + 1];
    assert!(ReviewSyncDoc::from_snapshot(&huge).is_err());
    assert!(ReviewBranchDoc::from_snapshot(&huge).is_err());

    let sync = ReviewSyncDoc::with_peer_id(1, "main").expect("new sync doc");
    let snap = sync.export_snapshot().expect("export snapshot");
    assert!(ReviewSyncDoc::from_snapshot(&snap).is_ok());
}
