// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';

/// Telemetry snapshot from live Rust spatial binaural FFI or Offline fallback.
class SpatialBinauralUiSnapshot {
  const SpatialBinauralUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.correlationFull,
    required this.sideToMidRatio,
    required this.monoCompatible,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final double correlationFull;
  final double sideToMidRatio;
  final bool monoCompatible;
  final String statusLine;
}

/// Invokes `processSpatialBinaural` on live Rust FFI or falls back cleanly offline.
SpatialBinauralUiSnapshot probeSpatialBinauralFfi({
  required CapStudioEngineService? engineService,
  required double azimuthDeg,
  required double widthScale,
  required bool enablePinnaShelf,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    final bool monoOk = widthScale <= 1.25;
    return SpatialBinauralUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      correlationFull: monoOk ? 0.82 : 0.12,
      sideToMidRatio: widthScale * 0.45,
      monoCompatible: monoOk,
      statusLine:
          'Offline Fallback · az ${azimuthDeg.round()}° · width ${widthScale.toStringAsFixed(2)}x',
    );
  }
  try {
    final List<double> pcm = List<double>.generate(
      256,
      (int i) => 0.35 * math.sin(2.0 * math.pi * 440.0 * i / 48000.0),
      growable: false,
    );
    final SpatialBinauralResult res =
        engineService.processSpatialBinaural(<String, Object?>{
      'samples': pcm,
      'config': <String, Object?>{
        'azimuth_deg': azimuthDeg.clamp(-180.0, 180.0),
        'elevation_deg': 0.0,
        'distance_m': (2.2 - widthScale * 0.7).clamp(0.4, 5.0),
        'sample_rate': 48000,
        'head_radius_m': 0.0875,
        'enable_pinna_shelf': enablePinnaShelf,
      },
    });
    if (!res.ok) {
      return SpatialBinauralUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        correlationFull: 0.0,
        sideToMidRatio: 0.0,
        monoCompatible: false,
        statusLine: 'Error: ${res.error ?? 'Spatial binaural FFI failed'}',
      );
    }
    return SpatialBinauralUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      correlationFull: res.correlationFull,
      sideToMidRatio: res.sideToMidRatio,
      monoCompatible: res.monoCompatible,
      statusLine:
          '● Rust FFI · corr ${res.correlationFull.toStringAsFixed(2)} · M/S ${res.sideToMidRatio.toStringAsFixed(2)}',
    );
  } catch (e) {
    return SpatialBinauralUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      correlationFull: 0.0,
      sideToMidRatio: 0.0,
      monoCompatible: false,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Spatial Binaural Audio card wired to M20 Rust FFI.
class SpatialBinauralCard extends StatefulWidget {
  const SpatialBinauralCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<SpatialBinauralCard> createState() => _SpatialBinauralCardState();
}

class _SpatialBinauralCardState extends State<SpatialBinauralCard> {
  double _azimuthDeg = 35.0;
  double _widthScale = 1.0;
  bool _enablePinnaShelf = true;
  late SpatialBinauralUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  SpatialBinauralUiSnapshot _compute() => probeSpatialBinauralFfi(
        engineService: widget.engineService,
        azimuthDeg: _azimuthDeg,
        widthScale: _widthScale,
        enablePinnaShelf: _enablePinnaShelf,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    return Semantics(
      label:
          'Spatial Binaural audio controls, azimuth ${_azimuthDeg.round()} degrees, ${_snap.monoCompatible ? "Mono Compatible" : "Phase Warning"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m20_spatial_binaural_card'),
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
                  'Spatial Binaural',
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
                      key: const ValueKey<String>('m20_binaural_mono_badge'),
                      label: _snap.monoCompatible ? 'Mono OK' : 'Phase Warn',
                      accent: _snap.monoCompatible
                          ? StudioTokens.accentMint
                          : StudioTokens.accentAmber,
                    ),
                    StudioBadgePill(
                      key: const ValueKey<String>('m20_binaural_backend_badge'),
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
            const SizedBox(height: 8),
            Semantics(
              label:
                  'Pinna elevation shelf ${_enablePinnaShelf ? "enabled" : "disabled"}',
              toggled: _enablePinnaShelf,
              button: true,
              child: FittedBox(
                alignment: AlignmentDirectional.centerStart,
                fit: BoxFit.scaleDown,
                child: StudioGlassActionChip(
                  key: const ValueKey<String>('m20_binaural_pinna_toggle'),
                  icon: Icons.surround_sound_rounded,
                  label: _enablePinnaShelf ? 'Pinna EQ On' : 'Pinna EQ Off',
                  active: _enablePinnaShelf,
                  onTap: () {
                    _enablePinnaShelf = !_enablePinnaShelf;
                    _refresh();
                  },
                ),
              ),
            ),
            const SizedBox(height: 6),
            _slider(
              'Azimuth Pan',
              '${_azimuthDeg >= 0 ? '+' : ''}${_azimuthDeg.round()}°',
              'm20_binaural_azimuth_slider',
              _azimuthDeg,
              -180.0,
              180.0,
              (double v) {
                _azimuthDeg = v;
                _refresh();
              },
            ),
            _slider(
              'M/S Width',
              '${_widthScale.toStringAsFixed(2)}x',
              'm20_binaural_width_slider',
              _widthScale,
              0.2,
              1.8,
              (double v) {
                _widthScale = v;
                _refresh();
              },
            ),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m20_binaural_status'),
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
                  style: TextStyle(
                    color: adaptiveAccentInk(context),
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
