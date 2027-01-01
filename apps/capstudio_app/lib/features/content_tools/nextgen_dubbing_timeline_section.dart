// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import '../../core/theme/studio_palettes.dart';

/// Interactive Batch Multilingual Dubbing & MuseTalk Lip-Sync Timeline UI (`#178`).
///
/// Wires live `evalDubbingTimelinePlan` (`capstudio_dubbing_timeline_plan_json`)
/// with target locale packs, shot framing modes, segment count chips, `0-LSB`
/// bypass toggle, accessible duration sliders, PaperLight WCAG-AA contrast,
/// and `120x240`–`3840x2160` Arabic RTL zero-overflow.
class NextGenDubbingTimelineSection extends StatefulWidget {
  const NextGenDubbingTimelineSection({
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
  State<NextGenDubbingTimelineSection> createState() =>
      _NextGenDubbingTimelineSectionState();
}

class _NextGenDubbingTimelineSectionState
    extends State<NextGenDubbingTimelineSection> {
  static const Map<String, List<String>> _localePacks = <String, List<String>>{
    'HI+ES': <String>['hi-IN', 'es-ES'],
    'HI+ES+AR': <String>['hi-IN', 'es-ES', 'ar-SA'],
    'JA+KO+FR': <String>['ja-JP', 'ko-KR', 'fr-FR'],
  };

  String _localePack = 'HI+ES+AR';
  String _shotType = 'close_up';
  int _segmentCount = 4;
  double _avgSourceMs = 2000.0;
  double _avgTargetMs = 2100.0;
  bool _bypass = false;

  void _runDubbingTimelinePlan() {
    final List<String> locales =
        _localePacks[_localePack] ?? const <String>['hi-IN', 'es-ES'];
    try {
      final Map<String, Object?> res = widget.engine.evalDubbingTimelinePlan(
        targetLocales: locales,
        segmentCount: _segmentCount,
        avgSourceMs: _avgSourceMs,
        avgTargetMs: _avgTargetMs,
        shotType: _shotType,
        bypass: _bypass,
      );
      final Object? frames = res['total_lipsync_frames'];
      final Object? trims = res['trim_warning_count'];
      final String mode = res['mode']?.toString() ?? 'native';
      widget.onStatus(
        'Dubbing Timeline ($mode): $_segmentCount segs · ${locales.length} locales '
        '· $_shotType · frames=${frames ?? 'dry_run'} · trims=${trims ?? 0}'
        '${_bypass ? ' · 0-LSB bypass' : ''}',
      );
    } on UnsupportedError {
      widget.onStatus(
        'Dubbing Timeline (web fallback): $_segmentCount segs · '
        '${locales.join(',')} · $_shotType',
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final StudioPalette p = widget.palette;
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final Color ink = adaptiveAccentInk(context, g.accent);

    return Container(
      key: const ValueKey<String>('nextgen_dubbing_timeline_section'),
      padding: EdgeInsets.all(widget.compact ? 8 : 10),
      decoration: BoxDecoration(
        color: g.cardSurface,
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: p.border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Semantics(
            header: true,
            child: Row(
              children: <Widget>[
                Icon(Icons.translate_rounded, size: 15, color: ink),
                const SizedBox(width: 6),
                Expanded(
                  child: Text(
                    'Batch Multilingual Dubbing Timeline (#178)',
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      color: p.onSurface,
                      fontSize: widget.compact ? 11.5 : 12.5,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                ),
              ],
            ),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 4,
            children: <Widget>[
              for (final String pack in _localePacks.keys)
                ChoiceChip(
                  key: ValueKey<String>('nextgen_dub_pack_$pack'),
                  label: Text(pack, style: const TextStyle(fontSize: 10.5)),
                  selected: _localePack == pack,
                  onSelected: (_) => setState(() => _localePack = pack),
                ),
            ],
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 4,
            children: <Widget>[
              for (final (String id, String label) in const <(String, String)>[
                ('close_up', 'Close-Up'),
                ('medium_wide', 'Medium'),
                ('voice_over', 'Voice-Over'),
              ])
                ChoiceChip(
                  key: ValueKey<String>('nextgen_dub_shot_$id'),
                  label: Text(label, style: const TextStyle(fontSize: 10.5)),
                  selected: _shotType == id,
                  onSelected: (_) => setState(() => _shotType = id),
                ),
              for (final int segs in const <int>[2, 4, 8])
                ChoiceChip(
                  key: ValueKey<String>('nextgen_dub_segs_$segs'),
                  label: Text('$segs segs', style: const TextStyle(fontSize: 10.5)),
                  selected: _segmentCount == segs,
                  onSelected: (_) => setState(() => _segmentCount = segs),
                ),
              FilterChip(
                key: const ValueKey<String>('nextgen_dub_bypass_chip'),
                label: const Text('0-LSB Bypass', style: TextStyle(fontSize: 10.5)),
                selected: _bypass,
                onSelected: (bool v) => setState(() => _bypass = v),
              ),
            ],
          ),
          const SizedBox(height: 6),
          _slider(
            label: 'Source Dur',
            valueLabel: '${_avgSourceMs.round()} ms',
            keyName: 'nextgen_dub_source_slider',
            value: _avgSourceMs,
            min: 500,
            max: 6000,
            formatter: (double v) => '${v.round()} ms source duration',
            onChanged: (double v) => setState(() => _avgSourceMs = v),
            p: p,
          ),
          _slider(
            label: 'Target Dur',
            valueLabel: '${_avgTargetMs.round()} ms',
            keyName: 'nextgen_dub_target_slider',
            value: _avgTargetMs,
            min: 500,
            max: 6000,
            formatter: (double v) => '${v.round()} ms target duration',
            onChanged: (double v) => setState(() => _avgTargetMs = v),
            p: p,
          ),
          const SizedBox(height: 6),
          Align(
            alignment: AlignmentDirectional.centerEnd,
            child: ElevatedButton.icon(
              key: const ValueKey<String>('nextgen_dub_eval_btn'),
              onPressed: _runDubbingTimelinePlan,
              icon: const Icon(Icons.playlist_play_rounded, size: 15),
              label: const Text('Plan Dubbing', style: TextStyle(fontSize: 11.5)),
            ),
          ),
        ],
      ),
    );
  }

  Widget _slider({
    required String label,
    required String valueLabel,
    required String keyName,
    required double value,
    required double min,
    required double max,
    required SemanticFormatterCallback formatter,
    required ValueChanged<double> onChanged,
    required StudioPalette p,
  }) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Row(
          children: <Widget>[
            Expanded(
              child: Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(color: p.secondaryText, fontSize: 10.5),
              ),
            ),
            Text(
              valueLabel,
              style: TextStyle(
                color: p.onSurface,
                fontSize: 10.5,
                fontWeight: FontWeight.w600,
              ),
            ),
          ],
        ),
        Semantics(
          label: label,
          child: Slider(
            key: ValueKey<String>(keyName),
            value: value,
            min: min,
            max: max,
            semanticFormatterCallback: formatter,
            onChanged: onChanged,
          ),
        ),
      ],
    );
  }
}
