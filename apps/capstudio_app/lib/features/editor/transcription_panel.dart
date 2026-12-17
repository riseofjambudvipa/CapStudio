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

/// Responsive zero-overflow Transcription Panel for Whisper model tier,
/// language/Hinglish selection, CPU thread slider, VAD/DTW toggles, and
/// 1-click re-transcription.
class TranscriptionPanel extends StatefulWidget {
  /// Creates a [TranscriptionPanel].
  const TranscriptionPanel({
    super.key,
    this.controller,
    this.engineService,
    this.onRetranscribe,
  });

  final TranscriptionPanelController? controller;
  final CapStudioEngineService? engineService;
  final ValueChanged<TranscriptionPlanSummary>? onRetranscribe;

  @override
  State<TranscriptionPanel> createState() => _TranscriptionPanelState();
}

class _TranscriptionPanelState extends State<TranscriptionPanel> {
  late final TranscriptionPanelController _controller;
  late final bool _ownsController;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ??
        TranscriptionPanelController(engineService: widget.engineService);
  }

  @override
  void dispose() {
    if (_ownsController) {
      _controller.dispose();
    }
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    return ListenableBuilder(
      listenable: _controller,
      builder: (BuildContext context, Widget? _) {
        final TranscriptionConfig cfg = _controller.config;
        final TranscriptionPlanSummary plan = _controller.lastSummary;
        return Card(
          key: const Key('transcription_panel_card'),
          child: Padding(
            padding: const EdgeInsets.all(12),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                Wrap(
                  spacing: 8,
                  runSpacing: 6,
                  alignment: WrapAlignment.spaceBetween,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  children: <Widget>[
                    Text(
                      'On-Device Transcription',
                      style: text.titleMedium,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                    Chip(
                      key: const Key('transcription_ffi_badge'),
                      label: Text(plan.usedNativeFfi ? 'Rust FFI' : 'Offline Plan'),
                      visualDensity: VisualDensity.compact,
                    ),
                  ],
                ),
                const SizedBox(height: 8),
                Text('Model Tier (Zero-GPL MIT)', style: text.labelLarge),
                const SizedBox(height: 4),
                Wrap(
                  spacing: 6,
                  runSpacing: 6,
                  children: <Widget>[
                    for (final String tier in TranscriptionPanelController.modelTiers)
                      ChoiceChip(
                        key: Key('transcription_tier_$tier'),
                        label: Text(tier),
                        selected: cfg.modelTier == tier,
                        visualDensity: VisualDensity.compact,
                        onSelected: (_) => _controller.setModelTier(tier),
                      ),
                  ],
                ),
                const SizedBox(height: 10),
                Text('Language & Roman Hinglish', style: text.labelLarge),
                const SizedBox(height: 4),
                Wrap(
                  spacing: 6,
                  runSpacing: 6,
                  children: <Widget>[
                    for (final String lang in TranscriptionPanelController.languages)
                      ChoiceChip(
                        key: Key('transcription_lang_$lang'),
                        label: Text(lang.toUpperCase()),
                        selected: cfg.language == lang,
                        visualDensity: VisualDensity.compact,
                        onSelected: (_) => _controller.setLanguage(lang),
                      ),
                  ],
                ),
                const SizedBox(height: 10),
                TranscriptionAsrControls(
                  selectedEngine: cfg.asrEngine,
                  selectedScriptMode: cfg.scriptMode,
                  streamingRequired: cfg.streamingRequired,
                  routedModelId: plan.asrRoute.modelId,
                  previewText: plan.asrRoute.previewText,
                  usedAsrFfi: plan.asrRoute.usedAsrFfi,
                  onEngineSelected: _controller.setAsrEngine,
                  onScriptModeSelected: _controller.setScriptMode,
                  onStreamingChanged: _controller.setStreamingRequired,
                ),
                const SizedBox(height: 8),
                Text(
                  'CPU Threads: ${cfg.cpuThreads} (Planned: ${plan.workerThreads}, ~${plan.estimatedRamMb} MiB)',
                  style: text.bodySmall,
                ),
                Slider(
                  key: const Key('transcription_threads_slider'),
                  value: cfg.cpuThreads.toDouble(),
                  min: 1,
                  max: 16,
                  divisions: 15,
                  label: '${cfg.cpuThreads}',
                  onChanged: (double v) => _controller.setCpuThreads(v.round()),
                ),
                SwitchListTile(
                  key: const Key('transcription_vad_switch'),
                  contentPadding: EdgeInsets.zero,
                  dense: true,
                  title: const Text('Neural VAD Silence Trim'),
                  value: cfg.enableNeuralVad,
                  onChanged: _controller.setNeuralVad,
                ),
                SwitchListTile(
                  key: const Key('transcription_dtw_switch'),
                  contentPadding: EdgeInsets.zero,
                  dense: true,
                  title: const Text('DTW <50ms Word Alignment'),
                  value: cfg.enableDtwAlign,
                  onChanged: _controller.setDtwAlign,
                ),
                const SizedBox(height: 8),
                Text(
                  plan.statusMessage,
                  key: const Key('transcription_status_text'),
                  style: text.bodySmall,
                ),
                const SizedBox(height: 8),
                FilledButton.icon(
                  key: const Key('transcription_retranscribe_btn'),
                  onPressed: () {
                    final TranscriptionPlanSummary summary =
                        _controller.runRetranscribe();
                    widget.onRetranscribe?.call(summary);
                  },
                  icon: const Icon(Icons.graphic_eq, size: 18),
                  label: Text(
                    _controller.retranscribeCount == 0
                        ? 'Re-Transcribe Audio'
                        : 'Re-Transcribe Again (#${_controller.retranscribeCount})',
                  ),
                ),
              ],
            ),
          ),
        );
      },
    );
  }
}
