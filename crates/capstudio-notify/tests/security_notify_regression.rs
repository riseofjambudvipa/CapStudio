// SPDX-License-Identifier: Apache-2.0

use capstudio_notify::scrub_secrets;

#[test]
fn notify_scrubs_colon_kv_bearer_pem_and_file_uri_paths() {
    let input = "auth:sk_live_secret123 Bearer eyJhbGciOiJIUzI1NiJ9 \
                 -----BEGIN file:///home/alice/render.mp4 job=ok_99";
    let redacted = scrub_secrets(input);

    assert!(!redacted.contains("sk_live_secret123"));
    assert!(!redacted.contains("eyJhbGciOiJIUzI1NiJ9"));
    assert!(!redacted.contains("-----BEGIN"));
    assert!(!redacted.contains("/home/alice"));
    assert!(redacted.contains("job=ok_99"));
}
