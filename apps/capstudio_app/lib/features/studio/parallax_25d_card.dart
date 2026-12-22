// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';

/// Telemetry snapshot from live Rust 2.5D parallax camera FFI or Offline fallback.
class Parallax25DUiSnapshot {
  const Parallax25DUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.wgslValidated,
    required this.layersComposited,
    required this.maxBlurRadiusPx,
    required this.outputRgbaLen,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final bool wgslValidated;
  final int layersComposited;
  final double maxBlurRadiusPx;
  final int outputRgbaLen;
  final String statusLine;
}

/// Invokes `renderParallax25D` on live Rust FFI or falls back cleanly offline.
Parallax25DUiSnapshot probeParallax25DFfi({
  required CapStudioEngineService? engineService,
  required double panX,
  required double focusDistance,
  required double apertureStrength,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return Parallax25DUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      wgslValidated: false,
      layersComposited: 2,
      maxBlurRadiusPx: (apertureStrength * 1.8).clamp(0.0, 12.0),
      outputRgbaLen: 0,
      statusLine:
          'Offline Fallback · pan ${panX.toStringAsFixed(2)} · f=${focusDistance.toStringAsFixed(1)}m',
    );
  }
  try {
    final Parallax25DResult res =
        engineService.renderParallax25D(<String, Object?>{
      'out_width': 16,
      'out_height': 16,
      'camera': <String, Object?>{
        'offset_x': panX,
        'offset_y': 0.0,
        'dolly_z': 0.0,
        'focal_length_mm': 50.0,
        'focus_distance': focusDistance.clamp(0.2, 10.0),
        'aperture_strength': apertureStrength.clamp(0.0, 4.0),
      },
      'layers': <Map<String, Object?>>[
        <String, Object?>{
          'spec': <String, Object?>{
            'layer_id': 'bg',
            'z_depth': 4.0,
            'opacity': 1.0,
            'width': 16,
            'height': 16,
          },
          'use_test_pattern': true,
        },
        <String, Object?>{
          'spec': <String, Object?>{
            'layer_id': 'fg',
            'z_depth': 1.6,
            'opacity': 0.85,
            'width': 16,
            'height': 16,
          },
          'use_test_pattern': true,
        },
      ],
    });
    if (!res.ok) {
      return Parallax25DUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        wgslValidated: false,
        layersComposited: 0,
        maxBlurRadiusPx: 0.0,
        outputRgbaLen: 0,
        statusLine: 'Error: ${res.error ?? '2.5D Parallax FFI failed'}',
      );
    }
    return Parallax25DUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      wgslValidated: res.wgslValidated,
      layersComposited: res.layersComposited,
      maxBlurRadiusPx: res.maxBlurRadiusPx,
      outputRgbaLen: res.outputRgbaLen,
      statusLine:
          '● Rust FFI · ${res.layersComposited} planes · blur ${res.maxBlurRadiusPx.toStringAsFixed(1)}px',
    );
  } catch (e) {
    return Parallax25DUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      wgslValidated: false,
      layersComposited: 0,
      maxBlurRadiusPx: 0.0,
      outputRgbaLen: 0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass 2.5D Multi-Plane Camera Parallax card wired to M20 Rust FFI.
class Parallax25DCard extends StatefulWidget {
  const Parallax25DCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<Parallax25DCard> createState() => _Parallax25DCardState();
}

class _Parallax25DCardState extends State<Parallax25DCard> {
  double _panX = 0.12;
  double _focusDistance = 2.0;
  double _apertureStrength = 1.0;
  late Parallax25DUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  Parallax25DUiSnapshot _compute() => probeParallax25DFfi(
        engineService: widget.engineService,
        panX: _panX,
        focusDistance: _focusDistance,
        apertureStrength: _apertureStrength,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    return Semantics(
      label:
          '2.5D Parallax Camera controls, ${_snap.layersComposited} planes, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m20_parallax_25d_card'),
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
                const Text(
                  '2.5D Camera Parallax',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: StudioTokens.textPrimary,
                    fontSize: 11.5,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                Wrap(
                  spacing: 4,
                  runSpacing: 4,
                  children: <Widget>[
                    StudioBadgePill(
                      key: const ValueKey<String>('m20_parallax_layers_badge'),
                      label: '${_snap.layersComposited} Planes',
                      accent: StudioTokens.accentCyan,
                    ),
                    StudioBadgePill(
                      key: const ValueKey<String>('m20_parallax_backend_badge'),
                      label: _snap.usedNativeFfi
                          ? 'Live Rust FFI'
                          : 'Offline Fallback',
                      accent: _snap.ok
                          ? StudioTokens.accentMint
                          : StudioTokens.accentAmber,
                    ),
                  ],
                ),
              ],
            ),
            const SizedBox(height: 6),
            _slider(
              'Camera Pan X',
              _panX.toStringAsFixed(2),
              'm20_parallax_pan_slider',
              _panX,
              -0.5,
              0.5,
              (double v) {
                _panX = v;
                _refresh();
              },
            ),
            _slider(
              'Focus Distance',
              '${_focusDistance.toStringAsFixed(1)} m',
              'm20_parallax_focus_slider',
              _focusDistance,
              0.5,
              6.0,
              (double v) {
                _focusDistance = v;
                _refresh();
              },
            ),
            _slider(
              'CoC Aperture',
              _apertureStrength.toStringAsFixed(2),
              'm20_parallax_aperture_slider',
              _apertureStrength,
              0.0,
              3.0,
              (double v) {
                _apertureStrength = v;
                _refresh();
              },
            ),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m20_parallax_status'),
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
      ),
    );
  }

  Widget _slider(
    String label,
    String val,
    String keyId,
    double value,
    double min,
    double max,
    ValueChanged<double> onChanged,
  ) =>
      Semantics(
        label: '$label $val',
        slider: true,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Row(
              children: <Widget>[
                Expanded(
                  child: Text(
                    label,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: const TextStyle(
                      color: StudioTokens.textSecondary,
                      fontSize: 10,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ),
                const SizedBox(width: 6),
                Text(
                  val,
                  style: const TextStyle(
                    color: StudioTokens.accentCyan,
                    fontSize: 10,
                    fontWeight: FontWeight.w700,
                  ),
                ),
              ],
            ),
            Slider(
              key: ValueKey<String>(keyId),
              value: value,
              min: min,
              max: max,
              onChanged: onChanged,
            ),
          ],
        ),
      );
}
