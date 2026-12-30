// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_ai_offline::validate_g2p_backend_id;

#[test]
fn g2p_firewall_blocks_separator_obfuscation_and_allows_permissive() {
    assert!(validate_g2p_backend_id("e-speak-ng").is_err());
    assert!(validate_g2p_backend_id("p_i_p_e_r-tts").is_err());
    assert!(validate_g2p_backend_id("l.o.q.u.i").is_err());
    assert!(validate_g2p_backend_id("capstudio-permissive-g2p").is_ok());
}
