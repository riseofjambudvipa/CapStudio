// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end streaming MP4 mux/demux tests for H.264+AAC-LC and AV1+Opus.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use capstudio_container::{
    AudioCodecSpec, ContainerError, StreamingAudioSample, StreamingMp4Config, StreamingMp4Reader,
    StreamingMp4Writer, StreamingVideoSample, VideoCodecSpec, probe_mp4_file,
};

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// RAII temp-file guard ensuring every test `.mp4` in `std::env::temp_dir()` is cleaned up.
struct TempMp4File {
    path: PathBuf,
}

impl TempMp4File {
    fn new(tag: &str) -> Self {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("capstudio_streaming_{tag}_{pid}_{seq}.mp4"));
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempMp4File {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[test]
fn roundtrip_h264_avc1_and_aac_lc_mp4a_streaming_with_seek_and_probe() {
    let temp = TempMp4File::new("h264_aac");
    // Minimal H.264 High Profile 4.0 SPS/PPS NAL bytes (without Annex-B start codes).
    let sps = vec![0x67, 0x64, 0x00, 0x28, 0xac, 0xd9, 0x40, 0x78, 0x02, 0x27, 0xe5, 0xc0];
    let pps = vec![0x68, 0xeb, 0xe3, 0xcb, 0x22, 0xc0];
    // ISO 14496-3 AudioSpecificConfig for AAC-LC, 48 kHz, 2 channels.
    let asc = vec![0x11, 0x90];

    let config = StreamingMp4Config {
        video: Some(VideoCodecSpec::H264 {
            width: 1920,
            height: 1080,
            avc_profile_indication: 100,
            profile_compatibility: 0x00,
            avc_level_indication: 40,
            sps_list: vec![sps.clone()],
            pps_list: vec![pps],
        }),
        video_timescale: 30_000,
        audio: Some(AudioCodecSpec::AacLc {
            sample_rate: 48_000,
            channel_count: 2,
            audio_specific_config: asc.clone(),
        }),
        expected_video_samples: 9,
        expected_audio_samples: 9,
    };

    let mut writer = StreamingMp4Writer::create_file(temp.path(), config).expect("create h264 writer");
    let mut expected_video = Vec::new();
    let mut expected_audio = Vec::new();
    for idx in 0..9_u32 {
        let v_payload = format!("h264-avcc-nal-frame-{idx:02}-payload").into_bytes();
        expected_video.push(v_payload.clone());
        writer
            .push_video_sample(&StreamingVideoSample {
                duration_ticks: 1_000, // 33.33ms per frame (30 fps)
                keyframe: idx % 3 == 0,
                composition_time_offset: None,
                payload: v_payload,
            })
            .expect("push h264 sample");

        let a_payload = format!("aac-lc-raw-frame-{idx:02}").into_bytes();
        expected_audio.push(a_payload.clone());
        writer
            .push_audio_sample(&StreamingAudioSample {
                duration_ticks: 1_024, // 21.33ms at 48 kHz
                payload: a_payload,
            })
            .expect("push aac sample");
    }
    let total_bytes = writer.finalize().expect("finalize h264+aac mp4");
    assert!(total_bytes > 256);

    // Verify StreamingMp4Reader streams samples directly from disk without loading full file.
    let mut reader = StreamingMp4Reader::open_file(temp.path()).expect("open h264+aac reader");
    assert_eq!(reader.file_size_bytes(), total_bytes);
    assert_eq!(reader.tracks().len(), 2);

    let v_track = reader.tracks().iter().find(|t| t.kind == "video").expect("video track");
    assert_eq!(v_track.codec, "avc1");
    assert_eq!((v_track.width, v_track.height), (Some(1920), Some(1080)));
    assert_eq!(v_track.codec_config, sps);

    let a_track = reader.tracks().iter().find(|t| t.kind == "audio").expect("audio track");
    assert_eq!(a_track.codec, "mp4a");
    assert_eq!((a_track.audio_sample_rate, a_track.audio_channels), (Some(48_000), Some(2)));
    assert_eq!(a_track.codec_config, asc);

    let mut got_video = Vec::new();
    let mut got_audio = Vec::new();
    while let Some(sample) = reader.next_sample().expect("stream sample") {
        match sample.kind.as_str() {
            "video" => got_video.push(sample.payload),
            "audio" => got_audio.push(sample.payload),
            other => panic!("unexpected track kind: {other}"),
        }
    }
    assert_eq!(got_video, expected_video);
    assert_eq!(got_audio, expected_audio);

    // Seek to mid-timeline (120 ms) and confirm playback resumes cleanly.
    reader.seek_to_ms(120).expect("seek to 120ms");
    let mid_sample = reader.next_sample().expect("read after seek").expect("sample at 120ms");
    assert!(!mid_sample.payload.is_empty());

    // Verify probe_mp4_file parses the streamed H.264+AAC-LC file cleanly.
    let probe = probe_mp4_file(temp.path()).expect("probe h264+aac mp4");
    assert!(probe.has_ftyp && probe.has_moov && probe.has_mdat);
    assert_eq!(probe.codec, "avc1");
    assert_eq!(probe.audio_codec.as_deref(), Some("mp4a"));
    assert_eq!(probe.frame_count, 9);
}

#[test]
fn roundtrip_av1_with_seq_header_obu_ctts_and_opus_streaming() {
    let temp = TempMp4File::new("av1_opus");
    // Non-empty AV1 Sequence Header OBU bytes (OBU_SEQUENCE_HEADER = 0x0a + size + payload).
    let seq_header_obu = vec![0x0a, 0x0b, 0x00, 0x00, 0x00, 0x42, 0xab, 0xbf, 0xc3, 0x77, 0x6b, 0xe4, 0x01];

    let config = StreamingMp4Config {
        video: Some(VideoCodecSpec::Av1 {
            width: 1280,
            height: 720,
            seq_profile: 0,
            seq_level_idx_0: 8,
            config_obus: seq_header_obu.clone(),
        }),
        video_timescale: 90_000,
        audio: Some(AudioCodecSpec::Opus {
            sample_rate: 48_000,
            channel_count: 2,
        }),
        expected_video_samples: 4,
        expected_audio_samples: 4,
    };

    // B-frame reordering offsets in 90 kHz ticks (I, P, B, B).
    let ctts_offsets = [Some(0_i64), Some(6_000), Some(3_000), Some(0)];
    let mut writer = StreamingMp4Writer::create_file(temp.path(), config).expect("create av1 writer");
    let mut expected_video = Vec::new();
    let mut expected_audio = Vec::new();

    for (idx, &cto) in ctts_offsets.iter().enumerate() {
        let v_payload = format!("av1-obu-frame-{idx:02}-bytes").into_bytes();
        expected_video.push(v_payload.clone());
        writer
            .push_video_sample(&StreamingVideoSample {
                duration_ticks: 3_000, // 33.33ms at 90 kHz
                keyframe: idx == 0,
                composition_time_offset: cto,
                payload: v_payload,
            })
            .expect("push av1 sample");

        let a_payload = format!("opus-pkt-{idx:02}").into_bytes();
        expected_audio.push(a_payload.clone());
        writer
            .push_audio_sample(&StreamingAudioSample {
                duration_ticks: 960, // 20ms at 48 kHz
                payload: a_payload,
            })
            .expect("push opus sample");
    }
    writer.finalize().expect("finalize av1+opus mp4");

    let mut reader = StreamingMp4Reader::open_file(temp.path()).expect("open av1+opus reader");
    let v_track = reader.tracks().iter().find(|t| t.kind == "video").expect("av1 track");
    assert_eq!(v_track.codec, "av01");
    assert_eq!((v_track.width, v_track.height), (Some(1280), Some(720)));
    assert_eq!(v_track.codec_config, seq_header_obu);

    let a_track = reader.tracks().iter().find(|t| t.kind == "audio").expect("opus track");
    assert_eq!(a_track.codec, "Opus");
    assert_eq!((a_track.audio_sample_rate, a_track.audio_channels), (Some(48_000), Some(2)));

    let mut got_video = Vec::new();
    let mut got_ctts = Vec::new();
    let mut got_audio = Vec::new();
    while let Some(sample) = reader.next_sample().expect("stream sample") {
        if sample.kind == "video" {
            got_video.push(sample.payload);
            got_ctts.push(sample.composition_time_offset);
        } else {
            got_audio.push(sample.payload);
        }
    }
    assert_eq!(got_video, expected_video);
    assert_eq!(got_ctts, ctts_offsets);
    assert_eq!(got_audio, expected_audio);
}

#[test]
fn rejects_invalid_h264_sps_pps_odd_dimensions_empty_payload_corrupt_stream_and_cleans_temp() {
    // 1. Empty SPS/PPS for H.264 must fail validation.
    let bad_sps = StreamingMp4Config {
        video: Some(VideoCodecSpec::H264 {
            width: 1280, height: 720, avc_profile_indication: 66, profile_compatibility: 0,
            avc_level_indication: 31, sps_list: Vec::new(), pps_list: vec![vec![0x68, 0xce]],
        }),
        video_timescale: 30_000, audio: None, expected_video_samples: 1, expected_audio_samples: 0,
    };
    assert!(matches!(StreamingMp4Writer::new(Cursor::new(Vec::new()), bad_sps), Err(ContainerError::InvalidArgument(_))));

    let bad_pps = StreamingMp4Config {
        video: Some(VideoCodecSpec::H264 {
            width: 1280, height: 720, avc_profile_indication: 66, profile_compatibility: 0,
            avc_level_indication: 31, sps_list: vec![vec![0x67, 0x42]], pps_list: Vec::new(),
        }),
        video_timescale: 30_000, audio: None, expected_video_samples: 1, expected_audio_samples: 0,
    };
    assert!(matches!(StreamingMp4Writer::new(Cursor::new(Vec::new()), bad_pps), Err(ContainerError::InvalidArgument(_))));

    // 2. Odd video dimensions must fail.
    let odd_dims = StreamingMp4Config {
        video: Some(VideoCodecSpec::Av1 {
            width: 1279, height: 720, seq_profile: 0, seq_level_idx_0: 8, config_obus: Vec::new(),
        }),
        video_timescale: 30_000, audio: None, expected_video_samples: 1, expected_audio_samples: 0,
    };
    assert!(matches!(StreamingMp4Writer::new(Cursor::new(Vec::new()), odd_dims), Err(ContainerError::InvalidArgument(_))));

    // 3. Empty sample payload must fail.
    let valid_cfg = StreamingMp4Config {
        video: Some(VideoCodecSpec::Av1 {
            width: 640, height: 360, seq_profile: 0, seq_level_idx_0: 8, config_obus: Vec::new(),
        }),
        video_timescale: 30_000, audio: None, expected_video_samples: 1, expected_audio_samples: 0,
    };
    let mut writer = StreamingMp4Writer::new(Cursor::new(Vec::new()), valid_cfg).expect("valid writer");
    let empty_err = writer.push_video_sample(&StreamingVideoSample {
        duration_ticks: 1_000, keyframe: true, composition_time_offset: None, payload: Vec::new(),
    });
    assert!(matches!(empty_err, Err(ContainerError::InvalidArgument(_))));

    // 4. Corrupt / truncated streams must be rejected cleanly by StreamingMp4Reader.
    assert!(matches!(StreamingMp4Reader::new(Cursor::new(b"short".to_vec())), Err(ContainerError::Mp4Codec(_))));
    assert!(matches!(StreamingMp4Reader::new(Cursor::new(b"not-a-valid-mp4-container-stream".to_vec())), Err(ContainerError::Mp4Codec(_))));

    // 5. RAII temp-file guard must clean up the file on drop.
    let leaked_path = {
        let guard = TempMp4File::new("raii_cleanup");
        fs::write(guard.path(), b"temp-mp4-probe").expect("write temp file");
        assert!(guard.path().exists());
        guard.path().to_path_buf()
    };
    assert!(!leaked_path.exists(), "RAII TempMp4File must remove file on drop");
}
