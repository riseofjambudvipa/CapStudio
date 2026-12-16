// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
// =============================================================================
// CapStudio — Viral Retention Coach & Broadcast Voice Enhance Controller
// Module:      apps/capstudio_app/lib/features/studio/retention_voice_controller.dart
// Purpose:     Reactive ChangeNotifier state controller & domain models for
//              3s Hook/Retention Coach and Broadcast Voice Enhance DSP, backed
//              by live Rust C-ABI FFI with graceful local fallback.
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import 'retention_voice_ffi_adapter.dart';

export 'retention_voice_ffi_adapter.dart' show StudioProBackend;

/// Two primary tabs of the Retention & Voice Enhance panel.
enum RetentionVoiceTab {
  retentionCoach('Retention Coach', Icons.insights_rounded),
  voiceEnhance('Voice Enhance', Icons.graphic_eq_rounded);
  const RetentionVoiceTab(this.label, this.icon);
  final String label;
  final IconData icon;
}

/// Broadcast voice enhancement DSP presets.
enum VoicePreset {
  podcastWarm('Podcast Warm', 'podcast_warm', Icons.podcasts_rounded),
  shortsCrisp('Shorts Crisp', 'shorts_crisp', Icons.bolt_rounded),
  noiseGateClean('Noise Gate Clean', 'noise_gate_clean', Icons.noise_aware_rounded),
  custom('Custom', 'custom', Icons.tune_rounded);
  const VoicePreset(this.label, this.rustKey, this.icon);
  final String label;
  final String rustKey;
  final IconData icon;
}

/// Actionable 3-second retention improvement suggestion.
class RetentionSuggestion {
  const RetentionSuggestion({
    required this.id, required this.title, required this.detail,
    required this.hookBoost, required this.overallBoost,
    this.deadAirReductionMs = 0, this.wpmDelta = 0, this.applied = false,
  });

  final String id, title, detail;
  final int hookBoost, overallBoost, deadAirReductionMs, wpmDelta;
  final bool applied;

  RetentionSuggestion copyWith({bool? applied}) => RetentionSuggestion(
        id: id, title: title, detail: detail, hookBoost: hookBoost, overallBoost: overallBoost,
        deadAirReductionMs: deadAirReductionMs, wpmDelta: wpmDelta, applied: applied ?? this.applied,
      );
}

const List<RetentionSuggestion> _kDefaultSuggestions = <RetentionSuggestion>[
  RetentionSuggestion(
    id: 'trim_dead_air', title: 'Trim 0.55s Opening Silence',
    detail: 'Remove leading breath pause before word #1 to lock 3s retention.',
    hookBoost: 14, overallBoost: 8, deadAirReductionMs: 550, wpmDelta: 12,
  ),
  RetentionSuggestion(
    id: 'punch_hook_caption', title: 'Add Kinetic 3s Hook Pop',
    detail: 'Trigger spring-scale word highlight at 0.4s for scroll-stop lift.',
    hookBoost: 12, overallBoost: 9, wpmDelta: 8,
  ),
  RetentionSuggestion(
    id: 'tighten_pacing', title: 'Tighten First-3s Cadence',
    detail: 'Compress mid-phrase gap to hit optimal 150–165 WPM hook pace.',
    hookBoost: 8, overallBoost: 7, deadAirReductionMs: 210, wpmDelta: 14,
  ),
];

/// Reactive state controller for Viral Retention Coach & Broadcast Voice Enhance.
class RetentionVoiceController extends ChangeNotifier {
  RetentionVoiceController({
    int baseHookScore = 64, int baseOverallScore = 71, int baseHookWpm = 128, int baseDeadAirMs = 840,
    List<RetentionSuggestion>? initialSuggestions, CapStudioEngineService? engineService,
  })  : _baseHookScore = baseHookScore.clamp(0, 100),
        _baseOverallScore = baseOverallScore.clamp(0, 100),
        _baseHookWpm = baseHookWpm.clamp(60, 260),
        _baseDeadAirMs = baseDeadAirMs.clamp(0, 10000),
        _suggestions = List<RetentionSuggestion>.from(initialSuggestions ?? _kDefaultSuggestions),
        _engineService = engineService,
        _backend = (engineService != null && engineService.isNativeLoaded)
            ? StudioProBackend.rustNativeFfi
            : StudioProBackend.localFallback;

  int _baseHookScore, _baseOverallScore, _baseHookWpm, _baseDeadAirMs;
  final List<RetentionSuggestion> _suggestions;
  final CapStudioEngineService? _engineService;
  StudioProBackend _backend;
  String? _lastSyncError;
  double? _nativeSnrGainDb;
  double? _nativePeakDbfs;
  int _nativeSamplesProcessed = 0;

  VoicePreset _voicePreset = VoicePreset.podcastWarm;
  double _noiseReduction = 0.45;
  bool _rumbleHighpassEnabled = true;
  double _presenceBoostDb = 2.5;

  StudioProBackend get engineBackend => _backend;
  String? get lastSyncError => _lastSyncError;
  double? get nativePeakDbfs => _nativePeakDbfs;
  int get nativeSamplesProcessed => _nativeSamplesProcessed;

  int get hookScore => (_baseHookScore + _sumApplied((RetentionSuggestion s) => s.hookBoost)).clamp(0, 100);
  int get overallScore => (_baseOverallScore + _sumApplied((RetentionSuggestion s) => s.overallBoost)).clamp(0, 100);
  int get hookWpm => (_baseHookWpm + _sumApplied((RetentionSuggestion s) => s.wpmDelta)).clamp(60, 260);
  int get deadAirMs => (_baseDeadAirMs - _sumApplied((RetentionSuggestion s) => s.deadAirReductionMs)).clamp(0, 10000);
  List<RetentionSuggestion> get suggestions => List<RetentionSuggestion>.unmodifiable(_suggestions);
  int get appliedCount => _suggestions.where((RetentionSuggestion s) => s.applied).length;

  VoicePreset get voicePreset => _voicePreset;
  double get noiseReduction => _noiseReduction;
  bool get rumbleHighpassEnabled => _rumbleHighpassEnabled;
  double get presenceBoostDb => _presenceBoostDb;

  double get estimatedSnrGainDb {
    if (_nativeSnrGainDb != null) return _nativeSnrGainDb!;
    final double nrGain = _noiseReduction * 14.0;
    final double hpfGain = _rumbleHighpassEnabled ? 2.4 : 0.0;
    final double presenceGain = _presenceBoostDb >= 0 ? _presenceBoostDb * 0.35 : _presenceBoostDb * 0.2;
    return double.parse((nrGain + hpfGain + presenceGain).clamp(0.0, 24.0).toStringAsFixed(1));
  }

  /// Runs live Rust `capstudio_analyze_retention_json` via FFI, or falls back gracefully.
  bool syncRetentionFromEngine({
    int durationMs = 12000,
    String platform = 'YoutubeShorts',
    List<Map<String, Object?>>? words,
    List<Map<String, Object?>> events = const <Map<String, Object?>>[],
  }) {
    final StudioProRetentionSnapshot snap = StudioProFfiAdapter.analyzeRetention(
      engine: _engineService,
      durationMs: durationMs,
      platform: platform,
      words: words ?? StudioProFfiAdapter.defaultRetentionWords,
      events: events,
    );
    _backend = snap.backend;
    _lastSyncError = snap.error;
    if (!snap.ok) {
      notifyListeners();
      return false;
    }
    _baseHookScore = snap.hookScore;
    _baseOverallScore = snap.overallScore;
    _baseHookWpm = snap.hookWpm;
    _baseDeadAirMs = snap.deadAirMs;
    if (snap.rawSuggestions.isNotEmpty) {
      _suggestions
        ..clear()
        ..addAll(snap.rawSuggestions.asMap().entries.map((MapEntry<int, Map<String, Object?>> e) {
          final Map<String, Object?> item = e.value;
          final String kind = (item['kind'] as String?) ?? 'PacingFix';
          final int sev = ((item['severity_0_to_100'] as num?) ?? 50).round().clamp(10, 100);
          final int startMs = ((item['start_ms'] as num?) ?? 0).round();
          final int endMs = ((item['end_ms'] as num?) ?? startMs).round();
          return RetentionSuggestion(
            id: 'rust_${kind.toLowerCase()}_${e.key}',
            title: '$kind (${(startMs / 1000).toStringAsFixed(1)}s)',
            detail: (item['reason'] as String?) ?? 'Apply pacing fix.',
            hookBoost: (sev / 7).round().clamp(4, 18),
            overallBoost: (sev / 10).round().clamp(3, 14),
            deadAirReductionMs: kind == 'TrimDeadAir' ? (endMs - startMs).clamp(0, 5000) : 0,
            wpmDelta: kind == 'BoostHookOpening' ? 12 : 6,
          );
        }));
    }
    notifyListeners();
    return true;
  }

  /// Runs live Rust `capstudio_enhance_voice_preview_json` via FFI, or falls back gracefully.
  bool syncVoicePreviewFromEngine({int sampleRateHz = 16000, List<double>? samples}) {
    final StudioProVoicePreviewSnapshot snap = StudioProFfiAdapter.previewVoiceEnhance(
      engine: _engineService,
      presetSnakeCase: _voicePreset.rustKey,
      noiseReduction: _noiseReduction,
      rumbleHighpassEnabled: _rumbleHighpassEnabled,
      presenceBoostDb: _presenceBoostDb,
      sampleRateHz: sampleRateHz,
      samples: samples,
    );
    _backend = snap.backend;
    _lastSyncError = snap.error;
    if (!snap.ok) {
      _nativeSnrGainDb = null;
      notifyListeners();
      return false;
    }
    _nativeSnrGainDb = snap.estimatedSnrGainDb;
    _nativePeakDbfs = snap.peakDbfs;
    _nativeSamplesProcessed = snap.samplesProcessed;
    notifyListeners();
    return true;
  }

  int _sumApplied(int Function(RetentionSuggestion) pick) {
    int total = 0;
    for (final RetentionSuggestion s in _suggestions) {
      if (s.applied) total += pick(s);
    }
    return total;
  }

  bool applySuggestion(String id) {
    final int idx = _suggestions.indexWhere((RetentionSuggestion s) => s.id == id);
    if (idx < 0 || _suggestions[idx].applied) return false;
    _suggestions[idx] = _suggestions[idx].copyWith(applied: true);
    notifyListeners();
    return true;
  }

  void resetSuggestions() {
    bool changed = false;
    for (int i = 0; i < _suggestions.length; i++) {
      if (_suggestions[i].applied) {
        _suggestions[i] = _suggestions[i].copyWith(applied: false);
        changed = true;
      }
    }
    if (changed) notifyListeners();
  }

  void selectPreset(VoicePreset preset) {
    _voicePreset = preset;
    _nativeSnrGainDb = null;
    switch (preset) {
      case VoicePreset.podcastWarm:
        _noiseReduction = 0.45; _rumbleHighpassEnabled = true; _presenceBoostDb = 2.5;
      case VoicePreset.shortsCrisp:
        _noiseReduction = 0.72; _rumbleHighpassEnabled = true; _presenceBoostDb = 6.0;
      case VoicePreset.noiseGateClean:
        _noiseReduction = 0.90; _rumbleHighpassEnabled = true; _presenceBoostDb = 1.0;
      case VoicePreset.custom:
        break;
    }
    notifyListeners();
  }

  void setNoiseReduction(double value) {
    _noiseReduction = value.clamp(0.0, 1.0);
    _voicePreset = VoicePreset.custom;
    _nativeSnrGainDb = null;
    notifyListeners();
  }

  void setRumbleHighpassEnabled(bool enabled) {
    _rumbleHighpassEnabled = enabled;
    _voicePreset = VoicePreset.custom;
    _nativeSnrGainDb = null;
    notifyListeners();
  }

  void setPresenceBoostDb(double db) {
    _presenceBoostDb = db.clamp(-6.0, 12.0);
    _voicePreset = VoicePreset.custom;
    _nativeSnrGainDb = null;
    notifyListeners();
  }
}
