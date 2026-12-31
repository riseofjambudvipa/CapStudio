// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_palettes.dart';

/// Interactive 6-Stem Neural Audio Separation & Dialogue-Priority Vocal Ducking
/// section wired live to C-ABI `#172` (`evalNeuralStemSixRemix`, `HTDemucs-6s`
/// MIT, `<= 128 MiB` RAM cap, and exact `0-LSB` unity bypass).
class NextGenNeuralStemSixSection extends StatefulWidget {
  const NextGenNeuralStemSixSection({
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
  State<NextGenNeuralStemSixSection> createState() =>
      _NextGenNeuralStemSixSectionState();
}

class _NextGenNeuralStemSixSectionState
    extends State<NextGenNeuralStemSixSection> {
  static const List<String> _stems = <String>[
    'vocals',
    'drums',
    'bass',
    'guitar',
    'piano',
    'other',
  ];
  static const List<double> _duckPresetsDb = <double>[0.0, 8.0, 14.0];

  String? _soloStem;
  double _vocalDuckDb = 8.0;
  double _guitarGain = 0.85;
  double _pianoGain = 0.90;
  bool _bypass = false;

  void _runSixStemRemix() {
    final Map<String, Object?> res = widget.engine.evalNeuralStemSixRemix(
      guitarGain: _guitarGain,
      pianoGain: _pianoGain,
      soloStem: _soloStem,
      vocalDuckDb: _vocalDuckDb,
      bypass: _bypass,
    );
    final String mode = res['mode'] == 'dry_run'
        ? 'dry-run'
        : '${res['stem_count'] ?? 6} stems · duck ${res['max_duck_reduction_db'] ?? _vocalDuckDb} dB';
    final String soloTag = _soloStem == null ? 'all' : 'solo:$_soloStem';
    final String bypassTag = _bypass ? ' · 0-LSB bypass' : '';
    widget.onStatus(
      '6-Stem Remix ($soloTag, duck ${_vocalDuckDb.toStringAsFixed(0)} dB$bypassTag): $mode',
    );
  }

  @override
  Widget build(BuildContext context) {
    final StudioPalette p = widget.palette;
    return Container(
      key: const ValueKey<String>('nextgen_neural_stem_six_section'),
      padding: EdgeInsets.all(widget.compact ? 6 : 10),
      decoration: BoxDecoration(
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: p.border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Semantics(
            header: true,
            child: Text(
              '6-Stem Neural Remix & Vocal Duck (HTDemucs-6s MIT)',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: p.onSurface,
                fontWeight: FontWeight.w700,
                fontSize: 12,
              ),
            ),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 4,
            runSpacing: 4,
            children: <Widget>[
              ChoiceChip(
                key: const ValueKey<String>('stem_six_solo_all'),
                label: const Text('All 6', style: TextStyle(fontSize: 10)),
                selected: _soloStem == null,
                visualDensity: VisualDensity.compact,
                onSelected: (_) => setState(() => _soloStem = null),
              ),
              for (final String stem in _stems)
                ChoiceChip(
                  key: ValueKey<String>('stem_six_solo_$stem'),
                  label: Text(stem, style: const TextStyle(fontSize: 10)),
                  selected: _soloStem == stem,
                  visualDensity: VisualDensity.compact,
                  onSelected: (_) => setState(() => _soloStem = stem),
                ),
            ],
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 4,
            runSpacing: 4,
            children: <Widget>[
              for (final double db in _duckPresetsDb)
                ChoiceChip(
                  key: ValueKey<String>('stem_six_duck_${db.toInt()}'),
                  label: Text('Duck ${db.toInt()}dB', style: const TextStyle(fontSize: 10)),
                  selected: (_vocalDuckDb - db).abs() < 0.01,
                  visualDensity: VisualDensity.compact,
                  onSelected: (_) => setState(() => _vocalDuckDb = db),
                ),
              FilterChip(
                key: const ValueKey<String>('stem_six_bypass_chip'),
                label: const Text('0-LSB Bypass', style: TextStyle(fontSize: 10)),
                selected: _bypass,
                visualDensity: VisualDensity.compact,
                onSelected: (bool v) => setState(() => _bypass = v),
              ),
            ],
          ),
          const SizedBox(height: 4),
          Semantics(
            label: 'Guitar stem gain',
            child: Slider(
              key: const ValueKey<String>('stem_six_guitar_slider'),
              value: _guitarGain,
              min: 0.0,
              max: 2.0,
              divisions: 20,
              label: 'Guitar ${_guitarGain.toStringAsFixed(2)}x',
              onChanged: (double v) => setState(() => _guitarGain = v),
            ),
          ),
          Semantics(
            label: 'Piano stem gain',
            child: Slider(
              key: const ValueKey<String>('stem_six_piano_slider'),
              value: _pianoGain,
              min: 0.0,
              max: 2.0,
              divisions: 20,
              label: 'Piano ${_pianoGain.toStringAsFixed(2)}x',
              onChanged: (double v) => setState(() => _pianoGain = v),
            ),
          ),
          Tooltip(
            message: 'Run 6-Stem Neural Separation & Dialogue Ducking',
            child: SizedBox(
              width: double.infinity,
              child: FilledButton(
                key: const ValueKey<String>('run_stem_six_btn'),
                style: FilledButton.styleFrom(
                  backgroundColor: p.accent,
                  foregroundColor: widget.accentInk,
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
                ),
                onPressed: _runSixStemRemix,
                child: const Text(
                  'Run 6-Stem Remix',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(fontSize: 11.5, fontWeight: FontWeight.w600),
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}
