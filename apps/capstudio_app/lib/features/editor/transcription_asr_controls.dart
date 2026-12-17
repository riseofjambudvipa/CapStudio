// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';

/// Supported Milestone 16.1b streaming & Indic ASR engine options exposed in
/// [TranscriptionAsrControls].
class AsrEngineOption {
  /// Creates an [AsrEngineOption].
  const AsrEngineOption({
    required this.id,
    required this.label,
    required this.ramMb,
  });

  final String id;
  final String label;
  final int ramMb;
}

/// Supported Hindi/Hinglish code-switching script output modes.
class AsrScriptModeOption {
  /// Creates an [AsrScriptModeOption].
  const AsrScriptModeOption({required this.id, required this.label});

  final String id;
  final String label;
}

/// Result of resolving an M16.1b streaming Indic ASR route (via live Rust FFI
/// when available, or deterministic local fallback).
class AsrRouteSnapshot {
  /// Creates an [AsrRouteSnapshot].
  const AsrRouteSnapshot({
    required this.engineKind,
    required this.modelId,
    required this.scriptMode,
    required this.previewText,
    required this.usedAsrFfi,
  });

  final String engineKind;
  final String modelId;
  final String scriptMode;
  final String previewText;
  final bool usedAsrFfi;
}

/// Invokes `capstudio_asr_route_json` via [CapStudioEngineService] when loaded,
/// returning a deterministic offline fallback otherwise.
AsrRouteSnapshot resolveAsrRouteSnapshot({
  required CapStudioEngineService? engine,
  required String language,
  required int ramBudgetMb,
  required bool streamingRequired,
  required String asrEngine,
  required String scriptMode,
}) {
  if (engine != null && engine.isNativeLoaded) {
    try {
      final Map<String, Object?> req = <String, Object?>{
        'language_tag': language,
        'ram_budget_mib': ramBudgetMb,
        'streaming_required': streamingRequired,
        'script_mode': scriptMode,
        if (asrEngine != 'auto') 'preferred_engine': asrEngine,
        'tokens': const <Map<String, Object?>>[
          <String, Object?>{
            'text': 'नमस्ते',
            'start_ms': 0,
            'end_ms': 420,
            'confidence': 0.98,
          },
          <String, Object?>{
            'text': 'dosto',
            'start_ms': 430,
            'end_ms': 820,
            'confidence': 0.96,
          },
          <String, Object?>{
            'text': 'CapStudio',
            'start_ms': 830,
            'end_ms': 1300,
            'confidence': 0.99,
          },
        ],
      };
      final Map<String, Object?> resp = engine.asrRoute(req);
      if (resp['ok'] == true) {
        final List<String> parts = <String>[];
        final Object? rawTokens = resp['normalized_tokens'];
        if (rawTokens is List<Object?>) {
          for (final Object? item in rawTokens) {
            if (item is Map<Object?, Object?>) {
              final String t = (item['text'] ?? '').toString().trim();
              if (t.isNotEmpty) parts.add(t);
            }
          }
        }
        return AsrRouteSnapshot(
          engineKind: (resp['engine'] ?? asrEngine).toString(),
          modelId: (resp['model_id'] ?? asrEngine).toString(),
          scriptMode: (resp['script_mode'] ?? scriptMode).toString(),
          previewText: parts.join(' '),
          usedAsrFfi: true,
        );
      }
    } catch (_) {
      // Fall through to deterministic local plan when shared lib is absent.
    }
  }
  final String fallbackModel = switch (asrEngine) {
    'sravaani_1' => 'sravaani-1.0-tdt-int8',
    'indic_conformer_600m_multi' => 'indic-conformer-600m-multi-int8',
    'moonshine_v2_streaming' => 'moonshine-v2-streaming-int8',
    'whisper_large_v3_turbo_int4' => 'whisper-large-v3-turbo-int4',
    'parakeet_tdt_v3' => 'parakeet-tdt-0.6b-v3-int8',
    _ => ramBudgetMb <= 128
        ? 'moonshine-v2-streaming-int8'
        : (streamingRequired
            ? 'sravaani-1.0-tdt-int8'
            : 'indic-conformer-600m-multi-int8'),
  };
  final String preview = scriptMode == 'RomanHinglish'
      ? 'nmste dosto CapStudio'
      : 'नमस्ते dosto CapStudio';
  return AsrRouteSnapshot(
    engineKind: asrEngine,
    modelId: fallbackModel,
    scriptMode: scriptMode,
    previewText: preview,
    usedAsrFfi: false,
  );
}

/// Responsive zero-overflow M16.1b Indic ASR engine & code-switching selector
/// embedded inside `TranscriptionPanel`.
class TranscriptionAsrControls extends StatelessWidget {
  /// Creates [TranscriptionAsrControls].
  const TranscriptionAsrControls({
    super.key,
    required this.selectedEngine,
    required this.selectedScriptMode,
    required this.streamingRequired,
    required this.routedModelId,
    required this.previewText,
    required this.usedAsrFfi,
    required this.onEngineSelected,
    required this.onScriptModeSelected,
    required this.onStreamingChanged,
  });

  static const List<AsrEngineOption> engines = <AsrEngineOption>[
    AsrEngineOption(id: 'auto', label: 'Auto Indic Router', ramMb: 512),
    AsrEngineOption(id: 'sravaani_1', label: 'SraVaani 1.0', ramMb: 380),
    AsrEngineOption(
      id: 'indic_conformer_600m_multi',
      label: 'IndicConformer 600M',
      ramMb: 320,
    ),
    AsrEngineOption(
      id: 'moonshine_v2_streaming',
      label: 'Moonshine v2 (64M)',
      ramMb: 64,
    ),
    AsrEngineOption(
      id: 'whisper_large_v3_turbo_int4',
      label: 'Whisper Turbo INT4',
      ramMb: 450,
    ),
    AsrEngineOption(
      id: 'parakeet_tdt_v3',
      label: 'Parakeet TDT v3',
      ramMb: 320,
    ),
  ];

  static const List<AsrScriptModeOption> scriptModes = <AsrScriptModeOption>[
    AsrScriptModeOption(id: 'Devanagari', label: 'Devanagari'),
    AsrScriptModeOption(id: 'RomanHinglish', label: 'RomanHinglish'),
    AsrScriptModeOption(id: 'AutoCodeSwitch', label: 'AutoCodeSwitch'),
  ];

  final String selectedEngine;
  final String selectedScriptMode;
  final bool streamingRequired;
  final String routedModelId;
  final String previewText;
  final bool usedAsrFfi;
  final ValueChanged<String> onEngineSelected;
  final ValueChanged<String> onScriptModeSelected;
  final ValueChanged<bool> onStreamingChanged;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Wrap(
          spacing: 6,
          runSpacing: 4,
          alignment: WrapAlignment.spaceBetween,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: <Widget>[
            Text('Streaming Indic ASR Engine', style: text.labelLarge),
            Chip(
              key: const Key('transcription_asr_routed_chip'),
              label: Text(
                usedAsrFfi ? 'FFI: $routedModelId' : 'Plan: $routedModelId',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
              visualDensity: VisualDensity.compact,
            ),
          ],
        ),
        const SizedBox(height: 4),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: <Widget>[
            for (final AsrEngineOption opt in engines)
              ChoiceChip(
                key: Key('transcription_asr_engine_${opt.id}'),
                label: Text(opt.label),
                selected: selectedEngine == opt.id,
                visualDensity: VisualDensity.compact,
                onSelected: (_) => onEngineSelected(opt.id),
              ),
          ],
        ),
        const SizedBox(height: 8),
        Text('Code-Switching Script Mode', style: text.labelLarge),
        const SizedBox(height: 4),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: <Widget>[
            for (final AsrScriptModeOption mode in scriptModes)
              ChoiceChip(
                key: Key('transcription_script_${mode.id}'),
                label: Text(mode.label),
                selected: selectedScriptMode == mode.id,
                visualDensity: VisualDensity.compact,
                onSelected: (_) => onScriptModeSelected(mode.id),
              ),
          ],
        ),
        SwitchListTile(
          key: const Key('transcription_streaming_switch'),
          contentPadding: EdgeInsets.zero,
          dense: true,
          title: const Text('Low-Latency Streaming ASR'),
          value: streamingRequired,
          onChanged: onStreamingChanged,
        ),
        if (previewText.isNotEmpty)
          Text(
            'Script Preview: $previewText',
            key: const Key('transcription_asr_preview_text'),
            style: text.bodySmall,
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
          ),
      ],
    );
  }
}

/// Builds a deterministic 16 kHz probe PCM clip (silence + 300 Hz speech + silence) for Neural VAD FFI.
List<double> buildVadProbePcm16k() {
  final List<double> pcm = List<double>.filled(4000, 0.0, growable: true);
  for (int i = 0; i < 4000; i++) {
    pcm.add(0.45 * math.sin(2.0 * math.pi * 300.0 * i / 16000.0));
  }
  pcm.addAll(List<double>.filled(4000, 0.0));
  return pcm;
}

/// Extracts non-empty word texts from Whisper FFI output for DTW alignment.
List<String> extractWhisperWordTexts(Object? rawWords) {
  final List<String> out = <String>[];
  if (rawWords is List<Object?>) {
    for (final Object? item in rawWords) {
      if (item is Map<Object?, Object?>) {
        final String text = (item['text'] ?? '').toString().trim();
        if (text.isNotEmpty) out.add(text);
      }
    }
  }
  return out.isEmpty ? const <String>['Namaste', 'CapStudio'] : out;
}

/// Builds a monotonic cross-attention probe request for Rust DTW word alignment.
Map<String, Object?> buildDtwProbeRequest(List<String> words) {
  final int numTokens = words.length;
  final int numFrames = numTokens * 2;
  final List<double> attn = List<double>.filled(numTokens * numFrames, 0.05);
  for (int i = 0; i < numTokens; i++) {
    attn[i * numFrames + (i * 2)] = 0.92;
    attn[i * numFrames + (i * 2) + 1] = 0.85;
  }
  return <String, Object?>{
    'num_tokens': numTokens,
    'num_frames': numFrames,
    'frame_hop_ms': 20.0,
    'median_kernel': 1,
    'attention': attn,
    'words': words,
  };
}
