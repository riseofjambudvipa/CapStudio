// ignore_for_file: prefer_const_constructors, prefer_const_declarations, prefer_const_literals_to_create_immutables, unnecessary_import, deprecated_member_use, unused_element, dead_null_aware_expression
// ============================================================================
// CapStudio — Native Caption Style Core Enums,
// Models, State Adapter & TemplateHelper
// ============================================================================
import 'dart:math' as math;
import 'dart:ui' as ui;
import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';
import 'caption_style_painters.dart';

enum ProjectTemplateType {
  popular_1,
  popularColoredMoveEffect,
  popularColoredMoveEffect2,
  popularMoveEffect,
  fantasyShakeMotion,
  standard,
  standardAnimated,
  standardMultiLine,
  standardGradient,
  standardOpacity,
  standardOpacityColored,
  standardColored,
  standardBlur1,
  standardBlur2,
  standard_1,
  standard_2,
  standardOpacityRed,
  standardOpacityRed2,
  standardShadowBlur,
  standardShadowBlurAnimation,
  standardShadowBlurWithAnimation,
  standardPip,
  standardPip2,
  standardType,
  standardType2,
  music_1,
  music_2,
  music_3,
  music_3_1,
  music_4,
  music_5,
  music_6,
  music_7,
  music_8,
  music_8_2,
  music_9,
  music_10,
  music_11,
  music_12,
  shadowProgress,
  shadowProgress2,
  musicWaveForm,
  rectangleProgressBar,
  gradientProgressBar,
  blueProgressBar,
  progressBarXP,
  progressBarMedia,
  progressBarSharp,
  strip,
  cinema,
  cinemaOpacity,
  cinemaOpacityRound,
  cinemaOpacityColored,
  textStyleOldText,
  textStyleDarkGreen,
  textStyleShadow,
  textStyleShadowAnimation,
  textStyleMusic,
  textStyleMusicShadow,
  textStylePurpleWidget,
  textStyleShadow2,
  textStyleImpactGlow,
  dramaticOverlay,
  multiLineBackground,
  musicBox,
  blurBox,
  textBoxAnimation,
  borderProgress,
  farFromText,
  grungeSplatter,
  midnightGold,
  fireAndGold,
  streetPop,
  frostNeon,
  popComic,
  softElegance,
  simpleDark,
  sunburst,
  straightForward,
  fireGlow,
  limePop,
  boldStatement,
  floatingNeonBox,
  punch,
  cartoonHighlight,
  whimsicalDuo,
  minimalEdge,
  boxedImpact,
  emberSoftGlow,
  echo,
  crimson,
  auroraCascade,
  kineticOutline,
  neonRibbon,
  viralPunch,
  creatorKaraoke,
  reelPop,
  storyMarker,
  podcastBold,
  luxurySerif,
  cleanInfluencer,
  beautyGlow,
  fitnessImpact,
  gamerGlitch,
  techHud,
  retroPixel,
  y2kChrome,
  zineCutout,
  comicBurst,
  cinematicQuote,
  travelPostcard,
  fashionEditorial,
  foodSticker,
  financeClean,
  motivationStack,
  bilingualSpotlight,
  commentStack,
  receiptRoll,
  liquidMorph,
  proStamp,
}

enum TextLabelType {
  none,
  plainText,
  standardBox,
  colorBox,
  gradientBox,
  mentalNote,
  separateBlackLabel,
  gradientText,
  iphoneNote,
  iphoneNote2,
  message,
  heart,
  pin,
  pin2,
  imessage,
  message2,
  neoBox,
  frameQuote,
  underLine,
  multiLines,
  dottedBox,
  glassBox,
  blurBorder,
  blurDoubleBorder,
  horizontalLine,
  divided,
  startLine,
  notebook,
  floating,
  glassNow,
  glassPill,
  glassPill2,
  searchGlass,
  multiGlass,
  fourGlow,
  neonAura,
  chip,
  darkest,
  ovalBadge,
}

enum ProjectTemplateAnimationType {
  none,
  scale,
  bounce,
  zoomIn,
  pop,
  softPop,
  punch,
  scaleEffect,
  size,
  sizeVertical,
  left,
  right,
  up,
  down,
  drop,
  slide,
  whipLeft,
  whipRight,
  float,
  slam,
  bounceUp,
  bounceDown,
  bounceLeft,
  bounceRight,
  yoyoUp,
  liftUp,
  liftDown,
  rollIn,
  tumble,
  zoomRotate,
  glitch,
  teleport,
  fade,
  fadeUp,
  fadeDown,
  softDown,
  softUp,
  expand,
  flick,
  flip,
  grow,
  magnetic,
  neonFlash,
  pulse,
  rise,
  rubber,
  shake,
  spin,
  spiral,
  swing,
  wobble,
}

enum ProjectTemplateLoopAnimationType {
  none,
  glitch,
  neonFlicker,
  gradientFlow,
  float,
  floatSway,
  breath,
  wobble,
  jitter,
  pulse,
  softBounce,
  letterWave,
  heartbeat,
}

enum ProjectTemplateWordAnimation {
  none,
  scale,
  tinyPop,
  punch,
  pulse,
  slideUp,
  slideDown,
  slideLeft,
  slideRight,
  yoyoLeft,
  yoyoRight,
  rise,
  magnetic,
  glitch,
  fade,
  fadeDown,
  fadeUp,
  softRise,
  softPop,
  letterHop,
  typewriter,
  rain,
  ascend,
  cascade,
  scatter,
  ripple,
  burst,
  twirl,
  streamLeft,
  streamRight,
  cartwheel,
  spring,
  plop,
  jitter,
  stamp,
  tilt,
  gather,
  domino,
  scramble,
  fountain,
  neonBlink,
  neonFlash,
  float,
  floatIn,
  whipIn,
  whipLeft,
  whipRight,
  spiral,
  spiralIn,
  bounce,
  bounceDown,
  bounceLeft,
  bounceRight,
  bounceUp,
  drop,
  expand,
  flick,
  flip,
  grow,
  pop,
  rollIn,
  rubber,
  shake,
  slam,
  spin,
  swing,
  teleport,
  tumble,
  wobble,
  zoomIn,
  zoomRotate,
}

typedef ProjectTemplateWordAnimationType = ProjectTemplateWordAnimation;

enum TextLabelAnimationType {
  none,
  leftMove,
  rightMove,
  upMove,
  downMove,
  pulse,
  colorShift,
  gradientFlow,
  liquidGradient,
  fade,
  fadeEnding,
  typewriter,
  wave,
  shake,
  rotate,
  elastic,
  glitch,
  color,
}

enum BackgroundType {
  none,
  plain,
  blackGradient,
}

typedef ProjectTemplateBackgroundType = BackgroundType;

enum TextType {
  none,
  word,
  all,
  hidden,
  hiddenExceptShadow,
  alwaysShow,
  lowOpacity,
  currentOnly,
  multiple,
}

typedef ProjectTemplateTextType = TextType;

enum LabelTextType {
  none,
  word,
  all,
  currentOnly,
  multiple,
}

enum GradientType {
  linear,
  radial,
  sweep,
}

enum TextAlignment {
  left,
  center,
  right,
}

enum SfxTrigger {
  word,
  line,
}

class GradientModel {
  final List<Color> colors;
  final List<double> stops;
  final Alignment begin;
  final Alignment end;
  final double? _beginX;
  final double? _beginY;
  final double? _endX;
  final double? _endY;
  final GradientType type;
  final TileMode tileMode;
  final Alignment center;
  final double radius;
  final double startAngle;
  final double endAngle;
  final double transformRotation;

  const GradientModel({
    required this.colors,
    this.stops = const <double>[],
    this.begin = const Alignment(0.0, -1.0),
    this.end = const Alignment(0.0, 1.0),
    double? beginX,
    double? beginY,
    double? endX,
    double? endY,
    this.type = GradientType.linear,
    this.tileMode = TileMode.clamp,
    this.center = Alignment.center,
    this.radius = 0.5,
    this.startAngle = 0.0,
    this.endAngle = 6.2831853,
    this.transformRotation = 0.0,
  })  : _beginX = beginX,
        _beginY = beginY,
        _endX = endX,
        _endY = endY;

  double get beginX => _beginX ?? begin.x;
  double get beginY => _beginY ?? begin.y;
  double get endX => _endX ?? end.x;
  double get endY => _endY ?? end.y;

  ui.Shader createShader(Rect bounds) {
    final safeColors = colors.isEmpty
        ? const <Color>[Color(0xFFFFFFFF), Color(0xFFFFFFFF)]
        : (colors.length == 1 ? <Color>[colors.first, colors.first] : colors);
    final safeStops = stops.length == safeColors.length
        ? stops
        : List<double>.generate(
            safeColors.length,
            (i) => i / (safeColors.length - 1),
          );
    return LinearGradient(
      begin: Alignment(beginX, beginY),
      end: Alignment(endX, endY),
      colors: safeColors,
      stops: safeStops,
      tileMode: tileMode,
    ).createShader(bounds);
  }
}

class ProjectTemplateStyle {
  final String fontFamily;
  final String? fontFamilyTag;
  final Map<String, String>? fontFamilyByLocale;
  final double fontSize;
  final double labelTextFontSize;
  final bool isLabelTextFontSizeEnabled;
  final Color textColor;
  final Color labelTextColor;
  final Color labelColor;
  final Color backgroundColor;
  final Color? templateColor;
  final BackgroundType backgroundType;
  final Object textType;
  final Object labelTextType;
  final double labelRadius;
  final double backgroundRadius;
  final double textShadowXAxis;
  final double textShadowYAxis;
  final double textShadowBlurRadius;
  final Color textShadowColor;
  final double labelTextShadowXAxis;
  final double labelTextShadowYAxis;
  final double labelTextShadowBlurRadius;
  final Color labelTextShadowColor;
  final double backgroundShadowXAxis;
  final double backgroundShadowYAxis;
  final double backgroundShadowBlurRadius;
  final Color backgroundShadowColor;
  final GradientModel? textGradient;
  final GradientModel? labelTextGradient;
  final GradientModel? backgroundGradient;
  final double backgroundBlur;
  final Color borderColor;
  final double borderWidth;
  final Color pointColor;
  final double lineHeight;
  final TextAlignment textAlignment;
  final ProjectTemplateWordAnimation openWordAnimation;
  final ProjectTemplateWordAnimation exitWordAnimation;
  final Object wordAnimationOverlap;

  const ProjectTemplateStyle({
    this.fontFamily = 'Montserrat',
    this.fontFamilyTag,
    this.fontFamilyByLocale,
    this.fontSize = 24.0,
    this.labelTextFontSize = 24.0,
    this.isLabelTextFontSizeEnabled = false,
    this.textColor = const Color(0xFFFFFFFF),
    this.labelTextColor = const Color(0xFFFFFFFF),
    this.labelColor = const Color(0x00000000),
    this.backgroundColor = const Color(0x00000000),
    this.templateColor = const Color(0x00000000),
    this.backgroundType = BackgroundType.none,
    this.textType = TextType.alwaysShow,
    this.labelTextType = LabelTextType.currentOnly,
    this.labelRadius = 0.0,
    double? backgroundRadius,
    this.textShadowXAxis = 0.0,
    this.textShadowYAxis = 0.0,
    this.textShadowBlurRadius = 0.0,
    this.textShadowColor = const Color(0x00000000),
    this.labelTextShadowXAxis = 0.0,
    this.labelTextShadowYAxis = 0.0,
    this.labelTextShadowBlurRadius = 0.0,
    this.labelTextShadowColor = const Color(0x00000000),
    this.backgroundShadowXAxis = 0.0,
    this.backgroundShadowYAxis = 0.0,
    this.backgroundShadowBlurRadius = 0.0,
    this.backgroundShadowColor = const Color(0x00000000),
    this.textGradient,
    this.labelTextGradient,
    this.backgroundGradient,
    this.backgroundBlur = 0.0,
    this.borderColor = const Color(0x00000000),
    this.borderWidth = 0.0,
    this.pointColor = const Color(0xFFFFFFFF),
    this.lineHeight = 1.15,
    this.textAlignment = TextAlignment.center,
    this.openWordAnimation = ProjectTemplateWordAnimation.none,
    this.exitWordAnimation = ProjectTemplateWordAnimation.none,
    this.wordAnimationOverlap = 0.58,
  }) : backgroundRadius = backgroundRadius ?? 0.0;

  Color get shadowColor => backgroundShadowColor;

  String effectiveFontFamily([String locale = 'en']) {
    if (fontFamily.isNotEmpty && fontFamily != 'Montserrat') return fontFamily;
    if (fontFamilyByLocale != null && fontFamilyByLocale!.isNotEmpty) {
      return fontFamilyByLocale![locale] ??
          fontFamilyByLocale!['en'] ??
          fontFamilyByLocale!.values.first;
    }
    if (fontFamily.isNotEmpty) return fontFamily;
    return 'Montserrat';
  }

  ProjectTemplateStyle copyWith({
    String? fontFamily,
    String? fontFamilyTag,
    Map<String, String>? fontFamilyByLocale,
    double? fontSize,
    double? labelTextFontSize,
    bool? isLabelTextFontSizeEnabled,
    Color? textColor,
    Color? labelTextColor,
    Color? labelColor,
    Color? backgroundColor,
    Color? templateColor,
    BackgroundType? backgroundType,
    Object? textType,
    Object? labelTextType,
    double? labelRadius,
    double? backgroundRadius,
    double? textShadowXAxis,
    double? textShadowYAxis,
    double? textShadowBlurRadius,
    Color? textShadowColor,
    double? labelTextShadowXAxis,
    double? labelTextShadowYAxis,
    double? labelTextShadowBlurRadius,
    Color? labelTextShadowColor,
    double? backgroundShadowXAxis,
    double? backgroundShadowYAxis,
    double? backgroundShadowBlurRadius,
    Color? backgroundShadowColor,
    GradientModel? textGradient,
    GradientModel? labelTextGradient,
    GradientModel? backgroundGradient,
    double? backgroundBlur,
    Color? borderColor,
    double? borderWidth,
    Color? pointColor,
    double? lineHeight,
    TextAlignment? textAlignment,
    ProjectTemplateWordAnimation? openWordAnimation,
    ProjectTemplateWordAnimation? exitWordAnimation,
    Object? wordAnimationOverlap,
  }) {
    return ProjectTemplateStyle(
      fontFamily: fontFamily ?? this.fontFamily,
      fontFamilyTag: fontFamilyTag ?? this.fontFamilyTag,
      fontFamilyByLocale: fontFamilyByLocale ?? this.fontFamilyByLocale,
      fontSize: fontSize ?? this.fontSize,
      labelTextFontSize: labelTextFontSize ?? this.labelTextFontSize,
      isLabelTextFontSizeEnabled: isLabelTextFontSizeEnabled ?? this.isLabelTextFontSizeEnabled,
      textColor: textColor ?? this.textColor,
      labelTextColor: labelTextColor ?? this.labelTextColor,
      labelColor: labelColor ?? this.labelColor,
      backgroundColor: backgroundColor ?? this.backgroundColor,
      templateColor: templateColor ?? this.templateColor,
      backgroundType: backgroundType ?? this.backgroundType,
      textType: textType ?? this.textType,
      labelTextType: labelTextType ?? this.labelTextType,
      labelRadius: labelRadius ?? this.labelRadius,
      backgroundRadius: backgroundRadius ?? this.backgroundRadius,
      textShadowXAxis: textShadowXAxis ?? this.textShadowXAxis,
      textShadowYAxis: textShadowYAxis ?? this.textShadowYAxis,
      textShadowBlurRadius: textShadowBlurRadius ?? this.textShadowBlurRadius,
      textShadowColor: textShadowColor ?? this.textShadowColor,
      labelTextShadowXAxis: labelTextShadowXAxis ?? this.labelTextShadowXAxis,
      labelTextShadowYAxis: labelTextShadowYAxis ?? this.labelTextShadowYAxis,
      labelTextShadowBlurRadius: labelTextShadowBlurRadius ?? this.labelTextShadowBlurRadius,
      labelTextShadowColor: labelTextShadowColor ?? this.labelTextShadowColor,
      backgroundShadowXAxis: backgroundShadowXAxis ?? this.backgroundShadowXAxis,
      backgroundShadowYAxis: backgroundShadowYAxis ?? this.backgroundShadowYAxis,
      backgroundShadowBlurRadius: backgroundShadowBlurRadius ?? this.backgroundShadowBlurRadius,
      backgroundShadowColor: backgroundShadowColor ?? this.backgroundShadowColor,
      textGradient: textGradient ?? this.textGradient,
      labelTextGradient: labelTextGradient ?? this.labelTextGradient,
      backgroundGradient: backgroundGradient ?? this.backgroundGradient,
      backgroundBlur: backgroundBlur ?? this.backgroundBlur,
      borderColor: borderColor ?? this.borderColor,
      borderWidth: borderWidth ?? this.borderWidth,
      pointColor: pointColor ?? this.pointColor,
      lineHeight: lineHeight ?? this.lineHeight,
      textAlignment: textAlignment ?? this.textAlignment,
      openWordAnimation: openWordAnimation ?? this.openWordAnimation,
      exitWordAnimation: exitWordAnimation ?? this.exitWordAnimation,
      wordAnimationOverlap: wordAnimationOverlap ?? this.wordAnimationOverlap,
    );
  }
}

class ProjectTemplateCue {
  final List<ProjectTemplateLine> lines;
  final bool canChangeMaxNumberLine;
  final ProjectTemplateAnimationType exitAnimationType;
  final bool hasActiveWordBackground;
  final bool hasActiveWordColor;
  final bool hasAnimation;
  final bool hasBackground;
  final bool hasBackgroundColor;
  final bool hasTag;
  final bool hasTemplateColor;
  final bool hasText;
  final bool hasTextColor;
  final ProjectTemplateLoopAnimationType loopAnimationType;
  final double loopSpeed;
  final int priority;
  final bool revealAllLines;
  final double spacing;
  final bool timeSyncedPaint;
  final String? painterBuilder;
  final String? customWidgetBuilder;
  final String? bottomWidgetBuilder;
  final String? topWidgetBuilder;
  final List<int>? paintOrderIndices;

  const ProjectTemplateCue({
    required this.lines,
    this.canChangeMaxNumberLine = true,
    this.exitAnimationType = ProjectTemplateAnimationType.none,
    this.hasActiveWordBackground = false,
    this.hasActiveWordColor = false,
    this.hasAnimation = false,
    this.hasBackground = false,
    this.hasBackgroundColor = false,
    this.hasTag = true,
    this.hasTemplateColor = true,
    this.hasText = false,
    this.hasTextColor = false,
    this.loopAnimationType = ProjectTemplateLoopAnimationType.none,
    this.loopSpeed = 3.0,
    this.priority = 500,
    this.revealAllLines = true,
    this.spacing = 8.0,
    this.timeSyncedPaint = true,
    this.painterBuilder,
    this.customWidgetBuilder,
    this.bottomWidgetBuilder,
    this.topWidgetBuilder,
    this.paintOrderIndices,
  });

  ProjectTemplateCue.single({
    required ProjectTemplateLine line,
    bool canChangeMaxNumberLine = true,
    ProjectTemplateAnimationType exitAnimationType = ProjectTemplateAnimationType.none,
    bool hasActiveWordBackground = false,
    bool hasActiveWordColor = false,
    bool hasAnimation = false,
    bool hasBackground = false,
    bool hasBackgroundColor = false,
    bool hasTag = true,
    bool hasTemplateColor = true,
    bool hasText = false,
    bool hasTextColor = false,
    ProjectTemplateLoopAnimationType loopAnimationType = ProjectTemplateLoopAnimationType.none,
    double loopSpeed = 3.0,
    int priority = 500,
    bool revealAllLines = true,
    double spacing = 8.0,
    bool timeSyncedPaint = true,
    String? painterBuilder,
    String? customWidgetBuilder,
    String? bottomWidgetBuilder,
    String? topWidgetBuilder,
    List<int>? paintOrderIndices,
  }) : this(
          lines: <ProjectTemplateLine>[line],
          canChangeMaxNumberLine: canChangeMaxNumberLine,
          exitAnimationType: exitAnimationType,
          hasActiveWordBackground: hasActiveWordBackground,
          hasActiveWordColor: hasActiveWordColor,
          hasAnimation: hasAnimation,
          hasBackground: hasBackground,
          hasBackgroundColor: hasBackgroundColor,
          hasTag: hasTag,
          hasTemplateColor: hasTemplateColor,
          hasText: hasText,
          hasTextColor: hasTextColor,
          loopAnimationType: loopAnimationType,
          loopSpeed: loopSpeed,
          priority: priority,
          revealAllLines: revealAllLines,
          spacing: spacing,
          timeSyncedPaint: timeSyncedPaint,
          painterBuilder: painterBuilder ?? line.painterBuilder,
          customWidgetBuilder: customWidgetBuilder ?? line.customWidgetBuilder,
          bottomWidgetBuilder: bottomWidgetBuilder ?? line.bottomWidgetBuilder,
          topWidgetBuilder: topWidgetBuilder ?? line.topWidgetBuilder,
          paintOrderIndices: paintOrderIndices,
        );

  static const List<int> offscreenSampleTimes = <int>[0, 45, 110, 220, 400, 620];

  bool get hasCustomReveal => lines.any((l) => l.lineIndex != 0);

  List<int> get revealSequence {
    final indices = List<int>.generate(lines.length, (i) => i);
    indices.sort((a, b) {
      final ra = lines[a].lineIndex > 0 ? lines[a].lineIndex : a;
      final rb = lines[b].lineIndex > 0 ? lines[b].lineIndex : b;
      return ra != rb ? ra.compareTo(rb) : a.compareTo(b);
    });
    return indices;
  }

  int revealRankOf(int lineSlotIndex) {
    if (lines.length <= 1) return lineSlotIndex;
    if (!hasCustomReveal) return lineSlotIndex.clamp(0, lines.length - 1);
    final seq = revealSequence;
    final idx = seq.indexOf(lineSlotIndex);
    return idx >= 0 ? idx : lineSlotIndex;
  }
}

class ProjectTemplateLine {
  final ProjectTemplateStyle style;
  final int maxNumberOfWords;
  final int lineIndex;
  final ProjectTemplateAnimationType openAnimation;
  final ProjectTemplateAnimationType exitAnimation;
  final ProjectTemplateLoopAnimationType loopAnimation;
  final double loopAnimationSpeed;
  final bool isWordAnimationEnabled;
  final Object ignorePunctuations;
  final bool enableEmoji;
  final Object? customWidget;
  final double? height;
  final double? maxWidth;
  final String? customWidgetBuilder;
  final String? bottomWidgetBuilder;
  final String? topWidgetBuilder;
  final String? painterBuilder;
  final Duration duration;

  const ProjectTemplateLine({
    required this.style,
    this.maxNumberOfWords = 1,
    this.lineIndex = 0,
    this.openAnimation = ProjectTemplateAnimationType.none,
    this.exitAnimation = ProjectTemplateAnimationType.none,
    this.loopAnimation = ProjectTemplateLoopAnimationType.none,
    this.loopAnimationSpeed = 3.0,
    this.isWordAnimationEnabled = true,
    this.ignorePunctuations = false,
    this.enableEmoji = false,
    this.customWidget,
    this.height,
    this.maxWidth,
    this.customWidgetBuilder,
    this.bottomWidgetBuilder,
    this.topWidgetBuilder,
    this.painterBuilder,
    this.duration = const Duration(milliseconds: 1200),
  });

  ProjectTemplateLine copyWith({
    ProjectTemplateStyle? style,
    int? maxNumberOfWords,
    int? lineIndex,
    ProjectTemplateAnimationType? openAnimation,
    ProjectTemplateAnimationType? exitAnimation,
    ProjectTemplateLoopAnimationType? loopAnimation,
    double? loopAnimationSpeed,
    bool? isWordAnimationEnabled,
    Object? ignorePunctuations,
    bool? enableEmoji,
    Object? customWidget,
    double? height,
    double? maxWidth,
    String? customWidgetBuilder,
    String? bottomWidgetBuilder,
    String? topWidgetBuilder,
    String? painterBuilder,
    Duration? duration,
  }) {
    return ProjectTemplateLine(
      style: style ?? this.style,
      maxNumberOfWords: maxNumberOfWords ?? this.maxNumberOfWords,
      lineIndex: lineIndex ?? this.lineIndex,
      openAnimation: openAnimation ?? this.openAnimation,
      exitAnimation: exitAnimation ?? this.exitAnimation,
      loopAnimation: loopAnimation ?? this.loopAnimation,
      loopAnimationSpeed: loopAnimationSpeed ?? this.loopAnimationSpeed,
      isWordAnimationEnabled: isWordAnimationEnabled ?? this.isWordAnimationEnabled,
      ignorePunctuations: ignorePunctuations ?? this.ignorePunctuations,
      enableEmoji: enableEmoji ?? this.enableEmoji,
      customWidget: customWidget ?? this.customWidget,
      height: height ?? this.height,
      maxWidth: maxWidth ?? this.maxWidth,
      customWidgetBuilder: customWidgetBuilder ?? this.customWidgetBuilder,
      bottomWidgetBuilder: bottomWidgetBuilder ?? this.bottomWidgetBuilder,
      topWidgetBuilder: topWidgetBuilder ?? this.topWidgetBuilder,
      painterBuilder: painterBuilder ?? this.painterBuilder,
      duration: duration ?? this.duration,
    );
  }
}

class TemplateHelper {
  const TemplateHelper._();

  static const List<double> musicBars_1 = <double>[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0];
  static const List<double> musicBars_2 = <double>[3.0, 4.0, 6.0, 5.0, 4.0, 3.0];
  static const List<double> musicBars_3 = <double>[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0];
  static const List<double> musicBars_4 = <double>[2.0, 4.0, 6.0, 8.0, 10.0, 8.0, 6.0, 4.0, 2.0];
  static const List<double> musicBars_5 = <double>[1.0, 2.0, 3.0, 4.0, 5.0, 4.0, 3.0, 2.0, 1.0];
  static const List<double> musicBars_6 = <double>[2.0, 3.0, 5.0, 6.0, 7.0, 6.0, 5.0, 3.0, 2.0];
  static const List<double> musicBars_7 = <double>[1.0, 3.0, 5.0, 7.0, 9.0, 11.0, 9.0, 7.0, 5.0, 3.0, 1.0];

  static double getMusicBarHeight(double baseHeight, Duration position, double speedMultiplier) {
    final t = position.inMicroseconds / 1000000.0;
    final wave = 0.55 + 0.45 * math.sin(t * 2.0 * math.pi * speedMultiplier + baseHeight * 0.85);
    return (baseHeight * 2.6 * wave).clamp(2.0, 36.0);
  }

  static Duration lineDuration(ProjectTemplateLine line) =>
      line.duration.inMilliseconds > 0 ? line.duration : const Duration(milliseconds: 1200);

  static double getScaleFactor(Size videoSize) {
    return math.min(videoSize.width / 650.0, videoSize.height / 755.0);
  }
}

class CapStyledWord {
  final String text;
  final double start;
  final double end;
  final int index;
  final int charStart;
  final int charEnd;

  const CapStyledWord({
    required this.text,
    required this.start,
    required this.end,
    required this.index,
    required this.charStart,
    required this.charEnd,
  });
}

class ProjectTemplateState {
  final ProjectTemplateLine line;
  final String currentText;
  final List<CapStyledWord> currentWords;
  final PainterAnimationFrame animationFrame;
  final Duration videoPosition;
  final double videoProgress;
  final Duration lineElapsed;
  final double lineOpenProgress;
  final TextDirection textDirection;
  final int activeWordIndex;
  final bool hasBackground;
  final Widget Function()? lineWidgetBuilder;

  const ProjectTemplateState({
    required this.line,
    required this.currentText,
    required this.currentWords,
    required this.animationFrame,
    required this.videoPosition,
    required this.videoProgress,
    required this.lineElapsed,
    required this.lineOpenProgress,
    this.textDirection = TextDirection.ltr,
    this.activeWordIndex = 0,
    this.hasBackground = false,
    this.lineWidgetBuilder,
  });

  bool isWordActive(CapStyledWord w) {
    final sec = videoPosition.inMicroseconds / 1000000.0;
    if (sec >= w.start && sec <= w.end) return true;
    return w.index == activeWordIndex;
  }

  double wordTypingProgress(CapStyledWord w) {
    final sec = videoPosition.inMicroseconds / 1000000.0;
    if (sec <= w.start) return 0.0;
    if (sec >= w.end) return 1.0;
    final dur = (w.end - w.start).clamp(0.05, 10.0);
    return ((sec - w.start) / dur).clamp(0.0, 1.0);
  }

  Color wordTextColor(CapStyledWord w) {
    final s = line.style;
    final active = isWordActive(w);
    final showMultiple = s.labelTextType == LabelTextType.multiple || s.labelTextType == TextType.multiple;
    final isHighlighted = showMultiple ? (w.index <= activeWordIndex) : active;
    if (isHighlighted) {
      if (s.labelTextColor.a > 0.0) {
        return s.labelTextColor;
      }
      if (s.textColor.a > 0.0) {
        return s.textColor;
      }
      if (s.templateColor != null && s.templateColor!.a > 0.0) {
        return s.templateColor!;
      }
      return const Color(0xFFFFFFFF);
    }
    if (s.textType == TextType.hiddenExceptShadow) {
      return const Color(0x00000000);
    }
    if (s.textType == TextType.hidden) {
      final baseCol = s.textColor.a > 0.0 ? s.textColor : const Color(0xFFFFFFFF);
      return baseCol.withValues(alpha: 0.42);
    }
    if (s.textType == TextType.lowOpacity && !isHighlighted) {
      final baseCol = s.textColor.a > 0.0 ? s.textColor : const Color(0xFFFFFFFF);
      return baseCol.withValues(alpha: (baseCol.a * 0.45).clamp(0.0, 1.0));
    }
    return s.textColor.a > 0.0 ? s.textColor : const Color(0xFFFFFFFF);
  }

  TextStyle get lineTextStyle {
    final s = line.style;
    final effectiveSize = s.isLabelTextFontSizeEnabled && s.labelTextFontSize > s.fontSize
        ? s.labelTextFontSize
        : (s.fontSize < 14.0 ? s.labelTextFontSize : s.fontSize);
    return TextStyle(
      fontFamily: s.effectiveFontFamily(),
      fontSize: effectiveSize.clamp(12.0, 72.0),
      fontWeight: FontWeight.w800,
      color: s.textColor.a > 0.0 ? s.textColor : (s.labelTextColor.a > 0.0 ? s.labelTextColor : Colors.white),
      height: s.lineHeight,
      shadows: s.textShadowBlurRadius > 0.0 || s.textShadowXAxis != 0.0 || s.textShadowYAxis != 0.0
          ? <Shadow>[
              Shadow(
                color: s.textShadowColor,
                blurRadius: s.textShadowBlurRadius,
                offset: Offset(s.textShadowXAxis, s.textShadowYAxis),
              ),
            ]
          : null,
    );
  }

  TextStyle wordTextStyle(CapStyledWord w) {
    final s = line.style;
    final active = isWordActive(w);
    final showMultiple = s.labelTextType == LabelTextType.multiple || s.labelTextType == TextType.multiple;
    final isHighlighted = showMultiple ? (w.index <= activeWordIndex) : active;
    final effectiveSize = (isHighlighted && s.isLabelTextFontSizeEnabled)
        ? s.labelTextFontSize
        : (s.fontSize < 14.0 ? s.labelTextFontSize : s.fontSize);
    final color = wordTextColor(w);
    final shadowBlur = isHighlighted && s.labelTextShadowBlurRadius > 0.0
        ? s.labelTextShadowBlurRadius
        : s.textShadowBlurRadius;
    final shadowColor = isHighlighted && s.labelTextShadowBlurRadius > 0.0
        ? s.labelTextShadowColor
        : s.textShadowColor;
    final shadowOffset = isHighlighted && (s.labelTextShadowXAxis != 0.0 || s.labelTextShadowYAxis != 0.0)
        ? Offset(s.labelTextShadowXAxis, s.labelTextShadowYAxis)
        : Offset(s.textShadowXAxis, s.textShadowYAxis);

    return TextStyle(
      fontFamily: s.effectiveFontFamily(),
      fontSize: effectiveSize.clamp(12.0, 72.0),
      fontWeight: FontWeight.w800,
      color: color,
      height: s.lineHeight,
      shadows: shadowBlur > 0.0 || shadowOffset != Offset.zero
          ? <Shadow>[
              Shadow(
                color: shadowColor,
                blurRadius: shadowBlur,
                offset: shadowOffset,
              ),
            ]
          : null,
    );
  }

  void paintActiveLabels(Canvas canvas, CustomTextPainter textPainter) {
    final s = line.style;
    if (s.labelColor.a <= 0.0) return;
    final showMultiple = s.labelTextType == LabelTextType.multiple || s.labelTextType == TextType.multiple;
    final paint = Paint()
      ..color = s.labelColor
      ..style = PaintingStyle.fill;
    for (final w in currentWords) {
      final active = showMultiple ? (w.index <= activeWordIndex) : isWordActive(w);
      if (!active) continue;
      final rect = textPainter.rectForCharacterRange(w.charStart, w.charEnd);
      if (rect == null || rect.isEmpty) continue;
      final inflated = rect.inflate(4.0);
      final rrect = RRect.fromRectAndRadius(
        inflated,
        Radius.circular(s.labelRadius > 0.0 ? s.labelRadius : 6.0),
      );
      canvas.drawRRect(rrect, paint);
    }
  }

  Widget getTemplateLineWidget() {
    if (lineWidgetBuilder != null) {
      return lineWidgetBuilder!();
    }
    return Wrap(
      alignment: WrapAlignment.center,
      crossAxisAlignment: WrapCrossAlignment.center,
      spacing: 5.0,
      runSpacing: 4.0,
      children: currentWords.map((w) {
        final active = isWordActive(w);
        final s = line.style;
        final hasPill = active && s.labelColor.a > 0.0;
        return AnimatedContainer(
          duration: const Duration(milliseconds: 90),
          padding: hasPill
              ? const EdgeInsets.symmetric(horizontal: 8.0, vertical: 3.0)
              : const EdgeInsets.symmetric(horizontal: 2.0, vertical: 1.0),
          decoration: hasPill
              ? BoxDecoration(
                  color: s.labelColor,
                  borderRadius: BorderRadius.circular(s.labelRadius > 0.0 ? s.labelRadius : 6.0),
                )
              : null,
          child: Text(
            w.text,
            style: wordTextStyle(w),
          ),
        );
      }).toList(),
    );
  }
}

class ProjectTextLabelPainterArguments {
  final String text;
  final ProjectTemplateStyle style;
  final PainterAnimationFrame frame;
  final void Function(RRect rrect)? onReportBlurLayout;

  const ProjectTextLabelPainterArguments({
    required this.text,
    required this.style,
    required this.frame,
    this.onReportBlurLayout,
  });

  void reportBlurLayout(RRect rrect) {
    onReportBlurLayout?.call(rrect);
  }
}
