// SPDX-License-Identifier: Apache-2.0

use capstudio_vfx::musetalk_lipsync::validate_musetalk_license;

#[test]
fn musetalk_firewall_rejects_unicode_homoglyphs_and_normalizes_spdx() {
    // Cyrillic 'а' (U+0430) in wav2lip must fail closed
    assert!(validate_musetalk_license("w\u{0430}v2lip-v1", "Apache-2.0").is_err());
    // Cyrillic 'А' (U+0410) in Apache-2.0 must fail closed
    assert!(validate_musetalk_license("musetalk-v1.5", "\u{0410}pache-2.0").is_err());
    // Valid ASCII model + license returns canonical SPDX string
    let canonical = validate_musetalk_license("musetalk-v1.5", "apache-2.0")
        .expect("valid Apache-2.0 musetalk model must pass");
    assert_eq!(canonical, "Apache-2.0");
}
