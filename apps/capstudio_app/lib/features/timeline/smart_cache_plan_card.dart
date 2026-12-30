// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';

/// Telemetry snapshot from live Rust smart render-cache planner FFI or Offline fallback.
class SmartCachePlanUiSnapshot {
  const SmartCachePlanUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.cacheHits,
    required this.dirtySegments,
    required this.evictedSegments,
    required this.projectedBytes,
    required this.budgetBytes,
    required this.hitRatio,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final List<String> cacheHits;
  final List<String> dirtySegments;
  final List<String> evictedSegments;
  final int projectedBytes;
  final int budgetBytes;
  final double hitRatio;
  final String statusLine;
}

/// Invokes `planSmartRenderCache` on live Rust FFI or falls back cleanly offline.
SmartCachePlanUiSnapshot probeSmartCachePlanFfi({
  required CapStudioEngineService? engineService,
  required int maxBudgetMib,
  required bool markClipDirty,
}) {
  const int mib = 1024 * 1024;
  final int budgetBytes = maxBudgetMib.clamp(16, 256) * mib;
  if (engineService == null || !engineService.isNativeLoaded) {
    return SmartCachePlanUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      cacheHits: markClipDirty ? const <String>['seg_intro', 'seg_outro'] : const <String>['seg_intro', 'seg_main', 'seg_outro'],
      dirtySegments: markClipDirty ? const <String>['seg_main'] : const <String>[],
      evictedSegments: maxBudgetMib < 96 ? const <String>['seg_stale'] : const <String>[],
      projectedBytes: (maxBudgetMib < 96 ? 64 : 88) * mib,
      budgetBytes: budgetBytes,
      hitRatio: markClipDirty ? 0.67 : 1.0,
      statusLine: 'Offline Fallback · $maxBudgetMib MiB budget',
    );
  }
  try {
    Map<String, Object?> seg(String id, int s, int e, String fp, int mb, int prio) => <String, Object?>{
          'segment_id': id,
          'start_frame': s,
          'end_frame': e,
          'content_fingerprint': fp,
          'estimated_bytes': mb * mib,
          'priority': prio,
        };
    final SmartCachePlanResult res = engineService.planSmartRenderCache(<String, Object?>{
      'existing': <Map<String, Object?>>[
        seg('seg_intro', 0, 120, 'fp_intro_v1', 24, 10),
        seg('seg_main', 120, 360, 'fp_main_v1', 40, 8),
        seg('seg_outro', 360, 480, 'fp_outro_v1', 24, 5),
        seg('seg_stale', 480, 600, 'fp_stale_v0', 16, 1),
      ],
      'desired': <Map<String, Object?>>[
        seg('seg_intro', 0, 120, 'fp_intro_v1', 24, 10),
        seg('seg_main', 120, 360, markClipDirty ? 'fp_main_v2' : 'fp_main_v1', 40, 8),
        seg('seg_outro', 360, 480, 'fp_outro_v1', 24, 5),
      ],
      'max_budget_bytes': budgetBytes,
    });
    if (!res.ok) {
      return SmartCachePlanUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        cacheHits: const <String>[],
        dirtySegments: const <String>[],
        evictedSegments: const <String>[],
        projectedBytes: 0,
        budgetBytes: budgetBytes,
        hitRatio: 0.0,
        statusLine: 'Error: ${res.error ?? 'Smart cache plan FFI failed'}',
      );
    }
    return SmartCachePlanUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      cacheHits: res.cacheHits,
      dirtySegments: res.dirtySegments,
      evictedSegments: res.evictedSegments,
      projectedBytes: res.projectedBytes,
      budgetBytes: budgetBytes,
      hitRatio: res.hitRatio,
      statusLine:
          '● Rust FFI · ${(res.hitRatio * 100).round()}% reuse · ${res.dirtySegments.length} dirty',
    );
  } catch (e) {
    return SmartCachePlanUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      cacheHits: const <String>[],
      dirtySegments: const <String>[],
      evictedSegments: const <String>[],
      projectedBytes: 0,
      budgetBytes: budgetBytes,
      hitRatio: 0.0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Smart Render-Cache Plan card wired to M19 Rust FFI.
class SmartCachePlanCard extends StatefulWidget {
  const SmartCachePlanCard({super.key, this.engineService});

  final CapStudioEngineService? engineService;

  @override
  State<SmartCachePlanCard> createState() => _SmartCachePlanCardState();
}

class _SmartCachePlanCardState extends State<SmartCachePlanCard> {
  int _budgetMib = 96;
  bool _markClipDirty = false;
  late SmartCachePlanUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  SmartCachePlanUiSnapshot _compute() => probeSmartCachePlanFfi(
        engineService: widget.engineService,
        maxBudgetMib: _budgetMib,
        markClipDirty: _markClipDirty,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final double usedMib = _snap.projectedBytes / (1024 * 1024);
    final double budgetMib = _snap.budgetBytes / (1024 * 1024);
    final double usageRatio = budgetMib > 0 ? (usedMib / budgetMib).clamp(0.0, 1.0) : 0.0;
    final String evictText = _snap.evictedSegments.isEmpty
        ? 'Evict: none'
        : 'Evict: ${_snap.evictedSegments.join(', ')}';

    return Semantics(
      label: 'Smart Render Cache Plan, ${(_snap.hitRatio * 100).round()}% reuse, ${_snap.dirtySegments.length} dirty segments, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m19_smart_cache_plan_card'),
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
                  'Smart Cache Plan',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: glass.textPrimary, fontSize: 11.5, fontWeight: FontWeight.w700),
                ),
                StudioBadgePill(
                  key: const ValueKey<String>('m19_smart_cache_backend_badge'),
                  label: _snap.usedNativeFfi ? 'Live Rust FFI' : 'Offline Fallback',
                  accent: _snap.ok ? StudioTokens.accentMint : StudioTokens.accentAmber,
                ),
              ],
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                for (final int mib in const <int>[48, 96, 128])
                  FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: ValueKey<String>('m19_cache_budget_$mib'),
                      icon: Icons.memory_rounded,
                      label: '$mib MiB',
                      active: _budgetMib == mib,
                      onTap: () {
                        _budgetMib = mib;
                        _refresh();
                      },
                    ),
                  ),
                FittedBox(
                  fit: BoxFit.scaleDown,
                  child: StudioGlassActionChip(
                    key: const ValueKey<String>('m19_cache_dirty_toggle'),
                    icon: Icons.edit_note_rounded,
                    label: _markClipDirty ? 'Dirty Clip' : 'Clean Timeline',
                    active: _markClipDirty,
                    accent: StudioTokens.accentAmber,
                    onTap: () {
                      _markClipDirty = !_markClipDirty;
                      _refresh();
                    },
                  ),
                ),
              ],
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 6,
              runSpacing: 4,
              children: <Widget>[
                StudioBadgePill(label: 'Reuse ${(_snap.hitRatio * 100).round()}%', accent: StudioTokens.accentMint),
                StudioBadgePill(label: 'Dirty ${_snap.dirtySegments.length}', accent: StudioTokens.accentAmber),
                StudioBadgePill(label: 'Hits ${_snap.cacheHits.length}', accent: StudioTokens.accentCyan),
              ],
            ),
            const SizedBox(height: 6),
            Text(
              'Budget ${usedMib.toStringAsFixed(0)} / ${budgetMib.toStringAsFixed(0)} MiB · $evictText',
              key: const ValueKey<String>('m19_smart_cache_budget_text'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(color: glass.textSecondary, fontSize: 10, fontWeight: FontWeight.w600),
            ),
            const SizedBox(height: 4),
            ClipRRect(
              borderRadius: BorderRadius.circular(999),
              child: LinearProgressIndicator(
                key: const ValueKey<String>('m19_smart_cache_budget_bar'),
                value: usageRatio,
                minHeight: 5,
                backgroundColor: glass.divider,
                valueColor: AlwaysStoppedAnimation<Color>(
                  usageRatio >= 0.9 ? adaptiveAccentInk(context, StudioTokens.accentAmber) : glass.accent,
                ),
              ),
            ),
            const SizedBox(height: 6),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m19_smart_cache_status'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: _snap.ok ? adaptiveAccentInk(context, StudioTokens.accentMint) : glass.textMuted,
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
