// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';

/// Telemetry snapshot from live Rust compound-clip evaluator FFI or Offline fallback.
class CompoundClipsUiSnapshot {
  const CompoundClipsUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.maxNestDepth,
    required this.defCount,
    required this.flattenedCount,
    required this.cycleGuarded,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final int maxNestDepth;
  final int defCount;
  final int flattenedCount;
  final bool cycleGuarded;
  final String statusLine;
}

/// Invokes `evalCompoundClip` on live Rust FFI or falls back cleanly offline.
CompoundClipsUiSnapshot probeCompoundClipsFfi({
  required CapStudioEngineService? engineService,
  required bool simulateCycle,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return CompoundClipsUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      maxNestDepth: 8,
      defCount: simulateCycle ? 1 : 2,
      flattenedCount: simulateCycle ? 0 : 1,
      cycleGuarded: true,
      statusLine: simulateCycle
          ? 'Offline Fallback · cycle rejected (DAG guard)'
          : 'Offline Fallback · 2 defs · max depth 8',
    );
  }
  try {
    final Map<String, Object?> request = simulateCycle
        ? <String, Object?>{
            'root_id': 'a',
            'defs': <Map<String, Object?>>[
              <String, Object?>{
                'id': 'a',
                'label': 'Self Cycle',
                'internal_tracks': const <Object?>[],
                'internal_clips': const <Object?>[],
                'child_compound_refs': <Map<String, Object?>>[
                  <String, Object?>{
                    'id': 'self',
                    'compound_id': 'a',
                    'track_id': 'v1',
                    'start': <String, Object?>{'num': 0, 'den': 1},
                    'source_in': <String, Object?>{'num': 0, 'den': 1},
                    'duration': <String, Object?>{'num': 1, 'den': 1},
                  },
                ],
              },
            ],
          }
        : <String, Object?>{
            'root_id': 'outer',
            'defs': <Map<String, Object?>>[
              <String, Object?>{
                'id': 'inner',
                'label': 'Inner Seq',
                'internal_tracks': <Map<String, Object?>>[
                  <String, Object?>{'id': 'v1', 'name': 'V1', 'kind': 'Video'},
                ],
                'internal_clips': <Map<String, Object?>>[
                  <String, Object?>{
                    'id': 'c1',
                    'track_id': 'v1',
                    'asset_ref': 'a1',
                    'start': <String, Object?>{'num': 0, 'den': 1},
                    'source_in': <String, Object?>{'num': 0, 'den': 1},
                    'duration': <String, Object?>{'num': 2, 'den': 1},
                    'effects': const <Object?>[],
                  },
                ],
                'child_compound_refs': const <Object?>[],
              },
              <String, Object?>{
                'id': 'outer',
                'label': 'Outer Seq',
                'internal_tracks': <Map<String, Object?>>[
                  <String, Object?>{'id': 'v1', 'name': 'V1', 'kind': 'Video'},
                ],
                'internal_clips': const <Object?>[],
                'child_compound_refs': <Map<String, Object?>>[
                  <String, Object?>{
                    'id': 'r1',
                    'compound_id': 'inner',
                    'track_id': 'v1',
                    'start': <String, Object?>{'num': 1, 'den': 1},
                    'source_in': <String, Object?>{'num': 0, 'den': 1},
                    'duration': <String, Object?>{'num': 2, 'den': 1},
                  },
                ],
              },
            ],
          };
    final CompoundClipEvalResult res = engineService.evalCompoundClip(request);
    if (!res.ok) {
      final bool isCycle = (res.error ?? '').toLowerCase().contains('cycle');
      return CompoundClipsUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        maxNestDepth: 8,
        defCount: 0,
        flattenedCount: 0,
        cycleGuarded: isCycle,
        statusLine: isCycle
            ? '● Rust FFI · Cycle rejected safely'
            : 'Error: ${res.error ?? 'Compound clip FFI failed'}',
      );
    }
    return CompoundClipsUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      maxNestDepth: res.maxNestDepth,
      defCount: res.defCount,
      flattenedCount: res.flattenedCount,
      cycleGuarded: true,
      statusLine:
          '● Rust FFI · ${res.flattenedCount} flattened · depth ≤${res.maxNestDepth}',
    );
  } catch (e) {
    return CompoundClipsUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      maxNestDepth: 8,
      defCount: 0,
      flattenedCount: 0,
      cycleGuarded: false,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Nested Compound Clips evaluator card wired to M20 Rust FFI.
class CompoundClipsCard extends StatefulWidget {
  const CompoundClipsCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<CompoundClipsCard> createState() => _CompoundClipsCardState();
}

class _CompoundClipsCardState extends State<CompoundClipsCard> {
  bool _simulateCycle = false;
  late CompoundClipsUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  CompoundClipsUiSnapshot _compute() => probeCompoundClipsFfi(
        engineService: widget.engineService,
        simulateCycle: _simulateCycle,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    return Semantics(
      label:
          'Compound Clips evaluator, max depth ${_snap.maxNestDepth}, ${_snap.cycleGuarded ? "DAG cycle guarded" : "cycle check inactive"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m20_compound_clips_card'),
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
                  'Compound Clips',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: StudioTokens.textPrimary,
                    fontSize: 11.5,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                StudioBadgePill(
                  key: const ValueKey<String>('m20_compound_backend_badge'),
                  label: _snap.usedNativeFfi
                      ? 'Live Rust FFI'
                      : 'Offline Fallback',
                  accent: _snap.ok
                      ? StudioTokens.accentMint
                      : StudioTokens.accentAmber,
                ),
              ],
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                Semantics(
                  label: 'Evaluate acyclic nested compound clip graph',
                  button: true,
                  selected: !_simulateCycle,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('m20_compound_valid_chip'),
                      icon: Icons.layers_rounded,
                      label: 'Valid Nest',
                      active: !_simulateCycle,
                      onTap: () {
                        _simulateCycle = false;
                        _refresh();
                      },
                    ),
                  ),
                ),
                Semantics(
                  label: 'Test cycle guard rejection',
                  button: true,
                  selected: _simulateCycle,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('m20_compound_cycle_chip'),
                      icon: Icons.sync_problem_rounded,
                      label: 'Test Cycle',
                      active: _simulateCycle,
                      accent: StudioTokens.accentAmber,
                      onTap: () {
                        _simulateCycle = true;
                        _refresh();
                      },
                    ),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 6,
              runSpacing: 4,
              children: <Widget>[
                StudioBadgePill(
                  key: const ValueKey<String>('m20_compound_depth_badge'),
                  label: 'Depth ≤${_snap.maxNestDepth}',
                  accent: StudioTokens.accentCyan,
                ),
                StudioBadgePill(
                  key: const ValueKey<String>('m20_compound_cycle_badge'),
                  label: _snap.cycleGuarded ? 'Cycle Guarded' : 'Unchecked',
                  accent: _snap.cycleGuarded
                      ? StudioTokens.accentMint
                      : StudioTokens.accentAmber,
                ),
                StudioBadgePill(
                  label: 'Flat ${_snap.flattenedCount}',
                  accent: StudioTokens.accentCyan,
                ),
              ],
            ),
            const SizedBox(height: 6),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m20_compound_status'),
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
