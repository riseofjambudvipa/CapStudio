// ignore_for_file: prefer_const_constructors, prefer_const_declarations, prefer_const_literals_to_create_immutables, unnecessary_import, deprecated_member_use, unused_element, dead_null_aware_expression
// ============================================================================
// CapStudio — Native Caption Runtime & Offscreen Export Renderer
// Renders all 120 ProjectTemplateType styles, 28 Multi-Line Painters,
// 27 Custom Widgets, 22 Music Equalizer & Progress Shapes, 39 TextLabels
// (36 Painters + BackdropFilter Blur), 138 Animations, and 72 Video Shadows
// ============================================================================
import 'dart:math' as math;
import 'dart:ui' as ui;
import 'package:collection/collection.dart';
import 'package:flutter/material.dart';
import '../../../core/logger/logger_service.dart';
import '../../../core/database/schemas/project.dart';
import '../../../core/database/schemas/word.dart';
import '../../../core/utils/color_utils.dart';
import '../domain/caption_engine.dart';
import '../domain/style_templates.dart';
import 'caption_style_models.dart';
import 'caption_style_painters.dart';
import 'caption_style_registry.dart';

ProjectTemplateType? resolveCapTemplateType(String? idOrName) {
  if (idOrName == null || idOrName.isEmpty) return null;
  final clean = idOrName
      .replaceFirst(RegExp(r'^cap_', caseSensitive: false), '')
      .replaceFirst('ProjectTemplateType.', '')
      .replaceAll(RegExp(r'[^a-zA-Z0-9]'), '')
      .trim()
      .toLowerCase();

  // 1. Direct match on enum values (e.g. 'music_1', 'popularColoredMoveEffect2')
  for (final t in ProjectTemplateType.values) {
    final tClean = t.name.toLowerCase().replaceAll(RegExp(r'[^a-zA-Z0-9]'), '');
    if (tClean == clean) {
      return t;
    }
  }

  // 2. Match against registered style templates (by template ID or display name)
  final rawLower = idOrName.trim().toLowerCase();
  for (final tmpl in allTemplates) {
    final tmplNameClean = tmpl.name.toLowerCase().replaceAll(RegExp(r'[^a-zA-Z0-9]'), '');
    final tmplIdClean = tmpl.id.toLowerCase().replaceAll(RegExp(r'[^a-zA-Z0-9]'), '');
    if (tmpl.name.toLowerCase() == rawLower ||
        tmpl.id.toLowerCase() == rawLower ||
        tmplNameClean == clean ||
        tmplIdClean == clean ||
        tmplIdClean == 'cap$clean') {
      final targetId = tmpl.id.replaceFirst(RegExp(r'^cap_'), '');
      for (final t in ProjectTemplateType.values) {
        if (t.name.toLowerCase() == targetId.toLowerCase()) {
          return t;
        }
      }
    }
  }

  return null;
}

TextLabelType resolveCapTextLabelType(String? idOrName) {
  if (idOrName == null || idOrName.isEmpty) return TextLabelType.none;
  final clean = idOrName
      .replaceFirst('textlabel_', '')
      .replaceFirst('TextLabelType.', '')
      .trim();
  for (final t in TextLabelType.values) {
    if (t.name.toLowerCase() == clean.toLowerCase()) {
      return t;
    }
  }
  return TextLabelType.none;
}

CapVideoShadowItem? resolveCapVideoShadow(String? id) {
  if (id == null || id.isEmpty || id == 'none') return null;
  for (final item in kCapVideoShadows) {
    if (item.id == id) return item;
  }
  return null;
}

/// Returns true when the active caption style, text label badge, or video shadow
/// uses rich Canvas painters, equalizers, multi-line boxes, or overlays that
/// plain `.ass` subtitles cannot reproduce accurately (requiring the 1:1
/// Pixel-Perfect frame compositor for exact preview-to-export parity).
bool templateRequiresPixelPerfectExport(
  ProjectConfigSchema config, {
  String textLabelType = 'none',
  String videoShadowId = 'none',
}) {
  if (textLabelType.isNotEmpty && textLabelType != 'none') return true;
  if (videoShadowId.isNotEmpty && videoShadowId != 'none') return true;
  final templateType = resolveCapTemplateType(config.name);
  if (templateType == null) return false;
  final cue = buildProjectTemplateCue(templateType);
  if (cue.painterBuilder != null ||
      cue.customWidgetBuilder != null ||
      cue.topWidgetBuilder != null ||
      cue.bottomWidgetBuilder != null ||
      cue.lines.length > 1 ||
      cue.hasActiveWordBackground ||
      cue.hasBackground) {
    return true;
  }
  return cue.lines.any(
    (l) =>
        l.painterBuilder != null ||
        l.customWidgetBuilder != null ||
        l.topWidgetBuilder != null ||
        l.bottomWidgetBuilder != null ||
        l.style.textGradient != null ||
        l.style.backgroundGradient != null,
  );
}

class _SafeCustomPainter extends CustomPainter {
  final CustomPainter delegate;
  final void Function(Canvas canvas, Size size)? fallback;

  _SafeCustomPainter(this.delegate, {this.fallback});

  @override
  void paint(Canvas canvas, Size size) {
    try {
      delegate.paint(canvas, size);
    } catch (e) {
      debugPrint('CustomPaint error safely recovered: $e');
      if (fallback != null) {
        try {
          fallback!(canvas, size);
        } catch (fallbackErr) {
          debugPrint('CustomPaint fallback error: $fallbackErr');
        }
      }
    }
  }

  @override
  bool shouldRepaint(covariant _SafeCustomPainter oldDelegate) {
    return delegate.shouldRepaint(oldDelegate.delegate);
  }
}

class CapVideoShadowOverlay extends StatelessWidget {
  final String? shadowId;
  final double opacity;

  const CapVideoShadowOverlay({
    super.key,
    required this.shadowId,
    this.opacity = 1.0,
  });

  @override
  Widget build(BuildContext context) {
    if (shadowId == null || shadowId == 'none' || shadowId!.isEmpty) {
      return const SizedBox.shrink();
    }
    final item = resolveCapVideoShadow(shadowId);
    if (item == null) return const SizedBox.shrink();

    Widget child;
    if (item.gradient != null) {
      final g = item.gradient!;
      child = DecoratedBox(
        decoration: BoxDecoration(
          gradient: LinearGradient(
            begin: Alignment(g.beginX, g.beginY),
            end: Alignment(g.endX, g.endY),
            colors: g.colors.map((c) => c.withValues(alpha: (c.a * 0.45).clamp(0.0, 1.0))).toList(),
            stops: g.stops.length == g.colors.length ? g.stops : null,
          ),
        ),
      );
    } else if (item.solidColor != null) {
      // Atmospheric color tint: subtle translucent tint (18% opacity, never an opaque solid block!)
      child = ColoredBox(color: item.solidColor!.withValues(alpha: 0.18));
    } else if (item.fullResAssetPath.isNotEmpty) {
      child = Image.asset(
        item.fullResAssetPath,
        fit: BoxFit.fill,
        errorBuilder: (_, __, ___) => const SizedBox.shrink(),
      );
    } else {
      return const SizedBox.shrink();
    }

    return IgnorePointer(
      child: Opacity(
        opacity: opacity.clamp(0.0, 1.0),
        child: SizedBox.expand(child: child),
      ),
    );
  }
}

class CapTextLabelOverlay extends StatelessWidget {
  final TextLabelType labelType;
  final String text;
  final TextLabelAnimationType animationType;
  final double currentTime;
  final double startTime;
  final double endTime;
  final Alignment alignment;
  final double scale;
  final ProjectTemplateStyle? styleOverride;

  const CapTextLabelOverlay({
    super.key,
    required this.labelType,
    required this.text,
    this.animationType = TextLabelAnimationType.fade,
    required this.currentTime,
    this.startTime = 0.0,
    this.endTime = 999999.0,
    this.alignment = const Alignment(0.0, -0.68),
    this.scale = 1.0,
    this.styleOverride,
  });

  @override
  Widget build(BuildContext context) {
    if (labelType == TextLabelType.none || text.trim().isEmpty) {
      return const SizedBox.shrink();
    }
    if (currentTime < startTime || currentTime > endTime) {
      return const SizedBox.shrink();
    }

    final baseStyle = kCapTextLabelDefaults[labelType] ?? const ProjectTemplateStyle();
    final effectiveStyle = styleOverride ?? baseStyle;

    final elapsed = (currentTime - startTime).clamp(0.0, 60.0);
    final openProgress = (elapsed / 0.55).clamp(0.0, 1.0);
    final frame = PainterAnimationFrame();
    ParametricTextLabelPainterAnimation(animationType).apply(frame, openProgress, text);

    final measureTp = CustomTextPainter(
      text: text,
      style: effectiveStyle,
      frame: frame,
      padding: BaseTextLabelPainter.stdPadding,
      constraints: BaseTextLabelPainter.stdConstraints,
    );

    RRect? reportedBlurRRect;
    final args = ProjectTextLabelPainterArguments(
      text: text,
      style: effectiveStyle,
      frame: frame,
      onReportBlurLayout: (rrect) {
        reportedBlurRRect = rrect;
      },
    );
    final painter = buildCapTextLabelPainter(labelType, args);

    final needsBlur = effectiveStyle.backgroundBlur > 0.0 ||
        labelType == TextLabelType.blurBorder ||
        labelType == TextLabelType.blurDoubleBorder ||
        labelType == TextLabelType.glassBox ||
        labelType == TextLabelType.glassNow ||
        labelType == TextLabelType.glassPill ||
        labelType == TextLabelType.glassPill2 ||
        labelType == TextLabelType.searchGlass ||
        labelType == TextLabelType.multiGlass ||
        labelType == TextLabelType.fourGlow ||
        labelType == TextLabelType.neonAura ||
        labelType == TextLabelType.chip ||
        labelType == TextLabelType.ovalBadge ||
        labelType == TextLabelType.floating;

    final paintBox = SizedBox(
      width: measureTp.size.width + 24.0,
      height: measureTp.size.height + 36.0,
      child: CustomPaint(
        painter: _SafeCustomPainter(
          painter,
          fallback: (canvas, size) {
            measureTp.paint(canvas);
          },
        ),
        size: Size(measureTp.size.width, measureTp.size.height),
      ),
    );

    return Align(
      alignment: alignment,
      child: Transform.scale(
        scale: scale,
        child: needsBlur
            ? ClipRRect(
                borderRadius: BorderRadius.circular(
                  reportedBlurRRect?.tlRadiusX ?? effectiveStyle.backgroundRadius.clamp(8.0, 32.0),
                ),
                child: BackdropFilter(
                  filter: ui.ImageFilter.blur(
                    sigmaX: effectiveStyle.backgroundBlur > 0 ? effectiveStyle.backgroundBlur : 10.0,
                    sigmaY: effectiveStyle.backgroundBlur > 0 ? effectiveStyle.backgroundBlur : 10.0,
                  ),
                  child: paintBox,
                ),
              )
            : paintBox,
      ),
    );
  }
}

class CapTemplateRenderer extends StatelessWidget {
  final ProjectTemplateType templateType;
  final Chunk chunk;
  final double currentTime;
  final double videoDuration;
  final Size canvasSize;
  final StyleConfigSchema? styleOverride;
  final ProjectConfigSchema? configOverride;
  final String? strokeColorHexOverride;
  final String? captionAnimationOverride;
  final bool isCardPreview;
  final double? scaleFactorOverride;

  const CapTemplateRenderer({
    super.key,
    required this.templateType,
    required this.chunk,
    required this.currentTime,
    this.videoDuration = 15.0,
    required this.canvasSize,
    this.styleOverride,
    this.configOverride,
    this.strokeColorHexOverride,
    this.captionAnimationOverride,
    this.isCardPreview = false,
    this.scaleFactorOverride,
  });

  ProjectTemplateAnimationType? _mapCustomAnimation(String? animName) {
    if (animName == null || animName.trim().isEmpty) return null;
    final clean = animName.trim().toLowerCase().replaceAll(RegExp(r'[\s_&]+'), '');
    return switch (clean) {
      'auto' => null,
      'none' => ProjectTemplateAnimationType.none,
      'pop' || 'popin' => ProjectTemplateAnimationType.pop,
      'softpop' => ProjectTemplateAnimationType.softPop,
      'bounce' || 'bouncein' || 'scalebounce' => ProjectTemplateAnimationType.bounce,
      'fade' || 'fadein' => ProjectTemplateAnimationType.fade,
      'fadeup' => ProjectTemplateAnimationType.fadeUp,
      'fadedown' => ProjectTemplateAnimationType.fadeDown,
      'zoomin' || 'popinzoom' || 'slowscalein' => ProjectTemplateAnimationType.zoomIn,
      'zoomout' || 'scale' => ProjectTemplateAnimationType.scale,
      'kinetictilt' || 'wordreveal' => ProjectTemplateAnimationType.rise,
      'glowpulse' => ProjectTemplateAnimationType.neonFlash,
      'glitch' => ProjectTemplateAnimationType.glitch,
      'punch' => ProjectTemplateAnimationType.punch,
      _ => null,
    };
  }

  ProjectTemplateStyle _resolveEffectiveStyle(
    ProjectTemplateStyle baseStyle,
    StyleTemplate? baseTemplate,
  ) {
    final effStyle = configOverride?.style ?? styleOverride;
    if (effStyle == null && configOverride == null) return baseStyle;

    String? fontFamily;
    if (effStyle != null &&
        effStyle.fontFamily.isNotEmpty &&
        (baseTemplate == null || effStyle.fontFamily != baseTemplate.fontFamily)) {
      fontFamily = effStyle.fontFamily;
    }

    double? fontSize;
    double? labelTextFontSize;
    if (effStyle != null &&
        effStyle.fontSize > 0 &&
        baseTemplate != null &&
        baseTemplate.fontSize > 0 &&
        (effStyle.fontSize - baseTemplate.fontSize).abs() > 0.25) {
      final ratio = (effStyle.fontSize / baseTemplate.fontSize).clamp(0.4, 2.5);
      fontSize = (baseStyle.fontSize * ratio).clamp(10.0, 96.0);
      labelTextFontSize = (baseStyle.labelTextFontSize * ratio).clamp(10.0, 96.0);
    }

    Color? textColor;
    if (effStyle != null &&
        effStyle.color.isNotEmpty &&
        baseTemplate != null &&
        effStyle.color.toLowerCase() != baseTemplate.color.toLowerCase()) {
      textColor = ColorUtils.fromHex(effStyle.color, fallback: baseStyle.textColor);
    }

    Color? labelTextColor;
    Color? labelColor;
    final hs = configOverride?.highlightStyle;
    if (hs != null &&
        hs.mainColor.isNotEmpty &&
        baseTemplate != null &&
        hs.mainColor.toLowerCase() != baseTemplate.mainColor.toLowerCase()) {
      final parsedMain = ColorUtils.fromHex(hs.mainColor, fallback: baseStyle.labelTextColor);
      if (baseStyle.labelColor.a > 0.0) {
        labelColor = parsedMain;
      } else {
        labelTextColor = parsedMain;
      }
    }

    double? borderWidth;
    Color? borderColor;
    if (configOverride != null &&
        baseTemplate != null &&
        configOverride!.stroke.toLowerCase() != baseTemplate.stroke.toLowerCase()) {
      borderWidth = switch (configOverride!.stroke.toLowerCase()) {
        'thick' || 'l' => 6.0,
        'medium' || 'm' => 4.0,
        'thin' || 's' => 2.0,
        _ => 0.0,
      };
    }
    if (strokeColorHexOverride != null &&
        strokeColorHexOverride!.isNotEmpty &&
        strokeColorHexOverride!.toLowerCase() != '#000000') {
      borderColor = ColorUtils.fromHex(strokeColorHexOverride!, fallback: baseStyle.borderColor);
      if ((borderWidth ?? baseStyle.borderWidth) <= 0.0) {
        borderWidth = 3.0;
      }
    }

    double? shadowBlur;
    double? shadowY;
    Color? shadowColor;
    if (configOverride != null &&
        baseTemplate != null &&
        configOverride!.shadow.toLowerCase() != baseTemplate.shadow.toLowerCase()) {
      switch (configOverride!.shadow.toLowerCase()) {
        case 'none':
          shadowBlur = 0.0;
          shadowY = 0.0;
          shadowColor = const Color(0x00000000);
          break;
        case 'soft':
        case 'small':
        case 's':
          shadowBlur = 6.0;
          shadowY = 2.0;
          shadowColor = const Color(0x99000000);
          break;
        case 'medium':
        case 'm':
        case 'hard':
          shadowBlur = 4.0;
          shadowY = 4.0;
          shadowColor = const Color(0xCC000000);
          break;
        case 'large':
        case 'l':
        case '3d':
          shadowBlur = 8.0;
          shadowY = 6.0;
          shadowColor = const Color(0xE6000000);
          break;
      }
    }

    Color? backgroundColor;
    BackgroundType? backgroundType;
    if (configOverride != null &&
        baseTemplate != null &&
        (configOverride!.background ?? 'none').toLowerCase() !=
            (baseTemplate.background ?? 'none').toLowerCase()) {
      final rawBg = (configOverride!.background ?? 'none').trim().toLowerCase();
      if (rawBg == 'none' || rawBg == 'transparent' || rawBg.isEmpty) {
        backgroundColor = const Color(0x00000000);
        backgroundType = BackgroundType.none;
      } else if (rawBg == 'pill' || rawBg == 'box') {
        backgroundColor = const Color(0xCC000000);
        backgroundType = BackgroundType.plain;
      } else {
        backgroundColor = ColorUtils.fromHex(rawBg, fallback: const Color(0xCC000000));
        backgroundType = BackgroundType.plain;
      }
    }

    double? lineHeight;
    if (effStyle?.lineHeight != null &&
        baseTemplate != null &&
        (effStyle!.lineHeight! - (baseTemplate.lineHeight ?? 1.2)).abs() > 0.01) {
      lineHeight = effStyle.lineHeight;
    }

    return baseStyle.copyWith(
      fontFamily: fontFamily,
      fontSize: fontSize,
      labelTextFontSize: labelTextFontSize,
      textColor: textColor,
      labelTextColor: labelTextColor,
      labelColor: labelColor,
      borderWidth: borderWidth,
      borderColor: borderColor,
      textShadowBlurRadius: shadowBlur,
      textShadowYAxis: shadowY,
      textShadowColor: shadowColor,
      backgroundColor: backgroundColor,
      backgroundType: backgroundType,
      lineHeight: lineHeight,
    );
  }

  List<List<WordSchema>> _splitWordsIntoTemplateLines(
    List<WordSchema> words,
    List<ProjectTemplateLine> templateLines,
  ) {
    if (words.isEmpty) return const <List<WordSchema>>[];
    final lineCount = math.max(1, templateLines.length);
    if (lineCount == 1) return <List<WordSchema>>[words];

    final hasExplicitWordCaps = templateLines.any((l) => l.maxNumberOfWords > 0);
    final result = <List<WordSchema>>[];
    int cursor = 0;

    if (hasExplicitWordCaps) {
      for (int i = 0; i < lineCount && cursor < words.length; i++) {
        final maxW = templateLines[i].maxNumberOfWords;
        if (maxW <= 0 || i == lineCount - 1) {
          result.add(words.sublist(cursor));
          cursor = words.length;
        } else {
          final end = math.min(words.length, cursor + maxW);
          result.add(words.sublist(cursor, end));
          cursor = end;
        }
      }
    } else {
      final basePerLine = (words.length / lineCount).ceil().clamp(1, words.length);
      for (int i = 0; i < lineCount && cursor < words.length; i++) {
        final end = (i == lineCount - 1) ? words.length : math.min(words.length, cursor + basePerLine);
        result.add(words.sublist(cursor, end));
        cursor = end;
      }
    }
    return result;
  }

  Widget _renderFallbackText() {
    final text = chunk.words.map((w) => w.text).join(' ');
    final fontSize = (styleOverride?.fontSize ?? 28.0).clamp(16.0, 72.0);
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16.0, vertical: 8.0),
      child: Text(
        text,
        textAlign: TextAlign.center,
        style: TextStyle(
          fontSize: fontSize,
          fontWeight: FontWeight.w800,
          color: Colors.white,
          shadows: const [
            Shadow(offset: Offset(0, 2), blurRadius: 4, color: Colors.black87),
            Shadow(offset: Offset(2, 0), blurRadius: 4, color: Colors.black87),
          ],
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    if (chunk.words.isEmpty) return const SizedBox.shrink();

    try {
      final cue = buildProjectTemplateCue(templateType);
      final baseTemplate = allTemplates.firstWhereOrNull(
        (t) => resolveCapTemplateType(t.id) == templateType,
      );
      final splitWords = _splitWordsIntoTemplateLines(chunk.words, cue.lines);
      if (splitWords.isEmpty) return const SizedBox.shrink();

      final videoPos = Duration(microseconds: (currentTime * 1000000.0).round());
      final safeTotalDur = videoDuration > 0.1 ? videoDuration : math.max(chunk.endTime, 10.0);
      final videoProg = (currentTime / safeTotalDur).clamp(0.0, 1.0);
      final baseScale = TemplateHelper.getScaleFactor(canvasSize);
      final scaleFactor = (scaleFactorOverride ?? baseScale).clamp(0.35, 8.0);

      final customAnim = _mapCustomAnimation(
        captionAnimationOverride ?? configOverride?.animation,
      );
      final effectiveTextTransform =
          configOverride?.style.textTransform ?? styleOverride?.textTransform;

    final lineWidgets = <Widget>[];
    ProjectTemplateState? primaryState;

    for (int slotIdx = 0; slotIdx < splitWords.length; slotIdx++) {
      final lineWords = splitWords[slotIdx];
      if (lineWords.isEmpty) continue;
      final templateLine = cue.lines[slotIdx.clamp(0, cue.lines.length - 1)];

      final lineStart = lineWords.first.start ?? chunk.startTime;
      final lineEnd = lineWords.last.end ?? chunk.endTime;

      // Respect revealAllLines: if false, only show lines that have started (in live video only, card preview shows full layout)
      if (!isCardPreview && !cue.revealAllLines && currentTime < lineStart - 0.03) {
        continue;
      }

      final lineDurSec = math.max(0.25, lineEnd - lineStart);
      final elapsedSec = (currentTime - lineStart).clamp(0.0, lineDurSec);
      final openProgress = (elapsedSec / math.min(0.42, lineDurSec * 0.65)).clamp(0.0, 1.0);

      // Build CapStyledWord list and joined line text with character ranges
      final captionWords = <CapStyledWord>[];
      final buffer = StringBuffer();
      int activeIdxInLine = 0;
      for (int wi = 0; wi < lineWords.length; wi++) {
        final w = lineWords[wi];
        var wText = w.text ?? '';
        if (effectiveTextTransform == 'uppercase') {
          wText = wText.toUpperCase();
        } else if (effectiveTextTransform == 'lowercase') {
          wText = wText.toLowerCase();
        } else if (effectiveTextTransform == 'capitalize' && wText.isNotEmpty) {
          wText = wText[0].toUpperCase() + wText.substring(1);
        }
        if (wi > 0) buffer.write(' ');
        final cStart = buffer.length;
        buffer.write(wText);
        final cEnd = buffer.length;
        final wStart = w.start ?? lineStart;
        final wEnd = w.end ?? lineEnd;
        if (currentTime >= wStart) {
          activeIdxInLine = wi;
        }
        captionWords.add(
          CapStyledWord(
            text: wText,
            start: wStart,
            end: wEnd,
            index: wi,
            charStart: cStart,
            charEnd: cEnd,
          ),
        );
      }

      final lineText = buffer.toString();
      final frame = PainterAnimationFrame();

      // 1. Open Line Animation (respects user customizer animation override)
      final openAnim = customAnim ?? templateLine.openAnimation;
      if (openAnim != ProjectTemplateAnimationType.none) {
        ParametricLinePainterAnimation(openAnim).apply(frame, openProgress, lineText);
      }

      // 2. Word Animation
      final wordAnim = templateLine.style.openWordAnimation;
      if (templateLine.isWordAnimationEnabled && wordAnim != ProjectTemplateWordAnimation.none) {
        ParametricWordPainterAnimation(wordAnim).apply(frame, openProgress, lineText);
      }

      // 3. Loop Animation (line or cue level)
      final loopAnim = templateLine.loopAnimation != ProjectTemplateLoopAnimationType.none
          ? templateLine.loopAnimation
          : cue.loopAnimationType;
      final loopSpeed = templateLine.loopAnimation != ProjectTemplateLoopAnimationType.none
          ? templateLine.loopAnimationSpeed
          : cue.loopSpeed;
      if (loopAnim != ProjectTemplateLoopAnimationType.none) {
        ParametricLoopPainterAnimation(loopAnim).apply(
          frame,
          currentTime,
          lineText,
          speed: loopSpeed,
        );
      }

      final effectiveLineStyle = _resolveEffectiveStyle(templateLine.style, baseTemplate);
      final configuredLine = templateLine.copyWith(
        style: effectiveLineStyle,
        duration: Duration(milliseconds: (lineDurSec * 1000.0).round()),
      );

      late final ProjectTemplateState lineState;
      lineState = ProjectTemplateState(
        line: configuredLine,
        currentText: lineText,
        currentWords: captionWords,
        animationFrame: frame,
        videoPosition: videoPos,
        videoProgress: videoProg,
        lineElapsed: Duration(milliseconds: (elapsedSec * 1000.0).round()),
        lineOpenProgress: openProgress,
        activeWordIndex: activeIdxInLine,
        hasBackground: cue.hasBackground,
      );
      primaryState ??= lineState;

      final painterExpr = configuredLine.painterBuilder ?? cue.painterBuilder;
      final customWidgetExpr = configuredLine.customWidgetBuilder ?? cue.customWidgetBuilder;

      Widget renderedLine;
      final customWidget = buildCapCustomWidget(customWidgetExpr, lineState);
      if (customWidget != null) {
        renderedLine = customWidget;
      } else {
        final multiLinePainter = buildCapMultiLinePainter(painterExpr, lineState);
        if (multiLinePainter != null) {
          final measureTp = CustomTextPainter(
            text: lineText,
            style: configuredLine.style,
            frame: frame,
            state: lineState,
            padding: BaseMultiLineTemplatePainter.defaultTextPadding,
            constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
          );
          renderedLine = SizedBox(
            width: math.max(0.0, measureTp.size.width),
            height: math.max(0.0, measureTp.size.height),
            child: CustomPaint(
              painter: _SafeCustomPainter(
                multiLinePainter,
                fallback: (canvas, size) {
                  measureTp.paint(canvas);
                },
              ),
              size: measureTp.size,
            ),
          );
        } else {
          final measureTp = CustomTextPainter(
            text: lineText,
            style: configuredLine.style,
            frame: frame,
            state: lineState,
            padding: BaseMultiLineTemplatePainter.defaultTextPadding,
            constraints: BaseMultiLineTemplatePainter.defaultBoxConstraints,
          );
          renderedLine = SizedBox(
            width: math.max(0.0, measureTp.size.width),
            height: math.max(0.0, measureTp.size.height),
            child: CustomPaint(
              painter: _SafeCustomPainter(
                _StandardCapLinePainter(lineState),
                fallback: (canvas, size) {
                  measureTp.paint(canvas);
                },
              ),
              size: measureTp.size,
            ),
          );
        }
      }

      lineWidgets.add(renderedLine);
    }

    if (lineWidgets.isEmpty || primaryState == null) {
      return const SizedBox.shrink();
    }

    final topShapeExpr = cue.topWidgetBuilder ?? cue.lines.first.topWidgetBuilder;
    final bottomShapeExpr = cue.bottomWidgetBuilder ?? cue.lines.first.bottomWidgetBuilder;
    final topShape = buildCapShapeWidget(topShapeExpr, primaryState);
    final bottomShape = buildCapShapeWidget(bottomShapeExpr, primaryState);

    final double spacing = cue.spacing.isFinite ? cue.spacing : 0.0;
    final bool hasPositiveSpacing = spacing > 0;
    final bool hasNegativeSpacing = spacing < 0;

    final children = <Widget>[];

    if (topShape != null) {
      children.add(topShape);
      if (hasPositiveSpacing) {
        children.add(SizedBox(height: spacing));
      }
    }

    for (int i = 0; i < lineWidgets.length; i++) {
      if (i > 0 && hasPositiveSpacing) {
        children.add(SizedBox(height: spacing));
      }
      final widget = lineWidgets[i];
      if (hasNegativeSpacing && i > 0) {
        children.add(
          Transform.translate(
            offset: Offset(0, spacing * i),
            child: widget,
          ),
        );
      } else {
        children.add(widget);
      }
    }

    if (bottomShape != null) {
      if (hasPositiveSpacing) {
        children.add(SizedBox(height: spacing));
      }
      if (hasNegativeSpacing && lineWidgets.isNotEmpty) {
        children.add(
          Transform.translate(
            offset: Offset(0, spacing * lineWidgets.length),
            child: bottomShape,
          ),
        );
      } else {
        children.add(bottomShape);
      }
    }

      return Transform.scale(
        scale: scaleFactor,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.center,
          children: children,
        ),
      );
    } catch (e, stack) {
      LoggerService.instance.log(LogLevel.error, 'CapTemplateRenderer',
          'Failed rendering template $templateType: $e\n$stack');
      return _renderFallbackText();
    }
  }
}

class _StandardCapLinePainter extends BaseMultiLineTemplatePainter {
  const _StandardCapLinePainter(super.state);

  @override
  void paint(Canvas canvas, Size size) {
    final style = state.line.style;
    final textPainter = CustomTextPainter(
      text: state.currentText,
      style: style,
      frame: state.animationFrame,
      state: state,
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
