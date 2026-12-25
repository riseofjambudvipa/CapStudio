// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';

/// Compact, 4-viewport-safe Liquid Glass card exposing live Rust FFI controls
/// for M29.2 Temporal Magic Erase (`#113`) and M29.3 Viral FX WGSL Pack (`#114`).
class MagicEraseFxCard extends StatefulWidget {
  const MagicEraseFxCard({
    super.key,
    required this.engine,
    required this.localeCode,
  });

  final CapStudioEngineService engine;
  final String localeCode;

  @override
  State<MagicEraseFxCard> createState() => _MagicEraseFxCardState();
}

class _MagicEraseFxCardState extends State<MagicEraseFxCard> {
  static const List<String> _presets = <String>[
    'vhs_retro',
    'cyber_glitch',
    'handheld_trauma',
    'neon_synthwave',
    'dreamy_orton',
    'prism_kaleida',
    'mosaic_censor',
    'duotone_comic',
  ];

  String _selectedPreset = 'cyber_glitch';
  bool _useTemporalNeighbor = true;
  TemporalMagicEraseResult? _eraseResult;
  ViralFxPackResult? _vfxResult;

  void _runErase() {
    final TemporalMagicEraseResult res = widget.engine.runTemporalMagicErase(
      <String, Object?>{
        'width': 32,
        'height': 32,
        'use_temporal_neighbor': _useTemporalNeighbor,
        'boxes': <Map<String, Object?>>[
          <String, Object?>{
            'x': 0.375,
            'y': 0.375,
            'width': 0.25,
            'height': 0.25,
          },
        ],
      },
    );
    setState(() => _eraseResult = res);
  }

  void _runViralFx() {
    final ViralFxPackResult res = widget.engine.previewViralFxPack(
      <String, Object?>{
        'width': 32,
        'height': 32,
        'preset': _selectedPreset,
        'time_sec': 1.0,
      },
    );
    setState(() => _vfxResult = res);
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final ThemeData theme = Theme.of(context);
    return Card(
      key: const Key('m29_magic_erase_fx_card'),
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Text(
              '${l10n.t('m29_magic_erase_title')} · ${l10n.t('m29_viral_fx_title')}',
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.titleSmall,
            ),
            const SizedBox(height: 6),
            Text(
              l10n.t('m29_viral_fx_sub'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.bodySmall,
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: _presets.map((String p) {
                return ChoiceChip(
                  label: Text(p, overflow: TextOverflow.ellipsis),
                  selected: _selectedPreset == p,
                  onSelected: (_) => setState(() => _selectedPreset = p),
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
                  label: const Text('Temporal Neighbor'),
                  selected: _useTemporalNeighbor,
                  onSelected: (bool v) =>
                      setState(() => _useTemporalNeighbor = v),
                ),
                FilledButton.tonal(
                  key: const Key('m29_run_erase_btn'),
                  onPressed: _runErase,
                  child: Text(l10n.t('m29_run_erase')),
                ),
                FilledButton(
                  key: const Key('m29_run_vfx_btn'),
                  onPressed: _runViralFx,
                  child: Text(l10n.t('m29_run_vfx')),
                ),
              ],
            ),
            if (_eraseResult != null) ...<Widget>[
              const SizedBox(height: 8),
              Text(
                'Erase: ${_eraseResult!.temporalFilledPixels}px temporal · '
                '${_eraseResult!.spatialFallbackPixels}px Telea · '
                '${_eraseResult!.nativeBacked ? "Rust FFI" : "Fallback"}',
                key: const Key('m29_erase_telemetry'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: theme.textTheme.bodySmall,
              ),
            ],
            if (_vfxResult != null) ...<Widget>[
              const SizedBox(height: 4),
              Text(
                'FX (${_vfxResult!.preset}): ${_vfxResult!.activeEffectCount} active · '
                'WGSL ${_vfxResult!.wgslValidated ? "OK" : "ERR"} · '
                'Δ ${_vfxResult!.meanAbsDeltaRgb.toStringAsFixed(1)}',
                key: const Key('m29_vfx_telemetry'),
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
