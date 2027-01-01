// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_palettes.dart';
import 'nextgen_neural_stem_six_section.dart';
import 'nextgen_diarized_index_section.dart';
import 'nextgen_speech_captions_section.dart';

/// Interactive studio card exposing CapStudio's local Zero-GPL Next-Gen Audio &
/// Speech engines: HTDemucs MIT 4-Stem Separator (#162) and Voxtral Mini 4B
/// Realtime <200ms Streaming Speech (#163).
class NextGenAudioStudioCard extends StatefulWidget {
  const NextGenAudioStudioCard({
    super.key,
    required this.engine,
    required this.l10n,
    this.palette,
  });

  final CapStudioEngineService engine;
  final CapStudioL10n l10n;
  final StudioPalette? palette;

  @override
  State<NextGenAudioStudioCard> createState() => _NextGenAudioStudioCardState();
}

class _NextGenAudioStudioCardState extends State<NextGenAudioStudioCard> {
  static const List<String> _stemModels = <String>[
    'htdemucs_ft_int8',
    'htdemucs_6s_int8',
  ];
  static const List<String> _speechModels = <String>[
    'voxtral_mini_4b_realtime',
    'whisper_large_v3_turbo',
  ];
  static const List<int> _chunkOptionsMs = <int>[40, 80, 160];
  static const List<String> _langOptions = <String>['en', 'hi', 'ar', 'es'];

  String _stemModel = 'htdemucs_ft_int8';
  double _vocalsGain = 1.0;
  double _drumsGain = 1.0;
  double _bassGain = 1.0;
  double _otherGain = 1.0;
  bool _soloVocals = false;

  String _speechModel = 'voxtral_mini_4b_realtime';
  int _chunkMs = 80;
  String _languageCode = 'en';
  int _chunks = 4;

  String _statusLine = 'Ready — 100% local Zero-GPL HTDemucs & Voxtral engines';

  void _resetUnityGains() {
    setState(() {
      _vocalsGain = 1.0;
      _drumsGain = 1.0;
      _bassGain = 1.0;
      _otherGain = 1.0;
      _soloVocals = false;
      _statusLine = 'Stem gains reset to 1.0x unity (0-LSB bypass)';
    });
  }

  void _runStemSeparator() {
    try {
      final Map<String, Object?> res = widget.engine.evalNeuralStemSeparate(
        model: _stemModel,
        vocalsGain: _vocalsGain,
        drumsGain: _drumsGain,
        bassGain: _bassGain,
        otherGain: _otherGain,
        soloVocals: _soloVocals,
      );
      final String tag = res['mode'] == 'dry_run'
          ? 'dry-run'
          : '${res['model_id'] ?? res['license'] ?? 'ok'}';
      setState(() {
        _statusLine = '4-Stem [$_stemModel]'
            '${_soloVocals ? ' (Solo Vocals)' : ''}: $tag';
      });
    } catch (err) {
      setState(() => _statusLine = '4-Stem error: $err');
    }
  }

  void _runRealtimeSpeech() {
    try {
      final Map<String, Object?> res = widget.engine.evalRealtimeSpeechStream(
        model: _speechModel,
        chunkMs: _chunkMs,
        languageCode: _languageCode,
        chunks: _chunks,
      );
      final String tag = res['mode'] == 'dry_run'
          ? 'dry-run'
          : '${res['end_to_end_latency_ms'] ?? _chunkMs}ms';
      setState(() {
        _statusLine = 'Speech [$_speechModel · $_languageCode · '
            '${_chunkMs}ms x$_chunks]: $tag';
      });
    } catch (err) {
      setState(() => _statusLine = 'Speech error: $err');
    }
  }

  @override
  Widget build(BuildContext context) {
    final StudioPalette p = widget.palette ?? StudioPalettes.obsidianPro;
    final bool isNative = widget.engine.isNativeLoaded;
    return ConstrainedBox(
      constraints: const BoxConstraints(maxWidth: 960),
      child: LayoutBuilder(
        builder: (BuildContext _, BoxConstraints box) {
          final bool compact = box.maxWidth < 320;
          return Container(
            key: const ValueKey<String>('nextgen_audio_studio_card'),
            padding: EdgeInsets.all(compact ? 8 : 12),
            decoration: BoxDecoration(
              color: p.surface,
              border: Border.all(color: p.border),
              borderRadius: BorderRadius.circular(12),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              mainAxisSize: MainAxisSize.min,
              children: <Widget>[
                _buildHeader(p, isNative, compact),
                const SizedBox(height: 10),
                _buildStemSection(p, compact),
                const SizedBox(height: 10),
                _buildSpeechSection(p, compact),
                const SizedBox(height: 10),
                NextGenNeuralStemSixSection(engine: widget.engine, palette: p, compact: compact, accentInk: highContrastInkFor(p.accent), onStatus: (String s) => setState(() => _statusLine = s)),
                const SizedBox(height: 10),
                NextGenSpeechCaptionsSection(engine: widget.engine, palette: p, compact: compact, accentInk: highContrastInkFor(p.accent), onStatus: (String s) => setState(() => _statusLine = s)),
                const SizedBox(height: 10),
                NextGenDiarizedIndexSection(engine: widget.engine, palette: p, compact: compact, accentInk: highContrastInkFor(p.accent), onStatus: (String s) => setState(() => _statusLine = s)),
                const SizedBox(height: 10),
                Semantics(
                  liveRegion: true,
                  child: Text(
                    _statusLine,
                    key: const ValueKey<String>('nextgen_audio_status_text'),
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      color: p.secondaryText,
                      fontSize: 11.5,
                      fontWeight: FontWeight.w500,
                    ),
                  ),
                ),
              ],
            ),
          );
        },
      ),
    );
  }

  Widget _buildHeader(StudioPalette p, bool isNative, bool compact) {
    final Widget badge = Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
      decoration: BoxDecoration(
        color: isNative ? p.accent : p.surface,
        border: Border.all(color: isNative ? p.accent : p.border),
        borderRadius: BorderRadius.circular(999),
      ),
      child: Text(
        isNative ? 'Native FFI' : 'Preview Mode',
        style: TextStyle(
          color: isNative ? p.onAccent : p.secondaryText,
          fontSize: 10,
          fontWeight: FontWeight.w700,
        ),
      ),
    );
    final Widget title = Semantics(
      header: true,
      child: Text(
      'Next-Gen Audio & Realtime Speech',
      maxLines: compact ? 2 : 1,
      overflow: TextOverflow.ellipsis,
      style: TextStyle(
        color: p.onSurface,
        fontSize: compact ? 12.5 : 13.5,
        fontWeight: FontWeight.w700,
      ),
    ));
    if (compact) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: <Widget>[title, const SizedBox(height: 6), badge],
      );
    }
    return Row(
      children: <Widget>[
        Expanded(child: title),
        const SizedBox(width: 8),
        badge,
      ],
    );
  }

  Widget _buildStemSection(StudioPalette p, bool compact) {
    return Container(
      padding: EdgeInsets.all(compact ? 8 : 10),
      decoration: BoxDecoration(
        color: p.surface,
        border: Border.all(color: p.border),
        borderRadius: BorderRadius.circular(10),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Text(
            'HTDemucs 4-Stem Separator (MIT)',
            style: TextStyle(
              color: p.onSurface,
              fontSize: 12,
              fontWeight: FontWeight.w700,
            ),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              for (final String model in _stemModels)
                ChoiceChip(
                  key: ValueKey<String>('stem_model_$model'),
                  label: Text(
                    model == 'htdemucs_ft_int8' ? 'HTDemucs FT' : 'HTDemucs 6s',
                    style: const TextStyle(fontSize: 10.5),
                  ),
                  selected: _stemModel == model,
                  onSelected: (_) => setState(() => _stemModel = model),
                ),
              FilterChip(
                key: const ValueKey<String>('stem_solo_vocals_chip'),
                label: const Text('Solo Vocals', style: TextStyle(fontSize: 10.5)),
                selected: _soloVocals,
                onSelected: (bool v) => setState(() => _soloVocals = v),
              ),
              ActionChip(
                key: const ValueKey<String>('stem_reset_unity_chip'),
                label: const Text('Reset 1.0x', style: TextStyle(fontSize: 10.5)),
                onPressed: _resetUnityGains,
              ),
            ],
          ),
          const SizedBox(height: 6),
          _buildGainSlider(
            p: p,
            label: 'Vocals',
            keyName: 'stem_vocals_slider',
            value: _vocalsGain,
            onChanged: (double v) => setState(() => _vocalsGain = v),
          ),
          _buildGainSlider(
            p: p,
            label: 'Drums',
            keyName: 'stem_drums_slider',
            value: _drumsGain,
            onChanged: (double v) => setState(() => _drumsGain = v),
          ),
          _buildGainSlider(
            p: p,
            label: 'Bass',
            keyName: 'stem_bass_slider',
            value: _bassGain,
            onChanged: (double v) => setState(() => _bassGain = v),
          ),
          _buildGainSlider(
            p: p,
            label: 'Other',
            keyName: 'stem_other_slider',
            value: _otherGain,
            onChanged: (double v) => setState(() => _otherGain = v),
          ),
          const SizedBox(height: 6),
          Align(
            alignment: AlignmentDirectional.centerEnd,
            child: ElevatedButton.icon(
              key: const ValueKey<String>('nextgen_audio_run_stems_btn'),
              onPressed: _runStemSeparator,
              icon: const Icon(Icons.graphic_eq_rounded, size: 15),
              label: const Text('Run 4-Stem', style: TextStyle(fontSize: 11.5)),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildGainSlider({
    required StudioPalette p,
    required String label,
    required String keyName,
    required double value,
    required ValueChanged<double> onChanged,
  }) {
    return Row(
      children: <Widget>[
        SizedBox(
          width: 46,
          child: Text(
            label,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: p.secondaryText, fontSize: 11),
          ),
        ),
        Expanded(
          child: Slider(
            key: ValueKey<String>(keyName),
            value: value,
            min: 0.0,
            max: 2.0,
            divisions: 20,
            semanticFormatterCallback: (double v) =>
                '$label ${v.toStringAsFixed(1)}x',
            onChanged: onChanged,
          ),
        ),
        SizedBox(
          width: 34,
          child: Text(
            '${value.toStringAsFixed(1)}x',
            textAlign: TextAlign.end,
            style: TextStyle(color: p.onSurface, fontSize: 10.5),
          ),
        ),
      ],
    );
  }

  Widget _buildSpeechSection(StudioPalette p, bool compact) {
    return Container(
      padding: EdgeInsets.all(compact ? 8 : 10),
      decoration: BoxDecoration(
        color: p.surface,
        border: Border.all(color: p.border),
        borderRadius: BorderRadius.circular(10),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Text(
            'Voxtral <200ms Realtime Speech (Apache-2.0)',
            style: TextStyle(
              color: p.onSurface,
              fontSize: 12,
              fontWeight: FontWeight.w700,
            ),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              for (final String model in _speechModels)
                ChoiceChip(
                  key: ValueKey<String>('speech_model_$model'),
                  label: Text(
                    model == 'voxtral_mini_4b_realtime'
                        ? 'Voxtral 4B'
                        : 'Whisper Turbo',
                    style: const TextStyle(fontSize: 10.5),
                  ),
                  selected: _speechModel == model,
                  onSelected: (_) => setState(() => _speechModel = model),
                ),
              for (final int ms in _chunkOptionsMs)
                ChoiceChip(
                  key: ValueKey<String>('speech_chunk_${ms}ms'),
                  label: Text('${ms}ms', style: const TextStyle(fontSize: 10.5)),
                  selected: _chunkMs == ms,
                  onSelected: (_) => setState(() => _chunkMs = ms),
                ),
            ],
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: <Widget>[
              for (final String code in _langOptions)
                ChoiceChip(
                  key: ValueKey<String>('speech_lang_$code'),
                  label: Text(
                    code.toUpperCase(),
                    style: const TextStyle(fontSize: 10.5),
                  ),
                  selected: _languageCode == code,
                  onSelected: (_) => setState(() => _languageCode = code),
                ),
              Tooltip(
                message: 'Decrease stream chunks',
                child: IconButton(
                  key: const ValueKey<String>('speech_chunks_dec_btn'),
                  constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
                  padding: EdgeInsets.zero,
                  icon: Icon(Icons.remove_circle_outline, size: 17, color: p.onSurface),
                  onPressed: _chunks > 1 ? () => setState(() => _chunks--) : null,
                ),
              ),
              Text(
                '$_chunks ch',
                key: const ValueKey<String>('speech_chunks_value'),
                style: TextStyle(color: p.onSurface, fontSize: 11, fontWeight: FontWeight.w600),
              ),
              Tooltip(
                message: 'Increase stream chunks',
                child: IconButton(
                  key: const ValueKey<String>('speech_chunks_inc_btn'),
                  constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
                  padding: EdgeInsets.zero,
                  icon: Icon(Icons.add_circle_outline, size: 17, color: p.onSurface),
                  onPressed:
                      _chunks < 16 ? () => setState(() => _chunks++) : null,
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Align(
            alignment: AlignmentDirectional.centerEnd,
            child: ElevatedButton.icon(
              key: const ValueKey<String>('nextgen_audio_run_speech_btn'),
              onPressed: _runRealtimeSpeech,
              icon: const Icon(Icons.record_voice_over_rounded, size: 15),
              label:
                  const Text('Stream Speech', style: TextStyle(fontSize: 11.5)),
            ),
          ),
        ],
      ),
    );
  }
}
