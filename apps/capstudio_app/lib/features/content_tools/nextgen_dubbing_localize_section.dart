// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_palettes.dart';

/// Interactive Dubbing Lip-Sync Localization section backed by local FFI.
class NextGenDubbingLocalizeSection extends StatefulWidget {
  const NextGenDubbingLocalizeSection({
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
  State<NextGenDubbingLocalizeSection> createState() =>
      _NextGenDubbingLocalizeSectionState();
}

class _NextGenDubbingLocalizeSectionState
    extends State<NextGenDubbingLocalizeSection> {
  static const List<String> _shotTypes = <String>[
    'close_up',
    'medium_wide',
    'voice_over',
  ];

  String _shotType = 'close_up';
  double _sourceDurationMs = 220.0;
  double _targetDurationMs = 200.0;
  bool _bypass = false;

  void _runDubbingLocalize() {
    try {
      final Map<String, Object?> res = widget.engine.evalDubbingLipSyncLocalize(
        sourceDurationMs: _sourceDurationMs,
        targetDurationMs: _targetDurationMs,
        shotType: _shotType,
        bypass: _bypass,
      );
      final String mode = res['mode'] == 'dry_run'
          ? 'dry-run'
          : (res['bypassed_zero_lsb'] == true ? '0-LSB bypass' : 'localized');
      widget.onStatus(
        'Dubbing Localize [$_shotType · ${_sourceDurationMs.round()}→'
        '${_targetDurationMs.round()}ms${_bypass ? ' · 0-LSB' : ''}]: $mode',
      );
    } catch (err) {
      widget.onStatus('Dubbing Localize error: $err');
    }
  }

  @override
  Widget build(BuildContext context) {
    final StudioPalette p = widget.palette;
    return Container(
      key: const ValueKey<String>('nextgen_dubbing_localize_section'),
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
          Text(
            'Auto-Dubbing Lip-Sync Localization',
            style: TextStyle(
              color: p.onSurface,
              fontWeight: FontWeight.w700,
              fontSize: 12.5,
            ),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              for (final String shot in _shotTypes)
                ChoiceChip(
                  key: ValueKey<String>('dubbing_shot_$shot'),
                  label: Text(
                    shot.replaceAll('_', ' '),
                    style: const TextStyle(fontSize: 11),
                  ),
                  selected: _shotType == shot,
                  onSelected: (_) => setState(() => _shotType = shot),
                ),
              Tooltip(
                message: 'Toggle exact 0-LSB dubbing localization bypass',
                child: FilterChip(
                  key: const ValueKey<String>('dubbing_bypass_chip'),
                  label: const Text(
                    '0-LSB Bypass',
                    style: TextStyle(fontSize: 11),
                  ),
                  selected: _bypass,
                  onSelected: (_) => setState(() => _bypass = !_bypass),
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          _durationSlider(
            p: p,
            sliderKey: const ValueKey<String>('dubbing_source_ms_slider'),
            label: 'Source Duration (${_sourceDurationMs.round()} ms)',
            semanticLabel: 'Dubbing Source Duration',
            value: _sourceDurationMs,
            onChanged: (double v) => setState(() => _sourceDurationMs = v),
          ),
          _durationSlider(
            p: p,
            sliderKey: const ValueKey<String>('dubbing_target_ms_slider'),
            label: 'Target Duration (${_targetDurationMs.round()} ms)',
            semanticLabel: 'Dubbing Target Duration',
            value: _targetDurationMs,
            onChanged: (double v) => setState(() => _targetDurationMs = v),
          ),
          const SizedBox(height: 6),
          Align(
            alignment: AlignmentDirectional.centerStart,
            child: Tooltip(
              message: 'Evaluate local dubbing lip-sync localization pass',
              child: FilledButton.icon(
                key: const ValueKey<String>('run_dubbing_localize_btn'),
                onPressed: _runDubbingLocalize,
                style: FilledButton.styleFrom(
                  backgroundColor: p.accent,
                  foregroundColor: widget.accentInk,
                ),
                icon: const Icon(Icons.translate_rounded, size: 16),
                label: const Text('Run Dubbing Localize'),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _durationSlider({
    required StudioPalette p,
    required Key sliderKey,
    required String label,
    required String semanticLabel,
    required double value,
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
          style: TextStyle(color: p.secondaryText, fontSize: 11),
        ),
        Semantics(
          label: semanticLabel,
          child: Slider(
            key: sliderKey,
            value: value.clamp(80.0, 1200.0),
            min: 80.0,
            max: 1200.0,
            semanticFormatterCallback: (double v) => '${v.round()} ms',
            onChanged: onChanged,
          ),
        ),
      ],
    );
  }
}
