// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

/// Single snapped montage cut decision from `capstudio_detect_beats_json`.
class BeatSnappedCutEntry {
  const BeatSnappedCutEntry({
    required this.originalMs,
    required this.snappedMs,
    required this.deltaMs,
    required this.snappedToBeat,
    required this.isDownbeat,
  });

  final int originalMs;
  final int snappedMs;
  final int deltaMs;
  final bool snappedToBeat;
  final bool isDownbeat;
}

/// Structured beat-grid and montage cut-snap snapshot.
class BeatSyncSnapshot {
  const BeatSyncSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.estimatedBpm,
    required this.confidence,
    required this.beatCount,
    required this.downbeatCount,
    required this.snappedCuts,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final double estimatedBpm;
  final double confidence;
  final int beatCount;
  final int downbeatCount;
  final List<BeatSnappedCutEntry> snappedCuts;
  final String statusLine;
}

/// Calls live Rust `capstudio_detect_beats_json` or fails closed to Offline.
BeatSyncSnapshot detectBeatsFfi({
  required CapStudioEngineService? engineService,
  required double syntheticBpm,
  required double sensitivity,
  required bool preferDownbeats,
  int durationMs = 4000,
  List<int> candidateCutsMs = const <int>[480, 1960, 3020],
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return BeatSyncSnapshot(
      usedNativeFfi: false,
      ok: false,
      estimatedBpm: syntheticBpm,
      confidence: 0.0,
      beatCount: 0,
      downbeatCount: 0,
      snappedCuts: const <BeatSnappedCutEntry>[],
      statusLine: 'Offline · ${syntheticBpm.round()} BPM montage preview',
    );
  }
  try {
    final Map<String, Object?> raw = engineService.detectBeats(<String, Object?>{
      'sample_rate': 48000,
      'min_bpm': 70.0,
      'max_bpm': 180.0,
      'sensitivity': sensitivity,
      'beats_per_bar': 4,
      'synthetic_bpm': syntheticBpm,
      'duration_ms': durationMs,
      'candidate_cuts_ms': candidateCutsMs,
      'prefer_downbeats': preferDownbeats,
    });
    final bool ok = raw['ok'] == true;
    final Map<String, Object?>? data = raw['data'] is Map<Object?, Object?>
        ? (raw['data']! as Map<Object?, Object?>).cast<String, Object?>()
        : null;
    if (!ok || data == null) {
      final String err = raw['error']?.toString() ?? 'Beat detection FFI failed';
      return BeatSyncSnapshot(
        usedNativeFfi: true,
        ok: false,
        estimatedBpm: 0,
        confidence: 0,
        beatCount: 0,
        downbeatCount: 0,
        snappedCuts: const <BeatSnappedCutEntry>[],
        statusLine: 'Error: $err',
      );
    }
    final Map<String, Object?> grid =
        (data['beat_grid'] as Map<Object?, Object?>?)?.cast<String, Object?>() ??
            const <String, Object?>{};
    final double bpm = ((grid['estimated_bpm'] as num?) ?? 0).toDouble();
    final double conf = ((grid['confidence'] as num?) ?? 0).toDouble();
    final List<Object?> beats =
        (grid['beats'] as List<Object?>?) ?? const <Object?>[];
    int downbeats = 0;
    for (final Object? b in beats) {
      if (b is Map<Object?, Object?> && b['is_downbeat'] == true) {
        downbeats++;
      }
    }
    final List<Object?> rawCuts =
        (data['snapped_cuts'] as List<Object?>?) ?? const <Object?>[];
    final List<BeatSnappedCutEntry> cuts = <BeatSnappedCutEntry>[];
    for (final Object? item in rawCuts) {
      if (item is Map<Object?, Object?>) {
        cuts.add(
          BeatSnappedCutEntry(
            originalMs: ((item['original_ms'] as num?) ?? 0).round(),
            snappedMs: ((item['snapped_ms'] as num?) ?? 0).round(),
            deltaMs: ((item['delta_ms'] as num?) ?? 0).round(),
            snappedToBeat: item['snapped_to_beat'] == true,
            isDownbeat: item['is_downbeat'] == true,
          ),
        );
      }
    }
    return BeatSyncSnapshot(
      usedNativeFfi: true,
      ok: true,
      estimatedBpm: bpm,
      confidence: conf,
      beatCount: beats.length,
      downbeatCount: downbeats,
      snappedCuts: cuts,
      statusLine:
          '${bpm.toStringAsFixed(1)} BPM · ${(conf * 100).round()}% conf · ${beats.length} beats ($downbeats downbeats) · ${cuts.length} cuts',
    );
  } on Object catch (err) {
    return BeatSyncSnapshot(
      usedNativeFfi: false,
      ok: false,
      estimatedBpm: 0,
      confidence: 0,
      beatCount: 0,
      downbeatCount: 0,
      snappedCuts: const <BeatSnappedCutEntry>[],
      statusLine: 'Offline · $err',
    );
  }
}

/// Milestone 17.6 Liquid Glass Beat-Sync Montage Auto-Cut card.
class BeatSyncMontageCard extends StatefulWidget {
  const BeatSyncMontageCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<BeatSyncMontageCard> createState() => _BeatSyncMontageCardState();
}

class _BeatSyncMontageCardState extends State<BeatSyncMontageCard> {
  double _targetBpm = 120.0;
  double _sensitivity = 1.0;
  bool _preferDownbeats = true;
  late BeatSyncSnapshot _snapshot;

  @override
  void initState() {
    super.initState();
    _snapshot = _runDetect();
  }

  BeatSyncSnapshot _runDetect() => detectBeatsFfi(
        engineService: widget.engineService,
        syntheticBpm: _targetBpm,
        sensitivity: _sensitivity,
        preferDownbeats: _preferDownbeats,
      );

  void _refresh() => setState(() => _snapshot = _runDetect());

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color cyanInk = adaptiveAccentInk(context);
    final Color mintInk = adaptiveAccentInk(context, StudioTokens.accentMint);
    final Color amberInk = adaptiveAccentInk(context, StudioTokens.accentAmber);
    return LayoutBuilder(
      builder: (BuildContext context, BoxConstraints c) {
        final bool micro = c.maxWidth < 210;
        return StudioGlassPanel(
          key: const ValueKey<String>('m17_beat_sync_card'),
          radius: 14,
          padding: EdgeInsets.all(micro ? 8 : 10),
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
                    'Beat-Sync Auto-Cut',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      color: glass.textPrimary,
                      fontSize: 11.5,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                  StudioBadgePill(
                    key: const ValueKey<String>('m17_beats_ffi_badge'),
                    label: _snapshot.usedNativeFfi ? '● Rust FFI' : 'Offline',
                    accent: _snapshot.usedNativeFfi ? mintInk : glass.textMuted,
                  ),
                ],
              ),
              const SizedBox(height: 6),
              Wrap(
                spacing: 4,
                runSpacing: 4,
                children: <Widget>[
                  for (final double bpm in const <double>[90.0, 120.0, 140.0])
                    FittedBox(
                      fit: BoxFit.scaleDown,
                      child: StudioGlassActionChip(
                        key: ValueKey<String>('m17_bpm_${bpm.round()}'),
                        icon: Icons.music_note_rounded,
                        label: '${bpm.round()} BPM',
                        active: (_targetBpm - bpm).abs() < 0.5,
                        accent: cyanInk,
                        onTap: () {
                          _targetBpm = bpm;
                          _refresh();
                        },
                      ),
                    ),
                ],
              ),
              const SizedBox(height: 4),
              Row(
                children: <Widget>[
                  Expanded(
                    child: Text(
                      'Prefer Downbeats',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: glass.textSecondary,
                        fontSize: 10.5,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                  ),
                  Switch(
                    key: const ValueKey<String>('m17_beats_downbeat_switch'),
                    value: _preferDownbeats,
                    activeThumbColor: cyanInk,
                    onChanged: (bool v) {
                      _preferDownbeats = v;
                      _refresh();
                    },
                  ),
                ],
              ),
              Row(
                children: <Widget>[
                  Expanded(
                    child: Text(
                      'Sensitivity',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: glass.textSecondary,
                        fontSize: 10,
                      ),
                    ),
                  ),
                  Text(
                    _sensitivity.toStringAsFixed(1),
                    style: TextStyle(
                      color: cyanInk,
                      fontSize: 10,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                ],
              ),
              Semantics(
                label: 'Beat-Sync Sensitivity',
                child: Slider(
                  key: const ValueKey<String>('m17_beats_sensitivity_slider'),
                  value: _sensitivity,
                  min: 0.5,
                  max: 1.8,
                  semanticFormatterCallback: (double v) => v.toStringAsFixed(1),
                  onChanged: (double v) {
                    _sensitivity = v;
                    _refresh();
                  },
                ),
              ),
              if (_snapshot.snappedCuts.isNotEmpty) ...<Widget>[
                const SizedBox(height: 4),
                Wrap(
                  spacing: 4,
                  runSpacing: 4,
                  children: _snapshot.snappedCuts.map((BeatSnappedCutEntry e) {
                    final String sign = e.deltaMs >= 0 ? '+' : '';
                    return StudioBadgePill(
                      label:
                          '${e.snappedMs}ms ($sign${e.deltaMs}ms)${e.isDownbeat ? " ★" : ""}',
                      accent: e.isDownbeat ? amberInk : cyanInk,
                    );
                  }).toList(growable: false),
                ),
              ],
              const SizedBox(height: 6),
              Text(
                _snapshot.statusLine,
                key: const ValueKey<String>('m17_beats_status_line'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: _snapshot.ok ? mintInk : glass.textMuted,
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
}
