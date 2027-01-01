// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import 'transcription_asr_controls.dart';
import 'transcription_controller.dart';

export 'transcription_controller.dart';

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
                  semanticFormatterCallback: (double v) => '${v.round()} CPU threads',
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
