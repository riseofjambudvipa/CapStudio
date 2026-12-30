// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';

/// Telemetry snapshot from live Rust scene-cut detector FFI or Offline fallback.
class SceneCutDetectorUiSnapshot {
  const SceneCutDetectorUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.hardCutCount,
    required this.flashIgnoredCount,
    required this.frameCount,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final int hardCutCount;
  final int flashIgnoredCount;
  final int frameCount;
  final String statusLine;
}

/// Invokes `detectSceneCuts` on live Rust FFI or falls back cleanly offline.
SceneCutDetectorUiSnapshot probeSceneCutDetectorFfi({
  required CapStudioEngineService? engineService,
  required double chiSquareThreshold,
  required bool flashSuppression,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    final int cuts = chiSquareThreshold <= 1.2 ? 1 : 0;
    return SceneCutDetectorUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      hardCutCount: cuts,
      flashIgnoredCount: flashSuppression ? 1 : 0,
      frameCount: 5,
      statusLine:
          'Offline Fallback · $cuts cuts · flash ${flashSuppression ? 'suppressed' : 'raw'}',
    );
  }
  try {
    final List<int> black = List<int>.filled(8 * 8 * 4, 0);
    final List<int> white = List<int>.filled(8 * 8 * 4, 255);
    final SceneCutDetectResult res =
        engineService.detectSceneCuts(<String, Object?>{
      'width': 8,
      'height': 8,
      'frames_rgba': <List<int>>[black, black, white, white, white],
      'config': <String, Object?>{
        'histogram_bins': 64,
        'chi_square_threshold': chiSquareThreshold.clamp(0.05, 2.0),
        'edge_change_threshold': 0.35,
        'min_shot_frames': 2,
        'flash_suppress_window': flashSuppression ? 2 : 0,
      },
    });
    if (!res.ok) {
      return SceneCutDetectorUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        hardCutCount: 0,
        flashIgnoredCount: 0,
        frameCount: 0,
        statusLine: 'Error: ${res.error ?? 'Scene cut FFI failed'}',
      );
    }
    return SceneCutDetectorUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      hardCutCount: res.hardCutCount,
      flashIgnoredCount: res.flashIgnoredCount,
      frameCount: res.frameCount,
      statusLine:
          '● Rust FFI · ${res.hardCutCount} cuts · ${res.flashIgnoredCount} flash ignored',
    );
  } catch (e) {
    return SceneCutDetectorUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      hardCutCount: 0,
      flashIgnoredCount: 0,
      frameCount: 0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Smart Scene-Cut Detector card wired to M20 Rust FFI.
class SceneCutDetectorCard extends StatefulWidget {
  const SceneCutDetectorCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<SceneCutDetectorCard> createState() => _SceneCutDetectorCardState();
}

class _SceneCutDetectorCardState extends State<SceneCutDetectorCard> {
  double _threshold = 0.45;
  bool _flashSuppression = true;
  late SceneCutDetectorUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  SceneCutDetectorUiSnapshot _compute() => probeSceneCutDetectorFfi(
        engineService: widget.engineService,
        chiSquareThreshold: _threshold,
        flashSuppression: _flashSuppression,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    return Semantics(
      label:
          'Scene Cut Detector controls, ${_snap.hardCutCount} detected cuts, flash suppression ${_flashSuppression ? "on" : "off"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m20_scene_cut_detector_card'),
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
                  'Scene-Cut Detector',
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
                      key: const ValueKey<String>('m20_scene_cut_count_badge'),
                      label: '${_snap.hardCutCount} Cuts',
                      accent: StudioTokens.accentCyan,
                    ),
                    StudioBadgePill(
                      key: const ValueKey<String>('m20_scene_cut_backend_badge'),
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
                  'Flash suppression ${_flashSuppression ? "enabled" : "disabled"}',
              toggled: _flashSuppression,
              button: true,
              child: FittedBox(
                alignment: AlignmentDirectional.centerStart,
                fit: BoxFit.scaleDown,
                child: StudioGlassActionChip(
                  key: const ValueKey<String>('m20_scene_cut_flash_toggle'),
                  icon: Icons.flash_off_rounded,
                  label: _flashSuppression ? 'Flash Filter On' : 'Flash Raw',
                  active: _flashSuppression,
                  onTap: () {
                    _flashSuppression = !_flashSuppression;
                    _refresh();
                  },
                ),
              ),
            ),
            const SizedBox(height: 6),
            Semantics(
              label: 'Hard-cut threshold ${_threshold.toStringAsFixed(2)}',
              slider: true,
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  Row(
                    children: <Widget>[
                      const Expanded(
                        child: Text(
                          'Hard-Cut Threshold',
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            color: StudioTokens.textSecondary,
                            fontSize: 10,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ),
                      const SizedBox(width: 6),
                      Text(
                        _threshold.toStringAsFixed(2),
                        style: TextStyle(
                          color: adaptiveAccentInk(context),
                          fontSize: 10,
                          fontWeight: FontWeight.w700,
                        ),
                      ),
                    ],
                  ),
                  Slider(
                    key: const ValueKey<String>('m20_scene_cut_threshold_slider'),
                    value: _threshold,
                    min: 0.1,
                    max: 1.8,
                    onChanged: (double v) {
                      _threshold = v;
                      _refresh();
                    },
                  ),
                ],
              ),
            ),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m20_scene_cut_status'),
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
