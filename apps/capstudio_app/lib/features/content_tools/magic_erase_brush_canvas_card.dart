// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';

/// Immutable normalized brush stroke recorded on [MagicEraseBrushCanvasCard].
class NormalizedBrushStroke {
  const NormalizedBrushStroke({
    required this.points,
    required this.radiusNorm,
    this.isEraser = false,
  });

  final List<Offset> points;
  final double radiusNorm;
  final bool isEraser;

  Map<String, Object?> toFfiJson() => <String, Object?>{
        'points': points
            .map((Offset p) => <double>[p.dx, p.dy])
            .toList(growable: false),
        'radius_norm': radiusNorm,
        'is_eraser': isEraser,
      };
}

/// Interactive Magic Erase Brush Canvas + M31 Vision FX Card (`#120–#124`),
/// 4-viewport zero-overflow and Arabic RTL safe.
class MagicEraseBrushCanvasCard extends StatefulWidget {
  const MagicEraseBrushCanvasCard({
    super.key,
    required this.engine,
    required this.localeCode,
  });

  final CapStudioEngineService engine;
  final String localeCode;

  @override
  State<MagicEraseBrushCanvasCard> createState() =>
      _MagicEraseBrushCanvasCardState();
}

class _MagicEraseBrushCanvasCardState extends State<MagicEraseBrushCanvasCard> {
  final List<NormalizedBrushStroke> _strokes = <NormalizedBrushStroke>[];
  List<Offset> _activePoints = <Offset>[];
  double _brushRadiusNorm = 0.08;
  bool _useTemporalNeighbor = true;

  MagicEraseBrushEvalResult? _brushResult;
  BgDepthFxEvalResult? _bgResult;
  FaceRetouchApplyResult? _faceResult;
  OneEuroReframeTrackResult? _reframeResult;
  VisionRegistryProbeResult? _regResult;

  Offset _normalize(Offset local, Size size) {
    final double w = size.width <= 0 ? 1.0 : size.width;
    final double h = size.height <= 0 ? 1.0 : size.height;
    return Offset(
      (local.dx / w).clamp(0.0, 1.0),
      (local.dy / h).clamp(0.0, 1.0),
    );
  }

  void _startStroke(Offset local, Size size) {
    setState(() {
      _activePoints = <Offset>[_normalize(local, size)];
    });
  }

  void _appendStroke(Offset local, Size size) {
    if (_activePoints.isEmpty) {
      _startStroke(local, size);
      return;
    }
    setState(() {
      _activePoints = <Offset>[..._activePoints, _normalize(local, size)];
    });
  }

  void _endStroke() {
    if (_activePoints.isEmpty) {
      return;
    }
    setState(() {
      _strokes.add(
        NormalizedBrushStroke(
          points: List<Offset>.unmodifiable(_activePoints),
          radiusNorm: _brushRadiusNorm,
        ),
      );
      _activePoints = <Offset>[];
    });
  }

  void _undoStroke() {
    if (_strokes.isEmpty) {
      return;
    }
    setState(() => _strokes.removeLast());
  }

  void _clearStrokes() {
    setState(() {
      _strokes.clear();
      _activePoints = <Offset>[];
      _brushResult = null;
    });
  }

  void _applyBrushErase() {
    final List<Map<String, Object?>> payload = _strokes.isNotEmpty
        ? _strokes.map((NormalizedBrushStroke s) => s.toFfiJson()).toList()
        : <Map<String, Object?>>[
            NormalizedBrushStroke(
              points: const <Offset>[Offset(0.35, 0.50), Offset(0.65, 0.50)],
              radiusNorm: _brushRadiusNorm,
            ).toFfiJson(),
          ];
    final MagicEraseBrushEvalResult res =
        widget.engine.evaluateMagicEraseBrushMask(
      strokes: payload,
      useTemporalNeighbor: _useTemporalNeighbor,
    );
    setState(() => _brushResult = res);
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final ThemeData theme = Theme.of(context);
    final List<NormalizedBrushStroke> previewStrokes = <NormalizedBrushStroke>[
      ..._strokes,
      if (_activePoints.isNotEmpty)
        NormalizedBrushStroke(
          points: _activePoints,
          radiusNorm: _brushRadiusNorm,
        ),
    ];

    return Card(
      key: const Key('m31_magic_erase_brush_card'),
      child: Padding(
        padding: const EdgeInsets.all(10),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          mainAxisSize: MainAxisSize.min,
          children: <Widget>[
            Text(
              l10n.t('m31_brush_title'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.titleSmall,
            ),
            const SizedBox(height: 4),
            Text(
              l10n.t('m31_brush_sub'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.bodySmall,
            ),
            const SizedBox(height: 8),
            SizedBox(
              height: 112,
              child: LayoutBuilder(
                builder: (BuildContext ctx, BoxConstraints constraints) {
                  final Size canvasSize = Size(
                    constraints.maxWidth.isFinite ? constraints.maxWidth : 200,
                    112,
                  );
                  return ClipRRect(
                    borderRadius: BorderRadius.circular(10),
                    child: GestureDetector(
                      key: const Key('m31_brush_canvas_gesture'),
                      onPanStart: (DragStartDetails d) =>
                          _startStroke(d.localPosition, canvasSize),
                      onPanUpdate: (DragUpdateDetails d) =>
                          _appendStroke(d.localPosition, canvasSize),
                      onPanEnd: (_) => _endStroke(),
                      child: RepaintBoundary(
                        child: CustomPaint(
                          key: const Key('m31_brush_canvas_painter'),
                          size: canvasSize,
                          painter: _MagicEraseBrushPainter(
                            strokes: previewStrokes,
                            strokeColor: theme.colorScheme.primary,
                            surfaceColor: theme.colorScheme.surfaceContainerHighest,
                          ),
                        ),
                      ),
                    ),
                  );
                },
              ),
            ),
            const SizedBox(height: 6),
            Text(
              '${l10n.t('m31_brush_size')}: '
              '${(_brushRadiusNorm * 100).round()}% · '
              '${_strokes.length} strokes',
              key: const Key('m31_brush_stroke_counter'),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.labelSmall,
            ),
            Slider(
              key: const Key('m31_brush_radius_slider'),
              value: _brushRadiusNorm,
              min: 0.02,
              max: 0.20,
              onChanged: (double v) => setState(() => _brushRadiusNorm = v),
            ),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                OutlinedButton(
                  key: const Key('m31_brush_undo_btn'),
                  onPressed: _strokes.isEmpty ? null : _undoStroke,
                  child: Text(l10n.t('m31_undo_stroke')),
                ),
                OutlinedButton(
                  key: const Key('m31_brush_clear_btn'),
                  onPressed: _strokes.isEmpty ? null : _clearStrokes,
                  child: Text(l10n.t('m31_clear_strokes')),
                ),
                FilterChip(
                  label: const Text('Temporal'),
                  selected: _useTemporalNeighbor,
                  onSelected: (bool v) =>
                      setState(() => _useTemporalNeighbor = v),
                ),
                FilledButton(
                  key: const Key('m31_apply_brush_btn'),
                  onPressed: _applyBrushErase,
                  child: Text(l10n.t('m31_apply_erase')),
                ),
              ],
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                FilledButton.tonal(
                  key: const Key('m31_run_bg_bokeh_btn'),
                  onPressed: () => setState(
                    () => _bgResult = widget.engine.evaluateBgDepthFx(),
                  ),
                  child: Text(l10n.t('m31_run_bg_bokeh')),
                ),
                FilledButton.tonal(
                  key: const Key('m31_run_face_retouch_btn'),
                  onPressed: () => setState(
                    () => _faceResult = widget.engine.applyFaceRetouch(),
                  ),
                  child: Text(l10n.t('m31_run_face_retouch')),
                ),
                FilledButton.tonal(
                  key: const Key('m31_run_reframe_btn'),
                  onPressed: () => setState(
                    () => _reframeResult = widget.engine.trackOneEuroReframe(),
                  ),
                  child: Text(l10n.t('m31_run_reframe')),
                ),
                FilledButton.tonal(
                  key: const Key('m31_run_vision_reg_btn'),
                  onPressed: () => setState(
                    () => _regResult = widget.engine.probeVisionModelRegistry(),
                  ),
                  child: Text(l10n.t('m31_run_vision_reg')),
                ),
              ],
            ),
            if (_brushResult != null)
              Padding(
                padding: const EdgeInsets.only(top: 6),
                child: Text(
                  'Brush: ${_brushResult!.strokeCount} strokes · '
                  '${_brushResult!.maskedPixels}px mask · '
                  '${_brushResult!.temporalFilledPixels}px temporal',
                  key: const Key('m31_brush_telemetry'),
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: theme.textTheme.bodySmall,
                ),
              ),
            if (_bgResult != null)
              Text(
                'Bokeh: ${_bgResult!.uniformBytes}B WGSL · '
                '${_bgResult!.edgePixels}px edges · '
                'CoC ${_bgResult!.meanBgCocPx.toStringAsFixed(1)}px',
                key: const Key('m31_bg_telemetry'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: theme.textTheme.bodySmall,
              ),
            if (_faceResult != null)
              Text(
                'Retouch: ${_faceResult!.retouchedPixels}px · '
                'Texture ${(_faceResult!.texturePreserveAlpha * 100).round()}%',
                key: const Key('m31_face_telemetry'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: theme.textTheme.bodySmall,
              ),
            if (_reframeResult != null)
              Text(
                'Reframe 9:16: ${_reframeResult!.cropWidth}x'
                '${_reframeResult!.cropHeight} · '
                '${_reframeResult!.shotSnaps} snaps',
                key: const Key('m31_reframe_telemetry'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: theme.textTheme.bodySmall,
              ),
            if (_regResult != null)
              Text(
                'Vision ONNX: ${_regResult!.registeredCount} safe models · '
                '<=${_regResult!.mobileCeilingMb} MiB',
                key: const Key('m31_reg_telemetry'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: theme.textTheme.bodySmall,
              ),
          ],
        ),
      ),
    );
  }
}

class _MagicEraseBrushPainter extends CustomPainter {
  const _MagicEraseBrushPainter({
    required this.strokes,
    required this.strokeColor,
    required this.surfaceColor,
  });

  final List<NormalizedBrushStroke> strokes;
  final Color strokeColor;
  final Color surfaceColor;

  @override
  void paint(Canvas canvas, Size size) {
    final Paint bgPaint = Paint()..color = surfaceColor;
    canvas.drawRect(Offset.zero & size, bgPaint);

    final double minDim = size.width < size.height ? size.width : size.height;
    for (final NormalizedBrushStroke stroke in strokes) {
      if (stroke.points.isEmpty) {
        continue;
      }
      final Paint p = Paint()
        ..color = strokeColor.withValues(alpha: 0.65)
        ..strokeWidth = (stroke.radiusNorm * minDim * 2.0).clamp(3.0, 48.0)
        ..strokeCap = StrokeCap.round
        ..strokeJoin = StrokeJoin.round
        ..style = PaintingStyle.stroke;
      if (stroke.points.length == 1) {
        final Offset c = Offset(
          stroke.points.first.dx * size.width,
          stroke.points.first.dy * size.height,
        );
        canvas.drawCircle(c, p.strokeWidth * 0.5, p..style = PaintingStyle.fill);
        continue;
      }
      final Path path = Path();
      final Offset first = stroke.points.first;
      path.moveTo(first.dx * size.width, first.dy * size.height);
      for (int i = 1; i < stroke.points.length; i++) {
        final Offset pt = stroke.points[i];
        path.lineTo(pt.dx * size.width, pt.dy * size.height);
      }
      canvas.drawPath(path, p);
    }
  }

  @override
  bool shouldRepaint(covariant _MagicEraseBrushPainter oldDelegate) =>
      oldDelegate.strokes != strokes ||
      oldDelegate.strokeColor != strokeColor ||
      oldDelegate.surfaceColor != surfaceColor;
}
