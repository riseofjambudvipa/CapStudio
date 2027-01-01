// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_ffi_m18_models.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

/// Camera stabilization presets routed to `capstudio_vfx_stabilize_track_json`.
enum VfxStabilizerPreset {
  handheldVlog('handheld_vlog', 'Handheld Vlog', 18.0, 0.12),
  actionWalk('action_walk', 'Action Walk', 32.0, 0.18),
  cinemaPan('cinema_pan', 'Cinema Pan', 24.0, 0.10),
  lockedTripod('locked_tripod', 'Locked Tripod', 60.0, 0.20);

  const VfxStabilizerPreset(
    this.id,
    this.label,
    this.defaultLambda,
    this.defaultMaxCrop,
  );
  final String id;
  final String label;
  final double defaultLambda;
  final double defaultMaxCrop;
}

/// Telemetry snapshot from live Rust `capstudio_vfx_stabilize_track_json` or Offline fallback.
class VfxStabilizerUiSnapshot {
  const VfxStabilizerUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.correctionCount,
    required this.recommendedZoomScale,
    required this.peakCropRatio,
    required this.statusLine,
    this.error,
  });

  final bool usedNativeFfi;
  final bool ok;
  final int correctionCount;
  final double recommendedZoomScale;
  final double peakCropRatio;
  final String statusLine;
  final String? error;
}

List<Map<String, Object?>> _buildSyntheticMotionSamples(
  VfxStabilizerPreset preset,
) {
  final double jitterAmp = switch (preset) {
    VfxStabilizerPreset.handheldVlog => 5.5,
    VfxStabilizerPreset.actionWalk => 11.0,
    VfxStabilizerPreset.cinemaPan => 3.0,
    VfxStabilizerPreset.lockedTripod => 6.0,
  };
  final double panDrift = preset == VfxStabilizerPreset.cinemaPan ? 4.0 : 0.8;
  return List<Map<String, Object?>>.generate(12, (int i) {
    final double sign = i.isEven ? 1.0 : -1.0;
    final double dx = i == 0 ? 0.0 : panDrift + sign * jitterAmp;
    final double dy = i == 0 ? 0.0 : -sign * (jitterAmp * 0.55);
    final double dTheta = i == 0 ? 0.0 : sign * 0.004 * math.sin(i.toDouble());
    return <String, Object?>{
      'frame_index': i,
      'dx_px': dx,
      'dy_px': dy,
      'd_theta_rad': dTheta,
    };
  });
}

/// Invokes live Rust `capstudio_vfx_stabilize_track_json` or fails closed to Offline.
VfxStabilizerUiSnapshot probeVfxStabilizeFfi({
  required CapStudioEngineService? engineService,
  required VfxStabilizerPreset preset,
  required double lambdaVelocity,
  required double maxCropRatio,
  int irlsIterations = 12,
  int frameWidth = 1920,
  int frameHeight = 1080,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    final double estZoom = 1.0 + (maxCropRatio * 0.45);
    return VfxStabilizerUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      correctionCount: 12,
      recommendedZoomScale: estZoom,
      peakCropRatio: maxCropRatio * 0.45,
      statusLine:
          'Offline · ${preset.label} · Zoom ${estZoom.toStringAsFixed(2)}x',
    );
  }
  try {
    final VfxStabilizeResult res = engineService.vfxStabilizeTrack(
      <String, Object?>{
        'config': <String, Object?>{
          'frame_width': frameWidth,
          'frame_height': frameHeight,
          'lambda_velocity': lambdaVelocity,
          'irls_iterations': irlsIterations,
          'max_crop_ratio': maxCropRatio,
        },
        'samples': _buildSyntheticMotionSamples(preset),
      },
    );
    if (!res.ok) {
      return VfxStabilizerUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        correctionCount: 0,
        recommendedZoomScale: 1.0,
        peakCropRatio: 0.0,
        statusLine: 'Error: ${res.error ?? 'L1 stabilizer FFI failed'}',
        error: res.error,
      );
    }
    return VfxStabilizerUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      correctionCount: res.correctionCount,
      recommendedZoomScale: res.recommendedZoomScale,
      peakCropRatio: res.peakCropRatio,
      statusLine:
          '● Rust FFI · ${res.correctionCount}f · Zoom ${res.recommendedZoomScale.toStringAsFixed(3)}x · Crop ${(res.peakCropRatio * 100).toStringAsFixed(1)}%',
    );
  } catch (err) {
    return VfxStabilizerUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      correctionCount: 0,
      recommendedZoomScale: 1.0,
      peakCropRatio: 0.0,
      statusLine: 'Error: $err',
      error: err.toString(),
    );
  }
}

/// Responsive Liquid Glass L1 Video Stabilization card wired to `capstudio_vfx_stabilize_track_json`.
class VfxStabilizerCard extends StatefulWidget {
  const VfxStabilizerCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<VfxStabilizerCard> createState() => _VfxStabilizerCardState();
}

class _VfxStabilizerCardState extends State<VfxStabilizerCard> {
  VfxStabilizerPreset _preset = VfxStabilizerPreset.handheldVlog;
  double _lambda = VfxStabilizerPreset.handheldVlog.defaultLambda;
  double _maxCrop = VfxStabilizerPreset.handheldVlog.defaultMaxCrop;
  late VfxStabilizerUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  VfxStabilizerUiSnapshot _compute() => probeVfxStabilizeFfi(
        engineService: widget.engineService,
        preset: _preset,
        lambdaVelocity: _lambda,
        maxCropRatio: _maxCrop,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color cyanInk = adaptiveAccentInk(context);
    final Color mintInk = adaptiveAccentInk(context, StudioTokens.accentMint);
    return LayoutBuilder(
      builder: (BuildContext _, BoxConstraints constraints) {
        final bool micro = constraints.maxWidth < 210;
        return StudioGlassPanel(
          key: const ValueKey<String>('m18_vfx_stabilizer_card'),
          radius: 14,
          padding: EdgeInsets.all(micro ? 6 : 10),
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
                    'L1 Video Stabilizer',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      color: glass.textPrimary,
                      fontSize: 12,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                  StudioBadgePill(
                    label: '${_snap.recommendedZoomScale.toStringAsFixed(2)}x Zoom',
                    accent: _snap.usedNativeFfi && _snap.ok ? mintInk : cyanInk,
                  ),
                ],
              ),
              const SizedBox(height: 8),
              Wrap(
                spacing: 6,
                runSpacing: 6,
                children: VfxStabilizerPreset.values
                    .map(
                      (VfxStabilizerPreset p) => FittedBox(
                        fit: BoxFit.scaleDown,
                        alignment: AlignmentDirectional.centerStart,
                        child: StudioGlassActionChip(
                          key: ValueKey<String>('m18_vfx_stab_preset_${p.id}'),
                          icon: Icons.video_stable_rounded,
                          label: p.label,
                          active: _preset == p,
                          accent: cyanInk,
                          onTap: () {
                            _preset = p;
                            _lambda = p.defaultLambda;
                            _maxCrop = p.defaultMaxCrop;
                            _refresh();
                          },
                        ),
                      ),
                    )
                    .toList(growable: false),
              ),
              const SizedBox(height: 8),
              _sliderRow(
                label: 'L1 Smoothness (λ)',
                valueText: _lambda.toStringAsFixed(0),
                key: const ValueKey<String>('m18_vfx_stab_lambda_slider'),
                value: _lambda,
                min: 4.0,
                max: 80.0,
                onChanged: (double v) {
                  _lambda = v;
                  _refresh();
                },
              ),
              _sliderRow(
                label: 'Max Border Crop',
                valueText: '${(_maxCrop * 100).round()}%',
                key: const ValueKey<String>('m18_vfx_stab_crop_slider'),
                value: _maxCrop,
                min: 0.05,
                max: 0.35,
                onChanged: (double v) {
                  _maxCrop = v;
                  _refresh();
                },
              ),
              const SizedBox(height: 4),
              Text(
                _snap.statusLine,
                key: const ValueKey<String>('m18_vfx_stab_status'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: _snap.usedNativeFfi && _snap.ok ? mintInk : glass.textMuted,
                  fontSize: 10,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ],
          ),
        );
      },
    );
  }

  Widget _sliderRow({
    required String label,
    required String valueText,
    required Key key,
    required double value,
    required double min,
    required double max,
    required ValueChanged<double> onChanged,
  }) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color cyanInk = adaptiveAccentInk(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Row(
          children: <Widget>[
            Expanded(
              child: Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: glass.textSecondary,
                  fontSize: 10.5,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ),
            const SizedBox(width: 6),
            Text(
              valueText,
              style: TextStyle(
                color: cyanInk,
                fontSize: 10.5,
                fontWeight: FontWeight.w700,
              ),
            ),
          ],
        ),
        Semantics(
          label: label,
          child: SliderTheme(
            data: SliderTheme.of(context).copyWith(
              trackHeight: 3,
              thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 6),
              overlayShape: const RoundSliderOverlayShape(overlayRadius: 12),
              activeTrackColor: cyanInk,
              inactiveTrackColor: glass.borderGlass,
              thumbColor: glass.textPrimary,
            ),
            child: Slider(
              key: key,
              value: value,
              min: min,
              max: max,
              semanticFormatterCallback: (_) => valueText,
              onChanged: onChanged,
            ),
          ),
        ),
      ],
    );
  }
}
