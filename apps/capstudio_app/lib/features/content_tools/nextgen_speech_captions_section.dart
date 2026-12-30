// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_palettes.dart';

/// Interactive Sub-200ms Realtime Speech Live Captions section (`#169`,
/// `Voxtral Mini 4B Realtime` Apache-2.0 / `Whisper Large-v3-Turbo` MIT),
/// mounted inside [NextGenAudioStudioCard].
class NextGenSpeechCaptionsSection extends StatefulWidget {
  const NextGenSpeechCaptionsSection({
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
  State<NextGenSpeechCaptionsSection> createState() =>
      _NextGenSpeechCaptionsSectionState();
}

class _NextGenSpeechCaptionsSectionState
    extends State<NextGenSpeechCaptionsSection> {
  static const List<({String id, String license, String label})> _models =
      <({String id, String license, String label})>[
        (
          id: 'voxtral-mini-4b-realtime-int8',
          license: 'Apache-2.0',
          label: 'Voxtral 4B (Apache-2.0)',
        ),
        (
          id: 'whisper-large-v3-turbo-int8',
          license: 'MIT',
          label: 'Whisper Turbo (MIT)',
        ),
      ];
  static const List<int> _chunkOptionsMs = <int>[40, 80, 160];
  static const List<String> _formats = <String>['srt', 'web_vtt'];
  static const List<String> _languages = <String>['en', 'hi', 'ar', 'es'];

  String _modelId = 'voxtral-mini-4b-realtime-int8';
  String _license = 'Apache-2.0';
  int _chunkMs = 80;
  int _chunkCount = 6;
  int _maxCharsPerLine = 42;
  String _languageCode = 'en';
  String _format = 'srt';
  bool _bypass = false;

  void _runSpeechCaptions() {
    try {
      final Map<String, Object?> res = widget.engine.evalRealtimeSpeechCaptions(
        modelId: _modelId,
        license: _license,
        chunkMs: _chunkMs,
        chunkCount: _chunkCount,
        maxCharsPerLine: _maxCharsPerLine,
        languageCode: _languageCode,
        format: _format,
        bypass: _bypass,
      );
      if (res['mode'] == 'dry_run') {
        final String bypassTag = _bypass ? ' · 0-LSB bypass' : '';
        widget.onStatus(
          'Live Captions [$_modelId · $_license · $_languageCode · '
          '${_chunkMs}ms x$_chunkCount · ${_maxCharsPerLine}c · $_format$bypassTag]: dry-run',
        );
      } else {
        final Object cues = res['cue_count'] ?? 0;
        final Object lat = res['end_to_end_latency_ms'] ?? _chunkMs;
        final bool ramOk = res['within_mobile_ram_cap'] == true;
        final bool bypassed = res['bypass_zero_lsb'] == true;
        widget.onStatus(
          'Live Captions: $cues cues · ${lat}ms · '
          '${ramOk ? "<=128 MiB OK" : "RAM cap"} · '
          '${bypassed ? "0-LSB bypass" : _format}',
        );
      }
    } catch (err) {
      widget.onStatus('Live Captions error: $err');
    }
  }

  @override
  Widget build(BuildContext context) {
    final StudioPalette p = widget.palette;
    return Container(
      key: const ValueKey<String>('nextgen_speech_captions_section'),
      padding: EdgeInsets.all(widget.compact ? 8 : 10),
      decoration: BoxDecoration(
        color: p.background,
        border: Border.all(color: p.border),
        borderRadius: BorderRadius.circular(10),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          Semantics(
            header: true,
            child: Text(
              'Realtime Speech Live Captions (<200ms SRT/WebVTT)',
              maxLines: widget.compact ? 2 : 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: p.onSurface,
                fontSize: 12,
                fontWeight: FontWeight.w700,
              ),
            ),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              for (final ({String id, String license, String label}) m in _models)
                ChoiceChip(
                  key: ValueKey<String>('captions_model_${m.id}'),
                  label: Text(
                    m.label,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                  selected: _modelId == m.id,
                  onSelected: (_) => setState(() {
                    _modelId = m.id;
                    _license = m.license;
                  }),
                ),
            ],
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              for (final String fmt in _formats)
                ChoiceChip(
                  key: ValueKey<String>('captions_format_$fmt'),
                  label: Text(fmt == 'web_vtt' ? 'WebVTT' : 'SRT'),
                  selected: _format == fmt,
                  onSelected: (_) => setState(() => _format = fmt),
                ),
              for (final int ms in _chunkOptionsMs)
                ChoiceChip(
                  key: ValueKey<String>('captions_chunk_ms_$ms'),
                  label: Text('${ms}ms'),
                  selected: _chunkMs == ms,
                  onSelected: (_) => setState(() => _chunkMs = ms),
                ),
              for (final String lang in _languages)
                ChoiceChip(
                  key: ValueKey<String>('captions_lang_$lang'),
                  label: Text(lang.toUpperCase()),
                  selected: _languageCode == lang,
                  onSelected: (_) => setState(() => _languageCode = lang),
                ),
              FilterChip(
                key: const ValueKey<String>('captions_bypass_chip'),
                label: const Text('0-LSB Bypass'),
                selected: _bypass,
                onSelected: (bool v) => setState(() => _bypass = v),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Text(
            'Chunks: $_chunkCount · Line wrap: $_maxCharsPerLine chars',
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: p.secondaryText, fontSize: 11),
          ),
          Semantics(
            label: 'Speech caption chunk count',
            child: Slider(
              key: const ValueKey<String>('captions_chunk_count_slider'),
              value: _chunkCount.toDouble(),
              min: 1,
              max: 60,
              divisions: 59,
              label: '$_chunkCount chunks',
              semanticFormatterCallback: (double v) => '${v.round()} chunks',
              onChanged: (double v) => setState(() => _chunkCount = v.round()),
            ),
          ),
          Semantics(
            label: 'Caption max characters per line',
            child: Slider(
              key: const ValueKey<String>('captions_max_chars_slider'),
              value: _maxCharsPerLine.toDouble(),
              min: 16,
              max: 84,
              divisions: 34,
              label: '$_maxCharsPerLine chars/line',
              semanticFormatterCallback: (double v) =>
                  '${v.round()} characters per line',
              onChanged: (double v) =>
                  setState(() => _maxCharsPerLine = v.round()),
            ),
          ),
          const SizedBox(height: 6),
          Align(
            alignment: AlignmentDirectional.centerEnd,
            child: Tooltip(
              message: 'Generate sub-200ms SRT/WebVTT live captions locally',
              child: FilledButton.icon(
                key: const ValueKey<String>('nextgen_speech_captions_run_btn'),
                onPressed: _runSpeechCaptions,
                icon: const Icon(Icons.closed_caption_rounded, size: 16),
                label: const Text('Generate Live Captions'),
                style: FilledButton.styleFrom(
                  backgroundColor: p.accent,
                  foregroundColor: widget.accentInk,
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}
