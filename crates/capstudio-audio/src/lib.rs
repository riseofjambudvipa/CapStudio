// SPDX-License-Identifier: Apache-2.0

//! CapStudio Zero-GPL Audio DSP crate:
//! - Zero-GPL media container & codec decoding (`symphonia`), resampling, and waveform peak extraction
//! - EBU R128 loudness metering & 2-pass loudness mastering with 5 ms lookahead true-peak brickwall limiting (`ebur128`)
//! - Sidechain RMS BGM auto-ducking with proportional vocal-band biquad carving
//! - J-cut / L-cut equal-power cosine crossfades
//! - Beat/transient onset detection & plosive-safe zero-crossing cut snapping
//! - Spectral-flux onset, BPM beat-grid estimation & montage auto-cut snap planning
//! - Captiono-style live sound-synced kinetic caption SFX scheduling
//! - Offline broadcast voice enhancement & spectral Wiener denoising
//! - Zero-GPL neural dereverb/separation model registry (`MossFormer2`, `DeepFilterNet3`, `GTCRN`) & LUFS-locked stem mixer
//! - 5-band RBJ parametric EQ, dynamic split-band de-esser & 20 ms room-tone noise floor matcher
//! - 3-band Linkwitz-Riley 4th-order (LR4) multiband dynamics processor
//! - Woodworth spherical-head binaural panning & stereo field correlation analyzer
//! - Broadcast loudness compliance auditing (ITU-R BS.1770-5, EBU R 128 v5.0 / Tech 3341–3342, ATSC A/85:2026-07)
//! - Audio-reactive motion graphics FFT spectrum visualizer (Hann radix-2 FFT, log bands, pink tilt & ballistics)
//! - M23.1 multi-cam audio sync via FFT GCC-PHAT & OLS/MAD clock-drift estimator
//! - M23.4 dynamic EQ, split-band sibilance-ratio de-esser & STFT Berouti dialogue isolation
//! - M25.3 true-stereo 8-line Householder FDN reverb & stereo tapped early reflections

#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod adaptive_ambience;
pub mod adm_ear_qc;
pub mod ambisonics_foa;
pub mod audio_reactive_fft;
pub mod audio_restoration;
pub mod audio_restoration_dsp;
pub mod beat_sync;
pub mod broadcast_r128_guard;
pub mod caption_sfx;
pub mod crossfade;
pub mod dubbing_isochrony;
pub mod dugan_automixer;
pub mod dynamic_eq_isolate;
pub mod error;
pub mod fdn_filters;
pub mod fdn_reverb;
mod json_mini;
pub mod loudness;
pub mod loudness_compliance;
mod m23_dsp;
pub mod mastering;
mod mastering_ducking;
pub mod media_decode;
pub mod mossformer_stem_mixer;
pub mod multiband_dynamics;
pub mod multicam_sync;
pub mod music_retarget;
pub mod neural_stem_separator;
pub mod neural_stem_six;
mod music_retarget_dsp;
pub mod parametric_eq_deesser;
pub mod phase_vocoder_stretch;
pub mod snap;
pub mod spatial_binaural;
pub mod true_peak_fir;
pub mod true_peak_limiter;
pub mod viseme_mfcc;
pub mod voice_enhance;

pub use adaptive_ambience::{
    AMBIENCE_CARVE_HIGH_HZ, AMBIENCE_CARVE_LOW_HZ, AdaptiveAmbienceConfig, AdaptiveAmbienceOutput,
    AdaptiveAmbienceReport, MAX_CARVE_DEPTH_DB, process_dialogue_adaptive_ambience,
};
pub use adm_ear_qc::{
    AdmChannelLayout, AdmDirectBed714, AdmDownmixMetrics, AdmEarQcReport, AdmEarScene,
    AdmHoaInput, AdmObjectInput, MAX_ADM_FRAMES, MAX_ADM_TRUE_PEAK_DBTP,
    MAX_DOWNMIX_LOUDNESS_DRIFT_LU, MIN_MONO_PHASE_CORRELATION, audit_adm_ear_downmix_qc,
    downmix_51_to_20, downmix_714_to_51, render_adm_to_714,
};
pub use music_retarget::{
    BeatFeatureVector, CHROMA_BINS, MAX_RESIDUAL_STRETCH_PCT, MAX_RETARGET_BEATS, MFCC_BINS,
    MusicRemixSegment, MusicRetargetConfig, MusicRetargetPlan, MusicRetargetResult,
    MusicSplicePoint, compute_beat_similarity_matrix, extract_beat_features, plan_music_retarget,
    render_retargeted_music,
};
pub use ambisonics_foa::{
    FOA_CHANNEL_COUNT, FoaBuffer, FoaRotationDeg, FoaSourceConfig, FoaStereoOutput, MAX_FOA_FRAMES,
    decode_foa_to_stereo_binaural, encode_mono_to_foa_ambix, rotate_foa_so3,
};
pub use audio_reactive_fft::{
    AudioReactiveFftConfig, AudioReactiveFrame, AudioReactiveSpectrumReport, DEFAULT_ATTACK_MS,
    DEFAULT_DB_CEILING, DEFAULT_DB_FLOOR, DEFAULT_MAX_FREQ_HZ, DEFAULT_MIN_FREQ_HZ,
    DEFAULT_PINK_TILT_DB_PER_OCTAVE, DEFAULT_RELEASE_MS, MAX_FFT_SIZE, MAX_SPECTRUM_BANDS,
    MAX_SPECTRUM_FRAMES, MIN_FFT_SIZE, MIN_SPECTRUM_BANDS, SpectrumBandInfo,
    analyze_audio_reactive_fft,
};
pub use audio_restoration::{
    AudioRestorationConfig, AudioRestorationReport, AudioRestorationResult, DeclickConfig,
    DeclipConfig, DehumConfig, DeplosiveConfig, MAX_AR_ORDER, MAX_DEHUM_HARMONICS,
    MAX_RESTORED_ABS_SAMPLE, MIN_AR_ORDER, restore_audio_f32,
};
pub use audio_restoration_dsp::MAX_CLICK_RUN;
pub use beat_sync::{
    BeatDetectConfig, BeatGridReport, BeatMarker, CutSnapConfig, SnappedCut, detect_beat_grid,
    plan_beat_synced_cuts,
};
pub use broadcast_r128_guard::{
    BROADCAST_MAX_TRUE_PEAK_DBTP, BroadcastR128GuardConfig, BroadcastR128GuardReport,
    EBU_R128_S1_MAX_SHORT_TERM_LUFS, MIN_BROADCAST_STEREO_CORRELATION,
    enforce_broadcast_r128_s1_guard,
};
pub use caption_sfx::{
    CaptionSfxConfig, CaptionSfxPreset, CaptionTokenTiming, CaptionTriggerMode, ScheduledSfxEvent,
    schedule_caption_sfx,
};
pub use crossfade::{
    AudioCutWindow, CrossfadeCurve, CutTransitionKind, compute_jl_cut_window, render_crossfade_f32,
};
pub use dynamic_eq_isolate::{
    DENORMAL_FLUSH_THRESHOLD, DialogueIsolateConfig, DynamicEqBandConfig, DynamicEqIsolateReport,
    DynamicEqIsolateRequest, ISOLATE_FFT_SIZE, ISOLATE_HOP_SIZE, MIN_SPECTRAL_FLOOR_BETA,
    SplitDeEsserConfig, process_dynamic_eq_isolate, process_dynamic_eq_isolate_json,
};
pub use error::{AudioError, AudioResult};
pub use neural_stem_separator::{
    BANNED_NEURAL_STEM_TOKENS, MAX_NEURAL_STEM_SAMPLE_RATE_HZ, MAX_NEURAL_STEM_SAMPLES,
    MIN_NEURAL_STEM_SAMPLE_RATE_HZ, NEURAL_STEM_ALLOWED_SPDX, NEURAL_STEM_RAM_CEILING_MIB,
    NeuralStemConfig, NeuralStemModelKind, NeuralStemSeparator, SeparatedStems,
    StemMixGains, StemSeparatorBackend, normalize_audio_model_token,
    validate_neural_stem_model,
};
pub use fdn_filters::{
    FDN_DENORMAL_THRESHOLD, FDN_LINE_COUNT, ImpulseReverbMetrics, analyze_reverb_impulse_response,
    apply_householder_8, compute_prime_delay_lengths,
};
pub use fdn_reverb::{
    FdnReverbConfig, FdnReverbPreset, FdnReverbProcessor, FdnReverbReport, MAX_FDN_FRAMES,
    MAX_FDN_MOD_DEPTH_MS, MAX_FDN_MOD_RATE_HZ, MAX_FDN_PRE_DELAY_MS, MAX_FDN_ROOM_SIZE,
    MAX_FDN_RT60_S, MAX_FDN_SAMPLE_RATE, MIN_FDN_ROOM_SIZE, MIN_FDN_RT60_S, MIN_FDN_SAMPLE_RATE,
    probe_fdn_reverb_impulse, process_fdn_reverb_stereo,
};
pub use loudness::{
    LoudnessMeasurement, LoudnessTarget, apply_gain_db_in_place, measure_loudness_f32,
};
pub use loudness_compliance::{
    BroadcastLoudnessProfile, BroadcastProfileSpec, DialogueSpanMs, LoudnessComplianceConfig,
    LoudnessComplianceReport, LoudnessViolation, LoudnessViolationKind, MAX_DIALOGUE_SPANS,
    MIN_STABLE_LRA_DURATION_MS, SILENCE_LUFS_SENTINEL, audit_broadcast_loudness,
};
pub use mastering::{
    DuckingConfig, MasteringReport, apply_lookahead_true_peak_limiter, apply_sidechain_ducking,
    master_loudness_two_pass,
};
pub use media_decode::{
    DecodedPcm, WaveformPeak, decode_audio_bytes, decode_audio_file, extract_waveform_peaks,
    resample_pcm,
};
pub use mossformer_stem_mixer::{
    AudioModelDescriptor, LufsLockedStemMixer, NeuralAudioModelKind, PermissiveAudioModelRegistry,
    StemMixConfig, StemMixReport,
};
pub use multiband_dynamics::{
    BandDynamicsConfig, MultibandDynamicsConfig, MultibandReport, process_multiband_dynamics_mono,
};
pub use multicam_sync::{
    DEFAULT_BANDPASS_HIGH_HZ, DEFAULT_BANDPASS_LOW_HZ, DEFAULT_MIN_PSR, MulticamSyncConfig,
    MulticamSyncReport, MulticamSyncRequest, MulticamSyncStatus, WindowLagEstimate,
    sync_multicam_audio, sync_multicam_audio_json,
};
pub use parametric_eq_deesser::{
    DeEsserConfig, EqBandKind, EqDeEsserReport, ParametricEq5Config, ParametricEqBand,
    RoomToneProfile, compute_room_tone_match_gain_db, measure_room_tone,
    process_parametric_eq_and_deesser,
};
pub use phase_vocoder_stretch::{
    DEFAULT_PVOC_FFT_SIZE, MAX_PITCH_SEMITONES, MAX_PVOC_FFT_SIZE, MAX_PVOC_OUTPUT_SAMPLES,
    MAX_PVOC_SAMPLES, MAX_STRETCH_RATIO, MIN_PITCH_SEMITONES, MIN_PVOC_FFT_SIZE,
    MIN_STRETCH_RATIO, PhaseVocoderConfig, PhaseVocoderReport, PhaseVocoderRequest,
    process_phase_vocoder_stretch,
};
pub use snap::{OnsetSnapConfig, SnapOutcome, detect_energy_onsets, snap_cut_point};
pub use spatial_binaural::{
    BinauralPanConfig, StereoFieldReport, analyze_stereo_field, apply_binaural_pan_mono_to_stereo,
};
pub use true_peak_fir::{
    TP_DENORMAL_FLUSH, TP_FIR_PHASES, TP_FIR_TAPS_PER_PHASE, TP_SILENCE_FLOOR_DBTP,
    measure_true_peak_4x_bs1770,
};
pub use true_peak_limiter::{
    DEFAULT_LOOKAHEAD_MS, MAX_CEILING_DBTP, MAX_LIMITER_SAMPLE_RATE, MAX_LIMITER_SAMPLES,
    MAX_LOOKAHEAD_MS, MIN_CEILING_DBTP, MIN_LIMITER_SAMPLE_RATE, MIN_LOOKAHEAD_MS,
    TruePeakLimiterConfig, TruePeakLimiterReport, apply_bs1770_true_peak_limiter,
};
pub use viseme_mfcc::{
    ACOUSTIC_VISEME_FPS, AcousticVisemeConfig, AcousticVisemeFrame, AcousticVisemeId,
    MFCC_COEFFS, MFCC_FFT_SIZE, MFCC_MEL_BANDS, extract_acoustic_visemes_60fps,
};
pub use voice_enhance::{
    VoiceEnhanceConfig, VoiceEnhancePreset, VoiceEnhanceReport, enhance_voice_mono,
};

/// Milestone 30.4 — 3-Layer Procedural S-Roll Auto-Foley Engine.
pub mod sroll_foley;
/// Milestone 30.4 — Pure-Rust Voice FX DSP Engine.
pub mod voice_fx;
pub use sroll_foley::{SROLL_BED_TARGET_DB, SROLL_PEAK_CEILING_DBFS, SROLL_PHONE_LPF_HZ, SROLL_TACTILE_TARGET_DB, SROLL_TRANSITION_TARGET_DB, SRollFoleyConfig, SRollFoleyEvent, SRollFoleyEventKind, SRollFoleyReport, SRollLayerStats, apply_phone_speaker_lpf, render_sroll_foley_mono};
pub use voice_fx::{VoiceFxConfig, VoiceFxPreset, VoiceFxReport, apply_voice_fx_mono};

/// Milestone 32.3 — Pro Dialogue Auto-Leveler (ITU-R BS.1770-5 AGC), Click/Breath & Room-Tone.
pub mod dialogue_polish;
/// Milestone 32.3 — Stationary Levinson-Durbin AR(p) Room-Tone Matcher & Synthesizer.
pub mod room_tone_ar;
pub use dialogue_polish::{
    DialoguePolishConfig, DialoguePolishReport, MAX_DIALOGUE_POLISH_SAMPLES, polish_dialogue_mono,
};
pub use room_tone_ar::{
    MAX_PARCOR_STABILITY, MAX_ROOM_TONE_AR_ORDER, MIN_ROOM_TONE_AR_ORDER, RoomToneArModel,
    fit_room_tone_ar_model, synthesize_room_tone_ar,
};

/// Milestone 39.3 — Pure-Rust STFT spectral voice mastering (dereverb, de-esser, de-plosive).
pub mod spectral_voice_master;
pub use spectral_voice_master::{
    DEESSER_HARD_CAP_DB, DEREVERB_ALPHA_DD, DEREVERB_GAIN_FLOOR, STFT_FFT_SIZE, STFT_HOP_SIZE,
    STFT_NUM_BINS, SpectralVoiceMasterConfig, SpectralVoiceMasterReport,
    process_spectral_voice_master,
};

#[cfg(test)]
mod tests {
    use std::f32::consts::TAU;

    use super::*;

    fn generate_sine_stereo(sample_rate: u32, seconds: f32, freq_hz: f32, amp: f32) -> Vec<f32> {
        let frames = (sample_rate as f32 * seconds) as usize;
        let mut out = Vec::with_capacity(frames * 2);
        for n in 0..frames {
            let s = (TAU * freq_hz * n as f32 / sample_rate as f32).sin() * amp;
            out.push(s);
            out.push(s);
        }
        out
    }

    #[test]
    fn ebur128_loudness_meter_measures_and_normalizes_toward_youtube_target() {
        // 2 seconds of stereo 1 kHz sine at -20 dBFS (~ -20 LUFS)
        let mut pcm = generate_sine_stereo(48_000, 2.0, 1_000.0, 0.1);
        let before = measure_loudness_f32(&pcm, 2, 48_000, LoudnessTarget::YouTubeStreaming)
            .expect("measure loudness before");

        assert!(before.integrated_lufs.is_finite());
        assert!(before.integrated_lufs < -17.0 && before.integrated_lufs > -24.0);
        assert!(before.recommended_gain_db > 3.0);

        apply_gain_db_in_place(&mut pcm, before.recommended_gain_db).expect("apply gain");
        let after = measure_loudness_f32(&pcm, 2, 48_000, LoudnessTarget::YouTubeStreaming)
            .expect("measure loudness after");

        assert!((after.integrated_lufs - (-14.0)).abs() < 0.8);
        assert!(after.true_peak_dbtp <= -0.9);
    }

    #[test]
    fn equal_power_cosine_crossfade_and_jl_cut_bounds_are_exact() {
        let j_cut = compute_jl_cut_window(
            48_000,
            CutTransitionKind::JCut {
                audio_lead_frames: 12_000,
                overlap_frames: 2_000,
            },
        )
        .expect("compute J-cut");
        assert_eq!(j_cut.start_frame, 35_000);
        assert_eq!(j_cut.end_frame, 37_000);

        let l_cut = compute_jl_cut_window(
            48_000,
            CutTransitionKind::LCut {
                audio_trail_frames: 6_000,
                overlap_frames: 1_000,
            },
        )
        .expect("compute L-cut");
        assert_eq!(l_cut.start_frame, 53_500);
        assert_eq!(l_cut.end_frame, 54_500);

        // Equal-power cosine crossfade between constant 0.5 signals preserves midpoint >= 0.707 * 0.5
        let outgoing = vec![0.5_f32; 202]; // 101 stereo frames
        let incoming = vec![0.5_f32; 202];
        let mixed = render_crossfade_f32(&outgoing, &incoming, 2, CrossfadeCurve::EqualPowerCosine)
            .expect("render crossfade");

        assert!((mixed[0] - 0.5).abs() < 1e-5);
        assert!((mixed[200] - 0.5).abs() < 1e-5);
        // Midpoint frame 50: cos(pi/4)*0.5 + sin(pi/4)*0.5 = sqrt(2)*0.5 ≈ 0.7071
        let mid = mixed[50 * 2];
        assert!((mid - (std::f32::consts::FRAC_1_SQRT_2)).abs() < 1e-4);
    }

    #[test]
    fn beat_onset_detection_and_zero_crossing_snap_work_reliably() {
        // 1 second mono at 48 kHz with a sharp percussive burst at frame 24_000.
        let mut mono = vec![0.001_f32; 48_000];
        for (i, sample) in mono[24_000..25_000].iter_mut().enumerate() {
            *sample = (TAU * 220.0 * i as f32 / 48_000.0).sin() * 0.85;
        }

        let onsets = detect_energy_onsets(&mono, 1, OnsetSnapConfig::default())
            .expect("detect onsets");
        assert!(!onsets.is_empty());

        let snapped_beat = snap_cut_point(&mono, 1, 24_100, &onsets, 512, 128)
            .expect("snap to beat");
        assert!(matches!(snapped_beat, SnapOutcome::BeatOnset(_)));

        // Far from any onset, snap inside a sine wave should land on a zero-crossing.
        let sine_mono: Vec<f32> = (0..4_800)
            .map(|n| (TAU * 440.0 * n as f32 / 48_000.0).sin() * 0.6)
            .collect();
        let snapped_zc = snap_cut_point(&sine_mono, 1, 1_000, &[], 200, 128)
            .expect("snap to zero crossing");
        assert!(matches!(snapped_zc, SnapOutcome::ZeroCrossing(_)));
        assert!(sine_mono[snapped_zc.frame()].abs() < 0.05);
    }

    #[test]
    fn captiono_style_caption_sfx_humanizes_without_consecutive_variant_repeats() {
        let tokens = vec![
            CaptionTokenTiming {
                text: "CapStudio".to_string(),
                start_ms: 1_000,
                end_ms: 1_900,
            },
            CaptionTokenTiming {
                text: "   ".to_string(),
                start_ms: 1_900,
                end_ms: 2_000,
            },
            CaptionTokenTiming {
                text: "Live!".to_string(),
                start_ms: 2_000,
                end_ms: 2_500,
            },
        ];

        let cfg = CaptionSfxConfig::default();
        let events = schedule_caption_sfx(&tokens, cfg).expect("schedule per-character sfx");
        assert_eq!(events.len(), 9 + 5); // "CapStudio" (9) + "Live!" (5)

        for pair in events.windows(2) {
            assert_ne!(pair[0].variant_index, pair[1].variant_index);
            assert!(pair[0].timestamp_ms <= pair[1].timestamp_ms);
        }
        for event in &events {
            assert!(event.pitch_semitones.abs() <= cfg.pitch_jitter_semitones + 1e-5);
            let expected_center = cfg.base_gain_db + cfg.voice_duck_db;
            assert!((event.effective_gain_db - expected_center).abs() <= cfg.gain_jitter_db + 1e-5);
        }
    }

    #[test]
    fn invalid_dsp_inputs_are_rejected_cleanly() {
        assert!(matches!(
            measure_loudness_f32(&[0.0, 0.0], 2, 0, LoudnessTarget::YouTubeStreaming),
            Err(AudioError::InvalidSampleRate(0))
        ));
        assert!(matches!(
            measure_loudness_f32(&[0.0, 0.0, 0.0], 2, 48_000, LoudnessTarget::BroadcastEbu),
            Err(AudioError::InvalidBufferLayout(_))
        ));
        assert!(matches!(
            compute_jl_cut_window(
                100,
                CutTransitionKind::JCut {
                    audio_lead_frames: 500,
                    overlap_frames: 100,
                }
            ),
            Err(AudioError::InvalidArgument(_))
        ));
        assert!(matches!(
            schedule_caption_sfx(
                &[CaptionTokenTiming {
                    text: "bad".to_string(),
                    start_ms: 500,
                    end_ms: 400,
                }],
                CaptionSfxConfig::default()
            ),
            Err(AudioError::InvalidArgument(_))
        ));
    }
}
