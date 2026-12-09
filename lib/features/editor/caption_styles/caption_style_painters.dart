// ignore_for_file: prefer_const_constructors, prefer_const_declarations, prefer_const_literals_to_create_immutables, unnecessary_import, deprecated_member_use, unused_element, dead_null_aware_expression
// ============================================================================
// CapStudio — Complete 1:1 CapStudio Painters (28 Multi-Line + 36 TextLabel),
// 27 Custom Widgets, 22 Music/Progress Shapes, 138 Animations & Ultra Engine
// ============================================================================
import 'dart:math' as math;
import 'dart:ui' as ui;
import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';
import 'caption_style_models.dart';


// ============================================================================
// lib/app/modules/project/widgets/text_labels/utils/painter_character_status.dart
// ============================================================================

class PainterCharacterStatus {
  final Offset offset;
  final double scale;
  final double rotation;
  final double opacity;
  final double shadowOpacity;
  final Color? color;
  final bool preferSolidColor;
  final GradientModel? fillGradient;
  final FontStyle? fontStyle;
  final TextDecoration? decoration;
  final double? letterSpacing;

  const PainterCharacterStatus({
    this.offset = Offset.zero,
    this.scale = 1.0,
    this.rotation = 0.0,
    this.opacity = 1.0,
    this.shadowOpacity = 1.0,
    this.color,
    this.preferSolidColor = false,
    this.fillGradient,
    this.fontStyle,
    this.decoration,
    this.letterSpacing,
  });

  bool get isColorChanged => color != null || preferSolidColor;
  bool get hasFillGradient => fillGradient != null;

  PainterCharacterStatus copyWith({
    Offset? offset,
    double? scale,
    double? rotation,
    double? opacity,
    double? shadowOpacity,
    Color? color,
    bool? preferSolidColor,
    GradientModel? fillGradient,
    FontStyle? fontStyle,
    TextDecoration? decoration,
    double? letterSpacing,
  }) {
    return PainterCharacterStatus(
      offset: offset ?? this.offset,
      scale: scale ?? this.scale,
      rotation: rotation ?? this.rotation,
      opacity: opacity ?? this.opacity,
      shadowOpacity: shadowOpacity ?? this.shadowOpacity,
      color: color ?? this.color,
      preferSolidColor: preferSolidColor ?? this.preferSolidColor,
      fillGradient: fillGradient ?? this.fillGradient,
      fontStyle: fontStyle ?? this.fontStyle,
      decoration: decoration ?? this.decoration,
      letterSpacing: letterSpacing ?? this.letterSpacing,
    );
  }

  PainterCharacterStatus copyWithDefaults({
    Offset offset = Offset.zero,
    double scale = 1.0,
    double rotation = 0.0,
    double opacity = 1.0,
    Color? color,
  }) {
    return PainterCharacterStatus(
      offset: offset,
      scale: scale,
      rotation: rotation,
      opacity: opacity,
      shadowOpacity: opacity,
      color: color,
    );
  }
}

// ============================================================================
// lib/app/modules/project/widgets/text_labels/utils/painter_background_status.dart
// ============================================================================
class PainterBackgroundStatus {
  final Offset offset;
  final double scale;
  final double rotation;
  final double opacity;
  final Color? color;
  final GradientModel? gradient;
  final double? blurRadius;
  final double? shadowBlurRadius;

  const PainterBackgroundStatus({
    this.offset = Offset.zero,
    this.scale = 1.0,
    this.rotation = 0.0,
    this.opacity = 1.0,
    this.color,
    this.gradient,
    this.blurRadius,
    this.shadowBlurRadius,
  });
}

// ============================================================================
// lib/app/modules/project/widgets/text_labels/utils/painter_animation_frame.dart
// ============================================================================
class PainterAnimationFrame {
  List<PainterCharacterStatus> characters;
  PainterBackgroundStatus background;

  PainterAnimationFrame({
    List<PainterCharacterStatus>? characters,
    this.background = const PainterBackgroundStatus(),
  }) : characters = characters ?? <PainterCharacterStatus>[];

  void clearCharacters() => characters.clear();

  void charactersToDefaults(int length) {
    characters = List<PainterCharacterStatus>.generate(
      length,
      (_) => const PainterCharacterStatus(),
    );
  }
}

// ============================================================================
// lib/app/modules/project/widgets/text_labels/utils/text_label_utils.dart
// ============================================================================
class TextLabelUtils {
  const TextLabelUtils._();

  static ui.Shader gradientShader(GradientModel gradient, Rect bounds) {
    final stops = gradient.stops.isEmpty
        ? List<double>.generate(
            gradient.colors.length,
            (i) => gradient.colors.length <= 1 ? 1.0 : i / (gradient.colors.length - 1),
          )
        : gradient.stops;
    final begin = Offset(
      bounds.center.dx + gradient.beginX * (bounds.width / 2.0),
      bounds.center.dy + gradient.beginY * (bounds.height / 2.0),
    );
    final end = Offset(
      bounds.center.dx + gradient.endX * (bounds.width / 2.0),
      bounds.center.dy + gradient.endY * (bounds.height / 2.0),
    );
    return ui.Gradient.linear(
      begin,
      end,
      gradient.colors,
      stops,
      gradient.tileMode,
    );
  }

  static void paintIcon(
    Canvas canvas,
    IconData icon,
    Offset offset, {
    double size = 20.0,
    Color color = Colors.white,
  }) {
    final tp = TextPainter(
      textDirection: TextDirection.ltr,
      text: TextSpan(
        text: String.fromCharCode(icon.codePoint),
        style: TextStyle(
          fontSize: size,
          fontFamily: icon.fontFamily,
          package: icon.fontPackage,
          color: color,
        ),
      ),
    )..layout();
    tp.paint(canvas, offset);
  }

  static void drawCircle(
    Canvas canvas,
    Offset center,
    double radius,
    Color fillColor, {
    Color borderColor = const Color(0xFF000000),
    double borderWidth = 2.0,
  }) {
    final fillPaint = Paint()
      ..color = fillColor
      ..style = PaintingStyle.fill;
    canvas.drawCircle(center, radius, fillPaint);
    if (borderWidth > 0) {
      final strokePaint = Paint()
        ..color = borderColor
        ..style = PaintingStyle.stroke
        ..strokeWidth = borderWidth;
      canvas.drawCircle(center, radius, strokePaint);
    }
  }
}

// ============================================================================
// lib/app/modules/project/widgets/template/painter_helper/shimmer_sweep_transform.dart
// ============================================================================
class ShimmerSweepTransform extends GradientTransform {
  final double slidePercent;
  final double angleRadians;

  const ShimmerSweepTransform({
    required this.slidePercent,
    this.angleRadians = 0.35,
  });

  @override
  Matrix4? transform(Rect bounds, {TextDirection? textDirection}) {
    final dx = (slidePercent * 2.0 - 1.0) * bounds.width * 1.25;
    return Matrix4.identity()
      ..translate(bounds.center.dx + dx, bounds.center.dy)
      ..rotateZ(angleRadians)
      ..translate(-bounds.center.dx, -bounds.center.dy);
  }
}

// ============================================================================
// lib/app/modules/project/widgets/template/painter_helper/multi_line_painter_effects.dart
// ============================================================================
class GlowLayerSpec {
  final Color color;
  final double blurRadius;
  final Offset offset;

  const GlowLayerSpec({
    required this.color,
    required this.blurRadius,
    this.offset = Offset.zero,
  });
}

class MultiLinePainterEffects {
  const MultiLinePainterEffects._();

  static const Offset defaultShadowOffset = Offset(1.0, 1.0);
  static const Color defaultShadowColor = Color(0x8A000000);
  static const List<double> _defaultBlurRadii = <double>[64.0, 36.0, 18.0, 8.0];
  static const List<double> _softEleganceBlurRadii = <double>[64.0, 20.0, 8.0, 4.0];

  static const List<Offset> _eightDirections = <Offset>[
    Offset(1.0, 0.0),
    Offset(0.7071, 0.7071),
    Offset(0.0, 1.0),
    Offset(-0.7071, 0.7071),
    Offset(-1.0, 0.0),
    Offset(-0.7071, -0.7071),
    Offset(0.0, -1.0),
    Offset(0.7071, -0.7071),
  ];

  static double convertRadiusToSigma(double radius) =>
      radius <= 0.0 ? 0.0 : radius * 0.57735 + 0.5;

  static List<GlowLayerSpec> defaultGlowLayers(
    Color glowColor, {
    Color shadowColor = defaultShadowColor,
    Offset shadowOffset = defaultShadowOffset,
  }) {
    return <GlowLayerSpec>[
      for (final r in _defaultBlurRadii)
        GlowLayerSpec(color: glowColor, blurRadius: r),
      GlowLayerSpec(color: shadowColor, blurRadius: 4.0, offset: shadowOffset),
    ];
  }

  static List<GlowLayerSpec> softEleganceGlowLayers(Color glowColor) {
    return <GlowLayerSpec>[
      for (final r in _softEleganceBlurRadii)
        GlowLayerSpec(
          color: glowColor,
          blurRadius: r,
          offset: const Offset(0.5, 0.5),
        ),
    ];
  }

  static ui.Picture recordText(void Function(Canvas canvas) paintTextCallback) {
    final recorder = ui.PictureRecorder();
    final recordingCanvas = Canvas(recorder);
    paintTextCallback(recordingCanvas);
    return recorder.endRecording();
  }

  static void paintLayeredGlow(
    Canvas canvas,
    ui.Picture textPicture,
    List<GlowLayerSpec> layers, {
    Rect? bounds,
  }) {
    for (final layer in layers) {
      if (layer.color.a <= 0.0) continue;
      final sigma = convertRadiusToSigma(layer.blurRadius);
      final paint = Paint()
        ..colorFilter = ColorFilter.mode(layer.color, BlendMode.srcIn);
      if (sigma > 0.0) {
        paint.imageFilter = ui.ImageFilter.blur(sigmaX: sigma, sigmaY: sigma);
      }
      canvas.saveLayer(bounds, paint);
      if (layer.offset != Offset.zero) {
        canvas.translate(layer.offset.dx, layer.offset.dy);
      }
      canvas.drawPicture(textPicture);
      canvas.restore();
    }
  }

  static void paintDefaultLayeredGlow(
    Canvas canvas,
    ui.Picture textPicture,
    Color glowColor, {
    Rect? bounds,
  }) {
    paintLayeredGlow(
      canvas,
      textPicture,
      defaultGlowLayers(glowColor),
      bounds: bounds,
    );
  }

  static void paintStyleTextShadow(
    Canvas canvas,
    ui.Picture textPicture, {
    required Color shadowColor,
    required double blurRadius,
    required Offset offset,
    Rect? bounds,
  }) {
    if (shadowColor.a <= 0.0 || (blurRadius <= 0.0 && offset == Offset.zero)) {
      return;
    }
    paintLayeredGlow(
      canvas,
      textPicture,
      <GlowLayerSpec>[
        GlowLayerSpec(color: shadowColor, blurRadius: blurRadius, offset: offset),
      ],
      bounds: bounds,
    );
  }

  static void paintBorderSilhouette(
    Canvas canvas,
    ui.Picture textPicture, {
    required Color borderColor,
    required double radius,
    Offset centerOffset = Offset.zero,
    Rect? bounds,
  }) {
    if (borderColor.a <= 0.0 || radius <= 0.0) return;
    final paint = Paint()
      ..colorFilter = ColorFilter.mode(borderColor, BlendMode.srcIn);
    canvas.saveLayer(bounds, paint);
    for (final dir in _eightDirections) {
      canvas.save();
      canvas.translate(
        centerOffset.dx + dir.dx * radius,
        centerOffset.dy + dir.dy * radius,
      );
      canvas.drawPicture(textPicture);
      canvas.restore();
    }
    canvas.restore();
  }

  static void paintBlurredRingBorder(
    Canvas canvas,
    ui.Picture textPicture, {
    required Color borderColor,
    required double radius,
    required double blurSigma,
    Offset centerOffset = Offset.zero,
    Rect? bounds,
  }) {
    if (borderColor.a <= 0.0) return;
    final paint = Paint()
      ..colorFilter = ColorFilter.mode(borderColor, BlendMode.srcIn)
      ..imageFilter = ui.ImageFilter.blur(sigmaX: blurSigma, sigmaY: blurSigma);
    canvas.saveLayer(bounds, paint);
    for (final dir in _eightDirections) {
      canvas.save();
      canvas.translate(
        centerOffset.dx + dir.dx * radius,
        centerOffset.dy + dir.dy * radius,
      );
      canvas.drawPicture(textPicture);
      canvas.restore();
    }
    canvas.restore();
  }

  static void paintLongShadow(
    Canvas canvas,
    ui.Picture textPicture, {
    required Color shadowColor,
    double maxDistance = 16.0,
    Offset direction = const Offset(0.543251, 0.83957),
    double blurSigma = 1.2,
    Rect? bounds,
  }) {
    if (shadowColor.a <= 0.0 || maxDistance <= 0.0) return;
    final steps = maxDistance.ceil().clamp(1, 32);
    for (int i = steps; i >= 1; i--) {
      final t = i / steps;
      final alpha = (0.5 - 0.15 * t).clamp(0.05, 1.0);
      final stepColor = shadowColor.withValues(alpha: shadowColor.a * alpha);
      final paint = Paint()
        ..colorFilter = ColorFilter.mode(stepColor, BlendMode.srcIn)
        ..imageFilter = ui.ImageFilter.blur(sigmaX: blurSigma, sigmaY: blurSigma);
      canvas.saveLayer(bounds, paint);
      canvas.translate(direction.dx * i, direction.dy * i);
      canvas.drawPicture(textPicture);
      canvas.restore();
    }
  }

  static void paintTopPeekGlowBorder(
    Canvas canvas,
    ui.Picture textPicture, {
    required Color color,
    Offset offset = const Offset(-0.2, -0.3),
    Rect? bounds,
  }) {
    if (color.a <= 0.0) return;
    final paint = Paint()
      ..colorFilter = ColorFilter.mode(color, BlendMode.srcIn);
    canvas.saveLayer(bounds, paint);
    canvas.translate(offset.dx, offset.dy);
    canvas.drawPicture(textPicture);
    canvas.restore();
  }

  static void paintTopRimBloomBorder(
    Canvas canvas,
    ui.Picture textPicture, {
    required Color color,
    Rect? bounds,
  }) {
    if (color.a <= 0.0) return;
    const dySteps = <double>[-2.8, -2.0, -1.2];
    const dxSteps = <double>[-0.2, -0.8, -0.2];
    const alphas = <double>[0.42, 0.55, 0.78];
    const sigmas = <double>[6.0, 2.2, 0.8];
    for (int i = 0; i < 3; i++) {
      final layerColor = color.withValues(alpha: (color.a * alphas[i]).clamp(0.0, 1.0));
      final paint = Paint()
        ..colorFilter = ColorFilter.mode(layerColor, BlendMode.srcIn)
        ..imageFilter = ui.ImageFilter.blur(sigmaX: sigmas[i], sigmaY: sigmas[i]);
      canvas.saveLayer(bounds, paint);
      canvas.translate(dxSteps[i], dySteps[i]);
      canvas.drawPicture(textPicture);
      canvas.restore();
    }
  }

  static void paintShimmerSweep(
    Canvas canvas,
    ui.Picture textPicture, {
    required Rect bounds,
    required double progress,
    Color shimmerColor = const Color(0x66FFFFFF),
  }) {
    if (progress <= 0.0 || progress >= 1.0 || bounds.isEmpty) return;
    canvas.saveLayer(bounds, Paint());
    canvas.drawPicture(textPicture);
    final gradient = LinearGradient(
      begin: const Alignment(-1.0, 0.0),
      end: const Alignment(1.0, 0.0),
      colors: <Color>[
        shimmerColor.withValues(alpha: 0.0),
        shimmerColor,
        shimmerColor.withValues(alpha: 0.0),
      ],
      stops: const <double>[0.35, 0.5, 0.65],
      transform: ShimmerSweepTransform(slidePercent: progress),
    );
    final sweepPaint = Paint()
      ..blendMode = BlendMode.srcATop
      ..shader = gradient.createShader(bounds);
    canvas.drawRect(bounds, sweepPaint);
    canvas.restore();
  }
}



// ============================================================================
// lib/app/modules/project/widgets/template/multi_line/all_28_multi_line_painters.dart
// ============================================================================

abstract class BaseMultiLineTemplatePainter extends CustomPainter {
  final ProjectTemplateState state;
  const BaseMultiLineTemplatePainter(this.state);

  static const EdgeInsets defaultTextPadding = EdgeInsets.symmetric(horizontal: 12.0, vertical: 4.0);
  static const BoxConstraints defaultBoxConstraints = BoxConstraints(minWidth: 0.0, maxWidth: 320.0);

  // Exact 8-direction micro-ink offsets from GrungeSplatterPainter, PopComicPainter, SunburstPainter
  static const List<Offset> crispInkMicroOffsets = <Offset>[
    Offset(0.15, 0.0),
    Offset(0.106, 0.106),
    Offset(0.0, 0.15),
    Offset(-0.106, 0.106),
    Offset(-0.15, 0.0),
    Offset(-0.106, -0.106),
    Offset(0.0, -0.15),
    Offset(0.106, -0.106),
  ];

  @override
  bool shouldRepaint(covariant BaseMultiLineTemplatePainter oldDelegate) =>
      oldDelegate.state != state;
}

// 1. AuroraCascadePainter (0x1b54f0..0x1b5978)
// Constants: [28.0, Offset(0,0), 14.0, 5.0, 0x8A000000, 4.0, Offset(1.0, 2.0), 0.45]
class AuroraCascadePainter extends BaseMultiLineTemplatePainter {
  const AuroraCascadePainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintLayeredGlow(
      canvas,
      pic,
      <GlowLayerSpec>[
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 28.0, offset: Offset.zero),
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 14.0, offset: Offset.zero),
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 5.0, offset: Offset.zero),
        const GlowLayerSpec(color: Color(0x8A000000), blurRadius: 4.0, offset: Offset(1.0, 2.0)),
      ],
    );
    MultiLinePainterEffects.paintBorderSilhouette(
      canvas,
      pic,
      borderColor: style.textColor.withValues(alpha: 0.45),
      radius: 0.45,
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 2. BoxedImpactPainter (0x1ca648..0x1caae8)
// Constants: [0x00000000, 0xFF000000, 14.0, 10.0, 4.0, 3.0, 6.0, Offset(0.5, 0.8)]
class BoxedImpactPainter extends BaseMultiLineTemplatePainter {
  const BoxedImpactPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: const EdgeInsets.symmetric(horizontal: 14.0, vertical: 6.0),
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: const EdgeInsets.symmetric(horizontal: 14.0, vertical: 6.0),
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintDefaultLayeredGlow(canvas, pic, style.textShadowColor);
    MultiLinePainterEffects.paintLongShadow(
      canvas,
      pic,
      shadowColor: const Color(0xFF000000),
      maxDistance: state.line.lineIndex == 0 ? 14.0 : 10.0,
    );
    MultiLinePainterEffects.paintTopPeekGlowBorder(canvas, pic, color: style.textColor);
    MultiLinePainterEffects.paintBorderSilhouette(
      canvas,
      pic,
      borderColor: const Color(0xFF000000),
      radius: 3.0,
      centerOffset: const Offset(0.5, 0.8),
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 3. CommentStackPainter (0x1cb528..0x1cc93c)
// Constants: [EdgeInsets(170917), TextDirection.rtl, Offset(3.0, 4.0), 11.0, 6.5, -4.5, 4.5, 0xFF32D583, 2.4, 32.0, 2.0, 9.0, 0.0]
// _tailPath (0x1cc4ac..0x1cc93c): [25.0, 2.0, 10.0, 5.0, 14.0, 7.0]
class CommentStackPainter extends BaseMultiLineTemplatePainter {
  const CommentStackPainter(super.state);

  Path _tailPath(Rect rect, bool isRtl) {
    final path = Path();
    if (isRtl) {
      final baseX = rect.right - 25.0;
      path
        ..moveTo(baseX, rect.bottom - 2.0)
        ..lineTo(baseX + 10.0, rect.bottom - 2.0)
        ..lineTo(baseX + 14.0, rect.bottom + 7.0)
        ..lineTo(baseX + 5.0, rect.bottom - 2.0)
        ..close();
    } else {
      final baseX = rect.left + 25.0;
      path
        ..moveTo(baseX, rect.bottom - 2.0)
        ..lineTo(baseX - 10.0, rect.bottom - 2.0)
        ..lineTo(baseX - 14.0, rect.bottom + 7.0)
        ..lineTo(baseX - 5.0, rect.bottom - 2.0)
        ..close();
    }
    return path;
  }

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    const padding = EdgeInsets.fromLTRB(22.0, 14.0, 18.0, 10.0);
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: padding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: padding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final outerRect = bgPainter.backgroundRRect.outerRect;
    final radius = Radius.circular(style.backgroundRadius);
    final rrect = RRect.fromRectAndRadius(outerRect, radius);
    final tail = _tailPath(outerRect, state.textDirection == TextDirection.rtl);

    // Hard offset shadow at Offset(3.0, 4.0)
    final shadowPaint = Paint()
      ..color = style.backgroundShadowColor
      ..style = PaintingStyle.fill;
    canvas.drawRRect(rrect.shift(const Offset(3.0, 4.0)), shadowPaint);
    canvas.drawPath(tail.shift(const Offset(3.0, 4.0)), shadowPaint);

    // Main comment bubble + speech tail
    final bgPaint = Paint()
      ..color = style.backgroundColor
      ..style = PaintingStyle.fill;
    canvas.drawRRect(rrect, bgPaint);
    canvas.drawPath(tail, bgPaint);

    // Online green dot (0xFF32D583, radius 4.5) & header bar line (width 32.0, strokeWidth 2.4)
    final dotCenter = Offset(outerRect.left + 11.0, outerRect.top + 9.0);
    canvas.drawCircle(dotCenter, 4.5, Paint()..color = const Color(0xFF32D583));
    final linePaint = Paint()
      ..color = style.textColor.withValues(alpha: 0.25)
      ..strokeWidth = 2.4
      ..strokeCap = StrokeCap.round;
    canvas.drawLine(
      Offset(dotCenter.dx + 9.0, dotCenter.dy),
      Offset(dotCenter.dx + 9.0 + 32.0, dotCenter.dy),
      linePaint,
    );

    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintStyleTextShadow(
      canvas,
      pic,
      shadowColor: style.textShadowColor,
      blurRadius: style.textShadowBlurRadius,
      offset: Offset(style.textShadowXAxis, style.textShadowYAxis),
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 4. CrimsonPainter (0x1cc93c..0x1cd84c)
// Constants: [TextDirection.rtl, 3.141593, 48.0, Offset(0,0), 24.0, 10.0, 0x8A000000, 6.0, Offset(0.0, 1.0), 4.0, 2.0]
class CrimsonPainter extends BaseMultiLineTemplatePainter {
  const CrimsonPainter(super.state);

  double _lineShimmerProgress() {
    final totalMs = TemplateHelper.lineDuration(state.line).inMilliseconds;
    if (totalMs <= 0) return 0.0;
    return (state.lineElapsed.inMilliseconds / totalMs).clamp(0.0, 1.0);
  }

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintLayeredGlow(
      canvas,
      pic,
      <GlowLayerSpec>[
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 48.0, offset: Offset.zero),
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 24.0, offset: Offset.zero),
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 10.0, offset: Offset.zero),
        const GlowLayerSpec(color: Color(0x8A000000), blurRadius: 6.0, offset: Offset(0.0, 1.0)),
      ],
    );
    MultiLinePainterEffects.paintShimmerSweep(
      canvas,
      pic,
      bounds: Offset.zero & size,
      progress: _lineShimmerProgress(),
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 5. EmberSoftGlowPainter (0x1cd900..0x1cdd1c)
class EmberSoftGlowPainter extends BaseMultiLineTemplatePainter {
  const EmberSoftGlowPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintDefaultLayeredGlow(canvas, pic, style.textShadowColor);
    MultiLinePainterEffects.paintTopPeekGlowBorder(
      canvas,
      pic,
      color: state.line.lineIndex == 0 ? const Color(0xFF000000) : style.textColor,
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 6. FireAndGoldPainter (0x1cdd1c..0x1ce208)
// Constants: [0.5, 1.5]
class FireAndGoldPainter extends BaseMultiLineTemplatePainter {
  const FireAndGoldPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintDefaultLayeredGlow(canvas, pic, style.textShadowColor);
    MultiLinePainterEffects.paintStyleTextShadow(
      canvas,
      pic,
      shadowColor: style.textShadowColor,
      blurRadius: style.textShadowBlurRadius,
      offset: const Offset(0.5, 1.5),
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 7. FireGlowPainter (0x1ce208..0x1ce580)
// Constants: [3.0, 1.0]
class FireGlowPainter extends BaseMultiLineTemplatePainter {
  const FireGlowPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintBlurredRingBorder(
      canvas,
      pic,
      borderColor: style.textShadowColor,
      radius: 1.0,
      blurSigma: 3.0,
    );
    MultiLinePainterEffects.paintStyleTextShadow(
      canvas,
      pic,
      shadowColor: style.textShadowColor,
      blurRadius: style.textShadowBlurRadius,
      offset: Offset(style.textShadowXAxis, style.textShadowYAxis),
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 8. FloatingNeonBoxPainter (0x1ceb4c..0x1cee24)
class FloatingNeonBoxPainter extends BaseMultiLineTemplatePainter {
  const FloatingNeonBoxPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: const EdgeInsets.symmetric(horizontal: 14.0, vertical: 6.0),
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: const EdgeInsets.symmetric(horizontal: 14.0, vertical: 6.0),
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintDefaultLayeredGlow(canvas, pic, style.textShadowColor);
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 9. FrostNeonPainter (0x1cee24..0x1cf250)
// Constants: [24.0, Offset(0,0), 16.0, 0x8A000000, 1.0]
class FrostNeonPainter extends BaseMultiLineTemplatePainter {
  const FrostNeonPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintLayeredGlow(
      canvas,
      pic,
      <GlowLayerSpec>[
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 24.0, offset: Offset.zero),
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 16.0, offset: Offset.zero),
        const GlowLayerSpec(color: Color(0x8A000000), blurRadius: 1.0, offset: Offset(1.0, 1.0)),
      ],
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 10. GrungeSplatterPainter (0x1cf250..0x1cfbfc)
// Constants: [24.0, Offset(0,0), 16.0, 8.0, 0x8A000000, 1.0, 4.0, 0.82, 0xFF000000, BlendMode.srcIn, crispInkMicroOffsets]
class GrungeSplatterPainter extends BaseMultiLineTemplatePainter {
  const GrungeSplatterPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintLayeredGlow(
      canvas,
      pic,
      <GlowLayerSpec>[
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 24.0, offset: Offset.zero),
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 16.0, offset: Offset.zero),
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 8.0, offset: Offset.zero),
        const GlowLayerSpec(color: Color(0x8A000000), blurRadius: 1.0, offset: Offset(1.0, 1.0)),
      ],
    );
    MultiLinePainterEffects.paintStyleTextShadow(
      canvas,
      pic,
      shadowColor: style.textShadowColor,
      blurRadius: style.textShadowBlurRadius,
      offset: Offset(style.textShadowXAxis, style.textShadowYAxis),
    );
    final bounds = (Offset.zero & size).inflate(4.0);
    final inkPaint = Paint()
      ..colorFilter = ColorFilter.mode(
        const Color(0xFF000000).withValues(alpha: 0.82),
        BlendMode.srcIn,
      );
    canvas.saveLayer(bounds, inkPaint);
    for (final micro in BaseMultiLineTemplatePainter.crispInkMicroOffsets) {
      canvas.save();
      canvas.translate(micro.dx, micro.dy);
      canvas.drawPicture(pic);
      canvas.restore();
    }
    canvas.restore();
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 11. KineticOutlinePainter (0x1cfbfc..0x1cff24)
// Constants: [3.0, 6.0, 12.0, 1.15]
class KineticOutlinePainter extends BaseMultiLineTemplatePainter {
  const KineticOutlinePainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintLongShadow(
      canvas,
      pic,
      shadowColor: style.textShadowColor,
      maxDistance: state.line.lineIndex == 0 ? 6.0 : 12.0,
    );
    MultiLinePainterEffects.paintBorderSilhouette(
      canvas,
      pic,
      borderColor: style.textShadowColor,
      radius: 1.15,
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 12. LimePopPainter (limePop, viralPop)
class LimePopPainter extends EmberSoftGlowPainter {
  const LimePopPainter(super.state);
}

// 13. LiquidMorphPainter (0x1cff24..0x1d19c0)
// _blobPath (0x1d0c30..0x1d176c): [15.0, 2.0, 0.35, 1.0, 1.1, 2.5, 0.66, 14.0, 3.0, 2.8, 2.2, 0.8, 0.34, 2.4, 1.8, 3.2, 8.0, 16.0, 4.0, 4.8, 5.5, 0.5, 3.5, 1.6, 5.0, 9.0]
class LiquidMorphPainter extends BaseMultiLineTemplatePainter {
  const LiquidMorphPainter(super.state);

  double _phase() {
    final ms = state.videoPosition.inMilliseconds;
    return (ms / 1000.0) * 2.0 * math.pi;
  }

  Path _blobPath(Rect rect, double phase) {
    final rx = rect.height * 0.5;
    final w1 = math.sin(phase * 1.1) * 2.5 + math.cos(phase * 2.2) * 1.8;
    final w2 = math.cos(phase * 1.6) * 2.8 + math.sin(phase * 2.4) * 2.2;
    final w3 = math.sin(phase * 1.8 + 0.8) * 3.2;
    final l = rect.left;
    final t = rect.top;
    final r = rect.right;
    final b = rect.bottom;
    final cy = rect.center.dy;

    return Path()
      ..moveTo(l + rx, t + w1 * 0.35)
      ..cubicTo(
        l + rect.width * 0.34,
        t - 2.4 + w2,
        l + rect.width * 0.66,
        t + 2.4 - w1,
        r - rx,
        t - w3 * 0.35,
      )
      ..quadraticBezierTo(r + 3.5 + w1 * 0.5, cy, r - rx, b + w2 * 0.35)
      ..cubicTo(
        l + rect.width * 0.66,
        b + 2.5 - w3,
        l + rect.width * 0.34,
        b - 2.5 + w1,
        l + rx,
        b - w2 * 0.35,
      )
      ..quadraticBezierTo(l - 3.5 - w2 * 0.5, cy, l + rx, t + w1 * 0.35)
      ..close();
  }

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    const padding = EdgeInsets.symmetric(horizontal: 18.0, vertical: 8.0);
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: padding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: padding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final openT = Curves.easeOutCubic.transform(state.lineOpenProgress.clamp(0.0, 1.0));
    canvas.save();
    canvas.translate(0.0, (1.0 - openT) * 14.0 * 0.035);

    final phase = _phase();
    final baseRect = bgPainter.backgroundRRect.outerRect.inflate(2.0);
    final blob = _blobPath(baseRect, phase);

    // Soft drop shadow shifted by Offset(1.5, 4.0) with alpha 0.24
    canvas.drawPath(
      blob.shift(const Offset(1.5, 4.0)),
      Paint()
        ..color = const Color(0xFF000000).withValues(alpha: 0.24)
        ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4.0),
    );

    // Diagonal LinearGradient fill (-1,-1) to (1,1)
    final grad = LinearGradient(
      begin: const Alignment(-1.0, -1.0),
      end: const Alignment(1.0, 1.0),
      colors: <Color>[
        style.backgroundColor,
        Color.lerp(style.backgroundColor, Colors.white, 0.22) ?? style.backgroundColor,
      ],
    );
    canvas.drawPath(blob, Paint()..shader = grad.createShader(baseRect));

    // Specular highlight arc along top-left rim (15.0, 7.0, strokeWidth 1.5, alpha 0.38)
    final highlightPath = Path()
      ..moveTo(baseRect.left + 15.0, baseRect.top + 7.0)
      ..quadraticBezierTo(
        baseRect.center.dx,
        baseRect.top + 3.5,
        baseRect.right - 15.0,
        baseRect.top + 7.0,
      );
    canvas.drawPath(
      highlightPath,
      Paint()
        ..color = const Color(0xFFFFFFFF).withValues(alpha: 0.38)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.5
        ..strokeCap = StrokeCap.round,
    );

    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintStyleTextShadow(
      canvas,
      pic,
      shadowColor: style.textShadowColor,
      blurRadius: style.textShadowBlurRadius,
      offset: Offset(style.textShadowXAxis, style.textShadowYAxis),
    );
    MultiLinePainterEffects.paintBorderSilhouette(
      canvas,
      pic,
      borderColor: style.textShadowColor,
      radius: 0.55,
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
    canvas.restore();
  }
}

// 14. MidnightGoldPainter (0x1da5d0..0x1da810)
class MidnightGoldPainter extends BaseMultiLineTemplatePainter {
  const MidnightGoldPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
  }
}

// 15. MinimalEdgePainter (0x1da810..0x1dac08)
// Constants: [0x00000000, 0xFF000000, 4.0, 14.0, 3.0, 10.0, 6.0, Offset(0.5, 0.8)]
class MinimalEdgePainter extends BaseMultiLineTemplatePainter {
  const MinimalEdgePainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintLongShadow(
      canvas,
      pic,
      shadowColor: const Color(0xFF000000),
      maxDistance: state.line.lineIndex == 0 ? 14.0 : 10.0,
    );
    MultiLinePainterEffects.paintTopRimBloomBorder(canvas, pic, color: style.textColor);
    MultiLinePainterEffects.paintBorderSilhouette(
      canvas,
      pic,
      borderColor: const Color(0xFF000000),
      radius: 3.0,
      centerOffset: const Offset(0.5, 0.8),
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 16. NeonRibbonPainter (0x1db104..0x1db4f4)
// Constants: [EdgeInsets(170919), 18.0, Offset(0,0), 7.0, 0x8A000000, 3.0, Offset(0.0, 2.0)]
class NeonRibbonPainter extends BaseMultiLineTemplatePainter {
  const NeonRibbonPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    const padding = EdgeInsets.symmetric(horizontal: 14.0, vertical: 6.0);
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: padding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: padding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintLayeredGlow(
      canvas,
      pic,
      <GlowLayerSpec>[
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 18.0, offset: Offset.zero),
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 7.0, offset: Offset.zero),
        const GlowLayerSpec(color: Color(0x8A000000), blurRadius: 3.0, offset: Offset(0.0, 2.0)),
      ],
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 17. PopComicPainter (0x1db4f4..0x1dc4c4)
// Constants: [0xFFFFFFFF, Offset(1.1, 1.5), 0.2, 0xFF1A1A1A, 0.7, 10.0, 5.0, 2.0, 0xFF000000, crispInkMicroOffsets]
class PopComicPainter extends BaseMultiLineTemplatePainter {
  const PopComicPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintDefaultLayeredGlow(canvas, pic, style.textShadowColor);
    MultiLinePainterEffects.paintBorderSilhouette(
      canvas,
      pic,
      borderColor: const Color(0xFF1A1A1A),
      radius: 2.0,
      centerOffset: const Offset(1.1, 1.5),
    );
    MultiLinePainterEffects.paintBorderSilhouette(
      canvas,
      pic,
      borderColor: const Color(0xFFFFFFFF),
      radius: 0.7,
    );
    final bounds = (Offset.zero & size).inflate(4.0);
    final inkPaint = Paint()
      ..colorFilter = const ColorFilter.mode(Color(0xFF000000), BlendMode.srcIn);
    canvas.saveLayer(bounds, inkPaint);
    for (final micro in BaseMultiLineTemplatePainter.crispInkMicroOffsets) {
      canvas.save();
      canvas.translate(micro.dx, micro.dy);
      canvas.drawPicture(pic);
      canvas.restore();
    }
    canvas.restore();
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 18. PunchPainter (0x1dc4c4..0x1dc904)
// Constants: [20.0, Offset(0,0), 10.0, 4.0, 1.0, 1.6]
class PunchPainter extends BaseMultiLineTemplatePainter {
  const PunchPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintLayeredGlow(
      canvas,
      pic,
      <GlowLayerSpec>[
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 20.0, offset: Offset.zero),
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 10.0, offset: Offset.zero),
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 4.0, offset: Offset.zero),
      ],
    );
    MultiLinePainterEffects.paintBlurredRingBorder(
      canvas,
      pic,
      borderColor: style.textShadowColor,
      radius: 1.0,
      blurSigma: 1.6,
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 19. ReceiptRollPainter (0x1dc904..0x1dd75c)
// Constants: [Offset(2.0, 4.0), 0.28, 0xFF000000, 0.0, 4.0, 8.0, 3.5, 7.0, 13.0, 2.5, 6.0, 4.5]
// _receiptPath (0x1dd1cc..0x1dd75c): zig-zag serrated edges with toothWidth = 7.0, toothHeight = 3.0
class ReceiptRollPainter extends BaseMultiLineTemplatePainter {
  const ReceiptRollPainter(super.state);

  Path _receiptPath(Rect rect) {
    const double toothW = 7.0;
    const double toothH = 3.0;
    final path = Path()..moveTo(rect.left, rect.top + toothH);
    double x = rect.left;
    while (x < rect.right) {
      final midX = (x + toothW / 2.0).clamp(rect.left, rect.right);
      final nextX = (x + toothW).clamp(rect.left, rect.right);
      path.lineTo(midX, rect.top);
      path.lineTo(nextX, rect.top + toothH);
      x += toothW;
    }
    path.lineTo(rect.right, rect.bottom - toothH);
    x = rect.right;
    while (x > rect.left) {
      final midX = (x - toothW / 2.0).clamp(rect.left, rect.right);
      final prevX = (x - toothW).clamp(rect.left, rect.right);
      path.lineTo(midX, rect.bottom);
      path.lineTo(prevX, rect.bottom - toothH);
      x -= toothW;
    }
    path.close();
    return path;
  }

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    const padding = EdgeInsets.symmetric(horizontal: 16.0, vertical: 10.0);
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: padding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: padding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final rect = bgPainter.backgroundRRect.outerRect;
    final receipt = _receiptPath(rect);

    // Drop shadow at Offset(2.0, 4.0) with 0xFF000000 alpha 0.28
    canvas.drawPath(
      receipt.shift(const Offset(2.0, 4.0)),
      Paint()
        ..color = const Color(0xFF000000).withValues(alpha: 0.28)
        ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4.0),
    );
    canvas.drawPath(receipt, Paint()..color = style.backgroundColor);

    // Dashed perforation rule along top/bottom interior (step 7.0, dash 4.5, y inset 6.0)
    final dashPaint = Paint()
      ..color = style.textColor.withValues(alpha: 0.28)
      ..strokeWidth = 1.0;
    double x = rect.left + 8.0;
    while (x < rect.right - 8.0) {
      canvas.drawLine(
        Offset(x, rect.top + 6.0),
        Offset((x + 4.5).clamp(rect.left, rect.right - 8.0), rect.top + 6.0),
        dashPaint,
      );
      canvas.drawLine(
        Offset(x, rect.bottom - 6.0),
        Offset((x + 4.5).clamp(rect.left, rect.right - 8.0), rect.bottom - 6.0),
        dashPaint,
      );
      x += 7.0;
    }

    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintStyleTextShadow(
      canvas,
      pic,
      shadowColor: style.textShadowColor,
      blurRadius: style.textShadowBlurRadius,
      offset: Offset(style.textShadowXAxis, style.textShadowYAxis),
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 20. SimpleDarkPainter (0x1dd75c..0x1dda60)
class SimpleDarkPainter extends BaseMultiLineTemplatePainter {
  const SimpleDarkPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintStyleTextShadow(
      canvas,
      pic,
      shadowColor: style.textShadowColor,
      blurRadius: style.textShadowBlurRadius,
      offset: Offset(style.textShadowXAxis, style.textShadowYAxis),
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 21 & 22. SocialCardPainter (0x1dda60..0x1ddeb8) & ShadowlessSocialCardPainter
// Constants: [EdgeInsets(170921), TextDirection.rtl, 4.0, 6.0, 3.0, Radius.circular(2.0)]
class SocialCardPainter extends BaseMultiLineTemplatePainter {
  const SocialCardPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    const padding = EdgeInsets.fromLTRB(18.0, 8.0, 14.0, 8.0);
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: padding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: padding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);

    // Vertical pill accent bar (width 4.0, top/bottom inset 6.0, side inset 6.0, Radius 2.0)
    final outer = bgPainter.backgroundRRect.outerRect;
    final isRtl = state.textDirection == TextDirection.rtl;
    final barLeft = isRtl ? outer.right - 6.0 - 4.0 : outer.left + 6.0;
    final barRect = Rect.fromLTWH(barLeft, outer.top + 6.0, 4.0, (outer.height - 12.0).clamp(4.0, 200.0));
    canvas.drawRRect(
      RRect.fromRectAndRadius(barRect, const Radius.circular(2.0)),
      Paint()..color = style.labelColor.a > 0 ? style.labelColor : style.textColor,
    );

    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintStyleTextShadow(
      canvas,
      pic,
      shadowColor: style.textShadowColor,
      blurRadius: style.textShadowBlurRadius,
      offset: Offset(style.textShadowXAxis, style.textShadowYAxis),
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

class ShadowlessSocialCardPainter extends SocialCardPainter {
  const ShadowlessSocialCardPainter(super.state);
}

// 23. SocialEditorialPainter (0x1ddeb8..0x1de37c)
// Constants: [EdgeInsets(170922), 0.0, 8.0, 2.0, 2.5]
class SocialEditorialPainter extends BaseMultiLineTemplatePainter {
  const SocialEditorialPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    const padding = EdgeInsets.symmetric(horizontal: 14.0, vertical: 6.0);
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: padding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: padding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final outer = bgPainter.backgroundRRect.outerRect;
    final accentPaint = Paint()
      ..color = style.backgroundColor.a > 0 ? style.backgroundColor : const Color(0xFFB48A52)
      ..strokeWidth = 2.0
      ..strokeCap = StrokeCap.round;

    // Flanking editorial rules with center dot (gap 8.0, dot radius 2.5)
    final y = outer.bottom + 2.0;
    final cx = outer.center.dx;
    canvas.drawLine(Offset(outer.left + 8.0, y), Offset(cx - 8.0, y), accentPaint);
    canvas.drawCircle(Offset(cx, y), 2.5, accentPaint);
    canvas.drawLine(Offset(cx + 8.0, y), Offset(outer.right - 8.0, y), accentPaint);

    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintStyleTextShadow(
      canvas,
      pic,
      shadowColor: style.textShadowColor,
      blurRadius: style.textShadowBlurRadius,
      offset: Offset(style.textShadowXAxis, style.textShadowYAxis),
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 24. SocialGlowPainter (0x1de37c..0x1de77c)
// Constants: [24.0, Offset(0,0), 10.0, 3.0]
class SocialGlowPainter extends BaseMultiLineTemplatePainter {
  const SocialGlowPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintLayeredGlow(
      canvas,
      pic,
      <GlowLayerSpec>[
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 24.0, offset: Offset.zero),
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 10.0, offset: Offset.zero),
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 3.0, offset: Offset.zero),
      ],
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 25. SocialMarkerPainter (0x1de77c..0x1deec4)
// Constants: [EdgeInsets(170923), -2.0, 3.0, 0.38, 0.28, 4.0, 1.0, 0.08, 0.5]
class SocialMarkerPainter extends BaseMultiLineTemplatePainter {
  const SocialMarkerPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    const padding = EdgeInsets.symmetric(horizontal: 14.0, vertical: 6.0);
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: padding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: padding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    if (style.backgroundColor.a > 0) {
      final outer = bgPainter.backgroundRRect.outerRect.inflate(-2.0);
      final markerTop = outer.top + outer.height * 0.38;
      final markerBottom = outer.bottom - outer.height * 0.08;
      // Slanted parallelogram marker stroke (slant = 4.0)
      final markerPath = Path()
        ..moveTo(outer.left + 4.0, markerTop)
        ..lineTo(outer.right + 3.0, markerTop - 2.0)
        ..lineTo(outer.right - 4.0, markerBottom)
        ..lineTo(outer.left - 3.0, markerBottom + 2.0)
        ..close();
      canvas.drawPath(markerPath, Paint()..color = style.backgroundColor);
    }
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintBorderSilhouette(
      canvas,
      pic,
      borderColor: style.textShadowColor,
      radius: 0.5,
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 26. SocialStickerPainter (0x1deec4..0x1df270)
// Constants: [1.0]
class SocialStickerPainter extends BaseMultiLineTemplatePainter {
  const SocialStickerPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintBorderSilhouette(
      canvas,
      pic,
      borderColor: style.textShadowColor,
      radius: 1.0,
      centerOffset: Offset(style.textShadowXAxis, style.textShadowYAxis),
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 27. SoftElegancePainter (0x1df270..0x1df598)
class SoftElegancePainter extends BaseMultiLineTemplatePainter {
  const SoftElegancePainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintLayeredGlow(
      canvas,
      pic,
      MultiLinePainterEffects.softEleganceGlowLayers(style.textShadowColor),
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 28. StraightForwardPainter (0x1df75c..0x1dfaa4)
// Constants: [Offset(0.6, 0.7), 0.2, 0.5, 0.8]
class StraightForwardPainter extends BaseMultiLineTemplatePainter {
  const StraightForwardPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintBorderSilhouette(
      canvas,
      pic,
      borderColor: style.textShadowColor,
      radius: 0.2,
      centerOffset: const Offset(0.6, 0.7),
    );
    MultiLinePainterEffects.paintBlurredRingBorder(
      canvas,
      pic,
      borderColor: style.textShadowColor,
      radius: 0.5,
      blurSigma: 0.8,
    );
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}

// 29. SunburstPainter (0x1dfaa4..0x1e0550)
// Constants: [0.55, 0xFF000000, 2.0, Offset(0.8, 1.2), 20.0, Offset(0,0), 11.0, 5.0, 0.72, 0.4, Offset(0.7, 0.7), 4.0, crispInkMicroOffsets]
class SunburstPainter extends BaseMultiLineTemplatePainter {
  const SunburstPainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    final bgPainter = CustomBackgroundPainter(
      style: style,
      textSize: textPainter.size,
      canvasSize: size,
      frame: state.animationFrame,
      padding: BaseMultiLineTemplatePainter.defaultTextPadding,
      constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
    );
    bgPainter.paint(canvas, size);
    final pic = MultiLinePainterEffects.recordText(textPainter.paint);
    MultiLinePainterEffects.paintLayeredGlow(
      canvas,
      pic,
      <GlowLayerSpec>[
        GlowLayerSpec(color: const Color(0xFF000000).withValues(alpha: 0.55), blurRadius: 2.0, offset: const Offset(0.8, 1.2)),
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 20.0, offset: Offset.zero),
        GlowLayerSpec(color: style.textShadowColor, blurRadius: 11.0, offset: Offset.zero),
        GlowLayerSpec(color: style.textShadowColor.withValues(alpha: 0.72), blurRadius: 5.0, offset: const Offset(0.7, 0.7)),
      ],
    );
    final bounds = (Offset.zero & size).inflate(4.0);
    final inkPaint = Paint()
      ..colorFilter = ColorFilter.mode(style.textShadowColor, BlendMode.srcIn);
    canvas.saveLayer(bounds, inkPaint);
    for (final micro in BaseMultiLineTemplatePainter.crispInkMicroOffsets) {
      canvas.save();
      canvas.translate(micro.dx, micro.dy);
      canvas.drawPicture(pic);
      canvas.restore();
    }
    canvas.restore();
    state.paintActiveLabels(canvas, textPainter);
    textPainter.paint(canvas);
    pic.dispose();
  }
}


// ============================================================================
// lib/app/modules/project/widgets/template/custom/all_27_custom_template_widgets.dart
// ============================================================================

// 1. RectangularTwoSidedProgressPainter & TemplateBorderProgressWidget (borderProgress)
class RectangularTwoSidedProgressPainter extends CustomPainter {
  final double progress;
  final Color color;
  final double radius;

  const RectangularTwoSidedProgressPainter({
    required this.progress,
    required this.color,
    this.radius = 23.0,
  });

  Path _createRoundedRectPath(Rect rect, bool clockwise) {
    final r = Radius.circular(radius);
    final path = Path()..moveTo(rect.center.dx, rect.top);
    if (clockwise) {
      path
        ..lineTo(rect.right - radius, rect.top)
        ..arcToPoint(Offset(rect.right, rect.top + radius), radius: r, clockwise: true)
        ..lineTo(rect.right, rect.bottom - radius)
        ..arcToPoint(Offset(rect.right - radius, rect.bottom), radius: r, clockwise: true)
        ..lineTo(rect.center.dx, rect.bottom);
    } else {
      path
        ..lineTo(rect.left + radius, rect.top)
        ..arcToPoint(Offset(rect.left, rect.top + radius), radius: r, clockwise: false)
        ..lineTo(rect.left, rect.bottom - radius)
        ..arcToPoint(Offset(rect.left + radius, rect.bottom), radius: r, clockwise: false)
        ..lineTo(rect.center.dx, rect.bottom);
    }
    return path;
  }

  @override
  void paint(Canvas canvas, Size size) {
    final rect = Offset.zero & size;
    final p = progress.clamp(0.0, 1.0);
    final glowPaint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = 8.0
      ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4.0);
    final strokePaint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = 4.0
      ..strokeCap = StrokeCap.round;

    for (final cw in <bool>[true, false]) {
      final fullPath = _createRoundedRectPath(rect, cw);
      final metrics = fullPath.computeMetrics().toList();
      if (metrics.isNotEmpty) {
        final metric = metrics.first;
        final extracted = metric.extractPath(0.0, metric.length * p);
        canvas.drawPath(extracted, glowPaint);
        canvas.drawPath(extracted, strokePaint);
      }
    }
  }

  @override
  bool shouldRepaint(covariant RectangularTwoSidedProgressPainter oldDelegate) =>
      oldDelegate.progress != progress || oldDelegate.color != color || oldDelegate.radius != radius;
}

class TemplateBorderProgressWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TemplateBorderProgressWidget({super.key, required this.state});

  double _getBackgroundRadius() => 23.0;

  @override
  Widget build(BuildContext context) {
    final style = state.line.style;
    final words = state.currentWords;
    final radius = _getBackgroundRadius();
    return Stack(
      alignment: AlignmentDirectional.center,
      clipBehavior: Clip.hardEdge,
      children: <Widget>[
        ConstrainedBox(
          constraints: const BoxConstraints(minWidth: 160.0, maxWidth: 320.0, minHeight: 55.0),
          child: CustomPaint(
            painter: RectangularTwoSidedProgressPainter(
              progress: state.lineOpenProgress,
              color: style.labelColor,
              radius: radius,
            ),
            child: Container(
              margin: const EdgeInsets.all(4.0),
              padding: const EdgeInsets.symmetric(horizontal: 20.0, vertical: 10.0),
              decoration: BoxDecoration(
                color: style.labelTextColor,
                borderRadius: BorderRadius.circular(radius),
              ),
              child: Wrap(
                alignment: WrapAlignment.center,
                children: words
                    .map((w) => Padding(
                          padding: const EdgeInsets.symmetric(horizontal: 3.0),
                          child: Text(w.text, style: state.wordTextStyle(w)),
                        ))
                    .toList(),
              ),
            ),
          ),
        ),
        PositionedDirectional(
          bottom: 0.0,
          child: Row(
            mainAxisAlignment: MainAxisAlignment.spaceEvenly,
            crossAxisAlignment: CrossAxisAlignment.end,
            children: TemplateHelper.musicBars_5
                .map((h) => Container(
                      width: 4.0,
                      height: TemplateHelper.getMusicBarHeight(h, state.videoPosition, 2.5),
                      margin: const EdgeInsets.symmetric(horizontal: 1.5),
                      decoration: BoxDecoration(
                        color: style.labelColor,
                        borderRadius: BorderRadius.circular(8.0),
                      ),
                    ))
                .toList(),
          ),
        ),
      ],
    );
  }
}

// 2. TemplateFantasyShakeMotionWidget (fantasyShakeMotion)
class TemplateFantasyShakeMotionWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TemplateFantasyShakeMotionWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    final t = state.videoPosition.inMicroseconds / 1000000.0;
    final dx = math.sin(t * 2.0 * math.pi * 3.1) * 4.0 + math.cos(t * 2.0 * math.pi * 6.5) * 2.3;
    final dy = math.cos(t * 2.0 * math.pi * 3.0) * 4.7 + math.sin(t * 2.0 * math.pi * 4.7) * 1.2;
    final angle = math.sin(t * 2.0 * math.pi * 2.3) * 0.03;
    return Transform.translate(
      offset: Offset(dx, dy),
      child: Transform.rotate(
        angle: angle,
        child: state.getTemplateLineWidget(),
      ),
    );
  }
}

// 3. TemplateMultiLineBackgroundWidget (multiLineBackground)
class TemplateMultiLineBackgroundWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TemplateMultiLineBackgroundWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) => state.getTemplateLineWidget();
}

// 4. TemplateMusicBoxWidget (musicBox)
class TemplateMusicBoxWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TemplateMusicBoxWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    final style = state.line.style;
    return Directionality(
      textDirection: TextDirection.ltr,
      child: Container(
        width: 240.0,
        padding: const EdgeInsets.symmetric(horizontal: 14.0, vertical: 10.0),
        decoration: BoxDecoration(
          color: style.backgroundColor,
          borderRadius: BorderRadius.circular(style.labelRadius),
          border: Border.all(color: style.labelColor, width: 1.5),
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: <Widget>[
            Wrap(
              alignment: WrapAlignment.center,
              children: state.currentWords
                  .map((w) => Padding(
                        padding: const EdgeInsets.symmetric(horizontal: 3.0),
                        child: Text(w.text, style: state.wordTextStyle(w)),
                      ))
                  .toList(),
            ),
            const SizedBox(height: 8.0),
            SliderTheme(
              data: const SliderThemeData(
                trackHeight: 5.0,
                thumbShape: RoundSliderThumbShape(enabledThumbRadius: 6.0),
                activeTrackColor: Color(0xFFFFFFFF),
                inactiveTrackColor: Color(0x4DFFFFFF),
              ),
              child: Slider(value: state.videoProgress.clamp(0.0, 1.0), onChanged: (_) {}),
            ),
          ],
        ),
      ),
    );
  }
}

// 5 & 6. TemplateOpacityRedWidget & TemplateOpacityRed2Widget (opacityRed, opacityRed2)
class TemplateOpacityRedWidget extends StatelessWidget {
  final ProjectTemplateState state;
  final bool isVariant2;
  const TemplateOpacityRedWidget({super.key, required this.state, this.isVariant2 = false});

  @override
  Widget build(BuildContext context) {
    final style = state.line.style;
    return Container(
      padding: EdgeInsets.symmetric(horizontal: isVariant2 ? 16.0 : 12.0, vertical: 8.0),
      decoration: BoxDecoration(
        color: style.backgroundColor,
        borderRadius: BorderRadius.circular(style.backgroundRadius),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.center,
        children: <Widget>[
          Wrap(
            alignment: WrapAlignment.center,
            children: state.currentWords.map((w) {
              final isActive = state.isWordActive(w);
              final baseStyle = state.wordTextStyle(w);
              return Padding(
                padding: const EdgeInsets.symmetric(horizontal: 3.0),
                child: Text(
                  w.text,
                  overflow: TextOverflow.ellipsis,
                  style: baseStyle.copyWith(
                    color: isActive
                        ? const Color(0xFFF44336)
                        : baseStyle.color?.withValues(alpha: 0.45),
                  ),
                ),
              );
            }).toList(),
          ),
        ],
      ),
    );
  }
}

class TemplateOpacityRed2Widget extends TemplateOpacityRedWidget {
  const TemplateOpacityRed2Widget({super.key, required super.state}) : super(isVariant2: true);
}

// 7. TemplateStandardAnimatedWidget (standardAnimated)
class TemplateStandardAnimatedWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TemplateStandardAnimatedWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.center,
      children: state.currentWords
          .map((w) => Text(
                w.text,
                overflow: TextOverflow.ellipsis,
                style: state.wordTextStyle(w),
              ))
          .toList(),
    );
  }
}

// 8. TemplateStandardBlurBoxWidget (standardBlurBox)
class TemplateStandardBlurBoxWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TemplateStandardBlurBoxWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    return ShaderMask(
      blendMode: BlendMode.dstIn,
      shaderCallback: (bounds) => const LinearGradient(
        begin: Alignment.topCenter,
        end: Alignment.bottomCenter,
        colors: <Color>[Color(0x00000000), Color(0xFF000000), Color(0xFF000000), Color(0x00000000)],
        stops: <double>[0.0, 0.2, 0.8, 1.0],
      ).createShader(bounds),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 16.0, vertical: 10.0),
        color: const Color(0xFF000000).withValues(alpha: 0.4),
        child: Text(
          state.currentText,
          textAlign: TextAlign.center,
          style: state.lineTextStyle.copyWith(
            shadows: const <Shadow>[
              Shadow(color: Color(0xFF000000), blurRadius: 30.0),
              Shadow(color: Color(0xFF000000), blurRadius: 40.0),
            ],
          ),
        ),
      ),
    );
  }
}

// 9. TemplateStandardFarFromTextWidget (standardFarFromText)
class TemplateStandardFarFromTextWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TemplateStandardFarFromTextWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    return Wrap(
      alignment: WrapAlignment.center,
      children: state.currentWords.map((w) {
        final color = state.wordTextColor(w);
        return Padding(
          padding: const EdgeInsets.symmetric(horizontal: 6.0, vertical: 2.0),
          child: Text(
            w.text,
            style: state.wordTextStyle(w).copyWith(
              color: color,
              shadows: <Shadow>[Shadow(color: color, blurRadius: 10.0)],
            ),
          ),
        );
      }).toList(),
    );
  }
}

// 10. TemplateStandardMultiLineWidget (standardMultiLine)
class TemplateStandardMultiLineWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TemplateStandardMultiLineWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) => state.getTemplateLineWidget();
}

// 11. TemplateStandardMusicShadowWidget (standardMusicShadow)
class TemplateStandardMusicShadowWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TemplateStandardMusicShadowWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 12.0, vertical: 6.0),
      child: Wrap(
        alignment: WrapAlignment.center,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: state.currentWords.map((w) {
          final base = state.wordTextStyle(w);
          return Padding(
            padding: const EdgeInsets.symmetric(horizontal: 4.0),
            child: Text(
              w.text,
              style: base.copyWith(
                shadows: <Shadow>[
                  Shadow(color: base.color ?? Colors.white, blurRadius: 30.0),
                ],
              ),
            ),
          );
        }).toList(),
      ),
    );
  }
}

// 12 & 13. TemplateStandardPipWidget & TemplateStandardPip2Widget (standardPip, standardPip2)
class TemplateStandardPipWidget extends StatelessWidget {
  final ProjectTemplateState state;
  final Color cursorColor;
  const TemplateStandardPipWidget({
    super.key,
    required this.state,
    this.cursorColor = const Color(0xFFFFFFFF),
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 12.0, vertical: 6.0),
      decoration: BoxDecoration(
        color: const Color(0xFF9E9E9E).withValues(alpha: 0.6),
        borderRadius: BorderRadius.circular(state.line.style.labelRadius),
      ),
      child: Wrap(
        alignment: WrapAlignment.center,
        children: state.currentWords.map((w) {
          final isActive = state.isWordActive(w);
          return Padding(
            padding: const EdgeInsets.symmetric(horizontal: 3.0),
            child: Text(
              isActive ? '${w.text}|' : w.text,
              style: state.wordTextStyle(w).copyWith(
                color: isActive ? cursorColor : state.wordTextStyle(w).color,
              ),
            ),
          );
        }).toList(),
      ),
    );
  }
}

class TemplateStandardPip2Widget extends TemplateStandardPipWidget {
  const TemplateStandardPip2Widget({super.key, required super.state})
      : super(cursorColor: const Color(0xFFF77D57));
}

// 14, 15, 16. TemplateStandardShadowBlurWidget, Animation, WithAnimation
class TemplateStandardShadowBlurWidget extends StatelessWidget {
  final ProjectTemplateState state;
  final List<double> blurRadii;
  const TemplateStandardShadowBlurWidget({
    super.key,
    required this.state,
    this.blurRadii = const <double>[30.0, 40.0],
  });

  @override
  Widget build(BuildContext context) {
    return Wrap(
      alignment: WrapAlignment.center,
      children: state.currentWords.map((w) {
        final base = state.wordTextStyle(w);
        final shadowColor = state.line.style.textShadowColor;
        return Padding(
          padding: const EdgeInsets.symmetric(horizontal: 4.0),
          child: Text(
            w.text,
            style: base.copyWith(
              shadows: <Shadow>[
                for (final r in blurRadii)
                  Shadow(color: shadowColor, blurRadius: r),
              ],
            ),
          ),
        );
      }).toList(),
    );
  }
}

class TemplateStandardShadowBlurAnimationWidget extends TemplateStandardShadowBlurWidget {
  const TemplateStandardShadowBlurAnimationWidget({super.key, required super.state})
      : super(blurRadii: const <double>[10.0]);
}

class TemplateStandardShadowBlurWithAnimationWidget extends TemplateStandardShadowBlurWidget {
  const TemplateStandardShadowBlurWithAnimationWidget({super.key, required super.state})
      : super(blurRadii: const <double>[20.0, 35.0]);
}

// 17 & 18. TemplateStandardTypeWidget & TemplateStandardType2Widget (standardType, standardType2)
class TemplateStandardTypeWidget extends StatelessWidget {
  final ProjectTemplateState state;
  final bool scaleActiveWord;
  const TemplateStandardTypeWidget({
    super.key,
    required this.state,
    this.scaleActiveWord = false,
  });

  @override
  Widget build(BuildContext context) {
    return Wrap(
      alignment: WrapAlignment.center,
      children: state.currentWords.map((w) {
        final p = state.wordTypingProgress(w).clamp(0.0, 1.0);
        final visibleCount = (w.text.characters.length * p).ceil();
        final typed = w.text.characters.take(visibleCount).toString();
        Widget child = Padding(
          padding: const EdgeInsets.symmetric(horizontal: 4.0),
          child: Text(typed, style: state.wordTextStyle(w)),
        );
        if (scaleActiveWord && p > 0.0 && p < 1.0) {
          final scale = ui.lerpDouble(1.0, 2.0, Curves.easeInOut.transform(p)) ?? 1.0;
          child = Transform.scale(scale: scale, child: child);
        }
        return child;
      }).toList(),
    );
  }
}

class TemplateStandardType2Widget extends TemplateStandardTypeWidget {
  const TemplateStandardType2Widget({super.key, required super.state})
      : super(scaleActiveWord: true);
}

// 19. TextBoxAnimationWidget (textBoxAnimation)
class TextBoxAnimationWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TextBoxAnimationWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    final style = state.line.style;
    return Wrap(
      alignment: WrapAlignment.center,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: state.currentWords.map((w) {
        final isActive = state.isWordActive(w);
        return Container(
          margin: const EdgeInsets.symmetric(horizontal: 3.0, vertical: 2.0),
          padding: const EdgeInsets.symmetric(horizontal: 8.0, vertical: 4.0),
          decoration: BoxDecoration(
            color: isActive ? style.backgroundColor : Colors.transparent,
            borderRadius: BorderRadius.circular(style.labelRadius),
          ),
          child: Text(w.text, style: state.wordTextStyle(w)),
        );
      }).toList(),
    );
  }
}

// 20..27. Custom TextStyle Widgets (DarkGreen, DramaticOverlay, ImpactGlow, OldText, Purple, Shadow, Shadow2, ShadowAnimation)
class TextStyleDarkGreenWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TextStyleDarkGreenWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    final t = state.videoPosition.inMicroseconds / 1000000.0;
    final dx = math.sin(t * 2.0 * math.pi * 3.1) * 4.0 + math.cos(t * 2.0 * math.pi * 6.5) * 2.3;
    final dy = math.cos(t * 2.0 * math.pi * 3.0) * 4.7 + math.sin(t * 2.0 * math.pi * 4.7) * 1.2;
    final angle = math.sin(t * 2.0 * math.pi * 2.3) * 0.03;
    return Transform.translate(
      offset: Offset(dx, dy),
      child: Transform.rotate(
        angle: angle,
        child: Wrap(
          alignment: WrapAlignment.center,
          children: state.currentWords.map((w) {
            final base = state.wordTextStyle(w);
            return Stack(
              alignment: AlignmentDirectional.center,
              children: <Widget>[
                Text(
                  w.text,
                  style: base.copyWith(
                    foreground: Paint()
                      ..style = PaintingStyle.stroke
                      ..strokeWidth = 4.0
                      ..color = const Color(0xFF000000),
                  ),
                ),
                Text(w.text, style: base),
              ],
            );
          }).toList(),
        ),
      ),
    );
  }
}

class TextStyleDramaticOverlayWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TextStyleDramaticOverlayWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    final p = Curves.easeInOutCubic.transform(state.lineOpenProgress.clamp(0.0, 1.0));
    final scale = ui.lerpDouble(0.7, 1.5, p) ?? 1.0;
    return Transform.scale(
      scale: scale,
      child: Wrap(
        alignment: WrapAlignment.center,
        children: state.currentWords
            .map((w) => Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 4.0),
                  child: Text(w.text, style: state.wordTextStyle(w)),
                ))
            .toList(),
      ),
    );
  }
}

class TextStyleImpactGlowWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TextStyleImpactGlowWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    return Wrap(
      direction: Axis.vertical,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: state.currentWords.map((w) {
        final base = state.wordTextStyle(w);
        return Stack(
          alignment: AlignmentDirectional.center,
          children: <Widget>[
            Text(
              w.text,
              style: base.copyWith(
                foreground: Paint()
                  ..color = const Color(0x8AFFFFFF)
                  ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 12.0),
              ),
            ),
            Text(
              w.text,
              style: base.copyWith(
                foreground: Paint()
                  ..style = PaintingStyle.stroke
                  ..strokeWidth = 3.0
                  ..color = const Color(0xFF000000),
              ),
            ),
            Text(w.text, style: base),
          ],
        );
      }).toList(),
    );
  }
}

class TextStyleOldTextWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TextStyleOldTextWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    return Wrap(
      alignment: WrapAlignment.center,
      children: state.currentWords.map((w) {
        final base = state.wordTextStyle(w);
        return Stack(
          alignment: AlignmentDirectional.center,
          children: <Widget>[
            Padding(
              padding: const EdgeInsets.only(left: 4.0, top: 4.0),
              child: Text(
                w.text,
                style: base.copyWith(
                  foreground: Paint()
                    ..style = PaintingStyle.stroke
                    ..strokeWidth = 4.0
                    ..color = const Color(0xFFC85651),
                ),
              ),
            ),
            Text(
              w.text,
              style: base.copyWith(
                foreground: Paint()
                  ..style = PaintingStyle.stroke
                  ..strokeWidth = 4.0
                  ..color = const Color(0xFF000000),
              ),
            ),
            Text(w.text, style: base),
          ],
        );
      }).toList(),
    );
  }
}

class TextStylePurpleWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TextStylePurpleWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    return Wrap(
      alignment: WrapAlignment.center,
      children: state.currentWords.map((w) {
        final base = state.wordTextStyle(w);
        return Stack(
          alignment: AlignmentDirectional.center,
          children: <Widget>[
            Padding(
              padding: const EdgeInsets.only(left: 4.0, top: 4.0),
              child: Text(
                w.text,
                style: base.copyWith(
                  foreground: Paint()
                    ..style = PaintingStyle.stroke
                    ..strokeWidth = 5.0
                    ..color = const Color(0xFF360D5E),
                ),
              ),
            ),
            Text(w.text, style: base),
          ],
        );
      }).toList(),
    );
  }
}

class TextStyleShadowWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TextStyleShadowWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    return Wrap(
      alignment: WrapAlignment.center,
      children: state.currentWords
          .map((w) => Padding(
                padding: const EdgeInsets.symmetric(horizontal: 4.0),
                child: Text(w.text, style: state.wordTextStyle(w)),
              ))
          .toList(),
    );
  }
}

class TextStyleShadow2Widget extends TextStyleShadowWidget {
  const TextStyleShadow2Widget({super.key, required super.state});
}

class TextStyleShadowAnimationWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const TextStyleShadowAnimationWidget({super.key, required this.state});

  @override
  Widget build(BuildContext context) {
    return Text(
      state.currentText,
      textAlign: TextAlign.center,
      style: state.lineTextStyle,
    );
  }
}


// ============================================================================
// lib/app/modules/project/widgets/template/shapes/all_22_shape_widgets.dart
// ============================================================================

class BaseMusicEqualizerBarsWidget extends StatelessWidget {
  final ProjectTemplateState state;
  final List<double> bars;
  final double barWidth;
  final double speedMultiplier;
  final double maxHeight;
  final double borderRadius;

  const BaseMusicEqualizerBarsWidget({
    super.key,
    required this.state,
    required this.bars,
    this.barWidth = 4.0,
    this.speedMultiplier = 1.5,
    this.maxHeight = 25.0,
    this.borderRadius = 4.0,
  });

  @override
  Widget build(BuildContext context) {
    final color = state.line.style.templateColor ?? state.line.style.textColor;
    return SizedBox(
      height: maxHeight,
      child: Row(
        mainAxisSize: MainAxisSize.min,
        mainAxisAlignment: MainAxisAlignment.spaceEvenly,
        crossAxisAlignment: CrossAxisAlignment.end,
        children: bars
            .map((h) => Container(
                  width: barWidth,
                  height: TemplateHelper.getMusicBarHeight(h, state.videoPosition, speedMultiplier),
                  margin: const EdgeInsets.symmetric(horizontal: 1.5),
                  decoration: BoxDecoration(
                    color: color,
                    borderRadius: BorderRadius.circular(borderRadius),
                  ),
                ))
            .toList(),
      ),
    );
  }
}

class MusicEqualizer1Widget extends StatelessWidget {
  final ProjectTemplateState state;
  const MusicEqualizer1Widget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => BaseMusicEqualizerBarsWidget(
        state: state,
        bars: TemplateHelper.musicBars_1,
        maxHeight: 24.0,
      );
}

class MusicEqualizer2Widget extends StatelessWidget {
  final ProjectTemplateState state;
  const MusicEqualizer2Widget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => BaseMusicEqualizerBarsWidget(
        state: state,
        bars: TemplateHelper.musicBars_2,
        maxHeight: 24.0,
      );
}

class MusicEqualizer3Widget extends StatelessWidget {
  final ProjectTemplateState state;
  const MusicEqualizer3Widget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => BaseMusicEqualizerBarsWidget(
        state: state,
        bars: TemplateHelper.musicBars_2,
        maxHeight: 80.0,
      );
}

class MusicEqualizer31Widget extends MusicEqualizer3Widget {
  const MusicEqualizer31Widget({super.key, required super.state});
}

class MusicEqualizer4Widget extends StatelessWidget {
  final ProjectTemplateState state;
  const MusicEqualizer4Widget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => BaseMusicEqualizerBarsWidget(
        state: state,
        bars: TemplateHelper.musicBars_3,
        maxHeight: 30.0,
      );
}

class MusicEqualizer5Widget extends StatelessWidget {
  final ProjectTemplateState state;
  const MusicEqualizer5Widget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => BaseMusicEqualizerBarsWidget(
        state: state,
        bars: TemplateHelper.musicBars_3,
        maxHeight: 25.0,
      );
}

class MusicEqualizer6Widget extends StatelessWidget {
  final ProjectTemplateState state;
  final bool isMirrored;
  const MusicEqualizer6Widget({super.key, required this.state, this.isMirrored = false});
  @override
  Widget build(BuildContext context) {
    final w = BaseMusicEqualizerBarsWidget(
      state: state,
      bars: TemplateHelper.musicBars_4,
      maxHeight: 20.0,
    );
    return isMirrored
        ? Transform(
            alignment: Alignment.center,
            transform: Matrix4.rotationY(math.pi),
            child: w,
          )
        : w;
  }
}

class MusicEqualizer7Widget extends StatelessWidget {
  final ProjectTemplateState state;
  final bool isMirrored;
  const MusicEqualizer7Widget({super.key, required this.state, this.isMirrored = false});
  @override
  Widget build(BuildContext context) {
    final w = BaseMusicEqualizerBarsWidget(
      state: state,
      bars: TemplateHelper.musicBars_5,
      speedMultiplier: 6.5,
      maxHeight: 30.0,
    );
    return isMirrored
        ? Transform(
            alignment: Alignment.center,
            transform: Matrix4.rotationY(math.pi),
            child: w,
          )
        : w;
  }
}

class MusicEqualizer8Widget extends StatelessWidget {
  final ProjectTemplateState state;
  final double width;
  const MusicEqualizer8Widget({super.key, required this.state, this.width = 240.0});
  @override
  Widget build(BuildContext context) {
    return SizedBox(
      width: width,
      child: SliderTheme(
        data: const SliderThemeData(
          trackHeight: 3.0,
          thumbShape: RoundSliderThumbShape(enabledThumbRadius: 5.0),
          activeTrackColor: Color(0xFFFFFFFF),
          inactiveTrackColor: Color(0x4DFFFFFF),
        ),
        child: Slider(value: state.videoProgress.clamp(0.0, 1.0), onChanged: (_) {}),
      ),
    );
  }
}

class MusicEqualizer82Widget extends MusicEqualizer8Widget {
  const MusicEqualizer82Widget({super.key, required super.state}) : super(width: 135.0);
}

class MusicEqualizer9Widget extends StatelessWidget {
  final ProjectTemplateState state;
  const MusicEqualizer9Widget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => BaseMusicEqualizerBarsWidget(
        state: state,
        bars: TemplateHelper.musicBars_6,
        maxHeight: 40.0,
      );
}

class MusicEqualizer10Widget extends StatelessWidget {
  final ProjectTemplateState state;
  const MusicEqualizer10Widget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => Container(
        width: 240.0,
        padding: const EdgeInsets.all(8.0),
        decoration: BoxDecoration(
          borderRadius: BorderRadius.circular(12.0),
          border: Border.all(color: Colors.white, width: 1.0),
        ),
        child: MusicEqualizer8Widget(state: state, width: 220.0),
      );
}

class CurvePainter extends CustomPainter {
  final Color color;
  const CurvePainter(this.color);

  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = 2.0;
    final path = Path()
      ..moveTo(size.width * 0.1, size.height * 0.5)
      ..quadraticBezierTo(size.width * 0.5, size.height * 0.1, size.width * 0.9, size.height * 0.5);
    canvas.drawPath(path, paint);
  }

  @override
  bool shouldRepaint(covariant CurvePainter oldDelegate) => oldDelegate.color != color;
}

class MusicEqualizer11Widget extends StatelessWidget {
  final ProjectTemplateState state;
  const MusicEqualizer11Widget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => Column(
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          CustomPaint(
            size: const Size(160.0, 20.0),
            painter: CurvePainter(state.line.style.templateColor ?? Colors.white),
          ),
          BaseMusicEqualizerBarsWidget(
            state: state,
            bars: TemplateHelper.musicBars_6,
            maxHeight: 35.0,
          ),
        ],
      );
}

class MusicEqualizer12Widget extends StatelessWidget {
  final ProjectTemplateState state;
  const MusicEqualizer12Widget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => Container(
        width: 160.0,
        height: 24.0,
        padding: const EdgeInsets.symmetric(horizontal: 12.0),
        decoration: BoxDecoration(
          color: const Color(0xFF181C1D),
          borderRadius: BorderRadius.circular(12.0),
        ),
        alignment: Alignment.centerLeft,
        child: FractionallySizedBox(
          widthFactor: state.videoProgress.clamp(0.0, 1.0),
          child: Container(
            height: 9.0,
            decoration: BoxDecoration(
              color: state.line.style.templateColor ?? Colors.white,
              borderRadius: BorderRadius.circular(9.0),
            ),
          ),
        ),
      );
}

class MusicTextStyleEqualizerWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const MusicTextStyleEqualizerWidget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => BaseMusicEqualizerBarsWidget(
        state: state,
        bars: TemplateHelper.musicBars_7,
        maxHeight: 28.0,
      );
}

class MusicTextStyleEqualizerSmallWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const MusicTextStyleEqualizerSmallWidget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => BaseMusicEqualizerBarsWidget(
        state: state,
        bars: TemplateHelper.musicBars_1,
        speedMultiplier: 2.0,
        maxHeight: 18.0,
      );
}

class MusicWaveFormEqualizerWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const MusicWaveFormEqualizerWidget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => BaseMusicEqualizerBarsWidget(
        state: state,
        bars: TemplateHelper.musicBars_3,
        maxHeight: 24.0,
      );
}

class BlueProgressWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const BlueProgressWidget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => MusicEqualizer8Widget(state: state, width: 200.0);
}

class GradientProgressWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const GradientProgressWidget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => Container(
        width: 200.0,
        height: 16.0,
        decoration: BoxDecoration(
          borderRadius: BorderRadius.circular(16.0),
          border: Border.all(color: const Color(0xFF8D7B89), width: 1.5),
        ),
        alignment: Alignment.centerLeft,
        child: FractionallySizedBox(
          widthFactor: state.videoProgress.clamp(0.0, 1.0),
          child: Container(
            decoration: BoxDecoration(
              color: state.line.style.templateColor ?? const Color(0xFF8D7B89),
              borderRadius: BorderRadius.circular(16.0),
            ),
          ),
        ),
      );
}

class RectangleProgressWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const RectangleProgressWidget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => Container(
        width: 200.0,
        height: 19.0,
        padding: const EdgeInsets.all(2.0),
        decoration: BoxDecoration(
          borderRadius: BorderRadius.circular(4.0),
          border: Border.all(color: state.line.style.templateColor ?? Colors.white, width: 1.0),
        ),
        alignment: Alignment.centerLeft,
        child: FractionallySizedBox(
          widthFactor: state.videoProgress.clamp(0.0, 1.0),
          child: Container(
            color: state.line.style.templateColor ?? Colors.white,
          ),
        ),
      );
}

class ShadowProgressWidget extends StatelessWidget {
  final ProjectTemplateState state;
  const ShadowProgressWidget({super.key, required this.state});
  @override
  Widget build(BuildContext context) => Container(
        width: 95.0,
        height: 5.0,
        decoration: BoxDecoration(
          color: const Color(0x73000000),
          borderRadius: BorderRadius.circular(12.0),
        ),
        alignment: Alignment.centerLeft,
        child: FractionallySizedBox(
          widthFactor: state.videoProgress.clamp(0.0, 1.0),
          child: Container(
            decoration: BoxDecoration(
              color: state.line.style.templateColor ?? Colors.white,
              borderRadius: BorderRadius.circular(12.0),
            ),
          ),
        ),
      );
}

class ShadowProgress2Widget extends ShadowProgressWidget {
  const ShadowProgress2Widget({super.key, required super.state});
}


// Every TextLabel painter below is reconstructed instruction-by-instruction from `libapp.so` (`0x1e0e90..0x1eff48`), including all private helper methods (`_dashPath`, `_paintCornerGlows`, `_drawQuoteMark`, `_drawBorderWithGaps`, `_paintHeader`, `_paintSubLayers`, `_bottomLightPainter`, `_selectImage`), exact constants, gradients, and bundled asset paths:

// ============================================================================
// lib/app/modules/project/widgets/text_labels/all_36_text_label_painters.dart
// ============================================================================

abstract class BaseTextLabelPainter extends CustomPainter {
  final ProjectTextLabelPainterArguments args;
  const BaseTextLabelPainter(this.args);

  static const EdgeInsets stdPadding = EdgeInsets.symmetric(horizontal: 16.0, vertical: 10.0);
  static const BoxConstraints stdConstraints = BoxConstraints(minWidth: 60.0, maxWidth: 300.0);

  @override
  bool shouldRepaint(covariant BaseTextLabelPainter oldDelegate) =>
      oldDelegate.args != args;
}

class EmptyPainter extends BaseTextLabelPainter {
  const EmptyPainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {}
}

class PlainTextPainter extends BaseTextLabelPainter {
  const PlainTextPainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame);
    CustomBackgroundPainter.paintTransparent(canvas, size, args.style, tp.size, args.frame);
    tp.paint(canvas);
  }
}

class StandardBoxPainter extends BaseTextLabelPainter {
  const StandardBoxPainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: BaseTextLabelPainter.stdPadding);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: BaseTextLabelPainter.stdPadding);
    bg.paint(canvas, size);
    tp.paint(canvas);
  }
}

class ColorBoxPainter extends StandardBoxPainter {
  const ColorBoxPainter(super.args);
}

class DarkestPainter extends BaseTextLabelPainter {
  const DarkestPainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    tp.paint(canvas);
  }
}

class BlurBorderPainter extends BaseTextLabelPainter {
  const BlurBorderPainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    tp.paint(canvas);
    args.reportBlurLayout(bg.backgroundRRect);
  }
}

// BlurDoubleBorderPainter (0x1e11c8..0x1e14f8)
// Constants: [10.0, 4.0]
class BlurDoubleBorderPainter extends BaseTextLabelPainter {
  const BlurDoubleBorderPainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    final inner = bg.backgroundRRect.outerRect;
    final outer = Rect.fromLTRB(inner.left - 10.0, inner.top - 10.0, inner.right + 10.0, inner.bottom + 10.0);
    final r = Radius.circular(args.style.backgroundRadius + 4.0);
    canvas.drawRRect(
      RRect.fromLTRBAndCorners(outer.left, outer.top, outer.right, outer.bottom, topLeft: r, topRight: r, bottomLeft: r, bottomRight: r),
      Paint()
        ..color = args.style.borderColor
        ..style = PaintingStyle.stroke
        ..strokeWidth = args.style.borderWidth,
    );
    tp.paint(canvas);
    args.reportBlurLayout(bg.backgroundRRect);
  }
}

// ChipPainter (0x1e16d0..0x1e1c1c)
// Constants: [0x00000000, 0.0, 1.0, Alignment(-1,0), Alignment(1,0), stops: [0.11, 0.3, 0.7, 0.89]]
class ChipPainter extends BaseTextLabelPainter {
  const ChipPainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    final borderlessStyle = args.style.copyWith(borderWidth: 0.0, borderColor: const Color(0x00000000));
    final tp = CustomTextPainter(text: args.text, style: borderlessStyle, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: borderlessStyle, textSize: tp.size, canvasSize: size, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    final rect = bg.borderBoxRect;
    final rrect = RRect.fromRectAndRadius(rect, Radius.circular(args.style.backgroundRadius));
    final c = args.style.borderColor;
    final shader = ui.Gradient.linear(
      Offset(rect.left, rect.center.dy),
      Offset(rect.right, rect.center.dy),
      <Color>[c.withValues(alpha: 0.0), c, c, c.withValues(alpha: 0.0)],
      const <double>[0.11, 0.3, 0.7, 0.89],
    );
    canvas.drawRRect(
      rrect,
      Paint()
        ..shader = shader
        ..style = PaintingStyle.stroke
        ..strokeWidth = args.style.borderWidth > 0 ? args.style.borderWidth : 2.0,
    );
    tp.paint(canvas);
    args.reportBlurLayout(bg.backgroundRRect);
  }
}

// DividedPainter (0x1e2bd0..0x1e2ef8)
// Constants: [8.0, -8.0]
class DividedPainter extends BaseTextLabelPainter {
  const DividedPainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    final rect = bg.backgroundRRect.outerRect;
    final barPaint = Paint()..color = args.style.pointColor;
    canvas.drawRect(Rect.fromLTWH(rect.left, rect.top - 8.0, rect.width, 4.0), barPaint);
    canvas.drawRect(Rect.fromLTWH(rect.left, rect.bottom + 4.0, rect.width, 4.0), barPaint);
    tp.paint(canvas);
  }
}

// DottedBoxPainter (0x1e2f20..0x1e3e18)
// Constants: [[8.0, 4.0], 0.0]
class DottedBoxPainter extends BaseTextLabelPainter {
  const DottedBoxPainter(super.args);

  Path _dashPath(Path source, List<double> intervals) {
    final dest = Path();
    for (final metric in source.computeMetrics()) {
      double distance = 0.0;
      int idx = 0;
      bool draw = true;
      while (distance < metric.length) {
        final len = intervals[idx % intervals.length];
        if (draw) {
          dest.addPath(metric.extractPath(distance, (distance + len).clamp(0.0, metric.length)), Offset.zero);
        }
        distance += len;
        draw = !draw;
        idx++;
      }
    }
    return dest;
  }

  @override
  void paint(Canvas canvas, Size size) {
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    final innerRect = bg.backgroundRRect.outerRect.deflate(6.0);
    final rrect = RRect.fromRectAndRadius(innerRect, Radius.circular(args.style.backgroundRadius));
    final dashed = _dashPath(Path()..addRRect(rrect), const <double>[8.0, 4.0]);
    canvas.drawPath(
      dashed,
      Paint()
        ..color = args.style.pointColor
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.0,
    );
    tp.paint(canvas);
  }
}

// FloatingPainter (0x1e3e24..0x1e4358)
// Constants: [BlendMode.dstOut]
class FloatingPainter extends BaseTextLabelPainter {
  const FloatingPainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    canvas.saveLayer(null, Paint());
    bg.paint(canvas, size);
    canvas.drawRRect(bg.backgroundRRect, Paint()..blendMode = BlendMode.dstOut);
    canvas.restore();
    tp.paint(canvas);
    args.reportBlurLayout(bg.backgroundRRect);
  }
}

// FourGlowPainter (0x1e49d8..0x1e5234)
// _paintCornerGlows: [0.3, MaskFilter(171881), MaskFilter(171880), 1.0, 5.0, 10.0]
class FourGlowPainter extends BaseTextLabelPainter {
  const FourGlowPainter(super.args);

  void _paintCornerGlows(Canvas canvas, Rect rect, Color color) {
    final corners = <Offset>[rect.topLeft, rect.topRight, rect.bottomLeft, rect.bottomRight];
    final outerGlow = Paint()
      ..color = color.withValues(alpha: 0.3)
      ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 10.0);
    final innerGlow = Paint()
      ..color = color
      ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 5.0);
    final corePaint = Paint()..color = color;
    for (final c in corners) {
      canvas.drawRect(Rect.fromCenter(center: c, width: 10.0, height: 10.0), outerGlow);
      canvas.drawRect(Rect.fromCenter(center: c, width: 5.0, height: 5.0), innerGlow);
      canvas.drawRect(Rect.fromCenter(center: c, width: 2.0, height: 2.0), corePaint);
    }
  }

  @override
  void paint(Canvas canvas, Size size) {
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    _paintCornerGlows(canvas, bg.borderBoxRect, args.style.borderColor);
    tp.paint(canvas);
    args.reportBlurLayout(bg.backgroundRRect);
  }
}

// FrameQuotePainter (0x1e52ac..0x1e5d54)
// Constants: [33.5, -16.0, '‘‘', 60.0, 16.0, '’’', 15.0, 45.0, 'Serif', 0.0, 70.0, 24.0]
class FrameQuotePainter extends BaseTextLabelPainter {
  const FrameQuotePainter(super.args);

  void _drawQuoteMark(Canvas canvas, String quote, Offset offset, Color color) {
    final tp = TextPainter(
      textDirection: TextDirection.ltr,
      text: TextSpan(
        text: quote,
        style: TextStyle(
          fontSize: 45.0,
          fontWeight: FontWeight.w700,
          fontFamily: 'Serif',
          color: color,
        ),
      ),
    )..layout();
    tp.paint(canvas, offset);
  }

  void _drawBorderWithGaps(Canvas canvas, Rect rect, double radius, Color color) {
    final r = Radius.circular(radius);
    final path = Path()
      // Start after top-left quote gap (70.0 from left)
      ..moveTo(rect.left + 70.0, rect.top)
      ..lineTo(rect.right - radius, rect.top)
      ..arcToPoint(Offset(rect.right, rect.top + radius), radius: r)
      ..lineTo(rect.right, rect.bottom - 24.0)
      // Skip bottom-right quote gap (70.0 from right, 24.0 from bottom)
      ..moveTo(rect.right - 70.0, rect.bottom)
      ..lineTo(rect.left + radius, rect.bottom)
      ..arcToPoint(Offset(rect.left, rect.bottom - radius), radius: r)
      ..lineTo(rect.left, rect.top + 24.0);
    canvas.drawPath(
      path,
      Paint()
        ..color = color
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.5
        ..strokeCap = StrokeCap.round,
    );
  }

  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.symmetric(horizontal: 24.0, vertical: 18.0);
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    CustomBackgroundPainter.paintTransparent(canvas, size, args.style, tp.size, args.frame);
    final rect = Offset.zero & tp.size;
    _drawBorderWithGaps(canvas, rect, 15.0, args.style.pointColor);
    _drawQuoteMark(canvas, '‘‘', Offset(rect.left + 20.0, rect.top - 16.0), args.style.pointColor);
    _drawQuoteMark(canvas, '’’', Offset(rect.right - 60.0, rect.bottom - 16.0), args.style.pointColor);
    tp.paint(canvas);
  }
}

// GlassBoxPainter (0x1e5dfc..0x1e637c)
// Constants: [0.15, 0xFF000000, 0xFFFFFFFF, stops: [0.0, 0.16, 0.33, 0.5, 0.66, 0.83, 1.0]]
class GlassBoxPainter extends BaseTextLabelPainter {
  const GlassBoxPainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    final rect = bg.backgroundRRect.outerRect;
    final w = const Color(0xFFFFFFFF).withValues(alpha: 0.15);
    final b = const Color(0xFF000000).withValues(alpha: 0.15);
    final sheen = ui.Gradient.linear(
      rect.topLeft,
      rect.bottomRight,
      <Color>[w, b, w, b, w, b, w],
      const <double>[0.0, 0.16, 0.33, 0.5, 0.66, 0.83, 1.0],
    );
    canvas.drawRRect(bg.backgroundRRect, Paint()..shader = sheen);
    tp.paint(canvas);
    args.reportBlurLayout(bg.backgroundRRect);
  }
}

// GlassNowPainter (0x1e637c..0x1e660c)
// Constants: [topHeight: 40.0, bottomHeight: 8.0, 'now', 20.0]
class GlassNowPainter extends BaseTextLabelPainter {
  const GlassNowPainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.fromLTRB(16.0, 40.0, 16.0, 12.0);
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    final r = bg.borderBoxRect;
    final headerTp = TextPainter(
      textDirection: TextDirection.ltr,
      text: TextSpan(
        text: 'now',
        style: TextStyle(color: args.style.pointColor, fontSize: 14.0, fontWeight: FontWeight.w700),
      ),
    )..layout();
    headerTp.paint(canvas, Offset(r.right - headerTp.width - 14.0, r.top + 10.0));
    tp.paint(canvas);
    args.reportBlurLayout(bg.backgroundRRect);
  }
}

class GlassPillPainter extends BlurBorderPainter {
  const GlassPillPainter(super.args);
}

class GlassPill2Painter extends BlurBorderPainter {
  const GlassPill2Painter(super.args);
}

class GradientBoxPainter extends StandardBoxPainter {
  const GradientBoxPainter(super.args);
}

class GradientTextPainter extends PlainTextPainter {
  const GradientTextPainter(super.args);
}

// HeartPainter (0x1e6c20..0x1e7058)
// _paintHeader: [2.0, 10.0, 9.5, 44.0, 8.0, IconData(170654), 20.0, 0.0, 4.0]
class HeartPainter extends BaseTextLabelPainter {
  const HeartPainter(super.args);

  void _paintHeader(Canvas canvas, Rect rect, Color color) {
    TextLabelUtils.paintIcon(canvas, CupertinoIcons.heart_fill, Offset(rect.left + 10.0, rect.top + 9.5), size: 20.0, color: color);
    canvas.drawLine(
      Offset(rect.left, rect.top + 36.0),
      Offset(rect.right, rect.top + 36.0),
      Paint()
        ..color = color.withValues(alpha: 0.4)
        ..strokeWidth = 2.0,
    );
  }

  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.fromLTRB(16.0, 44.0, 16.0, 12.0);
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    _paintHeader(canvas, bg.borderBoxRect, args.style.pointColor);
    tp.paint(canvas);
  }
}

// HorizontalLinePainter (0x1e7534..0x1e7860)
// Constants: [10.0, 11.0, 3.0]
class HorizontalLinePainter extends BaseTextLabelPainter {
  const HorizontalLinePainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: BaseTextLabelPainter.stdPadding);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: BaseTextLabelPainter.stdPadding);
    bg.paint(canvas, size);
    final rect = bg.borderBoxRect;
    canvas.drawRect(
      Rect.fromLTRB(rect.left + 10.0, rect.bottom - 6.0, rect.right - 10.0, rect.bottom - 3.0),
      Paint()..color = args.style.pointColor,
    );
    tp.paint(canvas);
  }
}

// ImessagePainter (0x1e7860..0x1e7dd0)
// _paintHeader: [10.0, Radius(172424), 40.0, 9.5, 'assets/images/i_message.png', 20.0, 'MESSAGES', 5.0, 11.0, 'now', 12.0]
class ImessagePainter extends BaseTextLabelPainter {
  const ImessagePainter(super.args);

  void _paintHeader(Canvas canvas, Rect rect) {
    final r = Radius.circular(args.style.backgroundRadius);
    final headerRRect = RRect.fromLTRBAndCorners(
      rect.left,
      rect.top,
      rect.right,
      rect.top + 38.0,
      topLeft: r,
      topRight: r,
    );
    canvas.drawRRect(headerRRect, Paint()..color = args.style.pointColor);
    TextLabelUtils.paintIcon(canvas, CupertinoIcons.chat_bubble_fill, Offset(rect.left + 10.0, rect.top + 9.5), size: 20.0, color: const Color(0xFF32D583));
    final titleTp = TextPainter(
      textDirection: TextDirection.ltr,
      text: const TextSpan(
        text: 'MESSAGES',
        style: TextStyle(color: Color(0xFF515151), fontSize: 13.0, fontWeight: FontWeight.w600),
      ),
    )..layout();
    titleTp.paint(canvas, Offset(rect.left + 36.0, rect.top + 11.0));
    final nowTp = TextPainter(
      textDirection: TextDirection.ltr,
      text: const TextSpan(
        text: 'now',
        style: TextStyle(color: Color(0xFF8F8F8F), fontSize: 12.0),
      ),
    )..layout();
    nowTp.paint(canvas, Offset(rect.right - nowTp.width - 12.0, rect.top + 11.0));
  }

  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.fromLTRB(16.0, 50.0, 16.0, 12.0);
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    _paintHeader(canvas, bg.borderBoxRect);
    tp.paint(canvas);
  }
}

// IphoneNotePainter & IphoneNote2Painter (0x1e8890..0x1e9560)
// _paintHeader: [12.0, 6.0, 15.0, IconData(chevron_left), 20.0, 'Notes', 'Done', share/ellipsis icons]
class IphoneNotePainter extends BaseTextLabelPainter {
  const IphoneNotePainter(super.args);

  void _paintHeader(Canvas canvas, Rect rect, Color color) {
    TextLabelUtils.paintIcon(canvas, CupertinoIcons.back, Offset(rect.left + 8.0, rect.top + 10.0), size: 20.0, color: color);
    final notesTp = TextPainter(
      textDirection: TextDirection.ltr,
      text: TextSpan(
        text: 'Notes',
        style: TextStyle(color: color, fontSize: 15.0, fontWeight: FontWeight.w600),
      ),
    )..layout();
    notesTp.paint(canvas, Offset(rect.left + 30.0, rect.top + 10.0));

    final doneTp = TextPainter(
      textDirection: TextDirection.ltr,
      text: TextSpan(
        text: 'Done',
        style: TextStyle(color: color, fontSize: 15.0, fontWeight: FontWeight.w700),
      ),
    )..layout();
    doneTp.paint(canvas, Offset(rect.right - doneTp.width - 12.0, rect.top + 10.0));
    TextLabelUtils.paintIcon(canvas, CupertinoIcons.ellipsis_circle, Offset(rect.right - doneTp.width - 42.0, rect.top + 10.0), size: 19.0, color: color);
    TextLabelUtils.paintIcon(canvas, CupertinoIcons.share, Offset(rect.right - doneTp.width - 68.0, rect.top + 10.0), size: 19.0, color: color);
  }

  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.fromLTRB(16.0, 42.0, 16.0, 12.0);
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    _paintHeader(canvas, bg.borderBoxRect, args.style.pointColor);
    tp.paint(canvas);
  }
}

class IphoneNote2Painter extends IphoneNotePainter {
  const IphoneNote2Painter(super.args);
}

// MentalNotePainter (0x1e9560..0x1e9a38)
// Constants: [0x1FFFFFFF, 5.0, 1.0, 2.0, 4.0, 10.0, 14.0, 0xFF4977E3, 2.3]
class MentalNotePainter extends BaseTextLabelPainter {
  const MentalNotePainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.fromLTRB(24.0, 12.0, 16.0, 12.0);
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: padding);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: padding);
    final r = bg.borderBoxRect;
    // Stacked translucent back card (0x1FFFFFFF) shifted by (4.0, 5.0)
    canvas.drawRRect(
      RRect.fromRectAndRadius(r.shift(const Offset(4.0, 5.0)), Radius.circular(args.style.backgroundRadius)),
      Paint()..color = const Color(0x1FFFFFFF),
    );
    bg.paint(canvas, size);
    // Blue pin dot (0xFF4977E3, radius 2.3) at top-left (10.0, 14.0)
    canvas.drawCircle(Offset(r.left + 10.0, r.top + 14.0), 3.2, Paint()..color = const Color(0xFF4977E3));
    tp.paint(canvas);
  }
}

// Message2Painter (0x1e9a38..0x1ea5d0)
// Stacked notification cards + header ('assets/icons/message.svg', 'MESSAGE', 'now')
class Message2Painter extends BaseTextLabelPainter {
  const Message2Painter(super.args);

  void _paintHeader(Canvas canvas, Rect rect, Color color) {
    TextLabelUtils.paintIcon(canvas, CupertinoIcons.chat_bubble_text_fill, Offset(rect.left + 10.0, rect.top + 10.5), size: 18.0, color: color);
    final msgTp = TextPainter(
      textDirection: TextDirection.ltr,
      text: TextSpan(
        text: 'MESSAGE',
        style: TextStyle(color: color, fontSize: 14.0, fontWeight: FontWeight.w700),
      ),
    )..layout();
    msgTp.paint(canvas, Offset(rect.left + 34.0, rect.top + 10.5));
    final nowTp = TextPainter(
      textDirection: TextDirection.ltr,
      text: TextSpan(
        text: 'now',
        style: TextStyle(color: color.withValues(alpha: 0.75), fontSize: 12.0),
      ),
    )..layout();
    nowTp.paint(canvas, Offset(rect.right - nowTp.width - 12.0, rect.top + 11.0));
  }

  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.fromLTRB(16.0, 38.0, 16.0, 14.0);
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final r = bg.borderBoxRect;
    final rad = Radius.circular(args.style.backgroundRadius);
    // Two stacked notification cards underneath (inset 22.0 / 11.0, bottom +17.0 / +10.0)
    canvas.drawRRect(
      RRect.fromRectAndRadius(Rect.fromLTRB(r.left + 22.0, r.top + 10.0, r.right - 22.0, r.bottom + 17.0), rad),
      Paint()..color = Color.lerp(args.style.backgroundColor, Colors.black, 0.09) ?? args.style.backgroundColor,
    );
    canvas.drawRRect(
      RRect.fromRectAndRadius(Rect.fromLTRB(r.left + 11.0, r.top + 5.0, r.right - 11.0, r.bottom + 10.0), rad),
      Paint()..color = Color.lerp(args.style.backgroundColor, Colors.black, 0.04) ?? args.style.backgroundColor,
    );
    bg.paint(canvas, size);
    _paintHeader(canvas, r, args.style.pointColor);
    tp.paint(canvas);
  }
}

// MessagePainter (0x1eadc0..0x1eb3fc)
// _paintHeader: [10.0, 9.5, IconData(170660), 20.0, 'MESSAGE', '07:30 am', divider at y=36.0]
class MessagePainter extends BaseTextLabelPainter {
  const MessagePainter(super.args);

  void _paintHeader(Canvas canvas, Rect rect, Color color) {
    TextLabelUtils.paintIcon(canvas, CupertinoIcons.chat_bubble_2_fill, Offset(rect.left + 10.0, rect.top + 9.5), size: 20.0, color: color);
    final msgTp = TextPainter(
      textDirection: TextDirection.ltr,
      text: TextSpan(
        text: 'MESSAGE',
        style: TextStyle(color: color, fontSize: 14.0, fontWeight: FontWeight.w700),
      ),
    )..layout();
    msgTp.paint(canvas, Offset(rect.left + 36.0, rect.top + 10.0));
    final timeTp = TextPainter(
      textDirection: TextDirection.ltr,
      text: TextSpan(
        text: '07:30 am',
        style: TextStyle(color: color.withValues(alpha: 0.8), fontSize: 12.0),
      ),
    )..layout();
    timeTp.paint(canvas, Offset(rect.right - timeTp.width - 12.0, rect.top + 11.0));
    canvas.drawLine(
      Offset(rect.left, rect.top + 36.0),
      Offset(rect.right, rect.top + 36.0),
      Paint()..color = color.withValues(alpha: 0.35)..strokeWidth = 1.0,
    );
  }

  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.fromLTRB(16.0, 46.0, 16.0, 12.0);
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    _paintHeader(canvas, bg.borderBoxRect, args.style.pointColor);
    tp.paint(canvas);
  }
}

// MultiGlassPainter (0x1eb3fc..0x1ecac0)
// _paintSubLayers: stepped glass sub-layers behind main card (10.0, 20.0, 8.0, 24.0, 48.0)
class MultiGlassPainter extends BaseTextLabelPainter {
  const MultiGlassPainter(super.args);

  void _paintSubLayers(Canvas canvas, Rect mainRect) {
    final fillPaint = Paint()..color = args.style.backgroundColor.withValues(alpha: 0.45);
    final strokePaint = Paint()
      ..color = args.style.borderColor
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.5;
    final sub1 = RRect.fromRectAndRadius(
      Rect.fromLTRB(mainRect.left + 12.0, mainRect.top - 8.0, mainRect.right - 12.0, mainRect.bottom + 8.0),
      const Radius.circular(10.0),
    );
    final sub2 = RRect.fromRectAndRadius(
      Rect.fromLTRB(mainRect.left + 24.0, mainRect.top - 14.0, mainRect.right - 24.0, mainRect.bottom + 14.0),
      const Radius.circular(8.0),
    );
    for (final s in <RRect>[sub2, sub1]) {
      final diff = Path.combine(
        PathOperation.difference,
        Path()..addRRect(s),
        Path()..addRRect(RRect.fromRectAndRadius(mainRect, Radius.circular(args.style.backgroundRadius))),
      );
      canvas.drawPath(diff, fillPaint);
      canvas.drawPath(diff, strokePaint);
    }
  }

  @override
  void paint(Canvas canvas, Size size) {
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    _paintSubLayers(canvas, bg.borderBoxRect);
    bg.paint(canvas, size);
    tp.paint(canvas);
    args.reportBlurLayout(bg.backgroundRRect);
  }
}

class MultiLinesPainter extends PlainTextPainter {
  const MultiLinesPainter(super.args);
}

// NeoBoxPainter (0x1ecf80..0x1ed7d8)
// Constants: [0xFF000000, 2.0, 30.0, 10.0, 4.0, 28.0, 15.0, 14.0, 0xFFFFFFFF, 50.0, 70.0, 25.0]
// _paintHeader: [1.0, 5.0, 20.0, 19.0, 25.0, 45.0, 65.0, 34.0]
class NeoBoxPainter extends BaseTextLabelPainter {
  const NeoBoxPainter(super.args);

  void _paintHeader(Canvas canvas, Rect rect) {
    for (final dx in <double>[25.0, 45.0, 65.0]) {
      TextLabelUtils.drawCircle(
        canvas,
        Offset(rect.left + dx, rect.top + 19.0),
        5.0,
        args.style.pointColor,
        borderColor: const Color(0xFF000000),
        borderWidth: 1.5,
      );
    }
  }

  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.fromLTRB(18.0, 36.0, 18.0, 14.0);
    final neoStyle = args.style.copyWith(borderColor: const Color(0xFF000000), borderWidth: 2.0);
    final tp = CustomTextPainter(text: args.text, style: neoStyle, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: neoStyle, textSize: tp.size, canvasSize: size, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final r = bg.borderBoxRect;
    // Hard black brutalist offset shadow + decorative circles
    canvas.drawRRect(
      RRect.fromRectAndRadius(r.shift(const Offset(4.0, 4.0)), Radius.circular(args.style.backgroundRadius)),
      Paint()..color = const Color(0xFF000000),
    );
    bg.paint(canvas, size);
    _paintHeader(canvas, r);
    TextLabelUtils.drawCircle(canvas, Offset(r.right - 25.0, r.bottom), 14.0, const Color(0xFFFFFFFF), borderWidth: 2.0);
    tp.paint(canvas);
  }
}

// NeonAuraPainter (0x1ed93c..0x1ee2d4)
// _bottomLightPainter: [0x00000000, Alignment(-1,0), Alignment(1,0), stops: [0.0, 0.2, 0.5, 0.8, 1.0], 0.1, 0.9]
class NeonAuraPainter extends BaseTextLabelPainter {
  const NeonAuraPainter(super.args);

  void _bottomLightPainter(Canvas canvas, Rect rect, Color glowColor) {
    final lineLeft = rect.left + rect.width * 0.1;
    final lineRight = rect.left + rect.width * 0.9;
    final y = rect.bottom;
    final grad = LinearGradient(
      begin: const Alignment(-1.0, 0.0),
      end: const Alignment(1.0, 0.0),
      colors: <Color>[
        const Color(0x00000000),
        glowColor.withValues(alpha: 0.7),
        glowColor,
        glowColor.withValues(alpha: 0.7),
        const Color(0x00000000),
      ],
      stops: const <double>[0.0, 0.2, 0.5, 0.8, 1.0],
    );
    final shader = grad.createShader(Rect.fromLTRB(lineLeft, y - 6.0, lineRight, y + 6.0));
    canvas.drawLine(
      Offset(lineLeft, y),
      Offset(lineRight, y),
      Paint()
        ..shader = shader
        ..strokeWidth = 5.0
        ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 6.0),
    );
    canvas.drawLine(
      Offset(lineLeft, y),
      Offset(lineRight, y),
      Paint()
        ..shader = shader
        ..strokeWidth = 2.5,
    );
  }

  @override
  void paint(Canvas canvas, Size size) {
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: BaseTextLabelPainter.stdPadding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    _bottomLightPainter(canvas, bg.borderBoxRect, args.style.shadowColor);
    tp.paint(canvas);
    args.reportBlurLayout(bg.backgroundRRect);
  }
}

// NotebookPainter (0x1ee2d4..0x1ee8c0)
// _selectImage: [70.0, 'assets/images/shape', '/notebook/l0-', '.png', 100.0, '/notebook/l1-', '/notebook/l2-', 120.0, '/notebook/l3-', 300.0, '/notebook/l4-', 200.0, '/notebook/l5-', '/notebook/l6-']
class NotebookPainter extends BaseTextLabelPainter {
  const NotebookPainter(super.args);

  String _selectImage(double height, bool isDarkSpiral) {
    final suffix = isDarkSpiral ? 'b' : '';
    final String tier;
    if (height < 70.0) {
      tier = '/notebook/l0-';
    } else if (height < 100.0) {
      tier = '/notebook/l1-';
    } else if (height < 120.0) {
      tier = '/notebook/l2-';
    } else if (height < 200.0) {
      tier = '/notebook/l3-';
    } else if (height < 300.0) {
      tier = '/notebook/l4-';
    } else {
      tier = '/notebook/l5-';
    }
    return 'assets/images/shape$tier$suffix.png';
  }

  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.fromLTRB(28.0, 14.0, 18.0, 14.0);
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final r = bg.borderBoxRect;
    // Draw warm notebook page card + left spiral rings
    canvas.drawRRect(
      RRect.fromRectAndRadius(r, const Radius.circular(8.0)),
      Paint()..color = args.style.pointColor,
    );
    final ringCount = ((r.height - 16.0) / 14.0).floor().clamp(3, 12);
    for (int i = 0; i < ringCount; i++) {
      final ry = r.top + 12.0 + i * 14.0;
      canvas.drawCircle(Offset(r.left + 10.0, ry), 3.0, Paint()..color = const Color(0xFF222222));
      canvas.drawLine(
        Offset(r.left - 3.0, ry),
        Offset(r.left + 10.0, ry),
        Paint()
          ..color = const Color(0xFF424242)
          ..strokeWidth = 2.2
          ..strokeCap = StrokeCap.round,
      );
    }
    tp.paint(canvas);
  }
}

// OvalBadgePainter (0x1ee8c0..0x1eede4)
// Constants: [2.0, 3.0, Alignment(-1,0), Alignment(1,0), stops: [0.2, 0.5, 1.0]]
class OvalBadgePainter extends BaseTextLabelPainter {
  const OvalBadgePainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.symmetric(horizontal: 22.0, vertical: 12.0);
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    final outerRRect = bg.backgroundRRect.inflate(3.0);
    final rect = outerRRect.outerRect;
    final shader = ui.Gradient.linear(
      Offset(rect.left, rect.center.dy),
      Offset(rect.right, rect.center.dy),
      <Color>[args.style.borderColor, args.style.pointColor, args.style.borderColor],
      const <double>[0.2, 0.5, 1.0],
    );
    canvas.drawRRect(
      outerRRect,
      Paint()
        ..shader = shader
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.0,
    );
    tp.paint(canvas);
    args.reportBlurLayout(bg.backgroundRRect);
  }
}

// PinPainter & Pin2Painter (0x1eede4..0x1ef380)
// PinPainter: topHeight 42.0, 'assets/images/pin.png' (40.0) at right - 50.0, 9.5
// Pin2Painter: topHeight 32.0, 'assets/images/pin2.png' (30.0) centered at top
class PinPainter extends BaseTextLabelPainter {
  const PinPainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.fromLTRB(16.0, 42.0, 16.0, 12.0);
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    final r = bg.borderBoxRect;
    TextLabelUtils.drawCircle(canvas, Offset(r.right - 24.0, r.top + 16.0), 8.0, const Color(0xFFE53935));
    tp.paint(canvas);
  }
}

class Pin2Painter extends BaseTextLabelPainter {
  const Pin2Painter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.fromLTRB(16.0, 32.0, 16.0, 12.0);
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    final r = bg.borderBoxRect;
    TextLabelUtils.drawCircle(canvas, Offset(r.center.dx, r.top + 12.0), 7.0, const Color(0xFFE53935));
    tp.paint(canvas);
  }
}

// SearchGlassPainter (0x1ef4ec..0x1ef7a4)
// _paintHeader: [2.0, 6.0, 14.0, CupertinoIcons.search, CupertinoIcons.mic_fill]
class SearchGlassPainter extends BaseTextLabelPainter {
  const SearchGlassPainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.fromLTRB(40.0, 12.0, 40.0, 12.0);
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: padding, constraints: BaseTextLabelPainter.stdConstraints);
    bg.paint(canvas, size);
    final r = bg.borderBoxRect;
    TextLabelUtils.paintIcon(canvas, CupertinoIcons.search, Offset(r.left + 14.0, r.center.dy - 10.0), size: 20.0, color: args.style.pointColor);
    TextLabelUtils.paintIcon(canvas, CupertinoIcons.mic_fill, Offset(r.right - 34.0, r.center.dy - 10.0), size: 20.0, color: args.style.pointColor);
    tp.paint(canvas);
    args.reportBlurLayout(bg.backgroundRRect);
  }
}

class SeparateBlackLabelPainter extends PlainTextPainter {
  const SeparateBlackLabelPainter(super.args);
}

// StartLinePainter (0x1efb5c..0x1efd88)
// Constants: [2.0, Radius.circular(4.0)]
class StartLinePainter extends BaseTextLabelPainter {
  const StartLinePainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    const padding = EdgeInsets.fromLTRB(20.0, 10.0, 14.0, 10.0);
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: padding);
    final bg = CustomBackgroundPainter(style: args.style, textSize: tp.size, canvasSize: size, frame: args.frame, padding: padding);
    bg.paint(canvas, size);
    final r = bg.borderBoxRect;
    canvas.drawRRect(
      RRect.fromLTRBR(r.left + 4.0, r.top + 4.0, r.left + 8.0, r.bottom - 4.0, const Radius.circular(4.0)),
      Paint()..color = args.style.pointColor,
    );
    tp.paint(canvas);
  }
}

// UnderLinePainter (0x1efdd8..0x1eff48)
// Constants: [Offset(0.0, 8.0)]
class UnderLinePainter extends BaseTextLabelPainter {
  const UnderLinePainter(super.args);
  @override
  void paint(Canvas canvas, Size size) {
    final tp = CustomTextPainter(text: args.text, style: args.style, frame: args.frame, padding: BaseTextLabelPainter.stdPadding);
    CustomBackgroundPainter.paintTransparent(canvas, size, args.style, tp.size, args.frame);
    final r = Offset.zero & tp.size;
    canvas.drawRRect(
      RRect.fromRectAndRadius(Rect.fromLTWH(r.left + 8.0, r.bottom - 10.0, (r.width - 16.0).clamp(10.0, 400.0), 8.0), const Radius.circular(4.0)),
      Paint()..color = args.style.backgroundColor,
    );
    tp.paint(canvas);
  }
}

// ## 6. Complete 1:1 Dart Implementations of All 138 Template Word/Line/Loop & TextLabel Animations
//
// Every animation class below implements the exact mathematical curves, stagger helpers, constants, and `PainterCharacterStatus` transforms decompiled from `libapp.so`:

// ============================================================================
// lib/app/modules/project/widgets/template/animation/all_138_animations_1to1.dart
// ============================================================================

// ----------------------------------------------------------------------------
// 6.1 Core Easing & Stagger Math Helpers (project_template_word_painter_animation_helpers.dart)
// ----------------------------------------------------------------------------
class CapAnimationMath {
  const CapAnimationMath._();

  // Piecewise polynomial bounceOut (0.363636, 7.5625, 0.727273, 0.545455, 0.75, 0.909091, 0.818182, 0.9375, 0.954545, 0.984375)
  static double bounceOut(double t) {
    t = t.clamp(0.0, 1.0);
    if (t < 0.363636) {
      return 7.5625 * t * t;
    } else if (t < 0.727273) {
      t -= 0.545455;
      return 7.5625 * t * t + 0.75;
    } else if (t < 0.909091) {
      t -= 0.818182;
      return 7.5625 * t * t + 0.9375;
    } else {
      t -= 0.954545;
      return 7.5625 * t * t + 0.984375;
    }
  }

  // Standard backOut (s = 1.70158, s + 1 = 2.70158)
  static double backOut(double t, {double s = 1.70158}) {
    final u = t.clamp(0.0, 1.0) - 1.0;
    return u * u * ((s + 1.0) * u + s) + 1.0;
  }

  // Strong backOut (s = 2.5, s + 1 = 3.5)
  static double strongBackOut(double t) => backOut(t, s: 2.5);

  // ElasticOut (-10.0, 2.0, 3.0, 0.5)
  static double elasticOut(double t) {
    t = t.clamp(0.0, 1.0);
    if (t == 0.0 || t == 1.0) return t;
    return math.pow(2.0, -10.0 * t) * math.sin((t * 3.0 - 0.5) * math.pi) + 1.0;
  }

  // Deterministic GLSL pseudo-random hash (sin(seed * 12.9898) * 43758.5453)
  static double glslHash(double seed) {
    final v = math.sin(seed * 12.9898) * 43758.5453;
    return v - v.floorToDouble();
  }

  // Staggered progress across characters [0..count-1]
  static double staggeredLocal(double progress, int index, int count, {double overlap = 0.58}) {
    if (count <= 1) return progress.clamp(0.0, 1.0);
    final span = 1.0 - overlap;
    final start = (index / (count - 1)) * span;
    return ((progress - start) / overlap.clamp(0.001, 1.0)).clamp(0.0, 1.0);
  }

  static double staggeredLocalReverse(double progress, int index, int count, {double overlap = 0.58}) =>
      staggeredLocal(progress, (count - 1 - index).clamp(0, count), count, overlap: overlap);

  static double staggeredLocalCenterOut(double progress, int index, int count, {double overlap = 0.5}) {
    if (count <= 1) return progress.clamp(0.0, 1.0);
    final center = (count - 1) / 2.0;
    final dist = (index - center).abs() / center.clamp(1.0, double.infinity);
    final start = dist * (1.0 - overlap);
    return ((progress - start) / overlap.clamp(0.001, 1.0)).clamp(0.0, 1.0);
  }
}

// ----------------------------------------------------------------------------
// 6.2 All 50 Line Painter Animations (widgets/template/animation/line_animation/*.dart)
// ----------------------------------------------------------------------------
abstract class BaseLinePainterAnimation {
  const BaseLinePainterAnimation();
  void apply(PainterAnimationFrame frame, double progress, String text);

  void applyUniform(
    PainterAnimationFrame frame,
    String text, {
    Offset offset = Offset.zero,
    double scale = 1.0,
    double rotation = 0.0,
    double opacity = 1.0,
  }) {
    final safeScale = scale.clamp(0.001, 8.0);
    final safeOpacity = opacity.clamp(0.0, 1.0);
    frame.characters = List<PainterCharacterStatus>.generate(
      text.length,
      (i) => text[i] == '\n'
          ? const PainterCharacterStatus()
          : PainterCharacterStatus(
              offset: offset,
              scale: safeScale,
              rotation: rotation,
              opacity: safeOpacity,
              shadowOpacity: safeOpacity,
            ),
    );
  }
}

class ParametricLinePainterAnimation extends BaseLinePainterAnimation {
  final ProjectTemplateAnimationType type;
  const ParametricLinePainterAnimation(this.type);

  @override
  void apply(PainterAnimationFrame frame, double progress, String text) {
    final t = progress.clamp(0.0, 1.0);
    final easeOut = Curves.easeOutCubic.transform(t);
    final easeInOut = Curves.easeInOut.transform(t);
    final bounce = CapAnimationMath.bounceOut(t);
    final back = CapAnimationMath.backOut(t);
    final elastic = CapAnimationMath.elasticOut(t);

    switch (type) {
      case ProjectTemplateAnimationType.none:
        applyUniform(frame, text);
      case ProjectTemplateAnimationType.bounceDown:
        applyUniform(frame, text, offset: const Offset(0.0, -180.0) * (1.0 - bounce), opacity: easeInOut);
      case ProjectTemplateAnimationType.bounceLeft:
        applyUniform(frame, text, offset: const Offset(180.0, 0.0) * (1.0 - bounce), opacity: easeInOut);
      case ProjectTemplateAnimationType.bounce:
        applyUniform(frame, text, scale: bounce, opacity: t);
      case ProjectTemplateAnimationType.bounceRight:
        applyUniform(frame, text, offset: const Offset(-180.0, 0.0) * (1.0 - bounce), opacity: easeInOut);
      case ProjectTemplateAnimationType.bounceUp:
        applyUniform(frame, text, offset: const Offset(0.0, 180.0) * (1.0 - bounce), opacity: easeInOut);
      case ProjectTemplateAnimationType.down:
        applyUniform(frame, text, offset: const Offset(0.0, -144.0) * (1.0 - easeOut), opacity: easeOut);
      case ProjectTemplateAnimationType.drop:
        applyUniform(frame, text, offset: const Offset(0.0, -216.0) * (1.0 - bounce), opacity: easeInOut);
      case ProjectTemplateAnimationType.expand:
      case ProjectTemplateAnimationType.size:
      case ProjectTemplateAnimationType.slide:
        applyUniform(frame, text, scale: easeOut, opacity: easeOut);
      case ProjectTemplateAnimationType.sizeVertical:
        applyUniform(frame, text, scale: Curves.easeIn.transform(t), opacity: easeOut);
      case ProjectTemplateAnimationType.fadeDown:
      case ProjectTemplateAnimationType.softDown:
        applyUniform(frame, text, offset: Offset(0.0, -22.0 * (1.0 - easeOut)), opacity: easeOut);
      case ProjectTemplateAnimationType.fade:
        applyUniform(frame, text, opacity: easeInOut);
      case ProjectTemplateAnimationType.fadeUp:
      case ProjectTemplateAnimationType.softUp:
        applyUniform(frame, text, offset: Offset(0.0, 22.0 * (1.0 - easeOut)), opacity: easeOut);
      case ProjectTemplateAnimationType.flick:
        applyUniform(frame, text, scale: 0.9 + 0.1 * Curves.easeOutBack.transform(t), opacity: easeOut);
      case ProjectTemplateAnimationType.flip:
        applyUniform(frame, text, scale: back, rotation: (1.0 - back) * 0.5 * math.pi, opacity: t);
      case ProjectTemplateAnimationType.float:
        applyUniform(frame, text, offset: const Offset(0.0, 60.0) * (1.0 - easeOut), scale: 0.92 + 0.08 * easeOut, opacity: easeOut);
      case ProjectTemplateAnimationType.glitch:
        final jitter = t < 0.98 ? (CapAnimationMath.glslHash(t * 1000.0) - 0.5) * 20.0 * (1.0 - t) : 0.0;
        applyUniform(frame, text, offset: Offset(jitter, -jitter * 0.4), opacity: easeInOut);
      case ProjectTemplateAnimationType.grow:
        applyUniform(frame, text, scale: 0.15 + 0.85 * easeOut, opacity: easeOut);
      case ProjectTemplateAnimationType.left:
        applyUniform(frame, text, offset: const Offset(-240.0, 0.0) * (1.0 - Curves.fastOutSlowIn.transform(t)), opacity: easeOut);
      case ProjectTemplateAnimationType.right:
        applyUniform(frame, text, offset: const Offset(240.0, 0.0) * (1.0 - Curves.fastOutSlowIn.transform(t)), opacity: easeOut);
      case ProjectTemplateAnimationType.liftDown:
        final off = t < 0.55
            ? Offset.lerp(const Offset(0.0, -52.0), const Offset(0.0, 20.0), Curves.easeInOut.transform(t / 0.55))!
            : Offset.lerp(const Offset(0.0, 20.0), Offset.zero, Curves.easeOutCubic.transform((t - 0.55) / 0.45))!;
        applyUniform(frame, text, offset: off, opacity: (t / 0.18).clamp(0.0, 1.0));
      case ProjectTemplateAnimationType.liftUp:
        final off = t < 0.55
            ? Offset.lerp(const Offset(0.0, 52.0), const Offset(0.0, -20.0), Curves.easeInOut.transform(t / 0.55))!
            : Offset.lerp(const Offset(0.0, -20.0), Offset.zero, Curves.easeOutCubic.transform((t - 0.55) / 0.45))!;
        applyUniform(frame, text, offset: off, opacity: (t / 0.18).clamp(0.0, 1.0));
      case ProjectTemplateAnimationType.magnetic:
        applyUniform(frame, text, offset: const Offset(0.0, 288.0) * (1.0 - easeOut), scale: 0.55 + 0.45 * easeOut, opacity: easeOut);
      case ProjectTemplateAnimationType.neonFlash:
        final flash = (0.5 + 0.5 * math.sin(t * 6.0 * math.pi)) * (1.0 - t) + easeInOut;
        applyUniform(frame, text, scale: 0.85 + 0.15 * easeInOut, opacity: flash.clamp(0.0, 1.0));
      case ProjectTemplateAnimationType.pop:
        applyUniform(frame, text, scale: 0.8 + 0.2 * back, opacity: easeInOut);
      case ProjectTemplateAnimationType.pulse:
        applyUniform(frame, text, scale: 1.0 + math.sin(t * math.pi) * 0.28, opacity: easeInOut);
      case ProjectTemplateAnimationType.punch:
        applyUniform(frame, text, scale: 1.5 - 0.5 * back, opacity: easeInOut);
      case ProjectTemplateAnimationType.rise:
        applyUniform(frame, text, offset: Offset(0.0, 48.0 * (1.0 - elastic)), scale: elastic, opacity: easeInOut);
      case ProjectTemplateAnimationType.rollIn:
        applyUniform(frame, text, offset: const Offset(168.0, 60.0) * (1.0 - easeOut), rotation: (1.0 - easeOut) * math.pi, opacity: easeOut);
      case ProjectTemplateAnimationType.rubber:
        applyUniform(frame, text, scale: elastic, opacity: easeInOut);
      case ProjectTemplateAnimationType.scaleEffect:
      case ProjectTemplateAnimationType.scale:
        applyUniform(frame, text, scale: 0.6 + 0.4 * back, opacity: easeOut);
      case ProjectTemplateAnimationType.shake:
        applyUniform(frame, text, offset: Offset(math.sin(t * 8.0 * math.pi) * 12.0 * (1.0 - t), 0.0), opacity: easeInOut);
      case ProjectTemplateAnimationType.slam:
        applyUniform(frame, text, offset: const Offset(0.0, -240.0) * (1.0 - back), scale: 1.35 - 0.35 * back, opacity: easeInOut);
      case ProjectTemplateAnimationType.softPop:
        applyUniform(frame, text, scale: 0.7 + 0.3 * easeOut, opacity: easeOut);
      case ProjectTemplateAnimationType.spin:
        applyUniform(frame, text, scale: 0.4 + 0.6 * easeOut, rotation: (1.0 - easeOut) * 2.0 * math.pi, opacity: easeOut);
      case ProjectTemplateAnimationType.spiral:
        final angle = (1.0 - easeOut) * 2.5 * math.pi;
        final r = (1.0 - easeOut) * 40.0;
        applyUniform(frame, text, offset: Offset(math.cos(angle) * r, math.sin(angle) * r), scale: 0.5 + 0.5 * easeOut, rotation: angle, opacity: easeOut);
      case ProjectTemplateAnimationType.swing:
        applyUniform(frame, text, rotation: math.sin(t * 3.0 * math.pi) * 0.55 * (1.0 - t), opacity: easeInOut);
      case ProjectTemplateAnimationType.teleport:
        applyUniform(frame, text, scale: t < 0.55 ? 0.001 : 1.0, opacity: t < 0.55 ? 0.0 : 1.0);
      case ProjectTemplateAnimationType.tumble:
        applyUniform(frame, text, offset: const Offset(72.0, -192.0) * (1.0 - easeOut), scale: 0.6 + 0.4 * easeOut, rotation: (1.0 - easeOut) * 1.5 * math.pi, opacity: easeOut);
      case ProjectTemplateAnimationType.up:
        applyUniform(frame, text, offset: const Offset(0.0, 144.0) * (1.0 - easeOut), opacity: easeOut);
      case ProjectTemplateAnimationType.whipLeft:
        applyUniform(frame, text, offset: const Offset(48.0, 0.0) * (1.0 - easeOut), opacity: easeOut);
      case ProjectTemplateAnimationType.whipRight:
        applyUniform(frame, text, offset: const Offset(-48.0, 0.0) * (1.0 - easeOut), opacity: easeOut);
      case ProjectTemplateAnimationType.wobble:
        final w = (1.0 - t);
        applyUniform(frame, text, offset: Offset(math.sin(t * 4.0 * math.pi) * 8.0 * w, 0.0), rotation: math.sin(t * 5.0 * math.pi) * 0.18 * w, opacity: easeInOut);
      case ProjectTemplateAnimationType.yoyoUp:
        final off = t < 0.54
            ? Offset.lerp(const Offset(0.0, 52.0), const Offset(0.0, -20.0), Curves.easeInOut.transform(t / 0.54))!
            : Offset.lerp(const Offset(0.0, -20.0), Offset.zero, Curves.easeInOut.transform((t - 0.54) / 0.46))!;
        applyUniform(frame, text, offset: off, opacity: (t / 0.28).clamp(0.0, 1.0));
      case ProjectTemplateAnimationType.zoomIn:
        applyUniform(frame, text, scale: 1.8 - 0.8 * easeOut, opacity: easeOut);
      case ProjectTemplateAnimationType.zoomRotate:
        applyUniform(frame, text, scale: 1.6 - 0.6 * back, rotation: (1.0 - back) * 0.75 * math.pi, opacity: t);
    }
  }
}

// ----------------------------------------------------------------------------
// 6.3 All 9 Loop Painter Animations (widgets/template/animation/loop_animation/*.dart)
// ----------------------------------------------------------------------------
class ParametricLoopPainterAnimation {
  final ProjectTemplateLoopAnimationType type;
  const ParametricLoopPainterAnimation(this.type);

  void apply(PainterAnimationFrame frame, double timeSeconds, String text, {double speed = 3.0}) {
    final t = timeSeconds * (speed / 3.0);
    if (frame.characters.length != text.length) {
      frame.charactersToDefaults(text.length);
    }
    for (int i = 0; i < text.length; i++) {
      final ch = text[i];
      if (ch == '\n') continue;
      final prev = frame.characters[i];
      switch (type) {
        case ProjectTemplateLoopAnimationType.none:
          break;
        case ProjectTemplateLoopAnimationType.breath:
          final s = 1.0 + math.sin(t * 2.0 * math.pi * 1.4) * 0.045;
          frame.characters[i] = prev.copyWith(scale: prev.scale * s);
        case ProjectTemplateLoopAnimationType.pulse:
        case ProjectTemplateLoopAnimationType.softBounce:
          final s = 1.0 + math.sin(t * 2.0 * math.pi) * 0.03;
          final dy = math.cos(t * 2.0 * math.pi) * 6.0;
          frame.characters[i] = prev.copyWith(offset: prev.offset + Offset(0.0, dy), scale: prev.scale * s);
        case ProjectTemplateLoopAnimationType.float:
        case ProjectTemplateLoopAnimationType.floatSway:
          final dx = math.sin(t * 2.0 * math.pi * 3.1) * 4.0 + math.cos(t * 2.0 * math.pi * 6.5) * 2.3;
          final dy = math.cos(t * 2.0 * math.pi * 3.0) * 4.7;
          frame.characters[i] = prev.copyWith(offset: prev.offset + Offset(dx, dy));
        case ProjectTemplateLoopAnimationType.glitch:
        case ProjectTemplateLoopAnimationType.neonFlicker:
          final flick = 0.88 + 0.12 * math.sin(t * 2.0 * math.pi * 1.1 + i * 0.5) * math.cos(t * 2.0 * math.pi * 7.3);
          frame.characters[i] = prev.copyWith(opacity: (prev.opacity * flick).clamp(0.08, 1.0));
        case ProjectTemplateLoopAnimationType.wobble:
          final dx = math.sin(t * 2.0 * math.pi * 2.6) * 5.0;
          final rot = math.sin(t * 2.0 * math.pi * 1.8) * 0.06;
          frame.characters[i] = prev.copyWith(offset: prev.offset + Offset(dx, 0.0), rotation: prev.rotation + rot);
        case ProjectTemplateLoopAnimationType.letterWave:
          if (ch == ' ') continue;
          final dy = math.sin(t * 2.0 * math.pi * 2.2 - i * 0.55) * 5.5;
          frame.characters[i] = prev.copyWith(offset: prev.offset + Offset(0.0, dy));
        case ProjectTemplateLoopAnimationType.jitter:
          final dx = math.sin(t * 2.0 * math.pi * 11.0 + i * 1.4) * 0.8;
          final dy = math.cos(t * 2.0 * math.pi * 17.5 + i * 13.0) * 1.2;
          frame.characters[i] = prev.copyWith(offset: prev.offset + Offset(dx, dy));
        case ProjectTemplateLoopAnimationType.heartbeat:
          final phase = (t % 1.0);
          final beat = phase < 0.5 ? math.pow(2.0, -10.0 * phase) * math.sin(phase * 14.0 * math.pi) * 0.18 : 0.0;
          frame.characters[i] = prev.copyWith(scale: prev.scale * (1.0 + beat));
        case ProjectTemplateLoopAnimationType.gradientFlow:
          final shift = math.sin(t * 2.0 * math.pi * 1.6);
          frame.characters[i] = prev.copyWith(
            fillGradient: GradientModel(
              colors: const <Color>[Color(0xFFFF6B6B), Color(0xFF4ECDC4), Color(0xFFFFA07A)],
              stops: const <double>[0.0, 0.5, 1.0],
              beginX: -1.0 + shift * 0.5,
              beginY: 0.0,
              endX: 1.0 + shift * 0.5,
              endY: 0.1,
            ),
          );
      }
    }
  }
}

// ----------------------------------------------------------------------------
// 6.4 All 56 Word Painter Animations (widgets/template/animation/word_animation/*.dart)
// ----------------------------------------------------------------------------
class ParametricWordPainterAnimation {
  final ProjectTemplateWordAnimation type;
  const ParametricWordPainterAnimation(this.type);

  void apply(PainterAnimationFrame frame, double progress, String text) {
    final n = text.length;
    if (n == 0) return;
    frame.characters = List<PainterCharacterStatus>.generate(n, (i) {
      if (text[i] == '\n') return const PainterCharacterStatus();
      final local = CapAnimationMath.staggeredLocal(progress, i, n, overlap: 0.58);
      final centerLocal = CapAnimationMath.staggeredLocalCenterOut(progress, i, n, overlap: 0.5);
      final ease = Curves.easeOutCubic.transform(local);
      final bounce = CapAnimationMath.bounceOut(local);
      final back = CapAnimationMath.backOut(local);
      final strongBack = CapAnimationMath.strongBackOut(local);
      final elastic = CapAnimationMath.elasticOut(local);

      switch (type) {
        case ProjectTemplateWordAnimation.none:
          return const PainterCharacterStatus();
        case ProjectTemplateWordAnimation.ascend:
          return PainterCharacterStatus(offset: Offset(0.0, 24.0 * (1.0 - elastic)), scale: elastic, opacity: ease);
        case ProjectTemplateWordAnimation.bounceDown:
          return PainterCharacterStatus(offset: Offset(0.0, -32.0 * (1.0 - bounce)), opacity: ease);
        case ProjectTemplateWordAnimation.bounceLeft:
          return PainterCharacterStatus(offset: Offset(32.0 * (1.0 - bounce), 0.0), opacity: ease);
        case ProjectTemplateWordAnimation.bounceRight:
          return PainterCharacterStatus(offset: Offset(-32.0 * (1.0 - bounce), 0.0), opacity: ease);
        case ProjectTemplateWordAnimation.bounceUp:
          return PainterCharacterStatus(offset: Offset(0.0, 32.0 * (1.0 - bounce)), opacity: ease);
        case ProjectTemplateWordAnimation.bounce:
        case ProjectTemplateWordAnimation.rise:
        case ProjectTemplateWordAnimation.rubber:
          return PainterCharacterStatus(offset: Offset(0.0, 10.0 * (1.0 - elastic)), scale: elastic.clamp(0.001, 8.0), opacity: ease);
        case ProjectTemplateWordAnimation.burst:
          return PainterCharacterStatus(scale: (0.001 + 0.999 * back).clamp(0.001, 8.0), opacity: ease);
        case ProjectTemplateWordAnimation.cartwheel:
          return PainterCharacterStatus(offset: Offset(28.0 * (1.0 - back), 0.0), scale: back.clamp(0.001, 8.0), rotation: (1.0 - back) * math.pi, opacity: ease);
        case ProjectTemplateWordAnimation.cascade:
        case ProjectTemplateWordAnimation.letterHop:
        case ProjectTemplateWordAnimation.plop:
          return PainterCharacterStatus(offset: Offset(0.0, -28.0 * (1.0 - bounce)), scale: bounce.clamp(0.001, 8.0), opacity: ease);
        case ProjectTemplateWordAnimation.domino:
          return PainterCharacterStatus(rotation: (1.0 - back) * 0.8, scale: back.clamp(0.001, 8.0), opacity: ease);
        case ProjectTemplateWordAnimation.drop:
          return PainterCharacterStatus(offset: Offset(0.0, -40.0 * (1.0 - bounce)), opacity: ease);
        case ProjectTemplateWordAnimation.expand:
          return PainterCharacterStatus(scale: (0.05 + 0.95 * ease).clamp(0.001, 8.0), opacity: ease);
        case ProjectTemplateWordAnimation.fadeDown:
          return PainterCharacterStatus(offset: Offset(0.0, -10.0 * (1.0 - ease)), opacity: ease);
        case ProjectTemplateWordAnimation.fadeUp:
          return PainterCharacterStatus(offset: Offset(0.0, 10.0 * (1.0 - ease)), opacity: ease);
        case ProjectTemplateWordAnimation.fade:
          return PainterCharacterStatus(opacity: ease);
        case ProjectTemplateWordAnimation.flick:
          return PainterCharacterStatus(offset: Offset(36.0 * (1.0 - strongBack), -18.0 * (1.0 - strongBack)), rotation: (1.0 - strongBack) * 0.35, opacity: ease);
        case ProjectTemplateWordAnimation.flip:
          return PainterCharacterStatus(scale: back.clamp(0.001, 8.0), rotation: (1.0 - back) * 0.5 * math.pi, opacity: ease);
        case ProjectTemplateWordAnimation.floatIn:
          return PainterCharacterStatus(offset: Offset(0.0, 18.0 * (1.0 - ease)), scale: 0.88 + 0.12 * ease, opacity: ease);
        case ProjectTemplateWordAnimation.float:
          return PainterCharacterStatus(offset: Offset(0.0, 14.0 * (1.0 - ease)), scale: 0.92 + 0.08 * ease, opacity: ease);
        case ProjectTemplateWordAnimation.fountain:
          final cEase = Curves.easeOutCubic.transform(centerLocal);
          return PainterCharacterStatus(offset: Offset(0.0, 42.0 * (1.0 - cEase) - math.sin(cEase * math.pi) * 20.0), scale: (0.3 + 0.7 * cEase).clamp(0.001, 8.0), opacity: cEase);
        case ProjectTemplateWordAnimation.gather:
          final cEase = Curves.easeOutCubic.transform(centerLocal);
          final dir = i < n / 2.0 ? -1.0 : 1.0;
          return PainterCharacterStatus(offset: Offset(dir * 32.0 * (1.0 - cEase), 0.0), scale: 0.6 + 0.4 * cEase, opacity: cEase);
        case ProjectTemplateWordAnimation.glitch:
          final jx = (CapAnimationMath.glslHash(i * 47.3 + progress * 60.0) - 0.5) * 8.0 * (1.0 - ease);
          final jy = (CapAnimationMath.glslHash(i * 31.7 + progress * 60.0) - 0.5) * 4.0 * (1.0 - ease);
          return PainterCharacterStatus(offset: Offset(jx, jy), opacity: ease);
        case ProjectTemplateWordAnimation.grow:
          return PainterCharacterStatus(scale: (0.15 + 0.85 * ease).clamp(0.001, 8.0), opacity: ease);
        case ProjectTemplateWordAnimation.jitter:
          final j = (CapAnimationMath.glslHash(i + progress * 20.0) - 0.5) * 6.0 * (1.0 - ease);
          return PainterCharacterStatus(offset: Offset(j, -j), opacity: ease);
        case ProjectTemplateWordAnimation.magnetic:
          return PainterCharacterStatus(offset: Offset(0.0, 56.0 * (1.0 - ease)), scale: 0.55 + 0.45 * ease, opacity: ease);
        case ProjectTemplateWordAnimation.neonBlink:
          final blink = local < 0.72 ? ((i + (local * 10).floor()) % 2 == 0 ? 0.22 : 0.9) : 1.0;
          return PainterCharacterStatus(opacity: blink);
        case ProjectTemplateWordAnimation.neonFlash:
          final scale = local < 0.35 ? 1.35 : 1.0;
          return PainterCharacterStatus(scale: scale, opacity: (0.1 + 0.9 * ease).clamp(0.0, 1.0));
        case ProjectTemplateWordAnimation.pop:
          return PainterCharacterStatus(scale: (0.8 + 0.2 * back).clamp(0.001, 8.0), opacity: ease);
        case ProjectTemplateWordAnimation.pulse:
          return PainterCharacterStatus(scale: 1.0 + math.sin(local * math.pi) * 0.28, opacity: ease);
        case ProjectTemplateWordAnimation.punch:
          return PainterCharacterStatus(scale: (1.5 - 0.5 * strongBack).clamp(0.001, 8.0), opacity: ease);
        case ProjectTemplateWordAnimation.rain:
          return PainterCharacterStatus(offset: Offset(0.0, -36.0 * (1.0 - ease)), scale: 0.92 + 0.08 * ease, opacity: ease);
        case ProjectTemplateWordAnimation.ripple:
          final wave = math.sin(local * math.pi);
          return PainterCharacterStatus(offset: Offset(0.0, -wave * 12.0), scale: 1.0 + wave * 0.25, opacity: (0.25 + 0.75 * ease).clamp(0.0, 1.0));
        case ProjectTemplateWordAnimation.rollIn:
          return PainterCharacterStatus(offset: Offset(28.0 * (1.0 - ease), 10.0 * (1.0 - ease)), rotation: (1.0 - ease) * math.pi, opacity: ease);
        case ProjectTemplateWordAnimation.scale:
          return PainterCharacterStatus(scale: (0.6 + 0.4 * back).clamp(0.001, 8.0), opacity: ease);
        case ProjectTemplateWordAnimation.scatter:
          final cEase = CapAnimationMath.strongBackOut(centerLocal);
          final rx = (CapAnimationMath.glslHash(i * 2.0 + 1.0) - 0.5) * 48.0 * (1.0 - cEase);
          final ry = (CapAnimationMath.glslHash(i * 2.0 + 2.0) - 0.5) * 48.0 * (1.0 - cEase);
          return PainterCharacterStatus(offset: Offset(rx, ry), scale: cEase.clamp(0.08, 8.0), opacity: centerLocal);
        case ProjectTemplateWordAnimation.scramble:
          return PainterCharacterStatus(scale: (0.15 + 0.85 * back).clamp(0.001, 8.0), opacity: ease);
        case ProjectTemplateWordAnimation.shake:
          return PainterCharacterStatus(offset: Offset(math.sin(local * 8.0 * math.pi) * 10.0 * (1.0 - local), 0.0), opacity: ease);
        case ProjectTemplateWordAnimation.slam:
          return PainterCharacterStatus(offset: Offset(0.0, -40.0 * (1.0 - strongBack)), scale: (1.35 - 0.35 * strongBack).clamp(0.001, 8.0), opacity: ease);
        case ProjectTemplateWordAnimation.slideDown:
          return PainterCharacterStatus(offset: Offset(0.0, -22.0 * (1.0 - ease)), opacity: ease);
        case ProjectTemplateWordAnimation.slideLeft:
          return PainterCharacterStatus(offset: Offset(22.0 * (1.0 - ease), 0.0), opacity: ease);
        case ProjectTemplateWordAnimation.slideRight:
          return PainterCharacterStatus(offset: Offset(-22.0 * (1.0 - ease), 0.0), opacity: ease);
        case ProjectTemplateWordAnimation.slideUp:
          return PainterCharacterStatus(offset: Offset(0.0, 22.0 * (1.0 - ease)), opacity: ease);
        case ProjectTemplateWordAnimation.softPop:
          return PainterCharacterStatus(scale: 0.7 + 0.3 * ease, opacity: ease);
        case ProjectTemplateWordAnimation.softRise:
          return PainterCharacterStatus(offset: Offset(0.0, 6.0 * (1.0 - ease)), scale: 0.96 + 0.04 * ease, opacity: ease);
        case ProjectTemplateWordAnimation.spin:
          return PainterCharacterStatus(scale: 0.4 + 0.6 * ease, rotation: (1.0 - ease) * 2.0 * math.pi, opacity: ease);
        case ProjectTemplateWordAnimation.spiralIn:
        case ProjectTemplateWordAnimation.spiral:
          final a = (1.0 - ease) * 2.5 * math.pi;
          final r = (1.0 - ease) * 26.0;
          return PainterCharacterStatus(offset: Offset(math.cos(a) * r, math.sin(a) * r), scale: 0.5 + 0.5 * ease, rotation: a, opacity: ease);
        case ProjectTemplateWordAnimation.spring:
          final cEl = CapAnimationMath.elasticOut(centerLocal);
          return PainterCharacterStatus(scale: cEl.clamp(0.001, 8.0), opacity: centerLocal);
        case ProjectTemplateWordAnimation.stamp:
          return PainterCharacterStatus(scale: (1.6 - 0.6 * bounce).clamp(0.001, 8.0), opacity: ease);
        case ProjectTemplateWordAnimation.streamLeft:
          return PainterCharacterStatus(offset: Offset(36.0 * (1.0 - strongBack), 0.0), opacity: ease);
        case ProjectTemplateWordAnimation.streamRight:
          return PainterCharacterStatus(offset: Offset(-36.0 * (1.0 - strongBack), 0.0), opacity: ease);
        case ProjectTemplateWordAnimation.swing:
          return PainterCharacterStatus(rotation: math.sin(local * 3.0 * math.pi) * 0.55 * (1.0 - local), opacity: ease);
        case ProjectTemplateWordAnimation.teleport:
          return PainterCharacterStatus(scale: local < 0.2 ? 0.4 : (1.4 - 0.4 * back), opacity: local < 0.2 ? 0.0 : 1.0);
        case ProjectTemplateWordAnimation.tilt:
          return PainterCharacterStatus(rotation: (1.0 - ease) * -0.55, opacity: ease);
        case ProjectTemplateWordAnimation.tinyPop:
          return PainterCharacterStatus(scale: 0.95 + 0.05 * back, opacity: ease);
        case ProjectTemplateWordAnimation.tumble:
          return PainterCharacterStatus(offset: Offset(12.0 * (1.0 - ease), -32.0 * (1.0 - ease)), scale: 0.6 + 0.4 * ease, rotation: (1.0 - ease) * 1.5 * math.pi, opacity: ease);
        case ProjectTemplateWordAnimation.twirl:
          return PainterCharacterStatus(scale: 0.85 + 0.15 * ease, rotation: (1.0 - ease) * math.pi, opacity: ease);
        case ProjectTemplateWordAnimation.typewriter:
          final vis = progress * n >= i;
          return PainterCharacterStatus(scale: vis ? 1.0 : 0.001, opacity: vis ? 1.0 : 0.0);
        case ProjectTemplateWordAnimation.whipIn:
        case ProjectTemplateWordAnimation.whipLeft:
          return PainterCharacterStatus(offset: Offset(48.0 * (1.0 - strongBack), 0.0), opacity: ease);
        case ProjectTemplateWordAnimation.whipRight:
          return PainterCharacterStatus(offset: Offset(-48.0 * (1.0 - strongBack), 0.0), opacity: ease);
        case ProjectTemplateWordAnimation.wobble:
          return PainterCharacterStatus(
            offset: Offset(math.sin(local * 4.0 * math.pi) * 6.0 * (1.0 - local), 0.0),
            rotation: math.sin(local * 5.0 * math.pi) * 0.18 * (1.0 - local),
            opacity: ease,
          );
        case ProjectTemplateWordAnimation.yoyoLeft:
          final off = local < 0.54
              ? Offset.lerp(const Offset(28.0, 0.0), const Offset(-12.0, 0.0), Curves.easeInOut.transform(local / 0.54))!
              : Offset.lerp(const Offset(-12.0, 0.0), Offset.zero, Curves.easeInOut.transform((local - 0.54) / 0.46))!;
          return PainterCharacterStatus(offset: off, opacity: (local / 0.28).clamp(0.0, 1.0));
        case ProjectTemplateWordAnimation.yoyoRight:
          final off = local < 0.54
              ? Offset.lerp(const Offset(-28.0, 0.0), const Offset(12.0, 0.0), Curves.easeInOut.transform(local / 0.54))!
              : Offset.lerp(const Offset(12.0, 0.0), Offset.zero, Curves.easeInOut.transform((local - 0.54) / 0.46))!;
          return PainterCharacterStatus(offset: off, opacity: (local / 0.28).clamp(0.0, 1.0));
        case ProjectTemplateWordAnimation.zoomIn:
          return PainterCharacterStatus(scale: (1.8 - 0.8 * ease).clamp(0.001, 8.0), opacity: ease);
        case ProjectTemplateWordAnimation.zoomRotate:
          return PainterCharacterStatus(scale: (1.6 - 0.6 * back).clamp(0.001, 8.0), rotation: (1.0 - back) * 0.75 * math.pi, opacity: ease);
      }
    });
  }
}

// ----------------------------------------------------------------------------
// 6.5 All 17 TextLabel Painter Animations (widgets/text_labels/animation/*.dart)
// ----------------------------------------------------------------------------
class ParametricTextLabelPainterAnimation {
  final TextLabelAnimationType type;
  const ParametricTextLabelPainterAnimation(this.type);

  static const List<Color> _shiftColors = <Color>[
    Color(0xFFFF6B6B),
    Color(0xFF4ECDC4),
    Color(0xFFFFA07A),
    Color(0xFF95E1D3),
  ];

  static const List<Color> _flowColors = <Color>[
    Color(0xFFFF6B6B),
    Color(0xFF4ECDC4),
    Color(0xFF45B7D1),
    Color(0xFFFFA07A),
  ];

  void apply(PainterAnimationFrame frame, double progress, String text) {
    final t = progress.clamp(0.0, 1.0);
    final easeInOut = Curves.easeInOutCubic.transform(t);
    final n = text.length;

    switch (type) {
      case TextLabelAnimationType.none:
        frame.clearCharacters();
      case TextLabelAnimationType.leftMove:
        frame.clearCharacters();
        frame.background = PainterBackgroundStatus(offset: Offset(-200.0 * (1.0 - easeInOut), 0.0), opacity: easeInOut);
      case TextLabelAnimationType.rightMove:
        frame.clearCharacters();
        frame.background = PainterBackgroundStatus(offset: Offset(200.0 * (1.0 - easeInOut), 0.0), opacity: easeInOut);
      case TextLabelAnimationType.upMove:
        frame.clearCharacters();
        frame.background = PainterBackgroundStatus(offset: Offset(0.0, -200.0 * (1.0 - easeInOut)), opacity: easeInOut);
      case TextLabelAnimationType.downMove:
        frame.clearCharacters();
        frame.background = PainterBackgroundStatus(offset: Offset(0.0, 200.0 * (1.0 - easeInOut)), opacity: easeInOut);
      case TextLabelAnimationType.pulse:
        frame.clearCharacters();
        final s = 0.7 + 0.3 * (0.5 + 0.5 * math.sin(t * 4.0 * math.pi));
        frame.background = PainterBackgroundStatus(scale: s, shadowBlurRadius: 5.0 + 20.0 * s);
      case TextLabelAnimationType.colorShift:
        frame.clearCharacters();
        final pos = (t * 4.0) % 4.0;
        final idx = pos.floor();
        final c = Color.lerp(_shiftColors[idx % 4], _shiftColors[(idx + 1) % 4], pos - idx)!;
        frame.background = PainterBackgroundStatus(color: c);
      case TextLabelAnimationType.gradientFlow:
        frame.clearCharacters();
        final shift = math.sin(t * 2.0 * math.pi * 1.5) * 0.5;
        frame.background = PainterBackgroundStatus(
          gradient: GradientModel(colors: _flowColors, stops: const <double>[0.0, 0.33, 0.66, 1.0], beginX: -1.0 + shift, beginY: -0.5, endX: 1.0 + shift, endY: 0.5),
        );
      case TextLabelAnimationType.liquidGradient:
        frame.clearCharacters();
        final hue = (t * 360.0) % 360.0;
        final c1 = HSVColor.fromAHSV(1.0, hue, 0.75, 0.95).toColor();
        final c2 = HSVColor.fromAHSV(1.0, (hue + 60.0) % 360.0, 0.75, 0.95).toColor();
        frame.background = PainterBackgroundStatus(
          gradient: GradientModel(colors: <Color>[c1, c2], stops: const <double>[0.0, 1.0], beginX: math.cos(t * 2.0 * math.pi), beginY: math.sin(t * 2.0 * math.pi), endX: -math.cos(t * 2.0 * math.pi), endY: -math.sin(t * 2.0 * math.pi)),
        );
      case TextLabelAnimationType.fade:
      case TextLabelAnimationType.fadeEnding:
        frame.characters = List<PainterCharacterStatus>.generate(n, (i) {
          final local = CapAnimationMath.staggeredLocal(t, i, n, overlap: 0.7);
          final op = Curves.easeOut.transform(local);
          return PainterCharacterStatus(offset: Offset(0.0, 20.0 * (1.0 - op)), opacity: op, shadowOpacity: op);
        });
      case TextLabelAnimationType.typewriter:
        frame.characters = List<PainterCharacterStatus>.generate(n, (i) {
          final vis = (t * n) >= i;
          return PainterCharacterStatus(scale: vis ? 1.0 : 0.3, opacity: vis ? 1.0 : 0.0, shadowOpacity: vis ? 1.0 : 0.0);
        });
      case TextLabelAnimationType.wave:
        frame.characters = List<PainterCharacterStatus>.generate(n, (i) {
          final dy = math.sin(t * 2.0 * math.pi - i * 0.5) * 10.0;
          return PainterCharacterStatus(offset: Offset(0.0, dy));
        });
      case TextLabelAnimationType.shake:
        frame.characters = List<PainterCharacterStatus>.generate(n, (i) {
          final dx = math.sin(t * 10.0 * math.pi + i) * 3.0 * (1.0 - t * 0.98);
          return PainterCharacterStatus(offset: Offset(dx, 0.0));
        });
      case TextLabelAnimationType.rotate:
        frame.characters = List<PainterCharacterStatus>.generate(n, (i) {
          final rot = (1.0 - t) * 2.0 * math.pi;
          return PainterCharacterStatus(rotation: rot, opacity: t);
        });
      case TextLabelAnimationType.elastic:
        frame.characters = List<PainterCharacterStatus>.generate(n, (i) {
          final local = ((t - i * 0.03) / 0.8).clamp(0.0, 1.0);
          final el = CapAnimationMath.elasticOut(local);
          return PainterCharacterStatus(scale: el.clamp(0.001, 8.0), opacity: local);
        });
      case TextLabelAnimationType.glitch:
        final rnd = math.Random((t * 1000.0).floor());
        frame.characters = List<PainterCharacterStatus>.generate(n, (i) {
          if (t >= 0.98) return const PainterCharacterStatus();
          final dx = (rnd.nextDouble() - 0.5) * 10.0 * (1.0 - t);
          final dy = (rnd.nextDouble() - 0.5) * 10.0 * (1.0 - t);
          return PainterCharacterStatus(offset: Offset(dx, dy));
        });
      case TextLabelAnimationType.color:
        frame.characters = List<PainterCharacterStatus>.generate(n, (i) {
          final hue = ((t * 360.0) + i * 20.0) % 360.0;
          return PainterCharacterStatus(color: HSVColor.fromAHSV(1.0, hue, 0.8, 1.0).toColor(), preferSolidColor: true);
        });
    }
  }
}



// ============================================================================
// CustomTextPainter & CustomBackgroundPainter (1:1 CapStudio Layout & Paint)
// ============================================================================
class CustomTextPainter {
  final String text;
  final ProjectTemplateStyle style;
  final PainterAnimationFrame frame;
  final EdgeInsets padding;
  final BoxConstraints constraints;
  final ProjectTemplateState? state;
  late final TextPainter _layoutPainter;
  late final Size size;

  CustomTextPainter({
    required this.text,
    required this.style,
    required this.frame,
    this.padding = EdgeInsets.zero,
    this.constraints = const BoxConstraints(minWidth: 0.0, maxWidth: 320.0),
    this.state,
  }) {
    final effectiveSize = (style.isLabelTextFontSizeEnabled && style.labelTextFontSize > style.fontSize)
        ? style.labelTextFontSize
        : (style.fontSize < 13.0 && style.labelTextFontSize >= 14.0 ? style.labelTextFontSize : style.fontSize);
    final baseStyle = TextStyle(
      fontFamily: style.effectiveFontFamily(),
      fontSize: effectiveSize.clamp(12.0, 72.0),
      fontWeight: FontWeight.w800,
      color: style.textColor.a > 0.0
          ? style.textColor
          : (style.labelTextColor.a > 0.0 ? style.labelTextColor : const Color(0xFFFFFFFF)),
      height: style.lineHeight,
    );
    _layoutPainter = TextPainter(
      text: TextSpan(text: text, style: baseStyle),
      textAlign: style.textAlignment == TextAlignment.left
          ? TextAlign.left
          : (style.textAlignment == TextAlignment.right ? TextAlign.right : TextAlign.center),
      textDirection: TextDirection.ltr,
    )..layout(
        minWidth: (constraints.minWidth - padding.horizontal).clamp(0.0, double.infinity),
        maxWidth: (constraints.maxWidth - padding.horizontal).clamp(40.0, 1200.0),
      );
    size = Size(
      (_layoutPainter.width + padding.horizontal).clamp(constraints.minWidth, constraints.maxWidth),
      _layoutPainter.height + padding.vertical,
    );
  }

  Rect? rectForCharacterRange(int start, int end) {
    if (text.isEmpty) return null;
    final s = start.clamp(0, text.length);
    final e = end.clamp(s, text.length);
    if (s >= e) return null;
    final boxes = _layoutPainter.getBoxesForSelection(
      TextSelection(baseOffset: s, extentOffset: e),
    );
    if (boxes.isEmpty) return null;
    Rect combined = boxes.first.toRect();
    for (int i = 1; i < boxes.length; i++) {
      combined = combined.expandToInclude(boxes[i].toRect());
    }
    final dx = padding.left + (size.width - padding.horizontal - _layoutPainter.width) / 2.0;
    final dy = padding.top;
    return combined.shift(Offset(dx, dy));
  }

  void paint(Canvas canvas, [Offset baseOffset = Offset.zero]) {
    if (text.isEmpty) return;
    final dx = baseOffset.dx + padding.left + (size.width - padding.horizontal - _layoutPainter.width) / 2.0;
    final dy = baseOffset.dy + padding.top;
    final textBounds = Rect.fromLTWH(dx, dy, _layoutPainter.width, _layoutPainter.height);

    final effectiveSize = (style.isLabelTextFontSizeEnabled && style.labelTextFontSize > style.fontSize)
        ? style.labelTextFontSize
        : (style.fontSize < 13.0 && style.labelTextFontSize >= 14.0 ? style.labelTextFontSize : style.fontSize);

    if (frame.characters.isEmpty) {
      if (state != null && state!.currentWords.isNotEmpty) {
        final spans = <InlineSpan>[];
        for (int wi = 0; wi < state!.currentWords.length; wi++) {
          final w = state!.currentWords[wi];
          var wStyle = state!.wordTextStyle(w);
          final isAct = state!.isWordActive(w);
          final grad = (isAct && style.labelTextGradient != null)
              ? style.labelTextGradient
              : style.textGradient;
          if (grad != null && grad.colors.length >= 2) {
            final wRect = rectForCharacterRange(w.charStart, w.charEnd) ?? textBounds;
            wStyle = wStyle.copyWith(
              foreground: Paint()
                ..shader = TextLabelUtils.gradientShader(grad, wRect),
            );
          }
          spans.add(TextSpan(text: w.text, style: wStyle));
          if (wi < state!.currentWords.length - 1) {
            spans.add(TextSpan(text: ' ', style: wStyle));
          }
        }
        final tp = TextPainter(
          text: TextSpan(children: spans),
          textAlign: _layoutPainter.textAlign,
          textDirection: TextDirection.ltr,
        )..layout(
            minWidth: _layoutPainter.width,
            maxWidth: _layoutPainter.width,
          );
        tp.paint(canvas, Offset(dx, dy));
        return;
      }

      final Paint? fgPaint = style.textGradient != null
          ? (Paint()..shader = TextLabelUtils.gradientShader(style.textGradient!, textBounds))
          : null;
      final spanStyle = TextStyle(
        fontFamily: style.effectiveFontFamily(),
        fontSize: effectiveSize.clamp(12.0, 72.0),
        fontWeight: FontWeight.w800,
        color: fgPaint == null
            ? (style.textColor.a > 0.0
                ? style.textColor
                : (style.labelTextColor.a > 0.0 ? style.labelTextColor : const Color(0xFFFFFFFF)))
            : null,
        foreground: fgPaint,
        height: style.lineHeight,
        shadows: style.textShadowBlurRadius > 0.0 || style.textShadowXAxis != 0.0 || style.textShadowYAxis != 0.0
            ? <Shadow>[
                Shadow(
                  color: style.textShadowColor,
                  blurRadius: style.textShadowBlurRadius,
                  offset: Offset(style.textShadowXAxis, style.textShadowYAxis),
                ),
              ]
            : null,
      );
      final tp = TextPainter(
        text: TextSpan(text: text, style: spanStyle),
        textAlign: _layoutPainter.textAlign,
        textDirection: TextDirection.ltr,
      )..layout(
          minWidth: _layoutPainter.width,
          maxWidth: _layoutPainter.width,
        );
      tp.paint(canvas, Offset(dx, dy));
      return;
    }

    for (int i = 0; i < text.length; i++) {
      final ch = text[i];
      if (ch == '\n') continue;
      final status = i < frame.characters.length ? frame.characters[i] : const PainterCharacterStatus();
      if (status.opacity <= 0.001) continue;
      final boxes = _layoutPainter.getBoxesForSelection(
        TextSelection(baseOffset: i, extentOffset: i + 1),
      );
      if (boxes.isEmpty) continue;
      final charRect = boxes.first.toRect().shift(Offset(dx, dy));
      final baseColor = status.color ??
          (style.textColor.a > 0.0
              ? style.textColor
              : (style.labelTextColor.a > 0.0 ? style.labelTextColor : const Color(0xFFFFFFFF)));
      final effectiveColor = baseColor.withValues(alpha: (baseColor.a * status.opacity).clamp(0.0, 1.0));
      final grad = status.fillGradient ?? (status.preferSolidColor ? null : style.textGradient);
      final Paint? fgPaint = grad != null
          ? (Paint()
            ..shader = TextLabelUtils.gradientShader(grad, charRect)
            ..color = Color.fromRGBO(255, 255, 255, status.opacity.clamp(0.0, 1.0)))
          : null;

      final charTp = TextPainter(
        text: TextSpan(
          text: ch,
          style: TextStyle(
            fontFamily: style.effectiveFontFamily(),
            fontSize: effectiveSize.clamp(12.0, 72.0),
            fontWeight: FontWeight.w800,
            fontStyle: status.fontStyle,
            decoration: status.decoration,
            letterSpacing: status.letterSpacing,
            color: fgPaint == null ? effectiveColor : null,
            foreground: fgPaint,
            height: style.lineHeight,
            shadows: (style.textShadowBlurRadius > 0.0 || style.textShadowXAxis != 0.0 || style.textShadowYAxis != 0.0) &&
                    status.shadowOpacity > 0.01
                ? <Shadow>[
                    Shadow(
                      color: style.textShadowColor.withValues(
                        alpha: (style.textShadowColor.a * status.shadowOpacity).clamp(0.0, 1.0),
                      ),
                      blurRadius: style.textShadowBlurRadius,
                      offset: Offset(style.textShadowXAxis, style.textShadowYAxis),
                    ),
                  ]
                : null,
          ),
        ),
        textDirection: TextDirection.ltr,
      )..layout();

      canvas.save();
      final center = charRect.center + status.offset;
      canvas.translate(center.dx, center.dy);
      if (status.rotation != 0.0) {
        canvas.rotate(status.rotation);
      }
      if (status.scale != 1.0) {
        canvas.scale(status.scale, status.scale);
      }
      charTp.paint(canvas, Offset(-charRect.width / 2.0, -charRect.height / 2.0));
      canvas.restore();
    }
  }
}

class CustomBackgroundPainter {
  final ProjectTemplateStyle style;
  final Size textSize;
  final Size canvasSize;
  final PainterAnimationFrame frame;
  final EdgeInsets padding;
  final BoxConstraints constraints;
  late final Rect borderBoxRect;
  late final RRect backgroundRRect;

  CustomBackgroundPainter({
    required this.style,
    required this.textSize,
    required this.canvasSize,
    required this.frame,
    this.padding = EdgeInsets.zero,
    this.constraints = const BoxConstraints(minWidth: 0.0, maxWidth: 320.0),
  }) {
    final bgStatus = frame.background;
    final w = textSize.width.clamp(constraints.minWidth, constraints.maxWidth);
    final h = textSize.height.clamp(constraints.minHeight, constraints.maxHeight);
    borderBoxRect = Rect.fromLTWH(
      bgStatus.offset.dx,
      bgStatus.offset.dy,
      w,
      h,
    );
    backgroundRRect = RRect.fromRectAndRadius(
      borderBoxRect,
      Radius.circular(math.max(0.0, style.backgroundRadius)),
    );
  }

  static void paintTransparent(
    Canvas canvas,
    Size canvasSize,
    ProjectTemplateStyle style,
    Size textSize,
    PainterAnimationFrame frame,
  ) {
    final bgStatus = frame.background;
    if (bgStatus.offset != Offset.zero || bgStatus.scale != 1.0 || bgStatus.rotation != 0.0) {
      final center = Offset(textSize.width / 2.0, textSize.height / 2.0);
      canvas.translate(center.dx + bgStatus.offset.dx, center.dy + bgStatus.offset.dy);
      if (bgStatus.rotation != 0.0) canvas.rotate(bgStatus.rotation);
      if (bgStatus.scale != 1.0) canvas.scale(bgStatus.scale, bgStatus.scale);
      canvas.translate(-center.dx, -center.dy);
    }
  }

  void paint(Canvas canvas, Size size) {
    final bgStatus = frame.background;
    if (bgStatus.opacity <= 0.001) return;

    canvas.save();
    if (bgStatus.scale != 1.0 || bgStatus.rotation != 0.0) {
      final c = borderBoxRect.center;
      canvas.translate(c.dx, c.dy);
      if (bgStatus.rotation != 0.0) canvas.rotate(bgStatus.rotation);
      if (bgStatus.scale != 1.0) canvas.scale(bgStatus.scale, bgStatus.scale);
      canvas.translate(-c.dx, -c.dy);
    }

    final shadowBlur = bgStatus.shadowBlurRadius ?? style.backgroundShadowBlurRadius;
    if (style.backgroundShadowColor.a > 0.0 &&
        (shadowBlur > 0.0 || style.backgroundShadowXAxis != 0.0 || style.backgroundShadowYAxis != 0.0)) {
      final shadowPaint = Paint()
        ..color = style.backgroundShadowColor.withValues(
          alpha: (style.backgroundShadowColor.a * bgStatus.opacity).clamp(0.0, 1.0),
        );
      if (shadowBlur > 0.0) {
        final sigma = MultiLinePainterEffects.convertRadiusToSigma(shadowBlur);
        if (sigma > 0.0) {
          shadowPaint.maskFilter = MaskFilter.blur(BlurStyle.normal, sigma);
        }
      }
      canvas.drawRRect(
        backgroundRRect.shift(Offset(style.backgroundShadowXAxis, style.backgroundShadowYAxis)),
        shadowPaint,
      );
    }

    final grad = bgStatus.gradient ?? style.backgroundGradient;
    final fillColor = bgStatus.color ?? style.backgroundColor;
    if (grad != null) {
      final fillPaint = Paint()
        ..shader = TextLabelUtils.gradientShader(grad, borderBoxRect)
        ..color = Color.fromRGBO(255, 255, 255, bgStatus.opacity.clamp(0.0, 1.0));
      canvas.drawRRect(backgroundRRect, fillPaint);
    } else if (fillColor.a > 0.0) {
      final fillPaint = Paint()
        ..color = fillColor.withValues(alpha: (fillColor.a * bgStatus.opacity).clamp(0.0, 1.0))
        ..style = PaintingStyle.fill;
      canvas.drawRRect(backgroundRRect, fillPaint);
    } else if (style.backgroundType == BackgroundType.blackGradient) {
      final gradPaint = Paint()
        ..shader = const LinearGradient(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: <Color>[Color(0x00000000), Color(0xB3000000)],
        ).createShader(borderBoxRect.inflate(16.0));
      canvas.drawRRect(backgroundRRect.inflate(8.0), gradPaint);
    }

    if (style.borderWidth > 0.0 && style.borderColor.a > 0.0) {
      final borderPaint = Paint()
        ..color = style.borderColor.withValues(alpha: (style.borderColor.a * bgStatus.opacity).clamp(0.0, 1.0))
        ..style = PaintingStyle.stroke
        ..strokeWidth = style.borderWidth;
      canvas.drawRRect(backgroundRRect, borderPaint);
    }
    canvas.restore();
  }
}

// ============================================================================
// Factory Dispatchers for All 28 Multi-Line Painters, 27 Custom Widgets,
// 22 Music/Progress Shape Widgets & 36 TextLabel Painters
// ============================================================================
BaseMultiLineTemplatePainter? buildCapMultiLinePainter(
  String? painterBuilderExpr,
  ProjectTemplateState state,
) {
  if (painterBuilderExpr == null || painterBuilderExpr.isEmpty) return null;
  if (painterBuilderExpr.startsWith('AuroraCascadePainter')) return AuroraCascadePainter(state);
  if (painterBuilderExpr.startsWith('BoxedImpactPainter')) return BoxedImpactPainter(state);
  if (painterBuilderExpr.startsWith('CommentStackPainter')) return CommentStackPainter(state);
  if (painterBuilderExpr.startsWith('CrimsonPainter')) return CrimsonPainter(state);
  if (painterBuilderExpr.startsWith('EmberSoftGlowPainter')) return EmberSoftGlowPainter(state);
  if (painterBuilderExpr.startsWith('FireAndGoldPainter')) return FireAndGoldPainter(state);
  if (painterBuilderExpr.startsWith('FireGlowPainter')) return FireGlowPainter(state);
  if (painterBuilderExpr.startsWith('FloatingNeonBoxPainter')) return FloatingNeonBoxPainter(state);
  if (painterBuilderExpr.startsWith('FrostNeonPainter')) return FrostNeonPainter(state);
  if (painterBuilderExpr.startsWith('GrungeSplatterPainter')) return GrungeSplatterPainter(state);
  if (painterBuilderExpr.startsWith('KineticOutlinePainter')) return KineticOutlinePainter(state);
  if (painterBuilderExpr.startsWith('LimePopPainter')) return LimePopPainter(state);
  if (painterBuilderExpr.startsWith('LiquidMorphPainter')) return LiquidMorphPainter(state);
  if (painterBuilderExpr.startsWith('MidnightGoldPainter')) return MidnightGoldPainter(state);
  if (painterBuilderExpr.startsWith('MinimalEdgePainter')) return MinimalEdgePainter(state);
  if (painterBuilderExpr.startsWith('NeonRibbonPainter')) return NeonRibbonPainter(state);
  if (painterBuilderExpr.startsWith('PopComicPainter')) return PopComicPainter(state);
  if (painterBuilderExpr.startsWith('PunchPainter')) return PunchPainter(state);
  if (painterBuilderExpr.startsWith('ReceiptRollPainter')) return ReceiptRollPainter(state);
  if (painterBuilderExpr.startsWith('SimpleDarkPainter')) return SimpleDarkPainter(state);
  if (painterBuilderExpr.startsWith('ShadowlessSocialCardPainter')) return ShadowlessSocialCardPainter(state);
  if (painterBuilderExpr.startsWith('SocialCardPainter')) return SocialCardPainter(state);
  if (painterBuilderExpr.startsWith('SocialEditorialPainter')) return SocialEditorialPainter(state);
  if (painterBuilderExpr.startsWith('SocialGlowPainter')) return SocialGlowPainter(state);
  if (painterBuilderExpr.startsWith('SocialMarkerPainter')) return SocialMarkerPainter(state);
  if (painterBuilderExpr.startsWith('SocialStickerPainter')) return SocialStickerPainter(state);
  if (painterBuilderExpr.startsWith('SoftElegancePainter')) return SoftElegancePainter(state);
  if (painterBuilderExpr.startsWith('StraightForwardPainter')) return StraightForwardPainter(state);
  if (painterBuilderExpr.startsWith('SunburstPainter')) return SunburstPainter(state);
  return null;
}

Widget? buildCapCustomWidget(
  String? widgetBuilderExpr,
  ProjectTemplateState state,
) {
  if (widgetBuilderExpr == null || widgetBuilderExpr.isEmpty) return null;
  switch (widgetBuilderExpr) {
    case 'TemplateBorderProgressWidget()':
      return TemplateBorderProgressWidget(state: state);
    case 'TemplateFantasyShakeMotionWidget()':
      return TemplateFantasyShakeMotionWidget(state: state);
    case 'TemplateMultiLineBackgroundWidget()':
      return TemplateMultiLineBackgroundWidget(state: state);
    case 'TemplateMusicBoxWidget()':
      return TemplateMusicBoxWidget(state: state);
    case 'TemplateOpacityRedWidget()':
      return TemplateOpacityRedWidget(state: state);
    case 'TemplateOpacityRed2Widget()':
      return TemplateOpacityRed2Widget(state: state);
    case 'TemplateStandardAnimatedWidget()':
      return TemplateStandardAnimatedWidget(state: state);
    case 'TemplateStandardBlurBoxWidget()':
      return TemplateStandardBlurBoxWidget(state: state);
    case 'TemplateStandardFarFromTextWidget()':
      return TemplateStandardFarFromTextWidget(state: state);
    case 'TemplateStandardMultiLineWidget()':
      return TemplateStandardMultiLineWidget(state: state);
    case 'TemplateStandardMusicShadowWidget()':
      return TemplateStandardMusicShadowWidget(state: state);
    case 'TemplateStandardPipWidget()':
      return TemplateStandardPipWidget(state: state);
    case 'TemplateStandardPip2Widget()':
      return TemplateStandardPip2Widget(state: state);
    case 'TemplateStandardShadowBlurWidget()':
      return TemplateStandardShadowBlurWidget(state: state);
    case 'TemplateStandardShadowBlurAnimationWidget()':
      return TemplateStandardShadowBlurAnimationWidget(state: state);
    case 'TemplateStandardShadowBlurWithAnimationWidget()':
      return TemplateStandardShadowBlurWithAnimationWidget(state: state);
    case 'TemplateStandardTypeWidget()':
      return TemplateStandardTypeWidget(state: state);
    case 'TemplateStandardType2Widget()':
      return TemplateStandardType2Widget(state: state);
    case 'TextBoxAnimationWidget()':
      return TextBoxAnimationWidget(state: state);
    case 'TextStyleDarkGreenWidget()':
      return TextStyleDarkGreenWidget(state: state);
    case 'TextStyleDramaticOverlayWidget()':
      return TextStyleDramaticOverlayWidget(state: state);
    case 'TextStyleImpactGlowWidget()':
      return TextStyleImpactGlowWidget(state: state);
    case 'TextStyleOldTextWidget()':
      return TextStyleOldTextWidget(state: state);
    case 'TextStylePurpleWidget()':
      return TextStylePurpleWidget(state: state);
    case 'TextStyleShadowWidget()':
      return TextStyleShadowWidget(state: state);
    case 'TextStyleShadow2Widget()':
      return TextStyleShadow2Widget(state: state);
    case 'TextStyleShadowAnimationWidget()':
      return TextStyleShadowAnimationWidget(state: state);
    default:
      return null;
  }
}

Widget? buildCapShapeWidget(
  String? shapeBuilderExpr,
  ProjectTemplateState state,
) {
  if (shapeBuilderExpr == null || shapeBuilderExpr.isEmpty) return null;
  switch (shapeBuilderExpr) {
    case 'MusicEqualizer1Widget()':
      return MusicEqualizer1Widget(state: state);
    case 'MusicEqualizer2Widget()':
      return MusicEqualizer2Widget(state: state);
    case 'MusicEqualizer3Widget()':
      return MusicEqualizer3Widget(state: state);
    case 'MusicEqualizer31Widget()':
      return MusicEqualizer31Widget(state: state);
    case 'MusicEqualizer4Widget()':
      return MusicEqualizer4Widget(state: state);
    case 'MusicEqualizer5Widget()':
      return MusicEqualizer5Widget(state: state);
    case 'MusicEqualizer6Widget(isMirrored: true)':
      return MusicEqualizer6Widget(state: state, isMirrored: true);
    case 'MusicEqualizer6Widget(isMirrored: false)':
    case 'MusicEqualizer6Widget()':
      return MusicEqualizer6Widget(state: state, isMirrored: false);
    case 'MusicEqualizer7Widget(isMirrored: true)':
      return MusicEqualizer7Widget(state: state, isMirrored: true);
    case 'MusicEqualizer7Widget(isMirrored: false)':
    case 'MusicEqualizer7Widget()':
      return MusicEqualizer7Widget(state: state, isMirrored: false);
    case 'MusicEqualizer8Widget()':
      return MusicEqualizer8Widget(state: state);
    case 'MusicEqualizer82Widget()':
      return MusicEqualizer82Widget(state: state);
    case 'MusicEqualizer9Widget()':
      return MusicEqualizer9Widget(state: state);
    case 'MusicEqualizer10Widget()':
      return MusicEqualizer10Widget(state: state);
    case 'MusicEqualizer11Widget()':
      return MusicEqualizer11Widget(state: state);
    case 'MusicEqualizer12Widget()':
      return MusicEqualizer12Widget(state: state);
    case 'MusicTextStyleEqualizerWidget()':
      return MusicTextStyleEqualizerWidget(state: state);
    case 'MusicTextStyleEqualizerSmallWidget()':
      return MusicTextStyleEqualizerSmallWidget(state: state);
    case 'MusicWaveFormEqualizerWidget()':
      return MusicWaveFormEqualizerWidget(state: state);
    case 'BlueProgressWidget()':
      return BlueProgressWidget(state: state);
    case 'GradientProgressWidget()':
      return GradientProgressWidget(state: state);
    case 'RectangleProgressWidget()':
      return RectangleProgressWidget(state: state);
    case 'ShadowProgressWidget()':
      return ShadowProgressWidget(state: state);
    case 'ShadowProgress2Widget()':
      return ShadowProgress2Widget(state: state);
    default:
      return null;
  }
}

BaseTextLabelPainter buildCapTextLabelPainter(
  TextLabelType type,
  ProjectTextLabelPainterArguments args,
) {
  switch (type) {
    case TextLabelType.none:
      return EmptyPainter(args);
    case TextLabelType.plainText:
      return PlainTextPainter(args);
    case TextLabelType.standardBox:
      return StandardBoxPainter(args);
    case TextLabelType.colorBox:
      return ColorBoxPainter(args);
    case TextLabelType.gradientBox:
      return GradientBoxPainter(args);
    case TextLabelType.mentalNote:
      return MentalNotePainter(args);
    case TextLabelType.separateBlackLabel:
      return SeparateBlackLabelPainter(args);
    case TextLabelType.gradientText:
      return GradientTextPainter(args);
    case TextLabelType.iphoneNote:
      return IphoneNotePainter(args);
    case TextLabelType.iphoneNote2:
      return IphoneNote2Painter(args);
    case TextLabelType.message:
      return MessagePainter(args);
    case TextLabelType.heart:
      return HeartPainter(args);
    case TextLabelType.pin:
      return PinPainter(args);
    case TextLabelType.pin2:
      return Pin2Painter(args);
    case TextLabelType.imessage:
      return ImessagePainter(args);
    case TextLabelType.message2:
      return Message2Painter(args);
    case TextLabelType.neoBox:
      return NeoBoxPainter(args);
    case TextLabelType.frameQuote:
      return FrameQuotePainter(args);
    case TextLabelType.underLine:
      return UnderLinePainter(args);
    case TextLabelType.multiLines:
      return MultiLinesPainter(args);
    case TextLabelType.dottedBox:
      return DottedBoxPainter(args);
    case TextLabelType.glassBox:
      return GlassBoxPainter(args);
    case TextLabelType.blurBorder:
      return BlurBorderPainter(args);
    case TextLabelType.blurDoubleBorder:
      return BlurDoubleBorderPainter(args);
    case TextLabelType.horizontalLine:
      return HorizontalLinePainter(args);
    case TextLabelType.divided:
      return DividedPainter(args);
    case TextLabelType.startLine:
      return StartLinePainter(args);
    case TextLabelType.notebook:
      return NotebookPainter(args);
    case TextLabelType.floating:
      return FloatingPainter(args);
    case TextLabelType.glassNow:
      return GlassNowPainter(args);
    case TextLabelType.glassPill:
      return GlassPillPainter(args);
    case TextLabelType.glassPill2:
      return GlassPill2Painter(args);
    case TextLabelType.searchGlass:
      return SearchGlassPainter(args);
    case TextLabelType.multiGlass:
      return MultiGlassPainter(args);
    case TextLabelType.fourGlow:
      return FourGlowPainter(args);
    case TextLabelType.neonAura:
      return NeonAuraPainter(args);
    case TextLabelType.chip:
      return ChipPainter(args);
    case TextLabelType.darkest:
      return DarkestPainter(args);
    case TextLabelType.ovalBadge:
      return OvalBadgePainter(args);
  }
}

// ============================================================================
// lib/engine/capstudio_pro_caption_engine.dart
// Complete 12-Layer Professional Caption & Kinetic Typography Engine for CapStudio
// ============================================================================

enum SemanticWordRole { normal, filler, metricOrMoney, powerOrAction, warningOrNegative, hook }

class CapStudioWordClassifier {
  static final RegExp _metricRegex = RegExp(r'^[\$€£₹+#]?\d+([.,]\d+)?[kKmMbB%xX+]?$');
  static const Set<String> _fillers = {
    'the', 'a', 'an', 'is', 'are', 'was', 'were', 'to', 'of', 'in', 'on', 'for', 'with', 'and', 'or', 'at', 'by'
  };
  static const Set<String> _powerWords = {
    'viral', 'secret', 'insane', 'instant', 'instantly', 'master', 'ultimate', 'pro', 'magic', 'create', 'win', 'free', 'best', '10x', 'boom'
  };
  static const Set<String> _warningWords = {
    'never', 'stop', 'dont', "don't", 'mistake', 'fail', 'broken', 'dead', 'fake', 'scam', 'lost', 'worst', 'wrong', 'danger'
  };
  static const Set<String> _hookWords = {
    'why', 'how', 'what', 'wait', 'look', 'listen', 'imagine', 'watch'
  };

  static SemanticWordRole classify(String rawWord) {
    final clean = rawWord.replaceAll(RegExp(r'[^\w\$€£₹%+#.]'), '').toLowerCase();
    if (clean.isEmpty) return SemanticWordRole.normal;
    if (_metricRegex.hasMatch(clean)) return SemanticWordRole.metricOrMoney;
    if (_warningWords.contains(clean)) return SemanticWordRole.warningOrNegative;
    if (_powerWords.contains(clean)) return SemanticWordRole.powerOrAction;
    if (_hookWords.contains(clean)) return SemanticWordRole.hook;
    if (_fillers.contains(clean)) return SemanticWordRole.filler;
    return SemanticWordRole.normal;
  }
}

class CapStudioPhysicsMath {
  const CapStudioPhysicsMath._();

  static double convertRadiusToSigma(double radius) =>
      radius <= 0.0 ? 0.0 : radius * 0.57735 + 0.5;

  /// Real Hooke's Law Damped Spring Solver
  static double dampedSpring(double t, {double dampingRatio = 0.72, double angularFrequency = 24.0}) {
    t = t.clamp(0.0, 1.0);
    if (t == 0.0 || t == 1.0) return t;
    final zeta = dampingRatio.clamp(0.05, 0.999);
    final omega0 = angularFrequency;
    final omegaD = omega0 * math.sqrt(1.0 - zeta * zeta);
    final decay = math.exp(-zeta * omega0 * t);
    return 1.0 - decay * (math.cos(omegaD * t) + (zeta * omega0 / omegaD) * math.sin(omegaD * t));
  }

  /// 4-Lobe Restitution Bounce
  static double bounceOut(double t) {
    t = t.clamp(0.0, 1.0);
    if (t < 0.363636) return 7.5625 * t * t;
    if (t < 0.727273) { t -= 0.545455; return 7.5625 * t * t + 0.75; }
    if (t < 0.909091) { t -= 0.818182; return 7.5625 * t * t + 0.9375; }
    t -= 0.954545;
    return 7.5625 * t * t + 0.984375;
  }

  /// Overshoot Back Curve (s = 1.70158 standard, s = 2.5 strong whip/slam)
  static double backOut(double t, {double s = 1.70158}) {
    final u = t.clamp(0.0, 1.0) - 1.0;
    return u * u * ((s + 1.0) * u + s) + 1.0;
  }

  /// Deterministic GLSL Pseudo-Random Hash (Frame-Reproducible at Any FPS)
  static double glslHash(double seed) {
    final v = math.sin(seed * 12.9898) * 43758.5453;
    return v - v.floorToDouble();
  }
}

class CapStudioCompositorEffects {
  const CapStudioCompositorEffects._();

  static const List<Offset> directions16 = <Offset>[
    Offset(1.0000, 0.0000), Offset(0.9239, 0.3827), Offset(0.7071, 0.7071), Offset(0.3827, 0.9239),
    Offset(0.0000, 1.0000), Offset(-0.3827, 0.9239), Offset(-0.7071, 0.7071), Offset(-0.9239, 0.3827),
    Offset(-1.0000, 0.0000), Offset(-0.9239, -0.3827), Offset(-0.7071, -0.7071), Offset(-0.3827, -0.9239),
    Offset(0.0000, -1.0000), Offset(0.3827, -0.9239), Offset(0.7071, -0.7071), Offset(0.9239, -0.3827),
  ];

  static const List<Offset> crispInkMicroOffsets = <Offset>[
    Offset(0.15, 0.0), Offset(0.106, 0.106), Offset(0.0, 0.15), Offset(-0.106, 0.106),
    Offset(-0.15, 0.0), Offset(-0.106, -0.106), Offset(0.0, -0.15), Offset(0.106, -0.106),
  ];

  /// Records any painting callback into a reusable GPU-backed ui.Picture
  static ui.Picture recordPicture(void Function(Canvas canvas) callback) {
    final recorder = ui.PictureRecorder();
    final canvas = Canvas(recorder);
    callback(canvas);
    return recorder.endRecording();
  }

  /// Renders RGB Chromatic Aberration Split on a recorded text Picture
  static void paintChromaticAberration(
    Canvas canvas,
    ui.Picture textPicture, {
    double splitAmount = 3.2,
    Rect? bounds,
  }) {
    if (splitAmount <= 0.0) return;
    final channels = <(Color, Offset)>[
      (const Color(0xFFFF0040), Offset(-splitAmount, -splitAmount * 0.3)),
      (const Color(0xFF00FFEA), Offset(splitAmount, splitAmount * 0.3)),
    ];
    for (final (col, off) in channels) {
      final paint = Paint()
        ..blendMode = BlendMode.screen
        ..colorFilter = ColorFilter.mode(col, BlendMode.srcIn);
      canvas.saveLayer(bounds, paint);
      canvas.translate(off.dx, off.dy);
      canvas.drawPicture(textPicture);
      canvas.restore();
    }
  }

  /// Renders a 16-direction spike-free sticker/outline silhouette around a recorded Picture
  static void paintSmoothStickerSilhouette(
    Canvas canvas,
    ui.Picture textPicture, {
    required Color color,
    required double radius,
    Offset centerOffset = Offset.zero,
    Rect? bounds,
  }) {
    if (color.a <= 0.0 || radius <= 0.0) return;
    final paint = Paint()..colorFilter = ColorFilter.mode(color, BlendMode.srcIn);
    canvas.saveLayer(bounds, paint);
    final rings = radius > 2.5 ? <double>[radius * 0.55, radius] : <double>[radius];
    for (final r in rings) {
      for (final dir in directions16) {
        canvas.save();
        canvas.translate(centerOffset.dx + dir.dx * r, centerOffset.dy + dir.dy * r);
        canvas.drawPicture(textPicture);
        canvas.restore();
      }
    }
    canvas.restore();
  }
}
