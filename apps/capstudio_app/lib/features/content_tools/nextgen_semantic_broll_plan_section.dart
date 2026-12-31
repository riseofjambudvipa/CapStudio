// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';

/// Interactive IntelliSearch Semantic Auto-B-Roll Cutaway Planner UI wired live
/// to C-ABI `#173` (`evalSemanticBrollPlan`, `SigLIP 2` Apache-2.0 INT8 + FTS5
/// BM25 Hybrid RRF, beat-grid snapping, media deduplication, and `0-LSB` bypass).
class NextGenSemanticBrollPlanSection extends StatefulWidget {
  const NextGenSemanticBrollPlanSection({
    super.key,
    required this.engine,
    required this.compact,
    required this.textColor,
    required this.mutedColor,
    required this.borderColor,
    required this.accentColor,
    required this.onStatus,
  });

  final CapStudioEngineService engine;
  final bool compact;
  final Color textColor;
  final Color mutedColor;
  final Color borderColor;
  final Color accentColor;
  final ValueChanged<String> onStatus;

  @override
  State<NextGenSemanticBrollPlanSection> createState() =>
      _NextGenSemanticBrollPlanSectionState();
}

class _NextGenSemanticBrollPlanSectionState
    extends State<NextGenSemanticBrollPlanSection> {
  static const List<int> _snapPresetsMs = <int>[0, 120, 180];

  int _minCutawayMs = 1200;
  int _maxCutawayMs = 4500;
  int _snapToleranceMs = 180;
  bool _allowRepeatMedia = false;
  bool _bypass = false;

  void _runBrollPlan() {
    final Map<String, Object?> res = widget.engine.evalSemanticBrollPlan(
      minCutawayMs: _minCutawayMs,
      maxCutawayMs: _maxCutawayMs,
      snapToleranceMs: _snapToleranceMs,
      allowRepeatMedia: _allowRepeatMedia,
      bypass: _bypass,
    );
    final String mode = res['mode'] == 'dry_run'
        ? 'dry-run'
        : '${(res['cutaways'] as List<Object?>?)?.length ?? 0} cuts · ${res['beat_snapped_count'] ?? 0} snapped';
    final String dedupTag = _allowRepeatMedia ? 'repeat-ok' : 'dedup';
    final String bypassTag = _bypass ? ' · 0-LSB bypass' : '';
    widget.onStatus(
      'Auto-B-Roll Plan ($_minCutawayMs–${_maxCutawayMs}ms, snap ${_snapToleranceMs}ms, $dedupTag$bypassTag): $mode',
    );
  }

  @override
  Widget build(BuildContext context) {
    final EdgeInsets pad = widget.compact
        ? const EdgeInsets.all(6)
        : const EdgeInsets.all(8);
    return Container(
      key: const ValueKey<String>('nextgen_semantic_broll_plan_section'),
      padding: pad,
      decoration: BoxDecoration(
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: widget.borderColor),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Semantics(
            header: true,
            child: Text(
              'IntelliSearch Auto-B-Roll Cutaway Planner (SigLIP 2)',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: widget.textColor,
                fontWeight: FontWeight.w600,
                fontSize: 11,
              ),
            ),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 4,
            runSpacing: 4,
            children: <Widget>[
              ChoiceChip(
                key: const ValueKey<String>('broll_pacing_fast'),
                label: const Text('Fast 1.2–2.5s', style: TextStyle(fontSize: 10)),
                selected: _maxCutawayMs == 2500,
                visualDensity: VisualDensity.compact,
                onSelected: (_) => setState(() {
                  _minCutawayMs = 1200;
                  _maxCutawayMs = 2500;
                }),
              ),
              ChoiceChip(
                key: const ValueKey<String>('broll_pacing_balanced'),
                label: const Text('Balanced 1.2–4.5s', style: TextStyle(fontSize: 10)),
                selected: _maxCutawayMs == 4500,
                visualDensity: VisualDensity.compact,
                onSelected: (_) => setState(() {
                  _minCutawayMs = 1200;
                  _maxCutawayMs = 4500;
                }),
              ),
              for (final int ms in _snapPresetsMs)
                ChoiceChip(
                  key: ValueKey<String>('broll_snap_$ms'),
                  label: Text(
                    ms == 0 ? 'Snap Off' : 'Beat ${ms}ms',
                    style: const TextStyle(fontSize: 10),
                  ),
                  selected: _snapToleranceMs == ms,
                  visualDensity: VisualDensity.compact,
                  onSelected: (_) => setState(() => _snapToleranceMs = ms),
                ),
            ],
          ),
          const SizedBox(height: 4),
          Wrap(
            spacing: 4,
            runSpacing: 4,
            children: <Widget>[
              FilterChip(
                key: const ValueKey<String>('broll_repeat_chip'),
                label: Text(
                  _allowRepeatMedia ? 'Repeat OK' : 'Dedup Clips',
                  style: const TextStyle(fontSize: 10),
                ),
                selected: !_allowRepeatMedia,
                visualDensity: VisualDensity.compact,
                onSelected: (bool dedup) =>
                    setState(() => _allowRepeatMedia = !dedup),
              ),
              FilterChip(
                key: const ValueKey<String>('broll_bypass_chip'),
                label: const Text('0-LSB Bypass', style: TextStyle(fontSize: 10)),
                selected: _bypass,
                visualDensity: VisualDensity.compact,
                onSelected: (bool v) => setState(() => _bypass = v),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Tooltip(
            message: 'Plan beat-aligned semantic B-roll cutaways',
            child: SizedBox(
              width: double.infinity,
              child: OutlinedButton(
                key: const ValueKey<String>('run_semantic_broll_btn'),
                style: OutlinedButton.styleFrom(
                  foregroundColor: widget.textColor,
                  side: BorderSide(color: widget.accentColor),
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                ),
                onPressed: _runBrollPlan,
                child: const Text(
                  'Plan Auto-B-Roll',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(fontSize: 11, fontWeight: FontWeight.w600),
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}
