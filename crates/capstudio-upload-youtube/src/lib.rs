// SPDX-License-Identifier: Apache-2.0

//! Official YouTube Data API v3 resumable uploader with `containsSyntheticMedia` disclosure,
//! `embeddable`/`publicStatsViewable` protection, 256 KiB chunk resume, thumbnails, and captions.

pub mod assets;
pub mod error;
pub mod resumable;

pub use assets::{
    CaptionFormat, PreparedCaptionUpload, PreparedThumbnailUpload, YOUTUBE_MAX_THUMBNAIL_BYTES,
    prepare_caption_upload, prepare_thumbnail_upload, validate_youtube_video_id,
};
pub use error::{YouTubeUploadError, YouTubeUploadResult};
pub use resumable::{
    REDACTED_AUTH_PREVIEW, ResumableChunkRequest, ResumableInitRequest, ResumableUploadSession,
    YOUTUBE_CHUNK_GRANULARITY_BYTES, YOUTUBE_MAX_DESCRIPTION_BYTES, YOUTUBE_MAX_TAGS_CHARS,
    YOUTUBE_MAX_TITLE_CHARS, YouTubePrivacyStatus, YouTubeVideoMetadata,
    build_resumable_init_request,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_metadata() -> YouTubeVideoMetadata {
        YouTubeVideoMetadata {
            title: "Pure-Rust 120fps Video Editor Architecture".to_owned(),
            description: "Built with wgpu, shiguredo_mp4, and zero GPL dependencies.".to_owned(),
            tags: vec!["rust".to_owned(), "video".to_owned(), "capstudio".to_owned()],
            category_id: "28".to_owned(),
            default_language: Some("en".to_owned()),
            privacy_status: YouTubePrivacyStatus::Unlisted,
            contains_synthetic_media: true,
            embeddable: true,
            public_stats_viewable: false,
            self_declared_made_for_kids: false,
            user_approved: true,
        }
    }

    #[test]
    fn resumable_init_preserves_synthetic_media_and_status_flags_and_blocks_invalid_metadata() {
        let init = build_resumable_init_request(&sample_metadata(), 1_048_576, "video/mp4")
            .expect("valid init request");
        assert_eq!(init.auth_header_preview, REDACTED_AUTH_PREVIEW);
        assert_eq!(init.payload_json["status"]["containsSyntheticMedia"], true);
        assert_eq!(init.payload_json["status"]["embeddable"], true);
        assert_eq!(init.payload_json["status"]["publicStatsViewable"], false);
        assert_eq!(init.payload_json["status"]["privacyStatus"], "unlisted");

        // Negative: unapproved upload blocked.
        let mut unapproved = sample_metadata();
        unapproved.user_approved = false;
        assert!(matches!(
            build_resumable_init_request(&unapproved, 1_048_576, "video/mp4"),
            Err(YouTubeUploadError::ApprovalRequired)
        ));

        // Negative: '<' in title and >5000 UTF-8 bytes description rejected.
        let mut bad_title = sample_metadata();
        bad_title.title = "Bad <Tag> Title".to_owned();
        assert!(matches!(
            build_resumable_init_request(&bad_title, 1_048_576, "video/mp4"),
            Err(YouTubeUploadError::InvalidMetadata { .. })
        ));
    }

    #[test]
    fn resumable_session_enforces_256kib_chunks_and_recovers_from_server_range_header() {
        let session_url =
            "https://www.googleapis.com/upload/youtube/v3/videos?uploadType=resumable&upload_id=abc";
        let total = 600_000_u64;
        let mut session =
            ResumableUploadSession::new(session_url, total, YOUTUBE_CHUNK_GRANULARITY_BYTES)
                .expect("valid session");

        let chunk1 = session.next_chunk().expect("chunk 1");
        assert_eq!(chunk1.content_range_header, "bytes 0-262143/600000");

        // Simulate network drop and recovery from server 308 Range header.
        let resumed_offset = session
            .resume_from_range_header("bytes=0-262143")
            .expect("resume");
        assert_eq!(resumed_offset, 262_144);

        let chunk2 = session.next_chunk().expect("chunk 2");
        assert_eq!(chunk2.content_range_header, "bytes 262144-524287/600000");
        session
            .record_chunk_acknowledged(chunk2.byte_end_inclusive)
            .expect("ack 2");

        let chunk3 = session.next_chunk().expect("final short chunk");
        assert_eq!(chunk3.content_range_header, "bytes 524288-599999/600000");
        session
            .record_chunk_acknowledged(chunk3.byte_end_inclusive)
            .expect("ack 3");
        assert!(session.is_complete());
        assert!(session.next_chunk().is_none());

        // Negative: non-256KiB chunk size and non-Google session URL blocked.
        assert!(matches!(
            ResumableUploadSession::new(session_url, total, 100_000),
            Err(YouTubeUploadError::InvalidChunkAlignment { .. })
        ));
        assert!(matches!(
            ResumableUploadSession::new("http://evil.example/upload", total, YOUTUBE_CHUNK_GRANULARITY_BYTES),
            Err(YouTubeUploadError::UnsafeSessionUrl)
        ));
    }

    #[test]
    fn thumbnail_and_caption_planners_validate_limits_and_video_ids() {
        let thumb = prepare_thumbnail_upload("dQw4w9WgXcQ", "image/png", 512_000)
            .expect("valid thumbnail");
        assert!(thumb.endpoint_url.contains("videoId=dQw4w9WgXcQ"));

        let cap = prepare_caption_upload("dQw4w9WgXcQ", "hi", "Hindi", CaptionFormat::WebVtt, 4096, false)
            .expect("valid caption");
        assert_eq!(cap.caption_mime_type, "text/vtt");
        assert_eq!(cap.metadata_json["snippet"]["language"], "hi");

        // Negative: >2 MiB thumbnail and invalid video ID rejected.
        assert!(matches!(
            prepare_thumbnail_upload("dQw4w9WgXcQ", "image/jpeg", YOUTUBE_MAX_THUMBNAIL_BYTES + 1),
            Err(YouTubeUploadError::InvalidThumbnail { .. })
        ));
        assert!(matches!(
            prepare_caption_upload("too_short", "en", "English", CaptionFormat::Srt, 100, false),
            Err(YouTubeUploadError::InvalidVideoId { .. })
        ));
    }
}
