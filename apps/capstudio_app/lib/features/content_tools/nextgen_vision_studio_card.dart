// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_palettes.dart';
import 'nextgen_cine_focus_rack_section.dart';
import 'nextgen_prompt_mask_track_section.dart';
import 'nextgen_mask_composite_section.dart';
import 'nextgen_onnx_pipeline_section.dart';
import 'nextgen_semantic_broll_plan_section.dart';

/// Interactive studio card exposing CapStudio's local Apache-2.0 Next-Gen Vision
/// engines: CineFocus Depth-of-Field, IntelliSearch Hybrid RRF, and Prompt-to-Mask.
class NextGenVisionStudioCard extends StatefulWidget {
  const NextGenVisionStudioCard({
    super.key,
    required this.engine,
    required this.l10n,
    this.palette,
  });

  final CapStudioEngineService engine;
  final CapStudioL10n l10n;
  final StudioPalette? palette;

  @override
  State<NextGenVisionStudioCard> createState() => _NextGenVisionStudioCardState();
}

class _NextGenVisionStudioCardState extends State<NextGenVisionStudioCard> {
  static const List<double> _fStops = <double>[1.4, 2.0, 2.8, 5.6];
  static const List<String> _searchModes = <String>['hybrid', 'visual', 'transcript'];

  double _focusDepth = 0.35;
  double _apertureFstop = 2.0;
  double _maxCocPx = 14.0;
  bool _cineBypass = false;
  String _searchMode = 'hybrid';
  bool _includeDryRunPatch = true;
  double _maskPointX = 0.50;
  double _maskPointY = 0.50;
  int _maskFrames = 3;
  final TextEditingController _queryController = TextEditingController(
    text: 'sunset beach',
  );
  String _statusLine = 'Ready — 100% local Apache-2.0 vision engines';

  @override
  void dispose() {
    _queryController.dispose();
    super.dispose();
  }

  void _runCineFocus() {
    try {
      final Map<String, Object?> res = widget.engine.evalCineFocus(
        focusDepth: _focusDepth,
        apertureFstop: _apertureFstop,
        maxCocPx: _maxCocPx,
        bypass: _cineBypass,
      );
      final String tag = res['mode'] == 'dry_run' ? 'dry-run' : '${res['model_id'] ?? 'ok'}';
      setState(() {
        _statusLine = 'CineFocus (f/${_apertureFstop.toStringAsFixed(1)}, '
            '${_cineBypass ? 'bypass' : '${_maxCocPx.round()}px'}): $tag';
      });
    } catch (err) {
      setState(() => _statusLine = 'CineFocus error: $err');
    }
  }

  void _runIntelliSearch() {
    final String q = _queryController.text.trim().isEmpty
        ? 'sunset beach'
        : _queryController.text.trim();
    try {
      final Map<String, Object?> res = widget.engine.evalIntelliSearch(
        query: q,
        mode: _searchMode,
        includeDryRunPatch: _includeDryRunPatch,
      );
      final String tag = res['mode'] == 'dry_run' ? 'dry-run' : '${res['model_id'] ?? 'ok'}';
      setState(() {
        _statusLine = 'IntelliSearch [$_searchMode] ("$q"): $tag';
      });
    } catch (err) {
      setState(() => _statusLine = 'IntelliSearch error: $err');
    }
  }

  void _runPromptToMask() {
    try {
      final Map<String, Object?> res = widget.engine.evalPromptToMask(
        pointXNorm: _maskPointX,
        pointYNorm: _maskPointY,
        frames: _maskFrames,
      );
      final String tag = res['mode'] == 'dry_run'
          ? 'dry-run'
          : '${res['frames_propagated'] ?? _maskFrames}f';
      setState(() {
        _statusLine = 'Prompt-to-Mask (${(_maskPointX * 100).round()}%, '
            '${(_maskPointY * 100).round()}% · ${_maskFrames}f): $tag';
      });
    } catch (err) {
      setState(() => _statusLine = 'Prompt-to-Mask error: $err');
    }
  }

  @override
  Widget build(BuildContext context) {
    final ColorScheme scheme = Theme.of(context).colorScheme;
    final Color borderColor = widget.palette?.border ?? scheme.outline;
    final Color surfaceColor = widget.palette?.surface ?? scheme.surface;
    final Color textColor = widget.palette?.onSurface ?? scheme.onSurface;
    final Color mutedColor = widget.palette?.secondaryText ?? scheme.onSurfaceVariant;
    final Color accentColor = widget.palette?.accent ?? scheme.primary;
    final bool isNative = widget.engine.isNativeLoaded;

    return ConstrainedBox(
      constraints: const BoxConstraints(maxWidth: 960),
      child: LayoutBuilder(
        builder: (BuildContext context, BoxConstraints box) {
          final bool compact = box.maxWidth < 320;
          return Container(
            key: const ValueKey<String>('nextgen_vision_studio_card'),
            padding: EdgeInsets.all(compact ? 8 : 10),
            decoration: BoxDecoration(
              color: surfaceColor,
              borderRadius: BorderRadius.circular(10),
              border: Border.all(color: borderColor),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              mainAxisSize: MainAxisSize.min,
              children: <Widget>[
                Wrap(
                  spacing: 6,
                  runSpacing: 4,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  children: <Widget>[
                    Semantics(
                      header: true,
                      child: Text(
                        'Next-Gen Vision Studio',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          color: textColor,
                          fontWeight: FontWeight.w700,
                          fontSize: 12,
                        ),
                      ),
                    ),
                    Container(
                      key: const ValueKey<String>('nextgen_vision_runtime_badge'),
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                      decoration: BoxDecoration(
                        borderRadius: BorderRadius.circular(999),
                        border: Border.all(color: accentColor),
                      ),
                      child: Text(
                        isNative ? 'Native FFI' : 'Preview Mode',
                        style: TextStyle(color: textColor, fontSize: 10, fontWeight: FontWeight.w600),
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 8),
                _buildCineFocusSection(compact, textColor, mutedColor, accentColor),
                const SizedBox(height: 8),
                NextGenCineFocusRackSection(
                  engine: widget.engine,
                  compact: compact,
                  textColor: textColor,
                  mutedColor: mutedColor,
                  borderColor: borderColor,
                  accentColor: accentColor,
                  onStatus: (String msg) => setState(() => _statusLine = msg),
                ),
                const SizedBox(height: 8),
                _buildIntelliSearchSection(compact, textColor, accentColor),
                const SizedBox(height: 8),
                NextGenSemanticBrollPlanSection(engine: widget.engine, compact: compact, textColor: textColor, mutedColor: mutedColor, borderColor: borderColor, accentColor: accentColor, onStatus: (String msg) => setState(() => _statusLine = msg)),
                const SizedBox(height: 8),
                _buildPromptMaskSection(compact, textColor, borderColor, accentColor),
                const SizedBox(height: 8),
                NextGenPromptMaskTrackSection(
                  engine: widget.engine,
                  compact: compact,
                  textColor: textColor,
                  mutedColor: mutedColor,
                  borderColor: borderColor,
                  accentColor: accentColor,
                  onStatus: (String msg) => setState(() => _statusLine = msg),
                ),
                const SizedBox(height: 8),
                NextGenOnnxPipelineSection(engine: widget.engine, compact: compact, textColor: textColor, mutedColor: mutedColor, borderColor: borderColor, accentColor: accentColor, onStatus: (String msg) => setState(() => _statusLine = msg)),
                const SizedBox(height: 8),
                NextGenMaskCompositeSection(engine: widget.engine, compact: compact, textColor: textColor, mutedColor: mutedColor, borderColor: borderColor, accentColor: accentColor, onStatus: (String msg) => setState(() => _statusLine = msg)),
                const SizedBox(height: 6),
                Semantics(
                  liveRegion: true,
                  child: Text(
                    _statusLine,
                    key: const ValueKey<String>('nextgen_vision_status_text'),
                    style: TextStyle(color: mutedColor, fontSize: 11),
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
          );
        },
      ),
    );
  }

  Widget _buildCineFocusSection(
    bool compact,
    Color textColor,
    Color mutedColor,
    Color accentColor,
  ) {
    final Widget sliderBlock = Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Text(
          'Focus: ${_focusDepth.toStringAsFixed(2)} | f/${_apertureFstop.toStringAsFixed(1)} | CoC ${_maxCocPx.round()}px',
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(color: textColor, fontSize: 11),
        ),
        Semantics(
          label: 'CineFocus focal depth',
          child: Slider(
            key: const ValueKey<String>('cine_focus_depth_slider'),
            value: _focusDepth,
            min: 0.05,
            max: 0.95,
            label: _focusDepth.toStringAsFixed(2),
            semanticFormatterCallback: (double v) => 'Depth ${(v * 100).round()} percent',
            onChanged: (double v) => setState(() => _focusDepth = v),
          ),
        ),
        Wrap(
          spacing: 4,
          runSpacing: 4,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: <Widget>[
            for (final double f in _fStops)
              ChoiceChip(
                key: ValueKey<String>('cine_fstop_${f.toStringAsFixed(1)}'),
                label: Text('f/${f.toStringAsFixed(1)}', style: const TextStyle(fontSize: 10)),
                selected: (_apertureFstop - f).abs() < 0.05,
                onSelected: (_) => setState(() => _apertureFstop = f),
              ),
            FilterChip(
              key: const ValueKey<String>('cine_bypass_chip'),
              label: Text('Bypass', style: TextStyle(color: textColor, fontSize: 10)),
              selected: _cineBypass,
              onSelected: (bool v) => setState(() => _cineBypass = v),
            ),
            IconButton(
              key: const ValueKey<String>('cine_coc_inc_btn'),
              tooltip: 'Increase bokeh radius',
              iconSize: 16,
              visualDensity: VisualDensity.compact,
              onPressed: () => setState(() => _maxCocPx = (_maxCocPx + 4).clamp(4.0, 32.0)),
              icon: Icon(Icons.blur_on_rounded, color: accentColor),
            ),
          ],
        ),
      ],
    );
    final Widget runBtn = Tooltip(
      message: 'Evaluate CineFocus depth-of-field rack focus',
      child: ElevatedButton(
        key: const ValueKey<String>('run_cine_focus_btn'),
        onPressed: _runCineFocus,
        child: const Text('CineFocus', style: TextStyle(fontSize: 11)),
      ),
    );
    if (compact) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[sliderBlock, const SizedBox(height: 4), runBtn],
      );
    }
    return Row(
      crossAxisAlignment: CrossAxisAlignment.center,
      children: <Widget>[Expanded(child: sliderBlock), const SizedBox(width: 6), runBtn],
    );
  }

  Widget _buildIntelliSearchSection(bool compact, Color textColor, Color accentColor) {
    final Widget field = TextField(
      key: const ValueKey<String>('intelli_search_query_field'),
      controller: _queryController,
      onSubmitted: (_) => _runIntelliSearch(),
      style: TextStyle(color: textColor, fontSize: 11),
      decoration: const InputDecoration(
        isDense: true,
        labelText: 'IntelliSearch query',
        hintText: 'Search clips by scene or dialogue...',
        border: OutlineInputBorder(),
      ),
    );
    final Widget runBtn = Tooltip(
      message: 'Run local Hybrid RRF semantic media search',
      child: ElevatedButton(
        key: const ValueKey<String>('run_intelli_search_btn'),
        onPressed: _runIntelliSearch,
        child: const Text('IntelliSearch', style: TextStyle(fontSize: 11)),
      ),
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        if (compact) ...<Widget>[field, const SizedBox(height: 4), runBtn] else Row(
          children: <Widget>[Expanded(child: field), const SizedBox(width: 6), runBtn],
        ),
        const SizedBox(height: 4),
        Wrap(
          spacing: 4,
          runSpacing: 4,
          children: <Widget>[
            for (final String mode in _searchModes)
              ChoiceChip(
                key: ValueKey<String>('intelli_mode_$mode'),
                label: Text(mode, style: const TextStyle(fontSize: 10)),
                selected: _searchMode == mode,
                onSelected: (_) => setState(() => _searchMode = mode),
              ),
            FilterChip(
              key: const ValueKey<String>('intelli_patch_chip'),
              label: Text('B-Roll Patch', style: TextStyle(color: textColor, fontSize: 10)),
              selected: _includeDryRunPatch,
              onSelected: (bool v) => setState(() => _includeDryRunPatch = v),
            ),
          ],
        ),
      ],
    );
  }

  Widget _buildPromptMaskSection(
    bool compact,
    Color textColor,
    Color borderColor,
    Color accentColor,
  ) {
    final Widget pad = Semantics(
      label: 'Prompt-to-Mask target point canvas, currently '
          '${(_maskPointX * 100).round()} percent by ${(_maskPointY * 100).round()} percent',
      child: LayoutBuilder(
        builder: (BuildContext context, BoxConstraints c) {
          final double w = c.maxWidth.clamp(64.0, 220.0);
          const double h = 52.0;
          return GestureDetector(
            key: const ValueKey<String>('prompt_mask_tap_canvas'),
            onTapDown: (TapDownDetails d) {
              setState(() {
                _maskPointX = (d.localPosition.dx / w).clamp(0.05, 0.95);
                _maskPointY = (d.localPosition.dy / h).clamp(0.05, 0.95);
              });
            },
            child: Container(
              width: w,
              height: h,
              decoration: BoxDecoration(
                borderRadius: BorderRadius.circular(8),
                border: Border.all(color: borderColor),
              ),
              child: Stack(
                children: <Widget>[
                  Positioned(
                    left: (_maskPointX * w - 6).clamp(0.0, w - 12),
                    top: (_maskPointY * h - 6).clamp(0.0, h - 12),
                    child: Container(
                      width: 12,
                      height: 12,
                      decoration: BoxDecoration(
                        shape: BoxShape.circle,
                        border: Border.all(color: accentColor, width: 2),
                      ),
                    ),
                  ),
                  Align(
                    alignment: AlignmentDirectional.bottomEnd,
                    child: Padding(
                      padding: const EdgeInsetsDirectional.only(end: 4, bottom: 2),
                      child: Text(
                        '${(_maskPointX * 100).round()}%,${(_maskPointY * 100).round()}% · ${_maskFrames}f',
                        style: TextStyle(color: textColor, fontSize: 9.5),
                      ),
                    ),
                  ),
                ],
              ),
            ),
          );
        },
      ),
    );
    final Widget controls = Wrap(
      spacing: 4,
      runSpacing: 4,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: <Widget>[
        IconButton(
          key: const ValueKey<String>('prompt_mask_frames_inc_btn'),
          tooltip: 'Cycle mask propagation frames',
          iconSize: 16,
          visualDensity: VisualDensity.compact,
          onPressed: () => setState(() => _maskFrames = _maskFrames >= 8 ? 1 : _maskFrames + 1),
          icon: Icon(Icons.burst_mode_rounded, color: accentColor),
        ),
        Tooltip(
          message: 'Run Prompt-to-Mask segmentation and optical-flow propagation',
          child: ElevatedButton(
            key: const ValueKey<String>('run_prompt_mask_btn'),
            onPressed: _runPromptToMask,
            child: const Text('Prompt-to-Mask', style: TextStyle(fontSize: 11)),
          ),
        ),
      ],
    );
    if (compact) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[pad, const SizedBox(height: 4), controls],
      );
    }
    return Row(
      children: <Widget>[Expanded(child: pad), const SizedBox(width: 6), controls],
    );
  }
}
