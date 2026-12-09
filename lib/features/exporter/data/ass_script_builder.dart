import 'package:meta/meta.dart';
import '../../../core/database/schemas/project.dart';
import '../../../core/database/schemas/word.dart';
import '../../editor/domain/caption_engine.dart';
import '../../../core/utils/text_layout_utils.dart';
import '../../../core/utils/ass_position_utils.dart';
import '../../../core/utils/ass_color_utils.dart';
import '../../../core/video/hook_title_models.dart';

/// Escapes a path for FFmpeg's subtitles filter.
String escapeAssPath(String path) {
  return path
      .replaceAll('\\', '/')
      .replaceAll(':', r'\:')
      .replaceAll("'", r"\'");
}

/// Converts a Hex color (e.g. '#f97316') to ASS color format (&HBBGGRR&).
/// Note that ASS uses Alpha Blue Green Red (AABBGGRR) hex mapping in reverse.
/// Delegates to shared [AssColorUtils] for unified hex-to-ASS color mapping.
String _toAssColor(String hex) => AssColorUtils.hexToAssColor(hex);

/// Converts seconds to ASS time format (H:MM:SS.CC where CC is centiseconds)
String _toAssTime(double seconds) {
  if (seconds.isNaN || seconds.isInfinite || seconds < 0) seconds = 0;
  final totalCs = (seconds * 100).round();
  final h = totalCs ~/ 360000;
  final m = (totalCs % 360000) ~/ 6000;
  final s = (totalCs % 6000) ~/ 100;
  final cs = totalCs % 100;

  return '$h:${m.toString().padLeft(2, '0')}:${s.toString().padLeft(2, '0')}.${cs.toString().padLeft(2, '0')}';
}

List<List<WordSchema>> splitWordsIntoLines({
  required List<WordSchema> words,
  required String fontFamily,
  required double fontSize,
  required String fontWeight,
  required double letterSpacing,
  required double maxPixelWidth,
  String textTransform = 'none',
  bool punctuationEnabled = true,
}) {
  return TextLayoutUtils.splitWordsIntoLines(
    words: words,
    fontFamily: fontFamily,
    fontSize: fontSize,
    fontWeight: fontWeight,
    letterSpacing: letterSpacing,
    maxPixelWidth: maxPixelWidth,
    textTransform: textTransform,
    punctuationEnabled: punctuationEnabled,
  );
}

/// Generates the complete .ass subtitle script file content based on project caption data
String generateAssScript(
  Project project,
  List<Chunk> chunks, {
  String? strokeColorHex,
  String? captionAnimation,
  bool punctuationEnabled = true,
  String emojiPosition = 'top',
  HookTitleConfig? hookTitleConfig,
}) {
  final config = project.config;
  final style = config.style;
  final hs = config.highlightStyle;

  final primaryColor = _toAssColor(style.color);
  final highlightColor = _toAssColor(hs.mainColor);

  // Outline and Back shadows
  final bool hasStroke = config.stroke.toLowerCase() != 'none';
  final String customStrokeAss = (strokeColorHex != null &&
          strokeColorHex.trim().isNotEmpty &&
          strokeColorHex.trim().toLowerCase() != '#000000')
      ? _toAssColor(strokeColorHex)
      : '&H00000000&';
  final outlineColor = hasStroke ? customStrokeAss : '&H00FFFFFF&';
  final shadowColor = '&H80000000&'; // 50% transparent black

  final int safePlayResX = project.width > 0 ? project.width : 1080;
  final int safePlayResY = project.height > 0 ? project.height : 1920;
  final double exportScale = safePlayResY / 640.0;
  final double assFontSize = (style.fontSize > 0 ? style.fontSize : 24.0) * exportScale;
  final int safeAssFontSize = assFontSize.toInt().clamp(1, 500);
  final String safeFontFamily = style.fontFamily.replaceAll(',', ' ').replaceAll('\r', '').replaceAll('\n', '').trim();
  final double outlineWidth = switch (config.stroke.toLowerCase()) {
    'thick' || 'l' => 6.0 * exportScale,
    'medium' || 'm' => 4.5 * exportScale,
    'thin' || 's' => 2.5 * exportScale,
    _ => 0.0,
  };
  final double shadowWidth = switch (config.shadow.toLowerCase()) {
    '3d' || 'extruded' => 5.0 * exportScale,
    'large' || 'l' => 5.0 * exportScale,
    'hard' || 'medium' || 'm' => 3.5 * exportScale,
    'soft' || 'small' || 's' => 2.0 * exportScale,
    _ => 0.0,
  };

  // Bold flag: ASS uses -1 for bold, 0 for normal.
  // Cover all font weights that render visually bold (600 = SemiBold and above).
  final int assBold = (style.fontWeight == 'bold' ||
                       style.fontWeight == '600' ||
                       style.fontWeight == '700' ||
                       style.fontWeight == '800' ||
                       style.fontWeight == '900')
      ? -1
      : 0;

  // Spacing
  final double assSpacing = (style.letterSpacing ?? 0.0) * exportScale;

  // Background box configuration: ignore 'none', 'transparent', and empty strings
  final bool hasExplicitBackground = !AssColorUtils.isTransparentOrNone(config.background);
  final bool hasBackgroundBox = hasExplicitBackground || style.highlightBackground == true;
  final String backColor = hasExplicitBackground
      ? AssColorUtils.resolveBackgroundAssColor(config.background!)
      : (style.highlightBackground == true ? highlightColor : shadowColor);
  final int borderStyle = hasBackgroundBox ? 3 : 1;
  // For opaque box style (borderStyle = 3), use the outline width as padding.
  // If outline width is 0, provide a default padding of 6.0 * exportScale.
  final double finalOutlineWidth = hasBackgroundBox
      ? (outlineWidth > 0 ? outlineWidth : 6.0 * exportScale)
      : outlineWidth;
  final String finalOutlineColor = hasBackgroundBox ? backColor : outlineColor;

  final buffer = StringBuffer()
    ..writeln('[Script Info]')
    ..writeln('Title: CapStudio Subtitles')
    ..writeln('ScriptType: v4.00+')
    ..writeln('PlayResX: $safePlayResX')
    ..writeln('PlayResY: $safePlayResY')
    ..writeln('ScaledBorderAndShadow: yes')
    ..writeln()
    ..writeln('[V4+ Styles]')
    ..writeln('Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding')
    // Note: Swap PrimaryColour and SecondaryColour so that un-highlighted text is primaryColor and highlighted text is highlightColor.
    ..writeln('Style: Default,${safeFontFamily.isEmpty ? "Arial" : safeFontFamily},$safeAssFontSize,$highlightColor,$primaryColor,$finalOutlineColor,$backColor,$assBold,0,0,0,100,100,${assSpacing.toStringAsFixed(1)},0,$borderStyle,${finalOutlineWidth.toStringAsFixed(1)},${shadowWidth.toStringAsFixed(1)},5,10,10,0,1');

  if (hookTitleConfig != null && hookTitleConfig.hasText) {
    final hookFont = hookTitleConfig.fontFamily
        .replaceAll(',', ' ')
        .replaceAll('\r', '')
        .replaceAll('\n', '')
        .trim();
    final hookBaseFontSize = 14.0 + (hookTitleConfig.sizePct.clamp(10.0, 100.0) / 100.0) * 32.0;
    final hookAssFontSize = (hookBaseFontSize * exportScale).round().clamp(10, 500);
    final hookPrimary = _toAssColor(hookTitleConfig.fontColorHex);
    final hookBg = AssColorUtils.resolveBackgroundAssColor(hookTitleConfig.backgroundColorHex);
    final hookBold = (hookTitleConfig.fontWeight == 'bold' ||
            hookTitleConfig.fontWeight == '700' ||
            hookTitleConfig.fontWeight == '800' ||
            hookTitleConfig.fontWeight == '900')
        ? -1
        : 0;
    final hookPadding = (12.0 * exportScale).clamp(4.0, 48.0);
    final hookMarginV = ((hookTitleConfig.positionYPct.clamp(2.0, 90.0) / 100.0) * safePlayResY).round();
    buffer.writeln(
      'Style: HookTitle,${hookFont.isEmpty ? "Outfit" : hookFont},$hookAssFontSize,$hookPrimary,$hookPrimary,$hookBg,$hookBg,$hookBold,0,0,0,100,100,0.5,0,3,${hookPadding.toStringAsFixed(1)},0.0,8,40,40,$hookMarginV,1',
    );
  }

  buffer
    ..writeln()
    ..writeln('[Events]')
    ..writeln('Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text');

  if (hookTitleConfig != null && hookTitleConfig.hasText) {
    final maxDur = project.duration > 0 ? project.duration : 60.0;
    final hookEndSec = hookTitleConfig.showForFullVideo
        ? maxDur
        : hookTitleConfig.durationSeconds.clamp(0.5, maxDur);
    final hookEndStr = _toAssTime(hookEndSec);
    final hookFade = hookTitleConfig.enableAnimation ? '{\\fad(350,350)}' : '';
    final cleanHookText = hookTitleConfig.text
        .replaceAll('{', '')
        .replaceAll('}', '')
        .replaceAll('\r', '')
        .replaceAll('\n', '\\N')
        .trim();
    if (cleanHookText.isNotEmpty) {
      buffer.writeln('Dialogue: 1,0:00:00.00,$hookEndStr,HookTitle,,0,0,0,,$hookFade$cleanHookText');
    }
  }

  final double captionMaxW = project.width * 0.80;

  for (final chunk in chunks) {
    final startStr = _toAssTime(chunk.startTime);
    final endStr = _toAssTime(chunk.endTime);

    // 2. Wrap words into lines
    final lines = splitWordsIntoLines(
      words: chunk.words,
      fontFamily: style.fontFamily,
      fontSize: style.fontSize * exportScale,
      fontWeight: style.fontWeight,
      letterSpacing: (style.letterSpacing ?? 0.0) * exportScale,
      maxPixelWidth: captionMaxW,
      textTransform: style.textTransform,
      punctuationEnabled: punctuationEnabled,
    );

    final pos = AssPositionUtils.calculatePosition(
      projectWidth: project.width.toDouble(),
      projectHeight: project.height.toDouble(),
      styleTop: style.top,
      styleLeft: style.left,
      fontFamily: style.fontFamily,
      fontSize: style.fontSize,
      fontWeight: style.fontWeight,
      letterSpacing: style.letterSpacing,
      words: chunk.words,
      textTransform: style.textTransform,
      punctuationEnabled: punctuationEnabled,
      emojiPosition: emojiPosition,
    );

    final double xTextCenter = pos.x;
    final double yTextCenter = pos.y;

    // Chunk fade-in (25ms fade in, 50ms fade out) — makes entries smooth
    const fadeTag = '\\fad(25,50)';
    final textBuffer = StringBuffer()
      ..write('{\\an5\\pos(${xTextCenter.round()},${yTextCenter.round()})$fadeTag}');

    int wordIndexInChunk = 0;
    for (int lineIdx = 0; lineIdx < lines.length; lineIdx++) {
      final lineWords = lines[lineIdx];
      if (lineIdx > 0) {
        textBuffer.write('\\N');
      }
      for (int i = 0; i < lineWords.length; i++) {
        final w = lineWords[i];
        final rawDuration = (w.end ?? 0.0) - (w.start ?? 0.0);
        final durationCentiseconds = (rawDuration * 100).round().clamp(1, 9999);
        final String rawText = (w.text ?? '')
            .replaceAll('{', '')
            .replaceAll('}', '')
            .replaceAll('\r', '')
            .replaceAll('\n', '')
            .trim();
        String cleanText = _transformText(rawText, style.textTransform);
        if (!punctuationEnabled) {
          cleanText = cleanText.replaceAll(RegExp(r'[.,!?;:"“”’‘—-]'), '');
        }

        // Emojis are overlayed as images, so we never burn them as text glyphs in the ASS subtitle file to prevent broken box glyphs.

        final spacePrefix = i == 0 ? '' : ' ';

        // Per-word color override based on className
        String colorTag = '';
        String colorReset = '';
        if (w.className != null) {
          final wordColor = switch (w.className) {
            'mainColor'   => _toAssColor(hs.mainColor),
            'secondColor' => _toAssColor(hs.secondColor),
            'thirdColor'  => _toAssColor(hs.thirdColor),
            _             => '',
          };
          if (wordColor.isNotEmpty) {
            colorTag  = '{\\c$wordColor}';
            // Since colors are swapped, we reset to the style's default highlight color
            colorReset = '{\\c$highlightColor}';
          }
        }

        // Active-word subtitle overlay animations
        final (animTag, animReset) = _getAnimationTags(
          word: w,
          chunk: chunk,
          config: config,
          outlineWidth: outlineWidth,
          exportScale: exportScale,
          wordIndex: wordIndexInChunk,
          overrideAnimation: captionAnimation,
        );

        // \k = instant karaoke highlight.
        textBuffer.write('$spacePrefix$colorTag$animTag{\\k$durationCentiseconds}$cleanText$animReset$colorReset');
        wordIndexInChunk++;
      }
    }

    final speakerName = (chunk.speaker ?? '')
        .replaceAll(',', ' ')
        .replaceAll('{', '')
        .replaceAll('}', '')
        .replaceAll('\r', '')
        .replaceAll('\n', '')
        .trim();
    buffer.writeln('Dialogue: 0,$startStr,$endStr,Default,$speakerName,0,0,0,,$textBuffer');
  }

  return buffer.toString();
}

/// Computes and returns the standard ASS tags required to apply active word subtitle overlay animations.
/// Returns a record/tuple `(animTag, animReset)` containing the animation string and its corresponding reset string.
(String, String) _getAnimationTags({
  required WordSchema word,
  required Chunk chunk,
  required ProjectConfigSchema config,
  required double outlineWidth,
  required double exportScale,
  required int wordIndex,
  String? overrideAnimation,
}) {
  if (word.start == null || word.end == null || word.start! >= word.end!) {
    return ('', '');
  }

  final wordStartRelative = word.start! - chunk.startTime;
  final wordEndRelative = word.end! - chunk.startTime;
  if (wordStartRelative.isNaN || wordStartRelative.isInfinite || wordEndRelative.isNaN || wordEndRelative.isInfinite) {
    return ('', '');
  }
  final startMs = (wordStartRelative * 1000).round().clamp(0, 999999);
  final endMs = (wordEndRelative * 1000).round().clamp(0, 999999);

  if (startMs >= endMs) {
    return ('', '');
  }

  final rawMode = (overrideAnimation != null &&
          overrideAnimation.isNotEmpty &&
          overrideAnimation.toLowerCase() != 'auto')
      ? overrideAnimation
      : config.animation;

  switch (rawMode) {
    case 'pop':
    case 'pop_in':
    case 'Pop in':
      return (
        '{\\t($startMs,$startMs,\\fscx112\\fscy112)\\t($endMs,$endMs,\\fscx100\\fscy100)}',
        '{\\fscx100\\fscy100}'
      );
    case 'pop_out':
    case 'Pop out':
      return (
        '{\\t($startMs,$startMs,\\fscx112\\fscy112)\\t($endMs,$endMs,\\fscx85\\fscy85)}',
        '{\\fscx100\\fscy100}'
      );
    case 'bounce':
    case 'bounce_in':
    case 'Bounce in':
      return (
        '{\\t($startMs,$startMs,\\fscy125\\fscx85)\\t($endMs,$endMs,\\fscx100\\fscy100)}',
        '{\\fscx100\\fscy100}'
      );
    case 'scale_bounce':
    case 'Scale bounce':
    case 'pop_in_&_zoom':
    case 'pop_in_zoom':
    case 'Pop in & zoom':
      return (
        '{\\t($startMs,$startMs,\\fscx122\\fscy122)\\t($endMs,$endMs,\\fscx100\\fscy100)}',
        '{\\fscx100\\fscy100}'
      );
    case 'zoom_in':
    case 'Zoom in':
    case 'slow_scale_in':
    case 'Slow scale in':
      final midMs = ((startMs + endMs) ~/ 2);
      return (
        '{\\fscx85\\fscy85\\t($startMs,$midMs,\\fscx108\\fscy108)\\t($midMs,$endMs,\\fscx100\\fscy100)}',
        '{\\fscx100\\fscy100}'
      );
    case 'zoom_out':
    case 'Zoom out':
      final midMs = ((startMs + endMs) ~/ 2);
      return (
        '{\\fscx125\\fscy125\\t($startMs,$midMs,\\fscx100\\fscy100)}',
        '{\\fscx100\\fscy100}'
      );
    case 'fade_in':
    case 'Fade in':
      final midMs = ((startMs + endMs) ~/ 2);
      return (
        '{\\alpha&HFF&\\t($startMs,$midMs,\\alpha&H00&)}',
        '{\\alpha&H00&}'
      );
    case 'fade_out':
    case 'Fade out':
      return (
        '{\\t($startMs,$endMs,\\alpha&H80&)}',
        '{\\alpha&H00&}'
      );
    case 'kineticTilt':
    case 'kinetic_tilt':
      final tiltDeg = wordIndex % 2 == 0 ? 5 : -5;
      return (
        '{\\t($startMs,$startMs,\\frz$tiltDeg)\\t($endMs,$endMs,\\frz0)}',
        '{\\frz0}'
      );
    case 'wordReveal':
    case 'word_reveal':
      final midMs = ((startMs + endMs) ~/ 2);
      return (
        '{\\fscy0\\t($startMs,$midMs,\\fscy100)}',
        '{\\fscy100}'
      );
    case 'glowPulse':
    case 'glow_pulse':
      final expandedBord = outlineWidth + (3.0 * exportScale);
      return (
        '{\\t($startMs,$startMs,\\bord$expandedBord)\\t($endMs,$endMs,\\bord$outlineWidth)}',
        '{\\bord$outlineWidth}'
      );
    default:
      return ('', '');
  }
}

String _transformText(String s, String mode) {
  final clean = s.replaceAll('{', '').replaceAll('}', '').replaceAll('\r', '').replaceAll('\n', '');
  return switch (mode) {
    'uppercase'  => clean.toUpperCase(),
    'lowercase'  => clean.toLowerCase(),
    'capitalize' => clean.isEmpty ? clean : clean[0].toUpperCase() + clean.substring(1),
    _            => clean,
  };
}

@visibleForTesting
(String, String) getAnimationTagsForTesting({
  required WordSchema word,
  required Chunk chunk,
  required ProjectConfigSchema config,
  required double outlineWidth,
  required double exportScale,
  required int wordIndex,
}) =>
    _getAnimationTags(
      word: word,
      chunk: chunk,
      config: config,
      outlineWidth: outlineWidth,
      exportScale: exportScale,
      wordIndex: wordIndex,
    );

@visibleForTesting
String transformTextForTesting(String s, String mode) =>
    _transformText(s, mode);
