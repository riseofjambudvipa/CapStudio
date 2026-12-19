// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_ffi_m18_models.dart';
import '../../core/theme/studio_glass.dart';

/// Geometric power-window shapes supported by `capstudio_hsl_power_window_json`.
enum PowerWindowShapeUi {
  none('None', 'Full Frame', Icons.crop_free_rounded),
  ellipse('Ellipse', 'Ellipse', Icons.circle_outlined),
  linearGradient('LinearGradient', 'Linear', Icons.gradient_rounded),
  roundedRect('RoundedRect', 'Rounded', Icons.rounded_corner_rounded);

  const PowerWindowShapeUi(this.wireValue, this.label, this.icon);
  final String wireValue;
  final String label;
  final IconData icon;
}

/// Snapshot returned by live Rust `capstudio_hsl_power_window_json` or Offline fallback.
class HslPowerWindowUiSnapshot {
  const HslPowerWindowUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.wgslValidated,
    required this.qualifiedPixelRatio,
    required this.meanMatte,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final bool wgslValidated;
  final double qualifiedPixelRatio;
  final double meanMatte;
  final String statusLine;
}

/// Invokes live Rust `capstudio_hsl_power_window_json` or fails closed to Offline.
HslPowerWindowUiSnapshot probeHslPowerWindowFfi({
  required CapStudioEngineService? engineService,
  required PowerWindowShapeUi shape,
  required double hueCenterDeg,
  required double hueWidthDeg,
  required double feather,
  required double saturation,
  required double mix,
  required bool invertMatte,
  required bool matteView,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return HslPowerWindowUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      wgslValidated: false,
      qualifiedPixelRatio: 0.34,
      meanMatte: 0.38,
      statusLine: 'Offline · ${shape.label} · Hue ${hueCenterDeg.round()}°',
    );
  }
  try {
    final HslPowerWindowResult res = engineService.hslPowerWindow(<String, Object?>{
      'width': 24,
      'height': 16,
      'use_test_pattern': true,
      'grade': <String, Object?>{
        'qualifier': <String, Object?>{
          'enabled': true,
          'hue_center_deg': hueCenterDeg,
          'hue_width_deg': hueWidthDeg,
          'hue_softness_deg': 10.0,
          'sat_min': 0.15,
          'sat_max': 1.0,
          'sat_softness': 0.05,
          'luma_min': 0.05,
          'luma_max': 0.95,
          'luma_softness': 0.05,
        },
        'window': <String, Object?>{
          'shape': shape.wireValue,
          'center_uv': <double>[0.5, 0.5],
          'radii_uv': <double>[0.36, 0.36],
          'rotation_rad': 0.0,
          'feather': feather,
          'corner_radius': 0.2,
        },
        'gain_rgb': <double>[1.0, 1.0, 1.0],
        'saturation': saturation,
        'contrast': 1.05,
        'mix': mix,
        'invert_matte': invertMatte,
        'matte_view': matteView,
      },
    });
    if (!res.ok) {
      return HslPowerWindowUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        wgslValidated: false,
        qualifiedPixelRatio: 0,
        meanMatte: 0,
        statusLine: 'Error: ${res.error ?? 'HSL Power Window FFI failed'}',
      );
    }
    return HslPowerWindowUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      wgslValidated: res.wgslValidated,
      qualifiedPixelRatio: res.qualifiedPixelRatio,
      meanMatte: res.meanMatte,
      statusLine:
          '● Rust FFI · ${res.wgslValidated ? 'WGSL Naga OK' : 'CPU'} · Qual ${(res.qualifiedPixelRatio * 100).round()}% · Matte ${(res.meanMatte * 100).round()}%',
    );
  } catch (e) {
    return HslPowerWindowUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      wgslValidated: false,
      qualifiedPixelRatio: 0,
      meanMatte: 0,
      statusLine: 'Error: $e',
    );
  }
}

/// Responsive Liquid Glass HSL Secondary Qualifier & Power-Window Mask card.
class HslPowerWindowCard extends StatefulWidget {
  const HslPowerWindowCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<HslPowerWindowCard> createState() => _HslPowerWindowCardState();
}

class _HslPowerWindowCardState extends State<HslPowerWindowCard> {
  PowerWindowShapeUi _shape = PowerWindowShapeUi.ellipse;
  double _hueCenter = 24.0;
  double _hueWidth = 35.0;
  double _feather = 0.10;
  double _saturation = 1.25;
  double _mix = 0.85;
  bool _invertMatte = false;
  bool _matteView = false;
  late HslPowerWindowUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  HslPowerWindowUiSnapshot _compute() => probeHslPowerWindowFfi(
        engineService: widget.engineService,
        shape: _shape,
        hueCenterDeg: _hueCenter,
        hueWidthDeg: _hueWidth,
        feather: _feather,
        saturation: _saturation,
        mix: _mix,
        invertMatte: _invertMatte,
        matteView: _matteView,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final Color hueSwatch = HSVColor.fromAHSV(1.0, _hueCenter % 360.0, 0.85, 0.95).toColor();
    return StudioGlassPanel(
      key: const ValueKey<String>('m18_hsl_window_card'),
      radius: 14,
      padding: const EdgeInsets.all(10),
      blurSigma: 0,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Wrap(
            alignment: WrapAlignment.spaceBetween,
            crossAxisAlignment: WrapCrossAlignment.center,
            spacing: 6,
            runSpacing: 4,
            children: <Widget>[
              Row(
                mainAxisSize: MainAxisSize.min,
                children: <Widget>[
                  Container(
                    width: 10,
                    height: 10,
                    decoration: BoxDecoration(color: hueSwatch, shape: BoxShape.circle),
                  ),
                  const SizedBox(width: 6),
                  const Flexible(
                    child: Text(
                      'HSL Qualifier & Power Window',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(color: StudioTokens.textPrimary, fontSize: 11.5, fontWeight: FontWeight.w700),
                    ),
                  ),
                ],
              ),
              StudioBadgePill(
                label: _snap.wgslValidated ? 'WGSL Naga OK' : (_snap.usedNativeFfi ? 'Rust FFI' : 'Offline'),
                accent: _snap.ok ? StudioTokens.accentMint : StudioTokens.accentAmber,
              ),
            ],
          ),
          const SizedBox(height: 8),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: PowerWindowShapeUi.values.map((PowerWindowShapeUi s) {
              return FittedBox(
                fit: BoxFit.scaleDown,
                child: StudioGlassActionChip(
                  key: ValueKey<String>('m18_hsl_shape_${s.wireValue}'),
                  icon: s.icon,
                  label: s.label,
                  active: _shape == s,
                  onTap: () {
                    _shape = s;
                    _refresh();
                  },
                ),
              );
            }).toList(growable: false),
          ),
          const SizedBox(height: 6),
          _slider('Hue Center', '${_hueCenter.round()}°', const ValueKey<String>('m18_hsl_hue_slider'),
              _hueCenter, 0.0, 359.0, (double v) { _hueCenter = v; _refresh(); }),
          _slider('Hue Width', '±${_hueWidth.round()}°', const ValueKey<String>('m18_hsl_width_slider'),
              _hueWidth, 5.0, 90.0, (double v) { _hueWidth = v; _refresh(); }),
          _slider('Window Feather', '${(_feather * 100).round()}%', const ValueKey<String>('m18_hsl_feather_slider'),
              _feather, 0.0, 0.40, (double v) { _feather = v; _refresh(); }),
          _slider('Secondary Sat', '${(_saturation * 100).round()}%', const ValueKey<String>('m18_hsl_sat_slider'),
              _saturation, 0.0, 2.0, (double v) { _saturation = v; _refresh(); }),
          _slider('Grade Mix', '${(_mix * 100).round()}%', const ValueKey<String>('m18_hsl_mix_slider'),
              _mix, 0.0, 1.0, (double v) { _mix = v; _refresh(); }),
          _toggle('Invert Matte', _invertMatte, const ValueKey<String>('m18_hsl_invert_switch'),
              (bool v) { _invertMatte = v; _refresh(); }),
          _toggle('Matte View', _matteView, const ValueKey<String>('m18_hsl_matte_switch'),
              (bool v) { _matteView = v; _refresh(); }),
          Text(
            _snap.statusLine,
            key: const ValueKey<String>('m18_hsl_window_status'),
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: _snap.ok ? StudioTokens.accentMint : StudioTokens.textMuted,
              fontSize: 10,
              fontWeight: FontWeight.w600,
            ),
          ),
        ],
      ),
    );
  }

  Widget _slider(
    String label,
    String val,
    Key key,
    double value,
    double min,
    double max,
    ValueChanged<double> onChanged,
  ) =>
      Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Row(
            children: <Widget>[
              Expanded(
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 10, fontWeight: FontWeight.w600),
                ),
              ),
              const SizedBox(width: 6),
              Text(val, style: const TextStyle(color: StudioTokens.accentCyan, fontSize: 10, fontWeight: FontWeight.w700)),
            ],
          ),
          Slider(key: key, value: value, min: min, max: max, onChanged: onChanged),
        ],
      );

  Widget _toggle(String label, bool value, Key key, ValueChanged<bool> onChanged) => Row(
        children: <Widget>[
          Expanded(
            child: Text(
              label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 10.5, fontWeight: FontWeight.w600),
            ),
          ),
          Switch(key: key, value: value, activeThumbColor: StudioTokens.accentCyan, onChanged: onChanged),
        ],
      );
}
