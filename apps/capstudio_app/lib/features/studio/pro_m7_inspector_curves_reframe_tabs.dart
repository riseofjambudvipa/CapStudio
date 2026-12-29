// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import 'm24_pro_cards.dart';
import '../editor/widgets/m26_pro_cards.dart';
import 'm25_pro_cards.dart';
import 'm27_pro_cards.dart';
import 'm24_visual_cards.dart';
import 'gyro_stabilize_card.dart';
import 'motion_tracker_card.dart';
import 'multicam_director_card.dart';
import 'multicam_sync_card.dart';
import 'pro_m7_ffi_adapter.dart';
import 'pro_m7_inspector_helpers.dart';
import 'pro_m7_painters.dart';
import 'scene_cut_detector_card.dart';
import 'time_remap_card.dart';
import 'vfx_stabilizer_card.dart';

/// Shared curve presets displayed in the Curves inspector tab.
const List<ProM7CurvePreset> kProM7Curves = <ProM7CurvePreset>[
  ProM7CurvePreset('ease_out', 'Ease Out', false, y1: 1.0, y2: 1.0),
  ProM7CurvePreset('ease_io', 'Ease In-Out', false, y1: 0.0, y2: 1.0),
  ProM7CurvePreset('spring_snap', 'Snappy Spring', true, k: 260, c: 22),
  ProM7CurvePreset('spring_bounce', 'Bouncy Spring', true, k: 180, c: 10),
];

/// Builds the Curves tab content including the M18 `TimeRemapCard`.
Widget buildProM7CurvesTab(
  BuildContext context, {
  required bool micro,
  required int curveIdx,
  required double curveTension,
  required ProM7CurveTelemetry curveTelemetry,
  required CapStudioEngineService? engineService,
  required ValueChanged<int> onCurveSelected,
  required ValueChanged<double> onTensionChanged,
}) {
  final ProM7CurvePreset p = kProM7Curves[curveIdx];
  return Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: <Widget>[
      buildProM7Header(
        'Keyframe Curve Editor',
        p.isSpring ? 'Analytical Spring' : 'Cubic Bézier',
      ),
      const SizedBox(height: 8),
      StudioGlassPanel(
        radius: 14,
        padding: const EdgeInsets.all(10),
        blurSigma: 0,
        child: SizedBox(
          height: micro ? 76 : 124,
          child: RepaintBoundary(
            child: CustomPaint(
              key: const ValueKey<String>('m7_curve_graph_paint'),
              painter: KeyframeCurvePainter(preset: p, tension: curveTension),
              size: Size.infinite,
            ),
          ),
        ),
      ),
      const SizedBox(height: 10),
      Wrap(
        spacing: 6,
        runSpacing: 6,
        children: List<Widget>.generate(kProM7Curves.length, (int idx) {
          final ProM7CurvePreset c = kProM7Curves[idx];
          return buildProM7FitChip(
            key: ValueKey<String>('m7_curve_preset_${c.id}'),
            icon: c.isSpring ? Icons.waves_rounded : Icons.timeline_rounded,
            label: c.label,
            active: curveIdx == idx,
            onTap: () => onCurveSelected(idx),
          );
        }),
      ),
      const SizedBox(height: 10),
      buildProM7Slider(
        context,
        label: p.isSpring ? 'Spring Stiffness' : 'Curve Tension',
        valueText: '${(curveTension * 100).round()}%',
        key: const ValueKey<String>('m7_curve_tension_slider'),
        value: curveTension,
        min: 0.1,
        max: 1.0,
        onChanged: onTensionChanged,
      ),
      buildProM7FfiLine(
        const ValueKey<String>('m7_curves_ffi_status'),
        curveTelemetry.statusLabel,
        curveTelemetry.usedNativeFfi,
      ),
      const SizedBox(height: 10),
      TimeRemapCard(engineService: engineService),
    ],
  );
}

/// Builds the Reframe tab content including Multicam, Motion Tracker, and Stabilizer cards.
Widget buildProM7ReframeTab(
  BuildContext context, {
  required bool micro,
  required bool reframeOn,
  required bool shotSnap,
  required double smoothness,
  required ProM7ReframeTelemetry reframeTelemetry,
  required CapStudioEngineService? engineService,
  required ValueChanged<bool> onReframeChanged,
  required ValueChanged<bool> onShotSnapChanged,
  required ValueChanged<double> onSmoothnessChanged,
}) {
  final double cx = reframeTelemetry.normalizedCenterX;
  return Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: <Widget>[
      buildProM7Header('9:16 Smart Auto-Reframe', '1-Euro Tracker'),
      const SizedBox(height: 8),
      buildProM7Toggle(
        label: '9:16 Auto-Reframe',
        value: reframeOn,
        key: const ValueKey<String>('m7_reframe_enable_switch'),
        onChanged: onReframeChanged,
      ),
      buildProM7Toggle(
        label: 'Shot-Boundary Snap',
        value: shotSnap,
        key: const ValueKey<String>('m7_reframe_snap_switch'),
        onChanged: onShotSnapChanged,
      ),
      const SizedBox(height: 6),
      buildProM7Slider(
        context,
        label: '1-Euro Smoothness',
        valueText: '${(smoothness * 100).round()}%',
        key: const ValueKey<String>('m7_reframe_smoothness_slider'),
        value: smoothness,
        min: 0.1,
        max: 1.0,
        onChanged: onSmoothnessChanged,
      ),
      const SizedBox(height: 8),
      StudioGlassPanel(
        radius: 14,
        padding: const EdgeInsets.all(10),
        blurSigma: 0,
        child: SizedBox(
          height: micro ? 68 : 104,
          child: RepaintBoundary(
            child: CustomPaint(
              key: const ValueKey<String>('m7_reframe_crop_indicator'),
              painter: ReframeCropPainter(
                enabled: reframeOn,
                cropCenterX: cx,
                snapActive: shotSnap,
              ),
              size: Size.infinite,
            ),
          ),
        ),
      ),
      const SizedBox(height: 6),
      buildProM7FfiLine(
        const ValueKey<String>('m7_reframe_ffi_status'),
        reframeTelemetry.statusLabel,
        reframeTelemetry.usedNativeFfi,
      ),
      const SizedBox(height: 10),
      MulticamDirectorCard(engineService: engineService),
      const SizedBox(height: 10),
      MotionTrackerCard(engineService: engineService),
      const SizedBox(height: 10),
      VfxStabilizerCard(engineService: engineService),
      const SizedBox(height: 10),
      SceneCutDetectorCard(engineService: engineService),
      const SizedBox(height: 10),
      MulticamSyncCard(engineService: engineService),
      const SizedBox(height: 10),
      GyroStabilizeCard(engineService: engineService),
      const SizedBox(height: 10),
      LensDistortionCard(engineService: engineService),
      const SizedBox(height: 10),
      ReconformDiffCard(engineService: engineService),
      const SizedBox(height: 10),
      TakeCompingCard(engineService: engineService),
      const SizedBox(height: 10),
      M26ImfValidateCard(engineService: engineService),
      const SizedBox(height: 10),
      MarkerChapterSyncCard(engineService: engineService),
    ],
  );
}
