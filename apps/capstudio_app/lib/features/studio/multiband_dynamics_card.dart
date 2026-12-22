// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';

/// Telemetry snapshot from live Rust 3-band LR4 multiband dynamics FFI or Offline fallback.
class MultibandDynamicsUiSnapshot {
  const MultibandDynamicsUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.maxGainReductionDb,
    required this.peakOutDbfs,
    required this.frames,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final List<double> maxGainReductionDb;
  final double peakOutDbfs;
  final int frames;
  final String statusLine;
}

List<double> _synthProbeSamples() => List<double>.generate(
      256,
      (int i) =>
          (0.35 * math.sin(i * 0.08) +
              0.28 * math.sin(i * 0.42) +
              0.18 * math.sin(i * 1.15))
          .clamp(-1.0, 1.0),
      growable: false,
    );

/// Invokes `processMultibandDynamics` on live Rust FFI or falls back cleanly offline.
MultibandDynamicsUiSnapshot probeMultibandDynamicsFfi({
  required CapStudioEngineService? engineService,
  required double lowMidHz,
  required double midHighHz,
  required double thresholdDb,
  required double ratio,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return MultibandDynamicsUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      maxGainReductionDb: const <double>[-1.4, -2.1, -0.9],
      peakOutDbfs: -2.4,
      frames: 256,
      statusLine: 'Offline Fallback · LR4 ${lowMidHz.round()}/${midHighHz.round()} Hz',
    );
  }
  try {
    final MultibandDynamicsResult res = engineService.processMultibandDynamics(<String, Object?>{
      'samples': _synthProbeSamples(),
      'config': <String, Object?>{
        'sample_rate': 48000,
        'low_mid_hz': lowMidHz,
        'mid_high_hz': midHighHz,
        'bands': <Map<String, Object?>>[
          <String, Object?>{
            'threshold_db': thresholdDb,
            'ratio': ratio,
            'knee_db': 6.0,
            'attack_ms': 15.0,
            'release_ms': 150.0,
            'makeup_gain_db': 0.0,
          },
          <String, Object?>{
            'threshold_db': thresholdDb + 2.0,
            'ratio': (ratio - 0.5).clamp(1.0, 12.0),
            'knee_db': 6.0,
            'attack_ms': 8.0,
            'release_ms': 110.0,
            'makeup_gain_db': 0.0,
          },
          <String, Object?>{
            'threshold_db': thresholdDb + 4.0,
            'ratio': (ratio - 1.0).clamp(1.0, 12.0),
            'knee_db': 4.0,
            'attack_ms': 4.0,
            'release_ms': 80.0,
            'makeup_gain_db': 0.0,
          },
        ],
      },
    });
    if (!res.ok) {
      return MultibandDynamicsUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        maxGainReductionDb: const <double>[],
        peakOutDbfs: -120.0,
        frames: 0,
        statusLine: 'Error: ${res.error ?? 'Multiband dynamics FFI failed'}',
      );
    }
    return MultibandDynamicsUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      maxGainReductionDb: res.maxGainReductionDb,
      peakOutDbfs: res.peakOutDbfs,
      frames: res.frames,
      statusLine:
          '● Rust FFI · ${res.frames}f · peak ${res.peakOutDbfs.toStringAsFixed(1)} dBFS',
    );
  } catch (e) {
    return MultibandDynamicsUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      maxGainReductionDb: const <double>[],
      peakOutDbfs: -120.0,
      frames: 0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass 3-Band LR4 Multiband Dynamics card wired to M19 Rust FFI.
class MultibandDynamicsCard extends StatefulWidget {
  const MultibandDynamicsCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<MultibandDynamicsCard> createState() => _MultibandDynamicsCardState();
}

class _MultibandDynamicsCardState extends State<MultibandDynamicsCard> {
  double _lowMidHz = 200.0;
  double _midHighHz = 2500.0;
  double _thresholdDb = -20.0;
  double _ratio = 3.0;
  late MultibandDynamicsUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  MultibandDynamicsUiSnapshot _compute() => probeMultibandDynamicsFfi(
        engineService: widget.engineService,
        lowMidHz: _lowMidHz,
        midHighHz: _midHighHz,
        thresholdDb: _thresholdDb,
        ratio: _ratio,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    const List<String> bandNames = <String>['Low', 'Mid', 'High'];
    return Semantics(
      label: '3-Band LR4 Multiband Dynamics controls, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m19_multiband_dynamics_card'),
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
                  'Multiband Dynamics',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: StudioTokens.textPrimary, fontSize: 11.5, fontWeight: FontWeight.w700),
                ),
                StudioBadgePill(
                  key: const ValueKey<String>('m19_multiband_backend_badge'),
                  label: _snap.usedNativeFfi ? 'Live Rust FFI' : 'Offline Fallback',
                  accent: _snap.ok ? StudioTokens.accentMint : StudioTokens.accentAmber,
                ),
              ],
            ),
            const SizedBox(height: 6),
            _slider('Low/Mid X-Over', '${_lowMidHz.round()} Hz', 'm19_mb_low_mid_slider', _lowMidHz, 80.0, 600.0, (double v) {
              _lowMidHz = v;
              _refresh();
            }),
            _slider('Mid/High X-Over', '${_midHighHz.round()} Hz', 'm19_mb_mid_high_slider', _midHighHz, 1000.0, 8000.0, (double v) {
              _midHighHz = v;
              _refresh();
            }),
            _slider('Threshold', '${_thresholdDb.round()} dB', 'm19_mb_threshold_slider', _thresholdDb, -40.0, -4.0, (double v) {
              _thresholdDb = v;
              _refresh();
            }),
            _slider('Ratio', '${_ratio.toStringAsFixed(1)}:1', 'm19_mb_ratio_slider', _ratio, 1.0, 10.0, (double v) {
              _ratio = v;
              _refresh();
            }),
            const SizedBox(height: 4),
            Wrap(
              spacing: 6,
              runSpacing: 4,
              children: List<Widget>.generate(3, (int i) {
                final double gr = i < _snap.maxGainReductionDb.length ? _snap.maxGainReductionDb[i] : 0.0;
                return StudioBadgePill(
                  key: ValueKey<String>('m19_mb_gr_band_$i'),
                  label: '${bandNames[i]} GR ${gr.toStringAsFixed(1)} dB',
                  accent: StudioTokens.accentCyan,
                );
              }),
            ),
            const SizedBox(height: 6),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m19_multiband_status'),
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

  Widget _slider(
    String label,
    String val,
    String keyId,
    double value,
    double min,
    double max,
    ValueChanged<double> onChanged,
  ) =>
      Semantics(
        label: '$label $val',
        child: Column(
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
            Slider(key: ValueKey<String>(keyId), value: value, min: min, max: max, onChanged: onChanged),
          ],
        ),
      );
}
