// SPDX-License-Identifier: Apache-2.0
//! Security regression tests for SSRF URL control characters and IPv6 special-use ranges.

use capstudio_ingest::link_metadata::validate_public_http_url;

#[test]
fn ssrf_validator_blocks_control_chars_and_ipv6_special_ranges() {
    for bad in [
        "https://example.com/path\r\nX-Injected: 1",
        "https://example.com/path\0null",
        "http://[64:ff9b:1::1]/secret",
        "http://[100::1]/discard",
        "http://[fec0::1]/sitelocal",
        "http://[2001:2::1]/bench",
    ] {
        assert!(
            validate_public_http_url(bad).is_err(),
            "SSRF validator must reject {bad:?}"
        );
    }

    assert!(validate_public_http_url("https://example.com/video/123").is_ok());
}
