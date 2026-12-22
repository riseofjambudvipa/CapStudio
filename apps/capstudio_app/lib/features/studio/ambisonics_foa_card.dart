// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// Ambisonics FOA quick-azimuth presets.
enum FoaAzimuthPreset {
  front(0.0, 'Front'),
  left(90.0, 'Left'),
  rear(180.0, 'Rear');

  const FoaAzimuthPreset(this.deg, this.label);
  final double deg;
  final String label;
}

/// Snapshot from live Rust Ambisonics FOA FFI or Offline fallback.
class AmbisonicsFoaUiSnapshot {
  const AmbisonicsFoaUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.energyDelta,
    required this.peakAbs,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final double energyDelta;
  final double peakAbs;
  final String statusLine;
}

/// Invokes `processAmbisonicsFoa` on live Rust FFI or falls back offline.
AmbisonicsFoaUiSnapshot probeAmbisonicsFoaFfi({
  required CapStudioEngineService? engineService,
  required double azimuthDeg,
  required double yawDeg,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return AmbisonicsFoaUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      energyDelta: 0.0,
      peakAbs: 0.0,
      statusLine:
          'Offline Fallback · az ${azimuthDeg.round()}° · yaw ${yawDeg.round()}°',
    );
  }
  try {
    final AmbisonicsFoaFfiResult res =
        engineService.processAmbisonicsFoa(<String, Object?>{
      'azimuth_deg': azimuthDeg,
      'elevation_deg': 0.0,
      'distance_m': 1.0,
      'yaw_deg': yawDeg,
      'pitch_deg': 0.0,
      'roll_deg': 0.0,
      'sample_rate': 48000,
      'frames': 256,
    });
    if (!res.ok) {
      return AmbisonicsFoaUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        energyDelta: 0.0,
        peakAbs: 0.0,
        statusLine: 'Error: ${res.error ?? 'Ambisonics FOA FFI failed'}',
      );
    }
    return AmbisonicsFoaUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      energyDelta: res.energyDelta,
      peakAbs: res.peakAbs,
      statusLine:
          '● Rust FFI · ${res.channels}ch · ΔE ${res.energyDelta.toStringAsExponential(1)}',
    );
  } catch (e) {
    return AmbisonicsFoaUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      energyDelta: 0.0,
      peakAbs: 0.0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Ambisonics FOA Spatializer card wired to M22.6 Rust FFI.
class AmbisonicsFoaCard extends StatefulWidget {
  const AmbisonicsFoaCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<AmbisonicsFoaCard> createState() => _AmbisonicsFoaCardState();
}

class _AmbisonicsFoaCardState extends State<AmbisonicsFoaCard> {
  FoaAzimuthPreset _preset = FoaAzimuthPreset.front;
  double _yawDeg = 0.0;
  late AmbisonicsFoaUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  AmbisonicsFoaUiSnapshot _compute() => probeAmbisonicsFoaFfi(
        engineService: widget.engineService,
        azimuthDeg: _preset.deg,
        yawDeg: _yawDeg,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m22_foa_title');
    final String action = l10n.t('m22_foa_action');
    return Semantics(
      label:
          '$title, ${_preset.label}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m22_ambisonics_foa_card'),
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
                Text(
                  title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(
                    color: StudioTokens.textPrimary,
                    fontSize: 11.5,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                StudioBadgePill(
                  key: const ValueKey<String>('m22_foa_backend_badge'),
                  label: _snap.usedNativeFfi
                      ? 'Live Rust FFI'
                      : 'Offline Fallback',
                  accent: _snap.ok
                      ? StudioTokens.accentMint
                      : StudioTokens.accentAmber,
                ),
              ],
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: FoaAzimuthPreset.values.map((FoaAzimuthPreset p) {
                return Semantics(
                  label: '$action ${p.label}',
                  button: true,
                  selected: _preset == p,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: ValueKey<String>('m22_foa_az_${p.name}'),
                      icon: Icons.surround_sound_rounded,
                      label: p.label,
                      active: _preset == p,
                      onTap: () {
                        _preset = p;
                        _refresh();
                      },
                    ),
                  ),
                );
              }).toList(growable: false),
            ),
            const SizedBox(height: 6),
            Semantics(
              label: 'Head-track yaw ${_yawDeg.round()} degrees',
              slider: true,
              child: Slider(
                key: const ValueKey<String>('m22_foa_yaw_slider'),
                value: _yawDeg,
                min: -180.0,
                max: 180.0,
                onChanged: (double v) {
                  _yawDeg = v;
                  _refresh();
                },
              ),
            ),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m22_foa_status'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color:
                    _snap.ok ? StudioTokens.accentMint : StudioTokens.textMuted,
                fontSize: 10,
                fontWeight: FontWeight.w600,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
