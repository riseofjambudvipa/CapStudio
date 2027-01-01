// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_upload_youtube::{
    YouTubePrivacyStatus, YouTubeVideoMetadata, build_resumable_init_request,
};

#[test]
fn youtube_resumable_init_rejects_crlf_in_mime_type() {
    let meta = YouTubeVideoMetadata {
        title: "Test Video".to_owned(),
        description: "Desc".to_owned(),
        tags: vec!["rust".to_owned()],
        category_id: "28".to_owned(),
        default_language: Some("en".to_owned()),
        privacy_status: YouTubePrivacyStatus::Private,
        contains_synthetic_media: false,
        embeddable: true,
        public_stats_viewable: false,
        self_declared_made_for_kids: false,
        user_approved: true,
    };
    assert!(build_resumable_init_request(&meta, 1024, "video/mp4").is_ok());
    assert!(
        build_resumable_init_request(&meta, 1024, "video/mp4\r\nX-Injected: evil").is_err(),
        "CRLF header injection in mime_type must fail closed"
    );
}
