// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// Gyro quaternion smoother modes.
enum GyroSmootherMode {
  slerp('slerp', 'SLERP'),
  gaussian('gaussian', 'Gaussian');

  const GyroSmootherMode(this.id, this.label);
  final String id;
  final String label;
}

/// Snapshot from live Rust Gyro Stabilization FFI or Offline fallback.
class GyroStabilizeUiSnapshot {
  const GyroStabilizeUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.autoZoom,
    required this.jitterReductionPct,
    required this.withinMaxZoom,
    required this.hemisphereContinuous,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final double autoZoom;
  final double jitterReductionPct;
  final bool withinMaxZoom;
  final bool hemisphereContinuous;
  final String statusLine;
}

/// Invokes `stabilizeGyroRollingShutter` on live Rust FFI or falls back offline.
GyroStabilizeUiSnapshot probeGyroStabilizeFfi({
  required CapStudioEngineService? engineService,
  required GyroSmootherMode smoother,
  required double maxZoom,
  required bool rollingShutterFix,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    final String rs = rollingShutterFix ? 'RS On' : 'RS Off';
    return GyroStabilizeUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      autoZoom: 1.0,
      jitterReductionPct: 0.0,
      withinMaxZoom: true,
      hemisphereContinuous: true,
      statusLine:
          'Offline Fallback · ${smoother.label} · $rs · max ${maxZoom.toStringAsFixed(2)}x',
    );
  }
  try {
    final GyroStabilizeFfiResult res =
        engineService.stabilizeGyroRollingShutter(<String, Object?>{
      'smoother': smoother.id,
      'max_zoom': maxZoom.clamp(1.0, 1.5),
      'rolling_shutter_fix': rollingShutterFix,
    });
    if (!res.ok) {
      return GyroStabilizeUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        autoZoom: 1.0,
        jitterReductionPct: 0.0,
        withinMaxZoom: false,
        hemisphereContinuous: false,
        statusLine: 'Error: ${res.error ?? 'Gyro Stabilize FFI failed'}',
      );
    }
    return GyroStabilizeUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      autoZoom: res.autoZoom,
      jitterReductionPct: res.jitterReductionPct,
      withinMaxZoom: res.withinMaxZoom,
      hemisphereContinuous: res.hemisphereContinuous,
      statusLine:
          '● Rust FFI · ${res.jitterReductionPct.toStringAsFixed(1)}% cut · ${res.autoZoom.toStringAsFixed(2)}x',
    );
  } catch (e) {
    return GyroStabilizeUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      autoZoom: 1.0,
      jitterReductionPct: 0.0,
      withinMaxZoom: false,
      hemisphereContinuous: false,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Gyro Stabilization & Rolling-Shutter card wired to M23.6 Rust FFI.
class GyroStabilizeCard extends StatefulWidget {
  const GyroStabilizeCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<GyroStabilizeCard> createState() => _GyroStabilizeCardState();
}

class _GyroStabilizeCardState extends State<GyroStabilizeCard> {
  GyroSmootherMode _smoother = GyroSmootherMode.slerp;
  bool _rollingShutterFix = true;
  double _maxZoom = 1.15;
  late GyroStabilizeUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  GyroStabilizeUiSnapshot _compute() => probeGyroStabilizeFfi(
        engineService: widget.engineService,
        smoother: _smoother,
        maxZoom: _maxZoom,
        rollingShutterFix: _rollingShutterFix,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m23_gyro_title');
    final String action = l10n.t('m23_gyro_action');
    return Semantics(
      label:
          '$title, ${_smoother.label}, ${_rollingShutterFix ? "RS On" : "RS Off"}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m23_gyro_stabilize_card'),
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
                  key: const ValueKey<String>('m23_gyro_backend_badge'),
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
              children: <Widget>[
                ...GyroSmootherMode.values.map((GyroSmootherMode m) {
                  return Semantics(
                    label: '$action ${m.label}',
                    button: true,
                    selected: _smoother == m,
                    child: FittedBox(
                      fit: BoxFit.scaleDown,
                      child: StudioGlassActionChip(
                        key: ValueKey<String>('m23_gyro_smoother_${m.id}'),
                        icon: Icons.screen_rotation_rounded,
                        label: m.label,
                        active: _smoother == m,
                        onTap: () {
                          _smoother = m;
                          _refresh();
                        },
                      ),
                    ),
                  );
                }),
                Semantics(
                  label: '$action rolling shutter toggle',
                  button: true,
                  toggled: _rollingShutterFix,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('m23_gyro_rs_toggle'),
                      icon: Icons.shutter_speed_rounded,
                      label: _rollingShutterFix ? 'RS On' : 'RS Off',
                      active: _rollingShutterFix,
                      onTap: () {
                        _rollingShutterFix = !_rollingShutterFix;
                        _refresh();
                      },
                    ),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 6),
            Semantics(
              label: 'Max zoom ${_maxZoom.toStringAsFixed(2)}x',
              slider: true,
              child: Slider(
                key: const ValueKey<String>('m23_gyro_zoom_slider'),
                value: _maxZoom,
                min: 1.0,
                max: 1.5,
                onChanged: (double v) {
                  _maxZoom = v;
                  _refresh();
                },
              ),
            ),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m23_gyro_status'),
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
