// SPDX-License-Identifier: Apache-2.0

//! Zero-GPL audio media decoding (`symphonia`), pure-Rust resampling & channel folding,
//! and exact waveform peak extraction (`min`, `max`, `rms`).

use std::f64::consts::PI;
use std::fs::File;
use std::io::{Cursor, ErrorKind};
use std::path::Path;

use serde::{Deserialize, Serialize};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{CODEC_TYPE_NULL, DecoderOptions};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use crate::error::AudioError;

const MIN_SAMPLE_RATE: u32 = 8_000;
const MAX_SAMPLE_RATE: u32 = 384_000;
const MAX_CHANNELS: u16 = 16;
const LANCZOS_RADIUS: i64 = 3;

/// Interleaved 32-bit floating-point PCM audio buffer normalized to `[-1.0, 1.0]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecodedPcm {
    /// Sample rate in Hertz (e.g., `16_000`, `44_100`, `48_000`).
    pub sample_rate: u32,
    /// Number of interleaved channels (e.g., `1` for mono, `2` for stereo).
    pub channels: u16,
    /// Interleaved floating-point PCM samples in `[-1.0, 1.0]`.
    pub samples: Vec<f32>,
}

impl DecodedPcm {
    /// Returns the number of multi-channel frames in this buffer.
    #[must_use]
    pub fn frame_count(&self) -> usize {
        if self.channels == 0 {
            0
        } else {
            self.samples.len() / usize::from(self.channels)
        }
    }

    /// Returns the audio duration in seconds.
    #[must_use]
    pub fn duration_secs(&self) -> f64 {
        if self.sample_rate == 0 {
            0.0
        } else {
            self.frame_count() as f64 / f64::from(self.sample_rate)
        }
    }
}

/// Exact amplitude peak and RMS statistics for a single waveform bucket.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WaveformPeak {
    /// Minimum sample amplitude in the bucket (`[-1.0, 1.0]`).
    pub min: f32,
    /// Maximum sample amplitude in the bucket (`[-1.0, 1.0]`).
    pub max: f32,
    /// Root-mean-square amplitude in the bucket (`[0.0, 1.0]`).
    pub rms: f32,
}

/// Decodes an in-memory audio container/bitstream into interleaved `f32` PCM (`[-1.0, 1.0]`).
pub fn decode_audio_bytes(bytes: &[u8], hint_ext: Option<&str>) -> Result<DecodedPcm, AudioError> {
    if bytes.is_empty() {
        return Err(AudioError::Decode("audio input bytes are empty".to_string()));
    }
    let hint = build_hint(hint_ext);
    let mss = MediaSourceStream::new(Box::new(Cursor::new(bytes.to_vec())), Default::default());
    decode_from_media_source(mss, &hint)
}

/// Decodes an audio file from disk into interleaved `f32` PCM (`[-1.0, 1.0]`).
pub fn decode_audio_file(path: &Path) -> Result<DecodedPcm, AudioError> {
    let file = File::open(path)?;
    if file.metadata()?.len() == 0 {
        return Err(AudioError::Decode(format!(
            "audio file is empty: {}",
            path.display()
        )));
    }
    let hint = build_hint(path.extension().and_then(|e| e.to_str()));
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    decode_from_media_source(mss, &hint)
}

fn build_hint(ext: Option<&str>) -> Hint {
    let mut hint = Hint::new();
    if let Some(raw) = ext {
        let trimmed = raw.trim().trim_start_matches('.');
        if !trimmed.is_empty() {
            hint.with_extension(trimmed);
        }
    }
    hint
}

fn decode_from_media_source(
    mss: MediaSourceStream,
    hint: &Hint,
) -> Result<DecodedPcm, AudioError> {
    let probed = symphonia::default::get_probe()
        .format(hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|err| AudioError::Decode(format!("failed to probe audio format: {err}")))?;

    let mut format = probed.format;
    let track = format
        .default_track()
        .filter(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .or_else(|| format.tracks().iter().find(|t| t.codec_params.codec != CODEC_TYPE_NULL))
        .ok_or_else(|| AudioError::Decode("no supported audio track found".to_string()))?;

    let track_id = track.id;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|err| AudioError::Decode(format!("failed to create audio decoder: {err}")))?;

    let mut sample_rate: Option<u32> = None;
    let mut channels: Option<u16> = None;
    let mut samples: Vec<f32> = Vec::new();
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(SymphoniaError::IoError(err)) if err.kind() == ErrorKind::UnexpectedEof => break,
            Err(SymphoniaError::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(err) => return Err(AudioError::Decode(format!("failed to read packet: {err}"))),
        };
        if packet.track_id() != track_id {
            continue;
        }

        let decoded = decoder
            .decode(&packet)
            .map_err(|err| AudioError::Decode(format!("failed to decode packet: {err}")))?;
        let spec = *decoded.spec();
        let packet_rate = spec.rate;
        let packet_channels = u16::try_from(spec.channels.count())
            .map_err(|_| AudioError::InvalidChannelCount(spec.channels.count() as u32))?;
        validate_sample_rate(packet_rate)?;
        validate_channel_count(packet_channels)?;

        if sample_rate.is_some_and(|prev| prev != packet_rate) {
            return Err(AudioError::Decode("variable sample rate stream is unsupported".to_string()));
        }
        if channels.is_some_and(|prev| prev != packet_channels) {
            return Err(AudioError::Decode("variable channel count stream is unsupported".to_string()));
        }
        sample_rate = Some(packet_rate);
        channels = Some(packet_channels);

        let needed = decoded.capacity() * usize::from(packet_channels);
        if sample_buf.as_ref().is_none_or(|b| b.capacity() < needed) {
            sample_buf = Some(SampleBuffer::<f32>::new(decoded.capacity() as u64, spec));
        }
        const MAX_DECODED_PCM_SAMPLES: usize = 57_600_000;
        if let Some(buf) = sample_buf.as_mut() {
            buf.copy_interleaved_ref(decoded);
            if samples.len().saturating_add(buf.samples().len()) > MAX_DECODED_PCM_SAMPLES {
                return Err(AudioError::Decode(format!(
                    "decoded PCM stream exceeds safety ceiling of {MAX_DECODED_PCM_SAMPLES} samples"
                )));
            }
            samples.extend(
                buf.samples()
                    .iter()
                    .map(|&s| if s.is_finite() { s.clamp(-1.0, 1.0) } else { 0.0 }),
            );
        }
    }

    match (sample_rate, channels) {
        (Some(sr), Some(ch)) if !samples.is_empty() => Ok(DecodedPcm {
            sample_rate: sr,
            channels: ch,
            samples,
        }),
        _ => Err(AudioError::Decode(
            "audio stream contained no decodable PCM samples".to_string(),
        )),
    }
}

/// Resamples interleaved PCM audio to `target_sample_rate` and `target_channels`.
///
/// Uses pure-Rust channel folding (e.g., stereo-to-mono averaging or mono-to-stereo duplication)
/// combined with anti-aliased Lanczos-3 sinc interpolation.
pub fn resample_pcm(
    pcm: &DecodedPcm,
    target_sample_rate: u32,
    target_channels: u16,
) -> Result<DecodedPcm, AudioError> {
    validate_pcm_buffer(pcm)?;
    validate_sample_rate(target_sample_rate)?;
    validate_channel_count(target_channels)?;

    let src_frames = pcm.frame_count();
    if src_frames == 0 {
        return Ok(DecodedPcm {
            sample_rate: target_sample_rate,
            channels: target_channels,
            samples: Vec::new(),
        });
    }

    let folded = fold_channels(&pcm.samples, pcm.channels, target_channels);
    if pcm.sample_rate == target_sample_rate {
        return Ok(DecodedPcm {
            sample_rate: target_sample_rate,
            channels: target_channels,
            samples: folded,
        });
    }

    let ch = usize::from(target_channels);
    let out_frames_u128 = ((src_frames as u128) * u128::from(target_sample_rate)
        + u128::from(pcm.sample_rate) / 2)
        / u128::from(pcm.sample_rate);
    let out_frames = usize::try_from(out_frames_u128.max(1)).map_err(|_| {
        AudioError::InvalidArgument("resampled output frame count overflows usize".to_string())
    })?;

    let ratio = f64::from(pcm.sample_rate) / f64::from(target_sample_rate);
    let filter_scale = ratio.max(1.0);
    let support = (LANCZOS_RADIUS as f64 * filter_scale).ceil() as i64;
    let max_frame_idx = (src_frames - 1) as i64;

    const MAX_RESAMPLED_SAMPLES: usize = 64_000_000;
    let total_samples = out_frames
        .checked_mul(ch)
        .filter(|&n| n <= MAX_RESAMPLED_SAMPLES)
        .ok_or_else(|| {
            AudioError::InvalidArgument(format!(
                "resampled output exceeds maximum safe sample count ({MAX_RESAMPLED_SAMPLES})"
            ))
        })?;
    let mut out = vec![0.0_f32; total_samples];
    let mut accum = vec![0.0_f64; ch];

    for out_idx in 0..out_frames {
        let src_pos = (out_idx as f64) * ratio;
        let center = src_pos.floor() as i64;
        accum.fill(0.0);
        let mut weight_sum = 0.0_f64;

        for tap in (center - support + 1)..=(center + support) {
            let w = lanczos_kernel((src_pos - tap as f64) / filter_scale, LANCZOS_RADIUS as f64);
            if w == 0.0 {
                continue;
            }
            let frame_base = (tap.clamp(0, max_frame_idx) as usize) * ch;
            for c in 0..ch {
                accum[c] += f64::from(folded[frame_base + c]) * w;
            }
            weight_sum += w;
        }

        let out_base = out_idx * ch;
        if weight_sum.abs() > 1e-12 {
            for c in 0..ch {
                out[out_base + c] = (accum[c] / weight_sum).clamp(-1.0, 1.0) as f32;
            }
        }
    }

    Ok(DecodedPcm {
        sample_rate: target_sample_rate,
        channels: target_channels,
        samples: out,
    })
}

/// Extracts `bucket_count` waveform peak buckets (`min`, `max`, `rms`) across `pcm`.
pub fn extract_waveform_peaks(
    pcm: &DecodedPcm,
    bucket_count: usize,
) -> Result<Vec<WaveformPeak>, AudioError> {
    validate_pcm_buffer(pcm)?;
    const MAX_WAVEFORM_BUCKETS: usize = 1_000_000;
    if bucket_count == 0 || bucket_count > MAX_WAVEFORM_BUCKETS {
        return Err(AudioError::InvalidArgument(format!(
            "bucket_count must be within 1..={MAX_WAVEFORM_BUCKETS}"
        )));
    }

    let total_frames = pcm.frame_count();
    if total_frames == 0 {
        return Err(AudioError::InvalidArgument(
            "cannot extract waveform peaks from an empty PCM buffer".to_string(),
        ));
    }

    let ch = usize::from(pcm.channels);
    let mut peaks = Vec::with_capacity(bucket_count);

    for bucket in 0..bucket_count {
        let start_frame = ((((bucket as u128) * (total_frames as u128)) / (bucket_count as u128)) as usize)
            .min(total_frames - 1);
        let end_frame = (((((bucket + 1) as u128) * (total_frames as u128)) / (bucket_count as u128)) as usize)
            .max(start_frame + 1)
            .min(total_frames);

        let slice = &pcm.samples[start_frame * ch..end_frame * ch];
        let mut min_val = f32::INFINITY;
        let mut max_val = f32::NEG_INFINITY;
        let mut sum_sq = 0.0_f64;

        for &sample in slice {
            let s = if sample.is_finite() { sample.clamp(-1.0, 1.0) } else { 0.0 };
            min_val = min_val.min(s);
            max_val = max_val.max(s);
            sum_sq += f64::from(s) * f64::from(s);
        }

        let rms = (sum_sq / slice.len() as f64).sqrt().clamp(0.0, 1.0) as f32;
        peaks.push(WaveformPeak {
            min: min_val.clamp(-1.0, 1.0),
            max: max_val.clamp(-1.0, 1.0),
            rms,
        });
    }

    Ok(peaks)
}

fn fold_channels(samples: &[f32], src_channels: u16, dst_channels: u16) -> Vec<f32> {
    if src_channels == dst_channels {
        return samples.to_vec();
    }
    let (src_ch, dst_ch) = (usize::from(src_channels), usize::from(dst_channels));
    let mut out = Vec::with_capacity((samples.len() / src_ch) * dst_ch);

    for frame in samples.chunks_exact(src_ch) {
        if dst_ch == 1 {
            let sum: f32 = frame.iter().copied().sum();
            out.push((sum / src_ch as f32).clamp(-1.0, 1.0));
        } else if src_ch == 1 {
            let s = frame[0].clamp(-1.0, 1.0);
            out.extend(std::iter::repeat_n(s, dst_ch));
        } else if dst_ch == 2 && src_ch > 2 {
            let (mut l_sum, mut r_sum, mut l_cnt, mut r_cnt) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
            for (idx, &s) in frame.iter().enumerate() {
                if idx % 2 == 0 {
                    l_sum += s;
                    l_cnt += 1.0;
                } else {
                    r_sum += s;
                    r_cnt += 1.0;
                }
            }
            out.push((l_sum / l_cnt.max(1.0)).clamp(-1.0, 1.0));
            out.push((r_sum / r_cnt.max(1.0)).clamp(-1.0, 1.0));
        } else {
            for c in 0..dst_ch {
                out.push(frame[c % src_ch].clamp(-1.0, 1.0));
            }
        }
    }
    out
}

fn lanczos_kernel(x: f64, radius: f64) -> f64 {
    let ax = x.abs();
    if ax < 1e-12 {
        1.0
    } else if ax >= radius {
        0.0
    } else {
        let pi_x = PI * ax;
        let pi_x_r = pi_x / radius;
        (pi_x.sin() / pi_x) * (pi_x_r.sin() / pi_x_r)
    }
}

fn validate_sample_rate(sample_rate: u32) -> Result<(), AudioError> {
    if !(MIN_SAMPLE_RATE..=MAX_SAMPLE_RATE).contains(&sample_rate) {
        return Err(AudioError::InvalidSampleRate(sample_rate));
    }
    Ok(())
}

fn validate_channel_count(channels: u16) -> Result<(), AudioError> {
    if channels == 0 || channels > MAX_CHANNELS {
        return Err(AudioError::InvalidChannelCount(u32::from(channels)));
    }
    Ok(())
}

fn validate_pcm_buffer(pcm: &DecodedPcm) -> Result<(), AudioError> {
    validate_sample_rate(pcm.sample_rate)?;
    validate_channel_count(pcm.channels)?;
    let ch = usize::from(pcm.channels);
    if !pcm.samples.len().is_multiple_of(ch) {
        return Err(AudioError::InvalidBufferLayout(format!(
            "sample count {} is not divisible by channel count {ch}",
            pcm.samples.len()
        )));
    }
    Ok(())
}
