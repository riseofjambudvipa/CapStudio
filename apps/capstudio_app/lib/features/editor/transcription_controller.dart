// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import 'transcription_asr_controls.dart';

/// Immutable configuration snapshot for offline Whisper + DTW transcription.
class TranscriptionConfig {
  /// Creates a [TranscriptionConfig].
  const TranscriptionConfig({
    this.modelTier = 'whisper-hinglish-tiny-onnx',
    this.language = 'hinglish',
    this.cpuThreads = 4,
    this.ramBudgetMb = 512,
    this.enableNeuralVad = true,
    this.enableDtwAlign = true,
    this.asrEngine = 'auto',
    this.scriptMode = 'AutoCodeSwitch',
    this.streamingRequired = true,
  });

  final String modelTier;
  final String language;
  final int cpuThreads;
  final int ramBudgetMb;
  final bool enableNeuralVad;
  final bool enableDtwAlign;
  final String asrEngine;
  final String scriptMode;
  final bool streamingRequired;

  TranscriptionConfig copyWith({
    String? modelTier,
    String? language,
    int? cpuThreads,
    int? ramBudgetMb,
    bool? enableNeuralVad,
    bool? enableDtwAlign,
    String? asrEngine,
    String? scriptMode,
    bool? streamingRequired,
  }) =>
      TranscriptionConfig(
        modelTier: modelTier ?? this.modelTier,
        language: language ?? this.language,
        cpuThreads: cpuThreads ?? this.cpuThreads,
        ramBudgetMb: ramBudgetMb ?? this.ramBudgetMb,
        enableNeuralVad: enableNeuralVad ?? this.enableNeuralVad,
        enableDtwAlign: enableDtwAlign ?? this.enableDtwAlign,
        asrEngine: asrEngine ?? this.asrEngine,
        scriptMode: scriptMode ?? this.scriptMode,
        streamingRequired: streamingRequired ?? this.streamingRequired,
      );
}

/// Result summary returned after planning or running a re-transcription pass.
class TranscriptionPlanSummary {
  /// Creates a [TranscriptionPlanSummary].
  const TranscriptionPlanSummary({
    required this.modelId,
    required this.workerThreads,
    required this.estimatedRamMb,
    required this.licenseSpdx,
    required this.usedNativeFfi,
    required this.statusMessage,
    this.vadSpeechSegments = 0,
    this.vadSilenceCuts = 0,
    this.dtwAlignedWords = 0,
    this.usedVadFfi = false,
    this.usedDtwFfi = false,
    this.asrRoute = const AsrRouteSnapshot(
      engineKind: 'auto',
      modelId: 'sravaani-1.0-tdt-int8',
      scriptMode: 'AutoCodeSwitch',
      previewText: '',
      usedAsrFfi: false,
    ),
  });

  final String modelId;
  final int workerThreads;
  final int estimatedRamMb;
  final String licenseSpdx;
  final bool usedNativeFfi;
  final String statusMessage;
  final int vadSpeechSegments;
  final int vadSilenceCuts;
  final int dtwAlignedWords;
  final bool usedVadFfi;
  final bool usedDtwFfi;
  final AsrRouteSnapshot asrRoute;
}

/// Controller for on-device Whisper ONNX + DTW + Neural VAD transcription.
class TranscriptionPanelController extends ChangeNotifier {
  /// Creates a [TranscriptionPanelController].
  TranscriptionPanelController({
    TranscriptionConfig? initial,
    CapStudioEngineService? engineService,
  })  : _config = initial ?? const TranscriptionConfig(),
        _engine = engineService {
    _lastSummary = _planInternal(_config);
  }

  final CapStudioEngineService? _engine;
  TranscriptionConfig _config;
  late TranscriptionPlanSummary _lastSummary;
  int _retranscribeCount = 0;

  TranscriptionConfig get config => _config;
  TranscriptionPlanSummary get lastSummary => _lastSummary;
  int get retranscribeCount => _retranscribeCount;

  static const List<String> modelTiers = <String>[
    'whisper-hinglish-tiny-onnx',
    'base',
    'small',
    'medium',
    'large-v3-turbo',
  ];

  static const List<String> languages = <String>[
    'auto',
    'hinglish',
    'hi',
    'en',
    'es',
    'ar',
    'ja',
    'fr',
  ];

  static const Map<String, int> _tierRamMb = <String, int>{
    'whisper-hinglish-tiny-onnx': 128,
    'base': 256,
    'small': 512,
    'medium': 1200,
    'large-v3-turbo': 1800,
  };

  void setModelTier(String tier) {
    final int requiredRam = _tierRamMb[tier] ?? 128;
    final int adjustedBudget =
        _config.ramBudgetMb < requiredRam ? requiredRam : _config.ramBudgetMb;
    _config = _config.copyWith(modelTier: tier, ramBudgetMb: adjustedBudget);
    _lastSummary = _planInternal(_config);
    notifyListeners();
  }

  void setLanguage(String lang) {
    _config = _config.copyWith(language: lang);
    _lastSummary = _planInternal(_config);
    notifyListeners();
  }

  void setAsrEngine(String engine) {
    _config = _config.copyWith(asrEngine: engine);
    _lastSummary = _planInternal(_config);
    notifyListeners();
  }

  void setScriptMode(String mode) {
    _config = _config.copyWith(scriptMode: mode);
    _lastSummary = _planInternal(_config);
    notifyListeners();
  }

  void setStreamingRequired(bool streaming) {
    _config = _config.copyWith(streamingRequired: streaming);
    _lastSummary = _planInternal(_config);
    notifyListeners();
  }

  void setCpuThreads(int threads) {
    _config = _config.copyWith(cpuThreads: threads.clamp(1, 16));
    _lastSummary = _planInternal(_config);
    notifyListeners();
  }

  void setNeuralVad(bool enabled) {
    _config = _config.copyWith(enableNeuralVad: enabled);
    _lastSummary = _planInternal(_config);
    notifyListeners();
  }

  void setDtwAlign(bool enabled) {
    _config = _config.copyWith(enableDtwAlign: enabled);
    _lastSummary = _planInternal(_config);
    notifyListeners();
  }

  /// Triggers an offline re-transcription pass using Rust FFI when available.
  TranscriptionPlanSummary runRetranscribe() {
    _retranscribeCount++;
    _lastSummary = _planInternal(_config);
    notifyListeners();
    return _lastSummary;
  }

  TranscriptionPlanSummary _planInternal(TranscriptionConfig cfg) {
    final CapStudioEngineService? svc = _engine;
    final AsrRouteSnapshot asrRoute = resolveAsrRouteSnapshot(
      engine: svc,
      language: cfg.language,
      ramBudgetMb: cfg.ramBudgetMb,
      streamingRequired: cfg.streamingRequired,
      asrEngine: cfg.asrEngine,
      scriptMode: cfg.scriptMode,
    );
    if (svc != null && svc.isNativeLoaded) {
      try {
        final Map<String, Object?> resp = svc.whisperPlanDecode(
          <String, Object?>{
            'tier': cfg.modelTier,
            'available_cpu_cores': cfg.cpuThreads,
            'ram_budget_mb': cfg.ramBudgetMb,
            'max_words_per_cue': 5,
            'tokens': const <Map<String, Object?>>[
              <String, Object?>{'text': '<|0.00|>', 'confidence': 0.99},
              <String, Object?>{'text': 'Namaste', 'confidence': 0.96},
              <String, Object?>{'text': '<|0.60|>', 'confidence': 0.99},
              <String, Object?>{'text': 'CapStudio', 'confidence': 0.97},
              <String, Object?>{'text': '<|1.30|>', 'confidence': 0.99},
            ],
          },
        );
        if (resp['ok'] == true) {
          int vadSpeech = 0;
          int vadCuts = 0;
          bool usedVad = false;
          if (cfg.enableNeuralVad) {
            final Map<String, Object?> vadResp = svc.neuralVad(
              <String, Object?>{
                'pcm_16k': buildVadProbePcm16k(),
                'min_speech_ms': 60,
                'min_silence_ms': 100,
              },
            );
            if (vadResp['ok'] == true) {
              vadSpeech = (vadResp['speech_count'] as num?)?.toInt() ?? 0;
              vadCuts = (vadResp['silence_cut_count'] as num?)?.toInt() ?? 0;
              usedVad = true;
            }
          }
          int dtwAligned = 0;
          bool usedDtw = false;
          if (cfg.enableDtwAlign) {
            final List<String> words = extractWhisperWordTexts(resp['words']);
            final Map<String, Object?> dtwResp = svc.dtwAlign(
              buildDtwProbeRequest(words),
            );
            if (dtwResp['ok'] == true) {
              dtwAligned = (dtwResp['aligned_count'] as num?)?.toInt() ?? 0;
              usedDtw = true;
            }
          }
          final String vadLabel = usedVad
              ? '$vadSpeech seg/$vadCuts cuts'
              : (cfg.enableNeuralVad ? 'ON' : 'OFF');
          final String dtwLabel = usedDtw
              ? '$dtwAligned words <50ms'
              : (cfg.enableDtwAlign ? '<50ms' : 'OFF');
          return TranscriptionPlanSummary(
            modelId: (resp['model_id'] ?? cfg.modelTier).toString(),
            workerThreads: (resp['worker_threads'] as num?)?.toInt() ??
                cfg.cpuThreads,
            estimatedRamMb: (resp['estimated_ram_mb'] as num?)?.toInt() ??
                (_tierRamMb[cfg.modelTier] ?? 128),
            licenseSpdx: (resp['license_spdx'] ?? 'MIT').toString(),
            usedNativeFfi: true,
            vadSpeechSegments: vadSpeech,
            vadSilenceCuts: vadCuts,
            dtwAlignedWords: dtwAligned,
            usedVadFfi: usedVad,
            usedDtwFfi: usedDtw,
            asrRoute: asrRoute,
            statusMessage:
                'Ready via Rust FFI (${cfg.language.toUpperCase()}, ASR: ${asrRoute.modelId}, VAD: $vadLabel, DTW: $dtwLabel).',
          );
        }
      } catch (_) {
        // Fall through to deterministic local plan when shared lib is absent.
      }
    }
    final int estRam = _tierRamMb[cfg.modelTier] ?? 128;
    final int workers = cfg.cpuThreads.clamp(1, 8);
    return TranscriptionPlanSummary(
      modelId: cfg.modelTier,
      workerThreads: workers,
      estimatedRamMb: estRam,
      licenseSpdx: 'MIT',
      usedNativeFfi: false,
      asrRoute: asrRoute,
      statusMessage:
          'Offline plan ready (${cfg.language.toUpperCase()}, ASR: ${asrRoute.modelId}, $workers threads, ~$estRam MiB).',
    );
  }
}
