// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// Snapshot from live Rust Planar Homography RANSAC FFI or Offline fallback.
class PlanarHomographyUiSnapshot {
  const PlanarHomographyUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.inlierCount,
    required this.totalPoints,
    required this.meanReprojectionErrorPx,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final int inlierCount;
  final int totalPoints;
  final double meanReprojectionErrorPx;
  final String statusLine;
}

/// Invokes `solvePlanarHomography` on live Rust FFI or falls back offline.
PlanarHomographyUiSnapshot probePlanarHomographyFfi({
  required CapStudioEngineService? engineService,
  required bool refineInliers,
  required double thresholdPx,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    final String refine = refineInliers ? 'Refined' : 'Fast';
    return PlanarHomographyUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      inlierCount: 0,
      totalPoints: 0,
      meanReprojectionErrorPx: 0.0,
      statusLine:
          'Offline Fallback · $refine · tol ${thresholdPx.toStringAsFixed(1)} px',
    );
  }
  try {
    final PlanarHomographyFfiResult res =
        engineService.solvePlanarHomography(<String, Object?>{
      'max_iterations': 200,
      'inlier_threshold_px': thresholdPx.clamp(0.5, 10.0),
      'seed': 42,
      'refine_inliers': refineInliers,
    });
    if (!res.ok) {
      return PlanarHomographyUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        inlierCount: 0,
        totalPoints: 0,
        meanReprojectionErrorPx: 0.0,
        statusLine: 'Error: ${res.error ?? 'Homography FFI failed'}',
      );
    }
    return PlanarHomographyUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      inlierCount: res.inlierCount,
      totalPoints: res.totalPoints,
      meanReprojectionErrorPx: res.meanReprojectionErrorPx,
      statusLine:
          '● Rust FFI · ${res.inlierCount}/${res.totalPoints} inliers · ${res.meanReprojectionErrorPx.toStringAsFixed(2)} px',
    );
  } catch (e) {
    return PlanarHomographyUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      inlierCount: 0,
      totalPoints: 0,
      meanReprojectionErrorPx: 0.0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Planar Homography RANSAC card wired to M22.6 Rust FFI.
class PlanarHomographyCard extends StatefulWidget {
  const PlanarHomographyCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<PlanarHomographyCard> createState() => _PlanarHomographyCardState();
}

class _PlanarHomographyCardState extends State<PlanarHomographyCard> {
  bool _refineInliers = true;
  double _thresholdPx = 3.0;
  late PlanarHomographyUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  PlanarHomographyUiSnapshot _compute() => probePlanarHomographyFfi(
        engineService: widget.engineService,
        refineInliers: _refineInliers,
        thresholdPx: _thresholdPx,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m22_homography_title');
    final String action = l10n.t('m22_homography_action');
    return Semantics(
      label:
          '$title, ${_refineInliers ? "Refined" : "Fast"}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m22_planar_homography_card'),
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
                  key: const ValueKey<String>('m22_homography_backend_badge'),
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
                Semantics(
                  label: '$action refine inliers',
                  button: true,
                  toggled: _refineInliers,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('m22_homography_refine_toggle'),
                      icon: Icons.transform_rounded,
                      label: _refineInliers ? 'Refined' : 'Fast',
                      active: _refineInliers,
                      onTap: () {
                        _refineInliers = !_refineInliers;
                        _refresh();
                      },
                    ),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 6),
            Semantics(
              label: 'Inlier threshold ${_thresholdPx.toStringAsFixed(1)} px',
              slider: true,
              child: Slider(
                key: const ValueKey<String>('m22_homography_threshold_slider'),
                value: _thresholdPx,
                min: 0.5,
                max: 10.0,
                onChanged: (double v) {
                  _thresholdPx = v;
                  _refresh();
                },
              ),
            ),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m22_homography_status'),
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
