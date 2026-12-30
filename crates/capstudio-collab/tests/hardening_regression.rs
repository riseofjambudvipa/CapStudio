// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_collab::CollabTimelineDoc;

#[test]
fn collab_timeline_doc_enforces_16mib_payload_cap() {
    let doc = CollabTimelineDoc::with_peer_id(7).expect("peer doc");
    let _ = doc.add_track("V1", "video").expect("track");
    let snap = doc.export_snapshot();
    assert!(CollabTimelineDoc::from_snapshot(&snap).is_ok());
    assert!(doc.import_bytes(&snap).is_ok());

    let oversized = vec![0_u8; 16 * 1024 * 1024 + 1];
    assert!(
        CollabTimelineDoc::from_snapshot(&oversized).is_err(),
        "snapshot > 16 MiB must be rejected"
    );
    assert!(
        doc.import_bytes(&oversized).is_err(),
        "delta > 16 MiB must be rejected"
    );
}
