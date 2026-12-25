// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';

/// Compact, 4-viewport-safe card driving M29.1 Multi-Roll Director (`#112`)
/// across A-Roll, B-Roll, C-Roll, V-Roll, S-Roll, and J/L-Cut presets.
class MultiRollDirectorCard extends StatefulWidget {
  const MultiRollDirectorCard({
    super.key,
    required this.engine,
    required this.localeCode,
  });

  final CapStudioEngineService engine;
  final String localeCode;

  @override
  State<MultiRollDirectorCard> createState() => _MultiRollDirectorCardState();
}

class _MultiRollDirectorCardState extends State<MultiRollDirectorCard> {
  static const List<String> _presets = <String>[
    'viral_short',
    'youtube_documentary',
    'podcast_multi_cam',
    'faceless_explainer',
  ];

  String _selectedPreset = 'viral_short';
  bool _enableJlCuts = true;
  bool _enableSRoll = true;
  MultiRollPlanResult? _plan;

  void _compilePlan() {
    final MultiRollPlanResult res = widget.engine.planMultiRoll(
      <String, Object?>{
        'title': 'CapStudio Multi-Roll Edit',
        'preset': _selectedPreset,
        'total_duration_ms': 14000,
        'has_talking_head_a_roll': _selectedPreset != 'faceless_explainer',
        'enable_jl_cuts': _enableJlCuts,
        'enable_s_roll_sfx': _enableSRoll,
      },
    );
    setState(() => _plan = res);
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final ThemeData theme = Theme.of(context);
    return Card(
      key: const Key('m29_multi_roll_director_card'),
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Text(
              l10n.t('m29_multi_roll_title'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.titleSmall,
            ),
            const SizedBox(height: 4),
            Text(
              l10n.t('m29_multi_roll_sub'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.bodySmall,
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: _presets.map((String preset) {
                return ChoiceChip(
                  label: Text(preset, overflow: TextOverflow.ellipsis),
                  selected: _selectedPreset == preset,
                  onSelected: (_) => setState(() => _selectedPreset = preset),
                );
              }).toList(growable: false),
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                FilterChip(
                  label: const Text('J/L-Cuts'),
                  selected: _enableJlCuts,
                  onSelected: (bool v) => setState(() => _enableJlCuts = v),
                ),
                FilterChip(
                  label: const Text('S-Roll SFX'),
                  selected: _enableSRoll,
                  onSelected: (bool v) => setState(() => _enableSRoll = v),
                ),
                FilledButton(
                  key: const Key('m29_compile_rolls_btn'),
                  onPressed: _compilePlan,
                  child: const Text('Compile Multi-Roll'),
                ),
              ],
            ),
            if (_plan != null) ...<Widget>[
              const SizedBox(height: 8),
              Text(
                '${_plan!.aspectRatio} · Retention ${_plan!.retentionScore}/100 · '
                'B-Roll ${_plan!.bRollPct.toStringAsFixed(0)}% · '
                'J:${_plan!.jCutCount} L:${_plan!.lCutCount} · '
                'S-Cues:${_plan!.sRollCueCount}',
                key: const Key('m29_roll_telemetry'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: theme.textTheme.bodySmall,
              ),
            ],
          ],
        ),
      ),
    );
  }
}
