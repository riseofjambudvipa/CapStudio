// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
// =============================================================================
// CapStudio — Studio Pro FFI Adapter for Retention Coach & Voice Enhancer
// Module:      apps/capstudio_app/lib/features/studio/retention_voice_ffi_adapter.dart
// Purpose:     Bridges CapStudioEngineService (Rust C-ABI FFI) to
//              RetentionVoiceController with graceful desktop/mobile fallback.
// =============================================================================

import 'dart:math' as math;

import '../../core/ffi/capstudio_engine_service.dart';

/// Active computation backend for Studio Pro analytics and DSP preview.
enum StudioProBackend {
  rustNativeFfi('Rust FFI'),
  localFallback('Fallback');

  const StudioProBackend(this.label);
  final String label;
}

/// Parsed retention audit snapshot returned from Rust FFI or fallback.
class StudioProRetentionSnapshot {
  const StudioProRetentionSnapshot({
    required this.backend,
    required this.ok,
    required this.hookScore,
    required this.overallScore,
    required this.hookWpm,
    required this.deadAirMs,
    required this.rawSuggestions,
    this.error,
  });

  final StudioProBackend backend;
  final bool ok;
  final int hookScore;
  final int overallScore;
  final int hookWpm;
  final int deadAirMs;
  final List<Map<String, Object?>> rawSuggestions;
  final String? error;
}

/// Parsed voice enhancer DSP telemetry returned from Rust FFI or fallback.
class StudioProVoicePreviewSnapshot {
  const StudioProVoicePreviewSnapshot({
    required this.backend,
    required this.ok,
    required this.estimatedSnrGainDb,
    required this.peakDbfs,
    required this.samplesProcessed,
    this.error,
  });

  final StudioProBackend backend;
  final bool ok;
  final double estimatedSnrGainDb;
  final double peakDbfs;
  final int samplesProcessed;
  final String? error;
}

/// Pure-Dart/FFI adapter keeping UI panels decoupled from raw `dart:ffi`.
class StudioProFfiAdapter {
  const StudioProFfiAdapter._();

  /// Synthesizes a deterministic speech + low-frequency rumble + hiss probe
  /// buffer (`16 kHz` mono, `1024` samples) for instant live DSP preview.
  static List<double> buildProbePcm({int sampleRateHz = 16000, int count = 1024}) {
    final int safeCount = count.clamp(256, 4096);
    return List<double>.generate(safeCount, (int i) {
      final double t = i / sampleRateHz;
      final double voice = 0.28 * math.sin(2.0 * math.pi * 320.0 * t);
      final double rumble = 0.18 * math.sin(2.0 * math.pi * 35.0 * t);
      final double hiss = (i.isEven ? 0.012 : -0.012);
      return voice + rumble + hiss;
    }, growable: false);
  }

  /// Default sample timeline words used when syncing Retention Coach without an
  /// external timeline clip attached yet.
  static const List<Map<String, Object?>> defaultRetentionWords = <Map<String, Object?>>[
    <String, Object?>{'text': 'Wait', 'start_ms': 1200, 'end_ms': 1600, 'has_emoji': false, 'has_sfx': false},
    <String, Object?>{'text': 'watch', 'start_ms': 1700, 'end_ms': 2100, 'has_emoji': false, 'has_sfx': false},
    <String, Object?>{'text': 'this', 'start_ms': 5200, 'end_ms': 5600, 'has_emoji': false, 'has_sfx': false},
  ];

  /// Executes `capstudio_analyze_retention_json` when [engine] is loaded, or
  /// returns a clean [StudioProBackend.localFallback] result.
  static StudioProRetentionSnapshot analyzeRetention({
    required CapStudioEngineService? engine,
    required int durationMs,
    required String platform,
    required List<Map<String, Object?>> words,
    List<Map<String, Object?>> events = const <Map<String, Object?>>[],
  }) {
    if (engine == null || !engine.isNativeLoaded) {
      return const StudioProRetentionSnapshot(
        backend: StudioProBackend.localFallback,
        ok: false,
        hookScore: 64,
        overallScore: 71,
        hookWpm: 128,
        deadAirMs: 840,
        rawSuggestions: <Map<String, Object?>>[],
        error: 'Native Rust FFI library not loaded',
      );
    }
    try {
      final Map<String, Object?> resp = engine.analyzeRetention(<String, Object?>{
        'duration_ms': durationMs,
        'platform': platform,
        'words': words,
        'events': events,
      });
      if (resp['ok'] != true || resp['report'] is! Map<String, Object?>) {
        return StudioProRetentionSnapshot(
          backend: StudioProBackend.localFallback,
          ok: false,
          hookScore: 64,
          overallScore: 71,
          hookWpm: 128,
          deadAirMs: 840,
          rawSuggestions: const <Map<String, Object?>>[],
          error: (resp['error'] as String?) ?? 'Rust retention analysis failed',
        );
      }
      final Map<String, Object?> report = resp['report']! as Map<String, Object?>;
      final List<Object?> rawList =
          (report['suggestions'] as List<Object?>?) ?? const <Object?>[];
      return StudioProRetentionSnapshot(
        backend: StudioProBackend.rustNativeFfi,
        ok: true,
        hookScore: ((report['hook_3s_score_0_to_100'] as num?) ?? 64).round().clamp(0, 100),
        overallScore: ((report['overall_score_0_to_100'] as num?) ?? 71).round().clamp(0, 100),
        hookWpm: ((report['hook_wpm'] as num?) ?? 128).round().clamp(60, 260),
        deadAirMs: ((report['dead_air_ms'] as num?) ?? 0).round().clamp(0, 10000),
        rawSuggestions: rawList.whereType<Map<String, Object?>>().toList(growable: false),
      );
    } catch (err) {
      return StudioProRetentionSnapshot(
        backend: StudioProBackend.localFallback,
        ok: false,
        hookScore: 64,
        overallScore: 71,
        hookWpm: 128,
        deadAirMs: 840,
        rawSuggestions: const <Map<String, Object?>>[],
        error: err.toString(),
      );
    }
  }

  /// Executes `capstudio_enhance_voice_preview_json` when [engine] is loaded,
  /// or returns a clean [StudioProBackend.localFallback] result.
  static StudioProVoicePreviewSnapshot previewVoiceEnhance({
    required CapStudioEngineService? engine,
    required String presetSnakeCase,
    required double noiseReduction,
    required bool rumbleHighpassEnabled,
    required double presenceBoostDb,
    int sampleRateHz = 16000,
    List<double>? samples,
  }) {
    final List<double> pcm = samples ?? buildProbePcm(sampleRateHz: sampleRateHz);
    if (engine == null || !engine.isNativeLoaded) {
      return StudioProVoicePreviewSnapshot(
        backend: StudioProBackend.localFallback,
        ok: false,
        estimatedSnrGainDb: 0.0,
        peakDbfs: -1.0,
        samplesProcessed: 0,
        error: 'Native Rust FFI library not loaded',
      );
    }
    try {
      final Map<String, Object?> resp = engine.enhanceVoicePreview(<String, Object?>{
        'config': <String, Object?>{
          'preset': presetSnakeCase,
          'sample_rate_hz': sampleRateHz,
          'noise_reduction': noiseReduction.clamp(0.0, 1.0),
          'highpass_hz': rumbleHighpassEnabled ? 80.0 : 20.0,
          'presence_boost_db': presenceBoostDb.clamp(-6.0, 12.0),
          'compressor_threshold_db': -18.0,
          'compressor_ratio': 3.0,
        },
        'samples': pcm,
        'include_output_samples': false,
      });
      if (resp['ok'] != true || resp['report'] is! Map<String, Object?>) {
        return StudioProVoicePreviewSnapshot(
          backend: StudioProBackend.localFallback,
          ok: false,
          estimatedSnrGainDb: 0.0,
          peakDbfs: -1.0,
          samplesProcessed: 0,
          error: (resp['error'] as String?) ?? 'Rust voice preview failed',
        );
      }
      final Map<String, Object?> report = resp['report']! as Map<String, Object?>;
      final double snr = ((report['estimated_snr_gain_db'] as num?) ?? 0.0)
          .toDouble()
          .clamp(0.0, 24.0);
      final double peak = ((report['peak_dbfs'] as num?) ?? -1.0).toDouble();
      final int processed = ((report['samples_processed'] as num?) ?? pcm.length).toInt();
      return StudioProVoicePreviewSnapshot(
        backend: StudioProBackend.rustNativeFfi,
        ok: true,
        estimatedSnrGainDb: double.parse(snr.toStringAsFixed(1)),
        peakDbfs: double.parse(peak.toStringAsFixed(2)),
        samplesProcessed: processed,
      );
    } catch (err) {
      return StudioProVoicePreviewSnapshot(
        backend: StudioProBackend.localFallback,
        ok: false,
        estimatedSnrGainDb: 0.0,
        peakDbfs: -1.0,
        samplesProcessed: 0,
        error: err.toString(),
      );
    }
  }
}
