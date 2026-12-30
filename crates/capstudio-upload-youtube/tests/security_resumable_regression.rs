// SPDX-License-Identifier: Apache-2.0

use capstudio_upload_youtube::ResumableUploadSession;

#[test]
fn resumable_upload_rejects_regressed_308_range_offset() {
    let mut session = ResumableUploadSession::new(
        "https://www.googleapis.com/upload/youtube/v3/videos?uploadType=resumable&upload_id=abc",
        1_048_576,
        262_144,
    )
    .expect("valid session");

    let advanced = session
        .resume_from_range_header("bytes=0-524287")
        .expect("monotonic advance must succeed");
    assert_eq!(advanced, 524_288);

    let regressed = session.resume_from_range_header("bytes=0-262143");
    assert!(
        regressed.is_err(),
        "stale/regressed 308 Range header must be rejected"
    );
    assert_eq!(session.bytes_uploaded(), 524_288);
}
