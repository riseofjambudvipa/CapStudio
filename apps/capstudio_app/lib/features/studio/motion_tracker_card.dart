// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_ffi_m18_models.dart';
import '../../core/theme/studio_glass.dart';

/// 2D motion tracker modes routed to `capstudio_motion_track_2d_json`.
enum MotionTrackModeUi {
  singlePoint('single_point', '1-Point Track', Icons.gps_fixed_rounded),
  twoPointSimilarity('two_point_similarity', '2-Point Planar', Icons.control_camera_rounded);

  const MotionTrackModeUi(this.wireValue, this.label, this.icon);
  final String wireValue;
  final String label;
  final IconData icon;
}

/// Snapshot returned by live Rust `capstudio_motion_track_2d_json` or Offline fallback.
class MotionTrackerUiSnapshot {
  const MotionTrackerUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.mode,
    required this.frameCount,
    required this.occludedCount,
    required this.meanConfidence,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final String mode;
  final int frameCount;
  final int occludedCount;
  final double meanConfidence;
  final String statusLine;
}

List<List<int>> _buildSyntheticTranslatingFrames(int width, int height) {
  final List<List<int>> frames = <List<int>>[];
  for (int f = 0; f < 4; f++) {
    final List<int> buf = List<int>.filled(width * height, 28);
    for (int y = 0; y < height; y++) {
      for (int x = 0; x < width; x++) {
        final int sx = (x - f).clamp(0, width - 1);
        final int sy = (y - (f ~/ 2)).clamp(0, height - 1);
        final bool patchA = (sx - 8).abs() <= 2 && (sy - 8).abs() <= 2;
        final bool patchB = (sx - 16).abs() <= 2 && (sy - 14).abs() <= 2;
        if (patchA) {
          buf[y * width + x] = 180 + ((sx * 19 + sy * 31) % 65);
        } else if (patchB) {
          buf[y * width + x] = 150 + ((sx * 23 + sy * 17) % 85);
        } else {
          buf[y * width + x] = 24 + ((x * 7 + y * 11) % 24);
        }
      }
    }
    frames.add(buf);
  }
  return frames;
}

/// Invokes live Rust `capstudio_motion_track_2d_json` or fails closed to Offline.
MotionTrackerUiSnapshot probeMotionTrack2dFfi({
  required CapStudioEngineService? engineService,
  required MotionTrackModeUi mode,
  required int patchRadiusPx,
  required int searchRadiusPx,
  required double minConfidence,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return MotionTrackerUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      mode: mode.wireValue,
      frameCount: 4,
      occludedCount: 0,
      meanConfidence: 0.94,
      statusLine: 'Offline · ${mode.label} · Patch ${patchRadiusPx}px',
    );
  }
  try {
    final List<List<int>> frames = _buildSyntheticTranslatingFrames(24, 24);
    final MotionTrack2dResult res = engineService.motionTrack2d(<String, Object?>{
      'width': 24,
      'height': 24,
      'frames_luma': frames,
      'anchor_a': <String, double>{'x': 8.0, 'y': 8.0},
      if (mode == MotionTrackModeUi.twoPointSimilarity)
        'anchor_b': <String, double>{'x': 16.0, 'y': 14.0},
      'config': <String, Object?>{
        'patch_radius_px': patchRadiusPx,
        'search_radius_px': searchRadiusPx,
        'min_confidence': minConfidence,
        'smoothing_alpha': 0.85,
      },
    });
    if (!res.ok) {
      return MotionTrackerUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        mode: mode.wireValue,
        frameCount: 0,
        occludedCount: 0,
        meanConfidence: 0,
        statusLine: 'Error: ${res.error ?? 'Motion tracker FFI failed'}',
      );
    }
    return MotionTrackerUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      mode: res.mode,
      frameCount: res.frameCount,
      occludedCount: res.occludedCount,
      meanConfidence: res.meanConfidence,
      statusLine:
          '● Rust FFI · ${res.mode} · ${res.frameCount}f · Conf ${(res.meanConfidence * 100).round()}% · Occl ${res.occludedCount}',
    );
  } catch (e) {
    return MotionTrackerUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      mode: mode.wireValue,
      frameCount: 0,
      occludedCount: 0,
      meanConfidence: 0,
      statusLine: 'Error: $e',
    );
  }
}

/// Responsive Liquid Glass 2D Point / Planar Similarity Motion Tracker card.
class MotionTrackerCard extends StatefulWidget {
  const MotionTrackerCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<MotionTrackerCard> createState() => _MotionTrackerCardState();
}

class _MotionTrackerCardState extends State<MotionTrackerCard> {
  MotionTrackModeUi _mode = MotionTrackModeUi.singlePoint;
  int _patchRadius = 2;
  int _searchRadius = 5;
  double _minConfidence = 0.50;
  late MotionTrackerUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  MotionTrackerUiSnapshot _compute() => probeMotionTrack2dFfi(
        engineService: widget.engineService,
        mode: _mode,
        patchRadiusPx: _patchRadius,
        searchRadiusPx: _searchRadius,
        minConfidence: _minConfidence,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    return StudioGlassPanel(
      key: const ValueKey<String>('m18_motion_tracker_card'),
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
                '2D ZNCC Motion Tracker',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(color: StudioTokens.textPrimary, fontSize: 11.5, fontWeight: FontWeight.w700),
              ),
              StudioBadgePill(
                label: _snap.usedNativeFfi ? 'Sub-Pixel NCC' : 'Offline',
                accent: _snap.ok ? StudioTokens.accentMint : StudioTokens.accentAmber,
              ),
            ],
          ),
          const SizedBox(height: 8),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: MotionTrackModeUi.values.map((MotionTrackModeUi m) {
              return FittedBox(
                fit: BoxFit.scaleDown,
                child: StudioGlassActionChip(
                  key: ValueKey<String>('m18_tracker_mode_${m.wireValue}'),
                  icon: m.icon,
                  label: m.label,
                  active: _mode == m,
                  onTap: () {
                    _mode = m;
                    _refresh();
                  },
                ),
              );
            }).toList(growable: false),
          ),
          const SizedBox(height: 6),
          _slider(
            'Patch Radius',
            '$_patchRadius px',
            const ValueKey<String>('m18_tracker_patch_slider'),
            _patchRadius.toDouble(),
            2.0,
            4.0,
            2,
            (double v) {
              _patchRadius = v.round();
              _refresh();
            },
          ),
          _slider(
            'Search Radius',
            '$_searchRadius px',
            const ValueKey<String>('m18_tracker_search_slider'),
            _searchRadius.toDouble(),
            3.0,
            8.0,
            5,
            (double v) {
              _searchRadius = v.round();
              _refresh();
            },
          ),
          _slider(
            'Occlusion Gate',
            '${(_minConfidence * 100).round()}%',
            const ValueKey<String>('m18_tracker_conf_slider'),
            _minConfidence,
            0.20,
            0.90,
            null,
            (double v) {
              _minConfidence = v;
              _refresh();
            },
          ),
          Text(
            _snap.statusLine,
            key: const ValueKey<String>('m18_motion_tracker_status'),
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
    );
  }

  Widget _slider(
    String label,
    String val,
    Key key,
    double value,
    double min,
    double max,
    int? divisions,
    ValueChanged<double> onChanged,
  ) =>
      Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Row(
            children: <Widget>[
              Expanded(
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 10, fontWeight: FontWeight.w600),
                ),
              ),
              const SizedBox(width: 6),
              Text(val, style: const TextStyle(color: StudioTokens.accentCyan, fontSize: 10, fontWeight: FontWeight.w700)),
            ],
          ),
          Slider(key: key, value: value, min: min, max: max, divisions: divisions, onChanged: onChanged),
        ],
      );
}
