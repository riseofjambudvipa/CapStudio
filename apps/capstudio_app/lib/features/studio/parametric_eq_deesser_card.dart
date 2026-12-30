// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_ffi_m18_models.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

/// Studio voice EQ & split-band de-esser presets routed to `capstudio_audio_eq_deesser_json`.
enum ParametricEqPreset {
  broadcastVoice('broadcast', 'Broadcast', 85.0, 2.5, -24.0, 10.0),
  podcastWarm('podcast', 'Podcast Warm', 70.0, 1.5, -22.0, 8.0),
  shortsCrisp('shorts', 'Shorts Crisp', 100.0, 4.0, -26.0, 12.0),
  deSibilance('desib', 'De-Sibilance', 80.0, 0.5, -30.0, 15.0);

  const ParametricEqPreset(
    this.id,
    this.label,
    this.hpfHz,
    this.presenceDb,
    this.deEsserThreshDb,
    this.deEsserMaxRedDb,
  );

  final String id;
  final String label;
  final double hpfHz;
  final double presenceDb;
  final double deEsserThreshDb;
  final double deEsserMaxRedDb;
}

/// Snapshot returned by live Rust `capstudio_audio_eq_deesser_json` or Offline fallback.
class ParametricEqUiSnapshot {
  const ParametricEqUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.peakInDbfs,
    required this.peakOutDbfs,
    required this.maxDeEsserReductionDb,
    required this.matchedGainDb,
    required this.processedSampleCount,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final double peakInDbfs;
  final double peakOutDbfs;
  final double maxDeEsserReductionDb;
  final double matchedGainDb;
  final int processedSampleCount;
  final String statusLine;
}

List<double> _buildSyntheticVocalSibilancePcm(int count, int sampleRate) {
  return List<double>.generate(count, (int i) {
    final double t = i / sampleRate;
    final double body = 0.22 * math.sin(2.0 * math.pi * 240.0 * t);
    final double presence = 0.10 * math.sin(2.0 * math.pi * 3000.0 * t);
    final double sibilance = 0.26 * math.sin(2.0 * math.pi * 6200.0 * t);
    return (body + presence + sibilance).clamp(-0.95, 0.95);
  }, growable: false);
}

/// Invokes live Rust `capstudio_audio_eq_deesser_json` or fails closed to Offline.
ParametricEqUiSnapshot probeParametricEqDeEsserFfi({
  required CapStudioEngineService? engineService,
  required double hpfHz,
  required double presenceGainDb,
  required double deEsserThresholdDb,
  required double deEsserMaxReductionDb,
  required bool matchRoomTone,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return ParametricEqUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      peakInDbfs: -6.2,
      peakOutDbfs: -7.1,
      maxDeEsserReductionDb: 4.5,
      matchedGainDb: 0.0,
      processedSampleCount: 512,
      statusLine: 'Offline · HPF ${hpfHz.round()} Hz · Presence ${presenceGainDb.toStringAsFixed(1)} dB',
    );
  }
  try {
    final List<double> pcm = _buildSyntheticVocalSibilancePcm(512, 16000);
    final AudioEqDeEsserResult res = engineService.audioEqDeEsser(<String, Object?>{
      'samples': pcm,
      'eq': <String, Object?>{
        'sample_rate_hz': 16000,
        'bands': <Map<String, Object?>>[
          <String, Object?>{'enabled': true, 'kind': 'high_pass', 'freq_hz': hpfHz, 'q': 0.707, 'gain_db': 0.0},
          <String, Object?>{'enabled': true, 'kind': 'peaking', 'freq_hz': 240.0, 'q': 1.2, 'gain_db': -1.5},
          <String, Object?>{'enabled': true, 'kind': 'peaking', 'freq_hz': 3000.0, 'q': 1.0, 'gain_db': presenceGainDb},
          <String, Object?>{'enabled': true, 'kind': 'high_shelf', 'freq_hz': 5000.0, 'q': 0.707, 'gain_db': 1.0},
          <String, Object?>{'enabled': true, 'kind': 'low_pass', 'freq_hz': 7400.0, 'q': 0.707, 'gain_db': 0.0},
        ],
      },
      'deesser': <String, Object?>{
        'enabled': true,
        'center_hz': 6200.0,
        'bandwidth_q': 2.5,
        'threshold_db': deEsserThresholdDb,
        'max_reduction_db': deEsserMaxReductionDb,
        'attack_ms': 1.5,
        'release_ms': 60.0,
      },
      if (matchRoomTone) 'target_room_tone_dbfs': -52.0,
    });
    if (!res.ok) {
      return ParametricEqUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        peakInDbfs: -120.0,
        peakOutDbfs: -120.0,
        maxDeEsserReductionDb: 0,
        matchedGainDb: 0,
        processedSampleCount: 0,
        statusLine: 'Error: ${res.error ?? 'Audio EQ/De-Esser FFI failed'}',
      );
    }
    return ParametricEqUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      peakInDbfs: res.peakInDbfs,
      peakOutDbfs: res.peakOutDbfs,
      maxDeEsserReductionDb: res.maxDeEsserReductionDb,
      matchedGainDb: res.matchedGainDb,
      processedSampleCount: res.processedSampleCount,
      statusLine:
          '● Rust FFI · Out ${res.peakOutDbfs.toStringAsFixed(1)} dBFS · De-Ess -${res.maxDeEsserReductionDb.toStringAsFixed(1)} dB',
    );
  } catch (e) {
    return ParametricEqUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      peakInDbfs: -120.0,
      peakOutDbfs: -120.0,
      maxDeEsserReductionDb: 0,
      matchedGainDb: 0,
      processedSampleCount: 0,
      statusLine: 'Error: $e',
    );
  }
}

/// Responsive Liquid Glass 5-Band Parametric EQ, Dynamic De-Esser & Room-Tone card.
class ParametricEqDeesserCard extends StatefulWidget {
  const ParametricEqDeesserCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<ParametricEqDeesserCard> createState() => _ParametricEqDeesserCardState();
}

class _ParametricEqDeesserCardState extends State<ParametricEqDeesserCard> {
  ParametricEqPreset _preset = ParametricEqPreset.broadcastVoice;
  double _hpfHz = ParametricEqPreset.broadcastVoice.hpfHz;
  double _presenceDb = ParametricEqPreset.broadcastVoice.presenceDb;
  double _deEsserThreshDb = ParametricEqPreset.broadcastVoice.deEsserThreshDb;
  double _deEsserMaxRedDb = ParametricEqPreset.broadcastVoice.deEsserMaxRedDb;
  bool _matchRoomTone = false;
  late ParametricEqUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  ParametricEqUiSnapshot _compute() => probeParametricEqDeEsserFfi(
        engineService: widget.engineService,
        hpfHz: _hpfHz,
        presenceGainDb: _presenceDb,
        deEsserThresholdDb: _deEsserThreshDb,
        deEsserMaxReductionDb: _deEsserMaxRedDb,
        matchRoomTone: _matchRoomTone,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    return StudioGlassPanel(
      key: const ValueKey<String>('m18_eq_deesser_card'),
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
                '5-Band EQ & Dynamic De-Esser',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(color: StudioGlassTheme.of(context).textPrimary, fontSize: 11.5, fontWeight: FontWeight.w700),
              ),
              StudioBadgePill(
                label: _snap.usedNativeFfi ? 'RBJ Biquad' : 'Offline',
                accent: _snap.ok ? StudioTokens.accentMint : StudioTokens.accentAmber,
              ),
            ],
          ),
          const SizedBox(height: 8),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: ParametricEqPreset.values.map((ParametricEqPreset p) {
              return FittedBox(
                fit: BoxFit.scaleDown,
                child: StudioGlassActionChip(
                  key: ValueKey<String>('m18_eq_preset_${p.id}'),
                  icon: Icons.equalizer_rounded,
                  label: p.label,
                  active: _preset == p,
                  accent: StudioTokens.accentMint,
                  onTap: () {
                    _preset = p;
                    _hpfHz = p.hpfHz;
                    _presenceDb = p.presenceDb;
                    _deEsserThreshDb = p.deEsserThreshDb;
                    _deEsserMaxRedDb = p.deEsserMaxRedDb;
                    _refresh();
                  },
                ),
              );
            }).toList(growable: false),
          ),
          const SizedBox(height: 6),
          _slider('High-Pass Rumble', '${_hpfHz.round()} Hz', const ValueKey<String>('m18_eq_hpf_slider'),
              _hpfHz, 40.0, 160.0, (double v) { _hpfHz = v; _refresh(); }),
          _slider('3 kHz Presence', '${_presenceDb >= 0 ? '+' : ''}${_presenceDb.toStringAsFixed(1)} dB',
              const ValueKey<String>('m18_eq_presence_slider'), _presenceDb, -6.0, 6.0,
              (double v) { _presenceDb = v; _refresh(); }),
          _slider('De-Esser Threshold', '${_deEsserThreshDb.round()} dB',
              const ValueKey<String>('m18_deesser_thresh_slider'), _deEsserThreshDb, -40.0, -6.0,
              (double v) { _deEsserThreshDb = v; _refresh(); }),
          _slider('Max Sibilance Cut', '-${_deEsserMaxRedDb.toStringAsFixed(1)} dB',
              const ValueKey<String>('m18_deesser_maxred_slider'), _deEsserMaxRedDb, 0.0, 18.0,
              (double v) { _deEsserMaxRedDb = v; _refresh(); }),
          Row(
            children: <Widget>[
              Expanded(
                child: Text(
                  'Room-Tone Floor Match (-52 dBFS)',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: StudioGlassTheme.of(context).textSecondary, fontSize: 10.5, fontWeight: FontWeight.w600),
                ),
              ),
              Switch(
                key: const ValueKey<String>('m18_eq_room_tone_switch'),
                value: _matchRoomTone,
                activeThumbColor: StudioTokens.accentMint,
                onChanged: (bool v) {
                  _matchRoomTone = v;
                  _refresh();
                },
              ),
            ],
          ),
          Text(
            _snap.statusLine,
            key: const ValueKey<String>('m18_eq_deesser_status'),
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: _snap.ok ? adaptiveAccentInk(context, StudioTokens.accentMint) : StudioGlassTheme.of(context).textMuted,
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
                  style: TextStyle(color: StudioGlassTheme.of(context).textSecondary, fontSize: 10, fontWeight: FontWeight.w600),
                ),
              ),
              const SizedBox(width: 6),
              Text(val, style: TextStyle(color: adaptiveAccentInk(context, StudioTokens.accentMint), fontSize: 10, fontWeight: FontWeight.w700)),
            ],
          ),
          Slider(key: key, value: value, min: min, max: max, onChanged: onChanged),
        ],
      );
}
