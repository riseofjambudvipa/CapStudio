// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Symphonia media decoding, resampling, and waveform peak extraction.

use std::f32::consts::TAU;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use capstudio_audio::{
    AudioError, DecodedPcm, decode_audio_bytes, decode_audio_file, extract_waveform_peaks,
    resample_pcm,
};

fn build_pcm16_wav_bytes(sample_rate: u32, channels: u16, interleaved_f32: &[f32]) -> Vec<u8> {
    let bits_per_sample: u16 = 16;
    let bytes_per_sample = u32::from(bits_per_sample / 8);
    let data_bytes = (interleaved_f32.len() as u32) * bytes_per_sample;
    let byte_rate = sample_rate * u32::from(channels) * bytes_per_sample;
    let block_align = channels * (bits_per_sample / 8);
    let riff_chunk_size = 36 + data_bytes;

    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&riff_chunk_size.to_le_bytes());
    wav.extend_from_slice(b"WAVE");

    // fmt chunk
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes()); // PCM fmt size
    wav.extend_from_slice(&1_u16.to_le_bytes()); // PCM format tag
    wav.extend_from_slice(&channels.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&bits_per_sample.to_le_bytes());

    // data chunk
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in interleaved_f32 {
        let clamped = s.clamp(-1.0, 1.0);
        let quantized = (clamped * 32_767.0).round() as i16;
        wav.extend_from_slice(&quantized.to_le_bytes());
    }
    wav
}

fn generate_stereo_sine(sample_rate: u32, frames: usize, freq_hz: f32, amp: f32) -> Vec<f32> {
    let mut out = Vec::with_capacity(frames * 2);
    for n in 0..frames {
        let s = (TAU * freq_hz * n as f32 / sample_rate as f32).sin() * amp;
        out.push(s);
        out.push(s);
    }
    out
}

fn unique_temp_wav_path(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "capstudio_audio_{tag}_{}_{nanos}.wav",
        std::process::id()
    ))
}

#[test]
fn decode_wav_bytes_and_file_48khz_stereo_exact_metadata_and_samples() {
    let sample_rate = 48_000;
    let frames = 24_000; // 0.5 seconds
    let source = generate_stereo_sine(sample_rate, frames, 440.0, 0.75);
    let wav_bytes = build_pcm16_wav_bytes(sample_rate, 2, &source);

    let from_bytes = decode_audio_bytes(&wav_bytes, Some("wav")).expect("decode wav bytes");
    assert_eq!(from_bytes.sample_rate, sample_rate);
    assert_eq!(from_bytes.channels, 2);
    assert_eq!(from_bytes.frame_count(), frames);
    assert_eq!(from_bytes.samples.len(), frames * 2);

    // Check sample fidelity within 16-bit quantization tolerance.
    for (decoded, expected) in from_bytes.samples.iter().zip(source.iter()) {
        assert!((*decoded - *expected).abs() < 2e-4);
    }

    let temp_path = unique_temp_wav_path("decode_48k");
    fs::write(&temp_path, &wav_bytes).expect("write temp wav");
    let from_file = decode_audio_file(&temp_path).expect("decode wav file");
    let _ = fs::remove_file(&temp_path);

    assert_eq!(from_file.sample_rate, sample_rate);
    assert_eq!(from_file.channels, 2);
    assert_eq!(from_file.frame_count(), frames);
    assert_eq!(from_file.samples, from_bytes.samples);
}

#[test]
fn resample_48khz_stereo_to_16khz_mono_and_44_1khz_to_48khz_stereo() {
    let frames_48k = 48_000; // 1.0 second
    let freq_hz = 440.0_f32;
    let amp = 0.8_f32;
    let stereo_48k = DecodedPcm {
        sample_rate: 48_000,
        channels: 2,
        samples: generate_stereo_sine(48_000, frames_48k, freq_hz, amp),
    };

    // 48 kHz stereo -> 16 kHz mono (Whisper / VAD pipeline)
    let mono_16k = resample_pcm(&stereo_48k, 16_000, 1).expect("resample to 16k mono");
    assert_eq!(mono_16k.sample_rate, 16_000);
    assert_eq!(mono_16k.channels, 1);
    assert_eq!(mono_16k.frame_count(), 16_000);
    assert_eq!(mono_16k.samples.len(), 16_000);

    // Verify interior signal integrity against analytical 440 Hz sine at 16 kHz.
    let mut max_err = 0.0_f32;
    for (i, &sample) in mono_16k.samples.iter().enumerate().take(15_900).skip(100) {
        let expected = (TAU * freq_hz * i as f32 / 16_000.0).sin() * amp;
        let err = (sample - expected).abs();
        if err > max_err {
            max_err = err;
        }
    }
    assert!(
        max_err < 0.02,
        "resampled 440 Hz sine drifted too far: max_err={max_err}"
    );

    // 44.1 kHz mono -> 48 kHz stereo (Opus export pipeline)
    let frames_44k = 4_410; // 0.1 seconds
    let mono_44k_samples: Vec<f32> = (0..frames_44k)
        .map(|n| (TAU * 500.0 * n as f32 / 44_100.0).sin() * 0.5)
        .collect();
    let mono_44k = DecodedPcm {
        sample_rate: 44_100,
        channels: 1,
        samples: mono_44k_samples,
    };
    let stereo_48k_out = resample_pcm(&mono_44k, 48_000, 2).expect("upsample to 48k stereo");
    assert_eq!(stereo_48k_out.sample_rate, 48_000);
    assert_eq!(stereo_48k_out.channels, 2);
    assert_eq!(stereo_48k_out.frame_count(), 4_800);
    for pair in stereo_48k_out.samples.as_chunks::<2>().0 {
        assert!((pair[0] - pair[1]).abs() < 1e-6);
    }
}

#[test]
fn extract_waveform_peaks_validates_bounds_and_silence_vs_sine_contrast() {
    let sample_rate = 48_000;
    let half_frames = 24_000;
    // First 0.5s silence, second 0.5s 440 Hz sine wave at amplitude 0.8
    let mut samples = vec![0.0_f32; half_frames * 2];
    samples.extend(generate_stereo_sine(sample_rate, half_frames, 440.0, 0.8));

    let pcm = DecodedPcm {
        sample_rate,
        channels: 2,
        samples,
    };

    let peaks = extract_waveform_peaks(&pcm, 64).expect("extract 64 waveform peaks");
    assert_eq!(peaks.len(), 64);

    for peak in &peaks {
        assert!(peak.min <= 0.0, "expected min <= 0, got {}", peak.min);
        assert!(peak.max >= 0.0, "expected max >= 0, got {}", peak.max);
        assert!(
            (0.0..=1.0).contains(&peak.rms),
            "expected 0 <= rms <= 1, got {}",
            peak.rms
        );
    }

    // First 32 buckets are pure silence.
    for silent in &peaks[..32] {
        assert_eq!(silent.min, 0.0);
        assert_eq!(silent.max, 0.0);
        assert_eq!(silent.rms, 0.0);
    }

    // Last 32 buckets contain the 0.8 amplitude sine wave (RMS ~ 0.8 / sqrt(2) ≈ 0.566).
    for active in &peaks[32..] {
        assert!(active.min < -0.75);
        assert!(active.max > 0.75);
        assert!((active.rms - (0.8 / std::f32::consts::SQRT_2)).abs() < 0.05);
    }
}

#[test]
fn negative_cases_reject_corrupt_empty_zero_and_missing_inputs() {
    // Empty bytes
    assert!(matches!(
        decode_audio_bytes(&[], Some("wav")),
        Err(AudioError::Decode(_))
    ));

    // Corrupt bytes
    let garbage = [0xDE_u8, 0xAD, 0xBE, 0xEF, 0x00, 0x11, 0x22, 0x33];
    assert!(matches!(
        decode_audio_bytes(&garbage, Some("wav")),
        Err(AudioError::Decode(_))
    ));

    // Missing file path
    let missing = unique_temp_wav_path("does_not_exist");
    assert!(matches!(
        decode_audio_file(&missing),
        Err(AudioError::Io(_))
    ));

    let valid_pcm = DecodedPcm {
        sample_rate: 48_000,
        channels: 2,
        samples: vec![0.1, -0.1, 0.2, -0.2],
    };

    // 0 buckets
    assert!(matches!(
        extract_waveform_peaks(&valid_pcm, 0),
        Err(AudioError::InvalidArgument(_))
    ));

    // Empty PCM buffer for waveform extraction
    let empty_pcm = DecodedPcm {
        sample_rate: 48_000,
        channels: 2,
        samples: Vec::new(),
    };
    assert!(matches!(
        extract_waveform_peaks(&empty_pcm, 16),
        Err(AudioError::InvalidArgument(_))
    ));

    // 0 target sample rate
    assert!(matches!(
        resample_pcm(&valid_pcm, 0, 1),
        Err(AudioError::InvalidSampleRate(0))
    ));

    // 0 target channels
    assert!(matches!(
        resample_pcm(&valid_pcm, 16_000, 0),
        Err(AudioError::InvalidChannelCount(0))
    ));

    // Misaligned interleaved buffer
    let bad_layout = DecodedPcm {
        sample_rate: 48_000,
        channels: 2,
        samples: vec![0.0, 0.1, 0.2],
    };
    assert!(matches!(
        extract_waveform_peaks(&bad_layout, 4),
        Err(AudioError::InvalidBufferLayout(_))
    ));
}
