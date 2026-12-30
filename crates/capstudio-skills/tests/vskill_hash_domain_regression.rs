// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_skills::compute_vskill_payload_sha256;

#[test]
fn vskill_payload_hash_distinguishes_absent_and_empty_motion_markdown() {
    let absent = compute_vskill_payload_sha256("# Skill", None);
    let empty = compute_vskill_payload_sha256("# Skill", Some(""));
    assert_ne!(absent, empty);
    assert_eq!(absent, compute_vskill_payload_sha256("# Skill", None));
}
