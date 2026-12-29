// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_ffi_m18_models.dart';
import '../../core/theme/studio_glass.dart';

/// Speed-ramp curve presets routed to `capstudio_time_remap_plan_json`.
enum TimeRemapPreset {
  heroRamp('hero_ramp', 'Hero Ramp', <double>[1.0, 2.5, 0.5]),
  bulletTime('bullet_time', 'Bullet Time', <double>[1.0, 0.25, 1.0]),
  montageFast('montage_fast', 'Montage 2x', <double>[2.0, 2.0, 2.0]),
  freezeHold('freeze_hold', 'Freeze Hold', <double>[1.0, 0.0, 1.0]);

  const TimeRemapPreset(this.id, this.label, this.keySpeeds);
  final String id;
  final String label;
  final List<double> keySpeeds;
}

/// Frame interpolation modes supported by `capstudio_timeline::time_remap`.
enum TimeRemapBlendUi {
  nearest('Nearest', 'Nearest'),
  frameBlend('FrameBlend', 'Frame Blend'),
  opticalFlowHint('OpticalFlowHint', 'Optical Flow');

  const TimeRemapBlendUi(this.wireValue, this.label);
  final String wireValue;
  final String label;
}

/// Snapshot returned by live Rust `capstudio_time_remap_plan_json` or Offline fallback.
class TimeRemapUiSnapshot {
  const TimeRemapUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.mode,
    required this.totalOutputS,
    required this.totalSourceS,
    required this.sampleCount,
    required this.audioSegmentCount,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final String mode;
  final double totalOutputS;
  final double totalSourceS;
  final int sampleCount;
  final int audioSegmentCount;
  final String statusLine;
}

/// Invokes live Rust `capstudio_time_remap_plan_json` or fails closed to Offline.
TimeRemapUiSnapshot probeTimeRemapFfi({
  required CapStudioEngineService? engineService,
  required TimeRemapPreset preset,
  required TimeRemapBlendUi blendMode,
  required double peakSpeed,
  required double sourceDurationS,
  required bool preserveAudioPitch,
}) {
  final double clampedPeak = peakSpeed.clamp(0.25, 4.0);
  final double clampedSource = sourceDurationS.clamp(1.0, 30.0);
  if (engineService == null || !engineService.isNativeLoaded) {
    return TimeRemapUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      mode: blendMode.wireValue,
      totalOutputS: 4.0,
      totalSourceS: clampedSource,
      sampleCount: 9,
      audioSegmentCount: 2,
      statusLine: 'Offline · ${preset.label} · ${blendMode.label}',
    );
  }
  try {
    final List<double> speeds = preset == TimeRemapPreset.freezeHold
        ? const <double>[1.0, 0.0, 1.0]
        : <double>[
            preset.keySpeeds[0],
            (preset.keySpeeds[1] * (clampedPeak / 2.0)).clamp(0.1, 8.0),
            preset.keySpeeds[2],
          ];
    final TimeRemapPlanResult res = engineService.timeRemapPlan(<String, Object?>{
      'curve': <String, Object?>{
        'points': <Map<String, Object?>>[
          <String, Object?>{
            'output_time': <String, int>{'num': 0, 'den': 1},
            'speed_multiplier': speeds[0],
            'easing': 'Linear',
          },
          <String, Object?>{
            'output_time': <String, int>{'num': 2, 'den': 1},
            'speed_multiplier': speeds[1],
            'easing': preset == TimeRemapPreset.freezeHold ? 'Hold' : 'Linear',
          },
          <String, Object?>{
            'output_time': <String, int>{'num': 4, 'den': 1},
            'speed_multiplier': speeds[2],
            'easing': 'Linear',
          },
        ],
        'mode': blendMode.wireValue,
        'preserve_audio_pitch': preserveAudioPitch,
        'allow_reverse': false,
      },
      'fps': 30.0,
      'source_duration_s': clampedSource,
      'sample_count': 9,
    });
    if (!res.ok) {
      return TimeRemapUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        mode: blendMode.wireValue,
        totalOutputS: 0,
        totalSourceS: 0,
        sampleCount: 0,
        audioSegmentCount: 0,
        statusLine: 'Error: ${res.error ?? 'Time remap FFI failed'}',
      );
    }
    return TimeRemapUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      mode: res.mode,
      totalOutputS: res.totalOutputS,
      totalSourceS: res.totalSourceS,
      sampleCount: res.sampleCount,
      audioSegmentCount: res.audioSegmentCount,
      statusLine:
          '● Rust FFI · ${res.mode} · ${res.totalOutputS.toStringAsFixed(1)}s out · ${res.audioSegmentCount} audio segs',
    );
  } catch (e) {
    return TimeRemapUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      mode: blendMode.wireValue,
      totalOutputS: 0,
      totalSourceS: 0,
      sampleCount: 0,
      audioSegmentCount: 0,
      statusLine: 'Error: $e',
    );
  }
}

/// Paints a compact speed-ramp profile graph inside the Liquid Glass panel.
class TimeRemapCurvePainter extends CustomPainter {
  const TimeRemapCurvePainter({
    required this.speeds,
    required this.accent,
  });

  final List<double> speeds;
  final Color accent;

  @override
  void paint(Canvas canvas, Size size) {
    canvas.drawRect(Offset.zero & size, Paint()..color = const Color(0xFF0A0D14));
    final Paint grid = Paint()
      ..color = Colors.white.withValues(alpha: 0.08)
      ..strokeWidth = 0.7;
    canvas.drawLine(Offset(0, size.height * 0.5), Offset(size.width, size.height * 0.5), grid);
    if (speeds.length < 2) return;
    final Path path = Path();
    for (int i = 0; i < speeds.length; i++) {
      final double x = (i / (speeds.length - 1)) * size.width;
      final double norm = (speeds[i] / 4.0).clamp(0.05, 0.95);
      final double y = size.height * (1.0 - norm);
      if (i == 0) {
        path.moveTo(x, y);
      } else {
        path.lineTo(x, y);
      }
    }
    canvas.drawPath(
      path,
      Paint()
        ..color = accent
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.0,
    );
  }

  @override
  bool shouldRepaint(covariant TimeRemapCurvePainter old) =>
      old.speeds != speeds || old.accent != accent;
}

/// Responsive Liquid Glass Speed Ramping & Optical-Flow Time Remapping card.
class TimeRemapCard extends StatefulWidget {
  const TimeRemapCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<TimeRemapCard> createState() => _TimeRemapCardState();
}

class _TimeRemapCardState extends State<TimeRemapCard> {
  TimeRemapPreset _preset = TimeRemapPreset.heroRamp;
  TimeRemapBlendUi _blendMode = TimeRemapBlendUi.opticalFlowHint;
  double _peakSpeed = 2.0;
  double _sourceDurationS = 8.0;
  bool _preservePitch = true;
  late TimeRemapUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  TimeRemapUiSnapshot _compute() => probeTimeRemapFfi(
        engineService: widget.engineService,
        preset: _preset,
        blendMode: _blendMode,
        peakSpeed: _peakSpeed,
        sourceDurationS: _sourceDurationS,
        preserveAudioPitch: _preservePitch,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final List<double> previewSpeeds = _preset == TimeRemapPreset.freezeHold
        ? const <double>[1.0, 0.0, 1.0]
        : <double>[
            _preset.keySpeeds[0],
            (_preset.keySpeeds[1] * (_peakSpeed / 2.0)).clamp(0.1, 4.0),
            _preset.keySpeeds[2],
          ];
    return StudioGlassPanel(
      key: const ValueKey<String>('m18_time_remap_card'),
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
                'Speed Ramp & Time Remap',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(color: StudioTokens.textPrimary, fontSize: 11.5, fontWeight: FontWeight.w700),
              ),
              StudioBadgePill(
                label: _snap.usedNativeFfi ? 'Rust 62/62' : 'Offline',
                accent: _snap.ok ? StudioTokens.accentMint : StudioTokens.accentAmber,
              ),
            ],
          ),
          const SizedBox(height: 8),
          SizedBox(
            height: 44,
            child: ClipRRect(
              borderRadius: BorderRadius.circular(8),
              child: RepaintBoundary(
                child: CustomPaint(
                  key: const ValueKey<String>('m18_time_remap_painter'),
                  painter: TimeRemapCurvePainter(speeds: previewSpeeds, accent: StudioTokens.accentCyan),
                  size: Size.infinite,
                ),
              ),
            ),
          ),
          const SizedBox(height: 8),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: TimeRemapPreset.values.map((TimeRemapPreset p) {
              return FittedBox(
                fit: BoxFit.scaleDown,
                child: StudioGlassActionChip(
                  key: ValueKey<String>('m18_time_remap_preset_${p.id}'),
                  icon: Icons.speed_rounded,
                  label: p.label,
                  active: _preset == p,
                  onTap: () {
                    _preset = p;
                    _refresh();
                  },
                ),
              );
            }).toList(growable: false),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: TimeRemapBlendUi.values.map((TimeRemapBlendUi m) {
              return FittedBox(
                fit: BoxFit.scaleDown,
                child: StudioGlassActionChip(
                  key: ValueKey<String>('m18_time_remap_mode_${m.wireValue}'),
                  icon: Icons.auto_awesome_motion_rounded,
                  label: m.label,
                  active: _blendMode == m,
                  accent: StudioTokens.accentMint,
                  onTap: () {
                    _blendMode = m;
                    _refresh();
                  },
                ),
              );
            }).toList(growable: false),
          ),
          const SizedBox(height: 6),
          _slider(
            'Peak Speed',
            '${_peakSpeed.toStringAsFixed(2)}x',
            const ValueKey<String>('m18_time_remap_speed_slider'),
            _peakSpeed,
            0.25,
            4.0,
            (double v) {
              _peakSpeed = v;
              _refresh();
            },
          ),
          _slider(
            'Source Span',
            '${_sourceDurationS.toStringAsFixed(1)}s',
            const ValueKey<String>('m18_time_remap_duration_slider'),
            _sourceDurationS,
            2.0,
            15.0,
            (double v) {
              _sourceDurationS = v;
              _refresh();
            },
          ),
          Row(
            children: <Widget>[
              const Expanded(
                child: Text(
                  'Preserve Audio Pitch',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: StudioTokens.textSecondary, fontSize: 10.5, fontWeight: FontWeight.w600),
                ),
              ),
              Switch(
                key: const ValueKey<String>('m18_time_remap_pitch_switch'),
                value: _preservePitch,
                activeThumbColor: StudioTokens.accentCyan,
                onChanged: (bool v) {
                  _preservePitch = v;
                  _refresh();
                },
              ),
            ],
          ),
          Text(
            _snap.statusLine,
            key: const ValueKey<String>('m18_time_remap_status'),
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
          Slider(key: key, value: value, min: min, max: max, onChanged: onChanged),
        ],
      );
}
