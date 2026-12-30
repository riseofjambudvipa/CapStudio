// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

/// Single contiguous multi-cam cut returned by `capstudio_multicam_autodirect_json`.
class MulticamCutItem {
  const MulticamCutItem({
    required this.angleId,
    required this.startMs,
    required this.endMs,
    required this.reason,
  });

  final String angleId;
  final int startMs;
  final int endMs;
  final String reason;

  int get durationMs => (endMs - startMs).clamp(0, 1 << 30);
}

/// Structured multi-cam auto-director plan snapshot.
class MulticamDirectorSnapshot {
  const MulticamDirectorSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.totalDurationMs,
    required this.cuts,
    required this.angleUsageMs,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final int totalDurationMs;
  final List<MulticamCutItem> cuts;
  final Map<String, int> angleUsageMs;
  final String statusLine;
}

/// Calls live Rust `capstudio_multicam_autodirect_json` or fails closed to Offline.
MulticamDirectorSnapshot planMulticamAutodirectFfi({
  required CapStudioEngineService? engineService,
  required int minShotDurationMs,
  required bool wideOnOverlap,
  required bool wideOnSilence,
  int totalDurationMs = 12000,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return MulticamDirectorSnapshot(
      usedNativeFfi: false,
      ok: false,
      totalDurationMs: totalDurationMs,
      cuts: const <MulticamCutItem>[],
      angleUsageMs: const <String, int>{},
      statusLine: 'Offline · Min shot ${minShotDurationMs}ms',
    );
  }
  try {
    final Map<String, Object?> raw = engineService.multicamAutodirect(
      <String, Object?>{
        'total_duration_ms': totalDurationMs,
        'min_shot_duration_ms': minShotDurationMs,
        'wide_shot_on_overlap': wideOnOverlap,
        'wide_shot_on_silence': wideOnSilence,
        'angles': const <Map<String, Object?>>[
          <String, Object?>{
            'angle_id': 'cam_wide',
            'label': 'Wide Shot',
            'media_uri': 'asset://wide.mp4',
            'speaker_id': null,
            'is_wide_shot': true,
            'sync_offset_ms': 0,
          },
          <String, Object?>{
            'angle_id': 'cam_host',
            'label': 'Host',
            'media_uri': 'asset://host.mp4',
            'speaker_id': 'host',
            'is_wide_shot': false,
            'sync_offset_ms': 0,
          },
          <String, Object?>{
            'angle_id': 'cam_guest',
            'label': 'Guest',
            'media_uri': 'asset://guest.mp4',
            'speaker_id': 'guest',
            'is_wide_shot': false,
            'sync_offset_ms': 12,
          },
        ],
        'segments': const <Map<String, Object?>>[
          <String, Object?>{
            'speaker_id': 'host',
            'start_ms': 0,
            'end_ms': 4000,
            'energy_db': -14.0,
          },
          <String, Object?>{
            'speaker_id': 'guest',
            'start_ms': 3500,
            'end_ms': 8500,
            'energy_db': -15.0,
          },
          <String, Object?>{
            'speaker_id': 'host',
            'start_ms': 10000,
            'end_ms': 12000,
            'energy_db': -13.5,
          },
        ],
      },
    );
    final bool ok = raw['ok'] == true;
    final Map<String, Object?>? data = raw['data'] is Map<Object?, Object?>
        ? (raw['data']! as Map<Object?, Object?>).cast<String, Object?>()
        : null;
    if (!ok || data == null) {
      final String err = raw['error']?.toString() ?? 'Multicam FFI failed';
      return MulticamDirectorSnapshot(
        usedNativeFfi: true,
        ok: false,
        totalDurationMs: 0,
        cuts: const <MulticamCutItem>[],
        angleUsageMs: const <String, int>{},
        statusLine: 'Error: $err',
      );
    }

    final int dur = ((data['total_duration_ms'] as num?) ?? totalDurationMs).round();
    final List<Object?> rawCuts =
        (data['cuts'] as List<Object?>?) ?? const <Object?>[];
    final List<MulticamCutItem> cuts = <MulticamCutItem>[];
    for (final Object? entry in rawCuts) {
      if (entry is Map<Object?, Object?>) {
        cuts.add(
          MulticamCutItem(
            angleId: entry['angle_id']?.toString() ?? 'cam',
            startMs: ((entry['start_ms'] as num?) ?? 0).round(),
            endMs: ((entry['end_ms'] as num?) ?? 0).round(),
            reason: entry['reason']?.toString() ?? '',
          ),
        );
      }
    }

    final Map<String, int> usage = <String, int>{};
    final List<Object?> rawUsage =
        (data['angle_usage_ms'] as List<Object?>?) ?? const <Object?>[];
    for (final Object? pair in rawUsage) {
      if (pair is List<Object?> && pair.length >= 2) {
        usage[pair[0].toString()] = ((pair[1] as num?) ?? 0).round();
      }
    }

    return MulticamDirectorSnapshot(
      usedNativeFfi: true,
      ok: true,
      totalDurationMs: dur,
      cuts: cuts,
      angleUsageMs: usage,
      statusLine:
          '${cuts.length} cuts · ${(dur / 1000.0).toStringAsFixed(1)}s · ${usage.length} angles',
    );
  } on Object catch (err) {
    return MulticamDirectorSnapshot(
      usedNativeFfi: false,
      ok: false,
      totalDurationMs: 0,
      cuts: const <MulticamCutItem>[],
      angleUsageMs: const <String, int>{},
      statusLine: 'Offline · $err',
    );
  }
}

Color _angleColor(String angleId) {
  if (angleId.contains('wide')) return StudioTokens.accentAmber;
  if (angleId.contains('host')) return StudioTokens.accentCyan;
  return StudioTokens.accentMint;
}

/// Milestone 17.6 Liquid Glass Multicam Auto-Director card.
class MulticamDirectorCard extends StatefulWidget {
  const MulticamDirectorCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<MulticamDirectorCard> createState() => _MulticamDirectorCardState();
}

class _MulticamDirectorCardState extends State<MulticamDirectorCard> {
  double _minShotMs = 1500.0;
  bool _wideOnOverlap = true;
  bool _wideOnSilence = true;
  late MulticamDirectorSnapshot _snapshot;

  @override
  void initState() {
    super.initState();
    _snapshot = _runPlan();
  }

  MulticamDirectorSnapshot _runPlan() => planMulticamAutodirectFfi(
        engineService: widget.engineService,
        minShotDurationMs: _minShotMs.round(),
        wideOnOverlap: _wideOnOverlap,
        wideOnSilence: _wideOnSilence,
      );

  void _refresh() => setState(() => _snapshot = _runPlan());

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (BuildContext context, BoxConstraints c) {
        final bool micro = c.maxWidth < 210;
        return StudioGlassPanel(
          key: const ValueKey<String>('m17_multicam_card'),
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
                    'Multicam Auto-Director',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      color: StudioGlassTheme.of(context).textPrimary,
                      fontSize: 11.5,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                  StudioBadgePill(
                    key: const ValueKey<String>('m17_multicam_ffi_badge'),
                    label: _snapshot.usedNativeFfi ? '● Rust FFI' : 'Offline',
                    accent: _snapshot.usedNativeFfi
                        ? StudioTokens.accentMint
                        : StudioTokens.textMuted,
                  ),
                ],
              ),
              const SizedBox(height: 4),
              Row(
                children: <Widget>[
                  Expanded(
                    child: Text(
                      'Wide on Overlap',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: StudioGlassTheme.of(context).textSecondary,
                        fontSize: 10.5,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                  ),
                  Switch(
                    key: const ValueKey<String>('m17_multicam_overlap_switch'),
                    value: _wideOnOverlap,
                    activeThumbColor: StudioTokens.accentAmber,
                    onChanged: (bool v) {
                      _wideOnOverlap = v;
                      _refresh();
                    },
                  ),
                ],
              ),
              Row(
                children: <Widget>[
                  Expanded(
                    child: Text(
                      'Wide on Silence',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: StudioGlassTheme.of(context).textSecondary,
                        fontSize: 10.5,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                  ),
                  Switch(
                    key: const ValueKey<String>('m17_multicam_silence_switch'),
                    value: _wideOnSilence,
                    activeThumbColor: StudioTokens.accentAmber,
                    onChanged: (bool v) {
                      _wideOnSilence = v;
                      _refresh();
                    },
                  ),
                ],
              ),
              Row(
                children: <Widget>[
                  Expanded(
                    child: Text(
                      'Min Shot',
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: StudioGlassTheme.of(context).textSecondary,
                        fontSize: 10,
                      ),
                    ),
                  ),
                  Text(
                    '${_minShotMs.round()} ms',
                    style: TextStyle(
                      color: adaptiveAccentInk(context),
                      fontSize: 10,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                ],
              ),
              Slider(
                key: const ValueKey<String>('m17_multicam_minshot_slider'),
                value: _minShotMs,
                min: 800.0,
                max: 3000.0,
                onChanged: (double v) {
                  _minShotMs = v;
                  _refresh();
                },
              ),
              if (_snapshot.cuts.isNotEmpty) ...<Widget>[
                const SizedBox(height: 4),
                ClipRRect(
                  borderRadius: BorderRadius.circular(6),
                  child: SizedBox(
                    height: micro ? 10 : 14,
                    child: Row(
                      children: _snapshot.cuts.map((MulticamCutItem cut) {
                        return Expanded(
                          flex: cut.durationMs.clamp(1, 100000),
                          child: Container(
                            margin: const EdgeInsetsDirectional.only(end: 1),
                            color: _angleColor(cut.angleId),
                          ),
                        );
                      }).toList(growable: false),
                    ),
                  ),
                ),
                const SizedBox(height: 6),
                Wrap(
                  spacing: 4,
                  runSpacing: 4,
                  children: _snapshot.angleUsageMs.entries.map((MapEntry<String, int> e) {
                    return StudioBadgePill(
                      label: '${e.key}: ${(e.value / 1000.0).toStringAsFixed(1)}s',
                      accent: _angleColor(e.key),
                    );
                  }).toList(growable: false),
                ),
              ],
              const SizedBox(height: 6),
              Text(
                _snapshot.statusLine,
                key: const ValueKey<String>('m17_multicam_status_line'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: _snapshot.ok
                      ? StudioTokens.accentMint
                      : StudioTokens.textMuted,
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
