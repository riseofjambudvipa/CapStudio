// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// Roll padding presets for script-to-timeline assembly.
enum ScriptRollPreset {
  tight(80, 80, 'Tight 80ms'),
  balanced(150, 200, 'Balanced'),
  generous(300, 350, 'Loose 300ms');

  const ScriptRollPreset(this.preRollMs, this.postRollMs, this.label);
  final int preRollMs;
  final int postRollMs;
  final String label;
}

/// Snapshot from live Rust Script-to-Timeline FFI or Offline fallback.
class ScriptToTimelineUiSnapshot {
  const ScriptToTimelineUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.segmentCount,
    required this.totalDurationMs,
    required this.meanCoverage,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final int segmentCount;
  final int totalDurationMs;
  final double meanCoverage;
  final String statusLine;
}

/// Invokes `buildScriptToTimeline` on live Rust FFI or falls back offline.
ScriptToTimelineUiSnapshot probeScriptToTimelineFfi({
  required CapStudioEngineService? engineService,
  required ScriptRollPreset preset,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return ScriptToTimelineUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      segmentCount: 0,
      totalDurationMs: 0,
      meanCoverage: 0.0,
      statusLine:
          'Offline Fallback · ${preset.label} · +${preset.preRollMs}/${preset.postRollMs}ms',
    );
  }
  try {
    final ScriptToTimelineFfiResult res =
        engineService.buildScriptToTimeline(<String, Object?>{
      'pre_roll_ms': preset.preRollMs,
      'post_roll_ms': preset.postRollMs,
    });
    if (!res.ok) {
      return ScriptToTimelineUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        segmentCount: 0,
        totalDurationMs: 0,
        meanCoverage: 0.0,
        statusLine: 'Error: ${res.error ?? 'Script-to-Timeline FFI failed'}',
      );
    }
    return ScriptToTimelineUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      segmentCount: res.segmentCount,
      totalDurationMs: res.totalDurationMs,
      meanCoverage: res.meanCoverage,
      statusLine:
          '● Rust FFI · ${res.segmentCount} segs · ${(res.meanCoverage * 100).round()}% cov',
    );
  } catch (e) {
    return ScriptToTimelineUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      segmentCount: 0,
      totalDurationMs: 0,
      meanCoverage: 0.0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Script-to-Timeline Assembly card wired to M22.6 Rust FFI.
class ScriptToTimelineCard extends StatefulWidget {
  const ScriptToTimelineCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<ScriptToTimelineCard> createState() => _ScriptToTimelineCardState();
}

class _ScriptToTimelineCardState extends State<ScriptToTimelineCard> {
  ScriptRollPreset _preset = ScriptRollPreset.balanced;
  late ScriptToTimelineUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  ScriptToTimelineUiSnapshot _compute() => probeScriptToTimelineFfi(
        engineService: widget.engineService,
        preset: _preset,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m22_script_title');
    final String action = l10n.t('m22_script_action');
    return Semantics(
      label:
          '$title, ${_preset.label}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m22_script_to_timeline_card'),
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
                  title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(
                    color: StudioTokens.textPrimary,
                    fontSize: 11.5,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                StudioBadgePill(
                  key: const ValueKey<String>('m22_script_backend_badge'),
                  label: _snap.usedNativeFfi
                      ? 'Live Rust FFI'
                      : 'Offline Fallback',
                  accent: _snap.ok
                      ? StudioTokens.accentMint
                      : StudioTokens.accentAmber,
                ),
              ],
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: ScriptRollPreset.values.map((ScriptRollPreset p) {
                return Semantics(
                  label: '$action ${p.label}',
                  button: true,
                  selected: _preset == p,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: ValueKey<String>('m22_script_preset_${p.name}'),
                      icon: Icons.auto_stories_rounded,
                      label: p.label,
                      active: _preset == p,
                      onTap: () {
                        _preset = p;
                        _refresh();
                      },
                    ),
                  ),
                );
              }).toList(growable: false),
            ),
            const SizedBox(height: 6),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m22_script_status'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color:
                    _snap.ok ? StudioTokens.accentMint : StudioTokens.textMuted,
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
