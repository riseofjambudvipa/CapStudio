// SPDX-License-Identifier: Apache-2.0

use capstudio_ingest::link_metadata::validate_public_http_url;
use capstudio_ingest::pdf_evidence::inspect_pdf_evidence;

#[test]
fn ingest_blocks_ipv4_compat_ipv6_zone_ids_and_oversized_pdf() {
    assert!(validate_public_http_url("https://example.com/article").is_ok());
    assert!(validate_public_http_url("http://[::127.0.0.1]/").is_err());
    assert!(validate_public_http_url("http://[fe80::1%eth0]/").is_err());
    assert!(inspect_pdf_evidence(vec![0u8; 64 * 1024 * 1024 + 1]).is_err());
}
