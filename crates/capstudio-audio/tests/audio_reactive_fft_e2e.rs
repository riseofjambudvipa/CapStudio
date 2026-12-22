// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Milestone 21.3 Audio-Reactive Motion Graphics FFT Spectrum Visualizer.

use std::f32::consts::TAU;

use capstudio_audio::{
    AudioError, AudioReactiveFftConfig, analyze_audio_reactive_fft,
};

fn generate_sine_pcm(
    sample_rate: u32,
    channels: u16,
    duration_sec: f32,
    freq_hz: f32,
    amp: f32,
) -> Vec<f32> {
    let frames = (sample_rate as f32 * duration_sec) as usize;
    let mut out = Vec::with_capacity(frames * channels as usize);
    for n in 0..frames {
        let s = (TAU * freq_hz * n as f32 / sample_rate as f32).sin() * amp;
        for _ in 0..channels {
            out.push(s);
        }
    }
    out
}

#[test]
fn bass_mid_high_sines_activate_respective_motion_drivers_and_peak_bands() {
    let cfg = AudioReactiveFftConfig {
        fft_size: 1_024,
        num_bands: 32,
        fps: 60.0,
        pink_tilt_db_per_octave: 0.0,
        attack_ms: 0.0,
        release_ms: 0.0,
        ..AudioReactiveFftConfig::default()
    };

    // 80 Hz bass sine
    let bass_pcm = generate_sine_pcm(48_000, 2, 0.25, 80.0, 0.7);
    let bass_rep = analyze_audio_reactive_fft(&bass_pcm, 2, 48_000, cfg).expect("bass fft");
    assert!(!bass_rep.is_silent);
    assert_eq!(bass_rep.bands_meta.len(), 32);
    let mid_frame = &bass_rep.frames[bass_rep.frames.len() / 2];
    assert!(
        mid_frame.bass > mid_frame.mid * 2.0 && mid_frame.bass > mid_frame.high * 2.0,
        "expected bass driver to dominate: bass={}, mid={}, high={}",
        mid_frame.bass,
        mid_frame.mid,
        mid_frame.high
    );
    assert!(
        (mid_frame.peak_freq_hz - 80.0).abs() < 35.0,
        "expected peak near 80 Hz, got {}",
        mid_frame.peak_freq_hz
    );

    // 1000 Hz mid sine
    let mid_pcm = generate_sine_pcm(48_000, 1, 0.25, 1_000.0, 0.7);
    let mid_rep = analyze_audio_reactive_fft(&mid_pcm, 1, 48_000, cfg).expect("mid fft");
    let m_frame = &mid_rep.frames[mid_rep.frames.len() / 2];
    assert!(
        m_frame.mid > m_frame.bass * 2.0 && m_frame.mid > m_frame.high * 2.0,
        "expected mid driver to dominate: bass={}, mid={}, high={}",
        m_frame.bass,
        m_frame.mid,
        m_frame.high
    );
    assert!(
        (m_frame.peak_freq_hz - 1_000.0).abs() < 250.0,
        "expected peak near 1000 Hz, got {}",
        m_frame.peak_freq_hz
    );

    // 8000 Hz high sine
    let high_pcm = generate_sine_pcm(48_000, 1, 0.25, 8_000.0, 0.7);
    let high_rep = analyze_audio_reactive_fft(&high_pcm, 1, 48_000, cfg).expect("high fft");
    let h_frame = &high_rep.frames[high_rep.frames.len() / 2];
    assert!(
        h_frame.high > h_frame.bass * 2.0 && h_frame.high > h_frame.mid * 2.0,
        "expected high driver to dominate: bass={}, mid={}, high={}",
        h_frame.bass,
        h_frame.mid,
        h_frame.high
    );
    assert!(
        (h_frame.peak_freq_hz - 8_000.0).abs() < 2_000.0,
        "expected peak near 8000 Hz, got {}",
        h_frame.peak_freq_hz
    );
}

#[test]
fn narrow_low_bands_with_128_bands_never_drop_to_zero_via_fractional_interpolation() {
    // At 48 kHz and fft_size=1024 (bin_hz = 46.875 Hz), 128 log bands from 20..20000 Hz
    // have sub-bin widths (~1-4 Hz) in the bass region. A 55 Hz sine must produce non-zero
    // energy in the matching narrow low band rather than dropping to zero.
    let cfg = AudioReactiveFftConfig {
        fft_size: 1_024,
        num_bands: 128,
        fps: 30.0,
        pink_tilt_db_per_octave: 0.0,
        attack_ms: 0.0,
        release_ms: 0.0,
        ..AudioReactiveFftConfig::default()
    };
    let pcm = generate_sine_pcm(48_000, 1, 0.2, 55.0, 0.8);
    let rep = analyze_audio_reactive_fft(&pcm, 1, 48_000, cfg).expect("128-band low sine");
    let target_band = rep
        .bands_meta
        .iter()
        .position(|b| b.low_hz <= 55.0 && 55.0 <= b.high_hz)
        .expect("55 Hz band must exist");
    let frame = &rep.frames[rep.frames.len() / 2];
    assert!(
        frame.bands[target_band] > 0.5,
        "narrow low band {target_band} dropped unexpectedly: {}",
        frame.bands[target_band]
    );
}

#[test]
fn pink_noise_tilt_boosts_high_frequencies_and_attack_release_ballistics_smooth_transients() {
    // Equal-amplitude 8 kHz sine: +3 dB/oct tilt at 8 kHz (+3 octaves above 1 kHz) adds +9 dB.
    let pcm = generate_sine_pcm(48_000, 1, 0.15, 8_000.0, 0.05);
    let flat_cfg = AudioReactiveFftConfig {
        pink_tilt_db_per_octave: 0.0,
        attack_ms: 0.0,
        release_ms: 0.0,
        ..AudioReactiveFftConfig::default()
    };
    let tilted_cfg = AudioReactiveFftConfig {
        pink_tilt_db_per_octave: 3.0,
        ..flat_cfg
    };
    let flat_rep = analyze_audio_reactive_fft(&pcm, 1, 48_000, flat_cfg).expect("flat");
    let tilted_rep = analyze_audio_reactive_fft(&pcm, 1, 48_000, tilted_cfg).expect("tilted");
    let band_8k = flat_rep
        .bands_meta
        .iter()
        .position(|b| b.low_hz <= 8_000.0 && 8_000.0 <= b.high_hz)
        .expect("8 kHz band");
    let flat_8k = flat_rep.frames[flat_rep.frames.len() / 2].bands[band_8k];
    let tilted_8k = tilted_rep.frames[tilted_rep.frames.len() / 2].bands[band_8k];
    assert!(
        tilted_8k > flat_8k + 0.10 && tilted_rep.peak_high > flat_rep.peak_high * 1.5,
        "expected pink tilt to lift 8 kHz energy: band {flat_8k}->{tilted_8k}, peak_high {}->{}",
        flat_rep.peak_high,
        tilted_rep.peak_high
    );

    // Attack/release ballistics: 0.15s tone burst followed by 0.35s silence.
    let mut burst = generate_sine_pcm(48_000, 1, 0.15, 1_000.0, 0.7);
    burst.extend(vec![0.0_f32; (48_000.0 * 0.35) as usize]);
    let ballistic_cfg = AudioReactiveFftConfig {
        fps: 60.0,
        attack_ms: 15.0,
        release_ms: 200.0,
        ..AudioReactiveFftConfig::default()
    };
    let rep = analyze_audio_reactive_fft(&burst, 1, 48_000, ballistic_cfg).expect("ballistics");
    // Shortly after tone ends (~frame 11), slow release retains positive tail that decays monotonically.
    let f_tail_start = rep.frames[12].mid;
    let f_tail_mid = rep.frames[18].mid;
    let f_tail_end = rep.frames.last().expect("last frame").mid;
    assert!(
        f_tail_start > f_tail_mid && f_tail_mid > f_tail_end && f_tail_start > 0.05,
        "expected smooth exponential release decay: {f_tail_start} -> {f_tail_mid} -> {f_tail_end}"
    );
}

#[test]
fn digital_silence_reports_is_silent_with_all_zero_finite_scalars() {
    let silence = vec![0.0_f32; 48_000 / 2]; // 0.5s mono silence
    let rep = analyze_audio_reactive_fft(&silence, 1, 48_000, AudioReactiveFftConfig::default())
        .expect("silence");
    assert!(rep.is_silent);
    assert_eq!(rep.peak_bass, 0.0);
    assert_eq!(rep.peak_mid, 0.0);
    assert_eq!(rep.peak_high, 0.0);
    for frame in &rep.frames {
        assert!(frame.bass.is_finite() && frame.bass == 0.0);
        assert!(frame.mid.is_finite() && frame.mid == 0.0);
        assert!(frame.high.is_finite() && frame.high == 0.0);
        assert!(frame.bands.iter().all(|&v| v.is_finite() && v == 0.0));
    }
}

#[test]
fn fail_closed_rejects_non_power_of_two_fft_nan_inf_and_invalid_bounds() {
    let good = vec![0.1_f32; 2_048];
    let default_cfg = AudioReactiveFftConfig::default();

    // Non-power-of-two FFT size
    let bad_fft = AudioReactiveFftConfig {
        fft_size: 1_000,
        ..default_cfg
    };
    assert!(matches!(
        analyze_audio_reactive_fft(&good, 1, 48_000, bad_fft),
        Err(AudioError::InvalidArgument(_))
    ));

    // Out-of-range num_bands
    let bad_bands = AudioReactiveFftConfig {
        num_bands: 3,
        ..default_cfg
    };
    assert!(matches!(
        analyze_audio_reactive_fft(&good, 1, 48_000, bad_bands),
        Err(AudioError::InvalidArgument(_))
    ));

    // NaN / Inf sample
    let mut with_nan = good.clone();
    with_nan[17] = f32::NAN;
    assert!(matches!(
        analyze_audio_reactive_fft(&with_nan, 1, 48_000, default_cfg),
        Err(AudioError::InvalidArgument(_))
    ));
    let mut with_inf = good.clone();
    with_inf[33] = f32::INFINITY;
    assert!(matches!(
        analyze_audio_reactive_fft(&with_inf, 1, 48_000, default_cfg),
        Err(AudioError::InvalidArgument(_))
    ));

    // Bad sample rate / channels / odd stereo buffer
    assert!(matches!(
        analyze_audio_reactive_fft(&good, 1, 4_000, default_cfg),
        Err(AudioError::InvalidSampleRate(4_000))
    ));
    assert!(matches!(
        analyze_audio_reactive_fft(&good, 0, 48_000, default_cfg),
        Err(AudioError::InvalidChannelCount(0))
    ));
    assert!(matches!(
        analyze_audio_reactive_fft(&[0.1, 0.2, 0.3], 2, 48_000, default_cfg),
        Err(AudioError::InvalidBufferLayout(_))
    ));

    // Inverted dB range
    let bad_db = AudioReactiveFftConfig {
        db_floor: 0.0,
        db_ceiling: -12.0,
        ..default_cfg
    };
    assert!(matches!(
        analyze_audio_reactive_fft(&good, 1, 48_000, bad_db),
        Err(AudioError::InvalidArgument(_))
    ));
}
