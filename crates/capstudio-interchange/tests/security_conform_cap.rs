// SPDX-License-Identifier: Apache-2.0
// Positive & negative regression tests for ConformReport message truncation cap.

use capstudio_interchange::{ConformReport, ConformSeverity};

#[test]
fn conform_report_preserves_short_message_and_truncates_oversized_utf8_message() {
    let mut report = ConformReport::default();

    // Positive: short diagnostic preserved intact.
    report.push(ConformSeverity::Info, "OK", "clip_1", "Matched 24fps rate");
    assert_eq!(report.diagnostics[0].message, "Matched 24fps rate");

    // Negative: oversized multibyte UTF-8 message truncated cleanly on char boundary <= 512 bytes.
    let huge_msg = "🔥".repeat(400); // 1600 bytes
    report.push(ConformSeverity::Warning, "HUGE", "clip_2", huge_msg);
    let stored = &report.diagnostics[1].message;
    assert!(stored.len() <= 512);
    assert!(!stored.is_empty());
}
