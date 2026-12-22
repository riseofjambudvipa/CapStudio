// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';

/// Exposure and focus assist overlay modes matching Rust `AssistOverlayMode`.
enum AssistOverlayModeUi {
  falseColor('false_color', 'False Color'),
  zebra('zebra', 'Zebra'),
  focusPeaking('focus_peaking', 'Focus Peaking');

  const AssistOverlayModeUi(this.wireValue, this.label);
  final String wireValue;
  final String label;
}

/// Telemetry snapshot from live Rust assist overlay FFI or Offline fallback.
class AssistOverlayUiSnapshot {
  const AssistOverlayUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.mode,
    required this.clippedHighPct,
    required this.crushedLowPct,
    required this.focusEdgePct,
    required this.meanIre,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final String mode;
  final double clippedHighPct;
  final double crushedLowPct;
  final double focusEdgePct;
  final double meanIre;
  final String statusLine;
}

/// Invokes `renderAssistOverlay` on live Rust FFI or falls back cleanly offline.
AssistOverlayUiSnapshot probeAssistOverlayFfi({
  required CapStudioEngineService? engineService,
  required AssistOverlayModeUi mode,
  required double threshold,
}) {
  final double clamped = threshold.clamp(0.05, 1.0);
  final double zebraHighIre = (clamped * 100.0).clamp(50.0, 105.0);
  final double sobelThreshold = (clamped * 0.6).clamp(0.05, 1.0);
  if (engineService == null || !engineService.isNativeLoaded) {
    return AssistOverlayUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      mode: mode.wireValue,
      clippedHighPct: 1.8,
      crushedLowPct: 2.4,
      focusEdgePct: 14.2,
      meanIre: 51.5,
      statusLine: 'Offline Fallback · ${mode.label}',
    );
  }
  try {
    final AssistOverlayResult res = engineService.renderAssistOverlay(<String, Object?>{
      'width': 16,
      'height': 16,
      'use_test_pattern': true,
      'mode': mode.wireValue,
      'zebra': <String, Object?>{
        'high_threshold_ire': zebraHighIre,
        'low_threshold_ire': 5.0,
        'stripe_period_px': 8,
        'frame_phase': 0,
      },
      'peaking': <String, Object?>{
        'sobel_threshold': sobelThreshold,
        'highlight_rgba': <int>[0, 255, 180, 255],
        'blend_alpha': 0.85,
      },
    });
    if (!res.ok) {
      return AssistOverlayUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        mode: mode.wireValue,
        clippedHighPct: 0.0,
        crushedLowPct: 0.0,
        focusEdgePct: 0.0,
        meanIre: 0.0,
        statusLine: 'Error: ${res.error ?? 'Assist overlay FFI failed'}',
      );
    }
    return AssistOverlayUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      mode: res.mode,
      clippedHighPct: res.clippedHighPct,
      crushedLowPct: res.crushedLowPct,
      focusEdgePct: res.focusEdgePct,
      meanIre: res.meanIre,
      statusLine:
          '● Rust FFI · ${res.mode} · ${res.meanIre.toStringAsFixed(1)} IRE',
    );
  } catch (e) {
    return AssistOverlayUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      mode: mode.wireValue,
      clippedHighPct: 0.0,
      crushedLowPct: 0.0,
      focusEdgePct: 0.0,
      meanIre: 0.0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Exposure & Focus Assist Overlay card wired to M19 Rust FFI.
class AssistOverlayCard extends StatefulWidget {
  const AssistOverlayCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<AssistOverlayCard> createState() => _AssistOverlayCardState();
}

class _AssistOverlayCardState extends State<AssistOverlayCard> {
  AssistOverlayModeUi _mode = AssistOverlayModeUi.zebra;
  double _threshold = 0.90;
  late AssistOverlayUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  AssistOverlayUiSnapshot _compute() => probeAssistOverlayFfi(
        engineService: widget.engineService,
        mode: _mode,
        threshold: _threshold,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final String threshLabel = _mode == AssistOverlayModeUi.focusPeaking
        ? '${(_threshold * 0.6).toStringAsFixed(2)} Sobel'
        : '${(_threshold * 100.0).clamp(50.0, 105.0).round()} IRE';
    return Semantics(
      label: 'Assist Overlay controls, ${_mode.label} mode, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m19_assist_overlay_card'),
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
                  'Assist Overlays',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: StudioTokens.textPrimary, fontSize: 11.5, fontWeight: FontWeight.w700),
                ),
                StudioBadgePill(
                  key: const ValueKey<String>('m19_assist_backend_badge'),
                  label: _snap.usedNativeFfi ? 'Live Rust FFI' : 'Offline Fallback',
                  accent: _snap.ok ? StudioTokens.accentMint : StudioTokens.accentAmber,
                ),
              ],
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: AssistOverlayModeUi.values.map((AssistOverlayModeUi m) {
                return FittedBox(
                  fit: BoxFit.scaleDown,
                  child: StudioGlassActionChip(
                    key: ValueKey<String>('m19_assist_mode_${m.wireValue}'),
                    icon: Icons.visibility_outlined,
                    label: m.label,
                    active: _mode == m,
                    accent: StudioTokens.accentCyan,
                    onTap: () {
                      _mode = m;
                      _refresh();
                    },
                  ),
                );
              }).toList(growable: false),
            ),
            const SizedBox(height: 6),
            Semantics(
              label: 'Assist threshold $threshLabel',
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  Row(
                    children: <Widget>[
                      const Expanded(
                        child: Text(
                          'Threshold',
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(color: StudioTokens.textSecondary, fontSize: 10, fontWeight: FontWeight.w600),
                        ),
                      ),
                      const SizedBox(width: 6),
                      Text(threshLabel, style: const TextStyle(color: StudioTokens.accentCyan, fontSize: 10, fontWeight: FontWeight.w700)),
                    ],
                  ),
                  Slider(
                    key: const ValueKey<String>('m19_assist_threshold_slider'),
                    value: _threshold,
                    min: 0.1,
                    max: 1.0,
                    onChanged: (double v) {
                      _threshold = v;
                      _refresh();
                    },
                  ),
                ],
              ),
            ),
            Wrap(
              spacing: 6,
              runSpacing: 4,
              children: <Widget>[
                _metric('Clip Hi', '${_snap.clippedHighPct.toStringAsFixed(1)}%'),
                _metric('Crush Lo', '${_snap.crushedLowPct.toStringAsFixed(1)}%'),
                _metric('Edge', '${_snap.focusEdgePct.toStringAsFixed(1)}%'),
                _metric('Mean', '${_snap.meanIre.toStringAsFixed(1)} IRE'),
              ],
            ),
            const SizedBox(height: 6),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m19_assist_status'),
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

  Widget _metric(String label, String value) => StudioBadgePill(
        label: '$label $value',
        accent: StudioTokens.accentCyan,
      );
}
