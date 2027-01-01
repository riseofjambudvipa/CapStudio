// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_palettes.dart';

/// Interactive 3D/4D Gaussian Splatting virtual studio 3-point relighting,
/// parabolic fly-to camera arc, and CSG cutaway section backed by local
/// Apache-2.0 `gsplat` FFI (`capstudio_render_3d_splat_relight_json`).
class NextGenRender3dRelightSection extends StatefulWidget {
  const NextGenRender3dRelightSection({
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
  State<NextGenRender3dRelightSection> createState() =>
      _NextGenRender3dRelightSectionState();
}

class _NextGenRender3dRelightSectionState
    extends State<NextGenRender3dRelightSection> {
  static const List<int> _splatPresets = <int>[16, 64, 256];
  static const List<(String, double, double, double, double)> _rigPresets =
      <(String, double, double, double, double)>[
    ('Studio 3-Point', 0.90, 5600.0, 0.35, 0.40),
    ('Warm Cinema', 1.25, 3400.0, 0.25, 0.55),
    ('Cool Rim', 0.80, 7400.0, 0.40, 0.85),
  ];

  String _activeRig = 'Studio 3-Point';
  int _splatCount = 64;
  double _keyLightIntensity = 0.90;
  double _keyKelvin = 5600.0;
  double _fillLightIntensity = 0.35;
  double _rimLightIntensity = 0.40;
  bool _cutawayEnabled = false;
  bool _bypass = false;

  void _applyRig((String, double, double, double, double) preset) {
    setState(() {
      _activeRig = preset.$1;
      _keyLightIntensity = preset.$2;
      _keyKelvin = preset.$3;
      _fillLightIntensity = preset.$4;
      _rimLightIntensity = preset.$5;
    });
  }

  void _runRelight() {
    try {
      final Map<String, Object?> res = widget.engine.evalRender3dSplatRelight(
        splatCount: _splatCount,
        keyLightIntensity: _keyLightIntensity,
        keyKelvin: _keyKelvin,
        fillLightIntensity: _fillLightIntensity,
        rimLightIntensity: _rimLightIntensity,
        cutawayPlaneX: _cutawayEnabled ? 0.0 : null,
        bypass: _bypass,
      );
      if (res['mode'] == 'dry_run') {
        widget.onStatus(
          '3DGS Virtual Relight [$_activeRig · $_splatCount splats · '
          '${_keyKelvin.round()}K${_cutawayEnabled ? ' · CSG Cutaway' : ''}'
          '${_bypass ? ' · 0-LSB bypass' : ''}]: dry-run (Apache-2.0)',
        );
      } else {
        final Object? frameMs = res['estimated_frame_ms'];
        final bool fpsOk = res['meets_100fps_budget'] == true;
        final bool vramOk = res['vram_within_mobile_cap'] == true;
        widget.onStatus(
          '3DGS Virtual Relight: $_splatCount splats · '
          '${fpsOk ? "100+ FPS OK" : "${frameMs}ms"} · '
          'VRAM ${vramOk ? "<=128 MiB OK" : "exceeded"}',
        );
      }
    } on UnsupportedError {
      widget.onStatus(
        '3DGS Virtual Relight [$_activeRig · $_splatCount splats · '
        '${_keyKelvin.round()}K]: native FFI offline preview',
      );
    } catch (err) {
      widget.onStatus('3DGS Virtual Relight error: $err');
    }
  }

  @override
  Widget build(BuildContext context) {
    final StudioPalette p = widget.palette;
    return Container(
      key: const ValueKey<String>('nextgen_render_3d_relight_section'),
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
              '3DGS Virtual Studio Relight & Cutaway (gsplat)',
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
              for (final (String, double, double, double, double) r in _rigPresets)
                ChoiceChip(
                  key: ValueKey<String>('nextgen_relight_rig_${r.$1}'),
                  label: Text(r.$1),
                  selected: _activeRig == r.$1,
                  onSelected: (_) => _applyRig(r),
                ),
              for (final int s in _splatPresets)
                ChoiceChip(
                  key: ValueKey<String>('nextgen_relight_splats_$s'),
                  label: Text('$s splats'),
                  selected: _splatCount == s,
                  onSelected: (_) => setState(() => _splatCount = s),
                ),
              FilterChip(
                key: const ValueKey<String>('nextgen_relight_cutaway_chip'),
                label: const Text('CSG Cutaway'),
                selected: _cutawayEnabled,
                onSelected: (bool v) => setState(() => _cutawayEnabled = v),
              ),
              FilterChip(
                key: const ValueKey<String>('nextgen_relight_bypass_chip'),
                label: const Text('0-LSB Bypass'),
                selected: _bypass,
                onSelected: (bool v) => setState(() => _bypass = v),
              ),
            ],
          ),
          const SizedBox(height: 6),
          _labeledSlider(
            p: p,
            sliderKey: const ValueKey<String>('nextgen_relight_key_slider'),
            label: 'Key Light: ${_keyLightIntensity.toStringAsFixed(2)}',
            value: _keyLightIntensity,
            min: 0.0,
            max: 2.0,
            divisions: 20,
            formatter: (double v) => '${v.toStringAsFixed(2)} key intensity',
            onChanged: (double v) => setState(() => _keyLightIntensity = v),
          ),
          _labeledSlider(
            p: p,
            sliderKey: const ValueKey<String>('nextgen_relight_kelvin_slider'),
            label: 'Color Temp: ${_keyKelvin.round()} K',
            value: _keyKelvin,
            min: 2000.0,
            max: 10000.0,
            divisions: 32,
            formatter: (double v) => '${v.round()} Kelvin',
            onChanged: (double v) => setState(() => _keyKelvin = v),
          ),
          const SizedBox(height: 4),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              FilledButton(
                key: const ValueKey<String>('nextgen_relight_eval_btn'),
                style: FilledButton.styleFrom(
                  backgroundColor: p.accent,
                  foregroundColor: widget.accentInk,
                ),
                onPressed: _runRelight,
                child: const Text('Eval 3DGS Relight'),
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
