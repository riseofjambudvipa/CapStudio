// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// Slow-motion optical flow interpolation modes.
enum OpticalFlowModeOption {
  blend('blend', 'Blend'),
  flowWarp('flow_warp', 'Flow Warp'),
  bidirectional('bidirectional', 'Bi-Dir');

  const OpticalFlowModeOption(this.id, this.label);
  final String id;
  final String label;
}

/// Snapshot from live Rust Optical Flow FFI or Offline fallback.
class OpticalFlowSlowMoUiSnapshot {
  const OpticalFlowSlowMoUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.wgslValidated,
    required this.flowMagnitudeMean,
    required this.occlusionPct,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final bool wgslValidated;
  final double flowMagnitudeMean;
  final double occlusionPct;
  final String statusLine;
}

/// Invokes `warpOpticalFlow` on live Rust FFI or falls back cleanly offline.
OpticalFlowSlowMoUiSnapshot probeOpticalFlowSlowMoFfi({
  required CapStudioEngineService? engineService,
  required OpticalFlowModeOption mode,
  required double factor,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return OpticalFlowSlowMoUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      wgslValidated: false,
      flowMagnitudeMean: 0.0,
      occlusionPct: 0.0,
      statusLine:
          'Offline Fallback · ${mode.label} · ${(factor * 100).round()}%',
    );
  }
  try {
    final OpticalFlowWarpResult res =
        engineService.warpOpticalFlow(<String, Object?>{
      'width': 16,
      'height': 16,
      'mode': mode.id,
      'interpolation_factor': factor.clamp(0.0, 1.0),
      'use_test_pattern': true,
    });
    if (!res.ok) {
      return OpticalFlowSlowMoUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        wgslValidated: false,
        flowMagnitudeMean: 0.0,
        occlusionPct: 0.0,
        statusLine: 'Error: ${res.error ?? 'Optical flow FFI failed'}',
      );
    }
    return OpticalFlowSlowMoUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      wgslValidated: res.wgslValidated,
      flowMagnitudeMean: res.flowMagnitudeMean,
      occlusionPct: res.occlusionPct,
      statusLine:
          '● Rust FFI · ${mode.label} · flow ${res.flowMagnitudeMean.toStringAsFixed(2)}',
    );
  } catch (e) {
    return OpticalFlowSlowMoUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      wgslValidated: false,
      flowMagnitudeMean: 0.0,
      occlusionPct: 0.0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Optical Flow Slow-Mo card wired to M21.6 Rust FFI.
class OpticalFlowSlowMoCard extends StatefulWidget {
  const OpticalFlowSlowMoCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<OpticalFlowSlowMoCard> createState() => _OpticalFlowSlowMoCardState();
}

class _OpticalFlowSlowMoCardState extends State<OpticalFlowSlowMoCard> {
  OpticalFlowModeOption _mode = OpticalFlowModeOption.bidirectional;
  double _factor = 0.5;
  late OpticalFlowSlowMoUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  OpticalFlowSlowMoUiSnapshot _compute() => probeOpticalFlowSlowMoFfi(
        engineService: widget.engineService,
        mode: _mode,
        factor: _factor,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m21_flow_title');
    final String action = l10n.t('m21_flow_action');
    return Semantics(
      label:
          '$title, ${_mode.label}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m21_optical_flow_card'),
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
                  key: const ValueKey<String>('m21_flow_backend_badge'),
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
              children: OpticalFlowModeOption.values
                  .map((OpticalFlowModeOption m) {
                return Semantics(
                  label: '$action ${m.label}',
                  button: true,
                  selected: _mode == m,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: ValueKey<String>('m21_flow_mode_${m.id}'),
                      icon: Icons.slow_motion_video_rounded,
                      label: m.label,
                      active: _mode == m,
                      onTap: () {
                        _mode = m;
                        _refresh();
                      },
                    ),
                  ),
                );
              }).toList(growable: false),
            ),
            const SizedBox(height: 6),
            Semantics(
              label: 'Interpolation factor ${(_factor * 100).round()}%',
              slider: true,
              child: Slider(
                key: const ValueKey<String>('m21_flow_factor_slider'),
                value: _factor,
                min: 0.0,
                max: 1.0,
                onChanged: (double v) {
                  _factor = v;
                  _refresh();
                },
              ),
            ),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m21_flow_status'),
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
}
