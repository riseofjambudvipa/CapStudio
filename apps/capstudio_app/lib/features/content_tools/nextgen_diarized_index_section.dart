// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_palettes.dart';

/// Interactive sub-200ms multi-speaker diarized speech-to-FTS5 transcript
/// indexer section backed by local Apache-2.0/MIT FFI
/// (`capstudio_realtime_diarized_index_json`).
class NextGenDiarizedIndexSection extends StatefulWidget {
  const NextGenDiarizedIndexSection({
    super.key,
    required this.engine,
    required this.palette,
    required this.compact,
    required this.accentInk,
    required this.onStatus,
  });

  final CapStudioEngineService engine;
  final StudioPalette palette;
  final bool compact;
  final Color accentInk;
  final ValueChanged<String> onStatus;

  @override
  State<NextGenDiarizedIndexSection> createState() =>
      _NextGenDiarizedIndexSectionState();
}

class _NextGenDiarizedIndexSectionState
    extends State<NextGenDiarizedIndexSection> {
  static const List<(String, String, String)> _models =
      <(String, String, String)>[
    ('Voxtral 4B RT', 'voxtral-mini-4b-realtime-int8', 'Apache-2.0'),
    ('Whisper v3-Turbo', 'whisper-large-v3-turbo-int8', 'MIT'),
  ];
  static const List<int> _speakerPresets = <int>[1, 2, 4, 8];
  static const List<String> _languages = <String>['en', 'hi', 'es', 'ar'];

  int _modelIndex = 0;
  int _maxSpeakers = 2;
  String _languageTag = 'en';
  int _chunkMs = 80;
  double _speechActivityRatio = 0.75;
  bool _bypass = false;

  void _runDiarizedIndex() {
    final (String label, String modelId, String license) = _models[_modelIndex];
    try {
      final Map<String, Object?> res = widget.engine.evalRealtimeDiarizedIndex(
        modelId: modelId,
        license: license,
        chunkMs: _chunkMs,
        maxSpeakers: _maxSpeakers,
        languageTag: _languageTag,
        speechActivityRatio: _speechActivityRatio,
        bypass: _bypass,
      );
      if (res['mode'] == 'dry_run') {
        widget.onStatus(
          'Diarized FTS5 Index [$label · ${_maxSpeakers}spk · $_languageTag · '
          '${_chunkMs}ms${_bypass ? ' · 0-LSB bypass' : ''}]: dry-run ($license)',
        );
      } else {
        final Object? peakMs = res['peak_latency_ms'];
        final Object? segs = res['segment_count'];
        final bool slaOk = res['meets_sub_200ms_sla'] == true;
        widget.onStatus(
          'Diarized FTS5 Index: $segs segs · ${peakMs}ms '
          '(${slaOk ? "<200ms SLA OK" : "SLA warn"}) · <=128 MiB',
        );
      }
    } on UnsupportedError {
      widget.onStatus(
        'Diarized FTS5 Index [$label · ${_maxSpeakers}spk · $_languageTag]: '
        'native FFI offline preview',
      );
    } catch (err) {
      widget.onStatus('Diarized FTS5 Index error: $err');
    }
  }

  @override
  Widget build(BuildContext context) {
    final StudioPalette p = widget.palette;
    return Container(
      key: const ValueKey<String>('nextgen_diarized_index_section'),
      padding: EdgeInsets.all(widget.compact ? 8 : 10),
      decoration: BoxDecoration(
        color: p.background,
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: p.border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          Semantics(
            header: true,
            child: Text(
              'Realtime Diarized Speech-to-FTS5 Index (<200ms)',
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: p.onSurface,
                fontWeight: FontWeight.w600,
                fontSize: widget.compact ? 11 : 12.5,
              ),
            ),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              for (int i = 0; i < _models.length; i++)
                ChoiceChip(
                  key: ValueKey<String>('nextgen_diarized_model_$i'),
                  label: Text(_models[i].$1),
                  selected: _modelIndex == i,
                  onSelected: (_) => setState(() => _modelIndex = i),
                ),
              for (final int spk in _speakerPresets)
                ChoiceChip(
                  key: ValueKey<String>('nextgen_diarized_spk_$spk'),
                  label: Text('${spk}spk'),
                  selected: _maxSpeakers == spk,
                  onSelected: (_) => setState(() => _maxSpeakers = spk),
                ),
              for (final String lang in _languages)
                ChoiceChip(
                  key: ValueKey<String>('nextgen_diarized_lang_$lang'),
                  label: Text(lang.toUpperCase()),
                  selected: _languageTag == lang,
                  onSelected: (_) => setState(() => _languageTag = lang),
                ),
              FilterChip(
                key: const ValueKey<String>('nextgen_diarized_bypass_chip'),
                label: const Text('0-LSB Bypass'),
                selected: _bypass,
                onSelected: (bool v) => setState(() => _bypass = v),
              ),
            ],
          ),
          const SizedBox(height: 6),
          _labeledSlider(
            p: p,
            sliderKey: const ValueKey<String>('nextgen_diarized_chunk_slider'),
            label: 'Chunk Window: $_chunkMs ms',
            value: _chunkMs.toDouble(),
            min: 20.0,
            max: 160.0,
            divisions: 14,
            formatter: (double v) => '${v.round()} milliseconds',
            onChanged: (double v) => setState(() => _chunkMs = v.round()),
          ),
          _labeledSlider(
            p: p,
            sliderKey: const ValueKey<String>('nextgen_diarized_vad_slider'),
            label: 'Speech Activity: ${(_speechActivityRatio * 100).round()}%',
            value: _speechActivityRatio,
            min: 0.0,
            max: 1.0,
            divisions: 20,
            formatter: (double v) => '${(v * 100).round()} percent speech',
            onChanged: (double v) => setState(() => _speechActivityRatio = v),
          ),
          const SizedBox(height: 4),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              FilledButton(
                key: const ValueKey<String>('nextgen_diarized_eval_btn'),
                style: FilledButton.styleFrom(
                  backgroundColor: p.accent,
                  foregroundColor: widget.accentInk,
                ),
                onPressed: _runDiarizedIndex,
                child: const Text('Run Diarized FTS5 Index'),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _labeledSlider({
    required StudioPalette p,
    required Key sliderKey,
    required String label,
    required double value,
    required double min,
    required double max,
    required int divisions,
    required String Function(double) formatter,
    required ValueChanged<double> onChanged,
  }) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        Text(
          label,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(color: p.onSurface, fontSize: 11),
        ),
        Semantics(
          label: label,
          slider: true,
          child: Slider(
            key: sliderKey,
            value: value,
            min: min,
            max: max,
            divisions: divisions,
            semanticFormatterCallback: formatter,
            onChanged: onChanged,
          ),
        ),
      ],
    );
  }
}
