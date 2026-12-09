import 'dart:convert';
import 'dart:io';
import 'package:meta/meta.dart';
import '../../../core/database/schemas/project.dart';
import '../../../core/database/schemas/word.dart';
import '../../../core/emoji/emoji_model.dart';
import '../../../core/utils/ass_position_utils.dart';
import '../../../core/utils/ass_color_utils.dart';
import '../../../core/video/hook_title_models.dart';
import '../../editor/domain/caption_engine.dart';

class SubtitleExporter {

  /// Export as SRT (SubRip) format
  /// Standard format: index, timecode, text, blank line
  static String toSrt(Project project, {bool punctuationEnabled = true}) {
    final chunks = CaptionEngine.buildChunks(
      project.words,
      project.segments,
      project.trimStart,
      project.trimEnd,
      project.config.subs.chunkSize,
      project.config.subs.chunkLineMaxLength,
    );

    final buffer = StringBuffer();
    int index = 1;

    for (final chunk in chunks) {
      if (chunk.words.isEmpty) continue;
      final visibleWords = chunk.words.where((w) => w.hidden != true).toList();
      if (visibleWords.isEmpty) continue;

      final start = _toSrtTime(chunk.startTime);
      final end = _toSrtTime(chunk.endTime);
      final text = _buildChunkText(visibleWords, project.config, punctuationEnabled: punctuationEnabled);

      buffer.writeln(index++);
      buffer.writeln('$start --> $end');
      buffer.writeln(text);
      buffer.writeln();
    }

    return buffer.toString();
  }

  /// Export as WebVTT format (for web video players)
  static String toVtt(Project project, {bool punctuationEnabled = true}) {
    final chunks = CaptionEngine.buildChunks(
      project.words,
      project.segments,
      project.trimStart,
      project.trimEnd,
      project.config.subs.chunkSize,
      project.config.subs.chunkLineMaxLength,
    );

    final buffer = StringBuffer();
    buffer.writeln('WEBVTT');
    buffer.writeln();

    int index = 1;
    for (final chunk in chunks) {
      if (chunk.words.isEmpty) continue;
      final visibleWords = chunk.words.where((w) => w.hidden != true).toList();
      if (visibleWords.isEmpty) continue;

      final start = _toVttTime(chunk.startTime);
      final end = _toVttTime(chunk.endTime);
      final text = _buildChunkText(visibleWords, project.config, punctuationEnabled: punctuationEnabled);

      buffer.writeln('${index++}');
      buffer.writeln('$start --> $end');
      buffer.writeln(text);
      buffer.writeln();
    }

    return buffer.toString();
  }

  /// Export as plain TXT (one line per chunk, timestamped)
  static String toTxt(Project project, {bool punctuationEnabled = true}) {
    final chunks = CaptionEngine.buildChunks(
      project.words,
      project.segments,
      project.trimStart,
      project.trimEnd,
      project.config.subs.chunkSize,
      project.config.subs.chunkLineMaxLength,
    );

    final buffer = StringBuffer();
    for (final chunk in chunks) {
      final visibleWords = chunk.words.where((w) => w.hidden != true).toList();
      if (visibleWords.isEmpty) continue;
      final text = _buildChunkText(visibleWords, project.config, punctuationEnabled: punctuationEnabled);
      buffer.writeln('[${_toSrtTime(chunk.startTime)}] $text');
    }

    return buffer.toString();
  }

  /// Save to a file path and return the written file path
  static Future<String> saveToFile(String content, String outputPath) async {
    final file = File(outputPath);
    final parentDir = file.parent;
    if (!parentDir.existsSync()) {
      await parentDir.create(recursive: true);
    }
    await file.writeAsString(content, encoding: utf8);
    return file.path;
  }

  /// Export as ASS (Advanced SubStation Alpha) format with embedded styles
  static String toAss(
    Project project, {
    String? strokeColorHex,
    bool punctuationEnabled = true,
    HookTitleConfig? hookTitleConfig,
  }) {
    final chunks = CaptionEngine.buildChunks(
      project.words,
      project.segments,
      project.trimStart,
      project.trimEnd,
      project.config.subs.chunkSize,
      project.config.subs.chunkLineMaxLength,
    );

    final config = project.config;
    final style = config.style;
    final hs = config.highlightStyle;
    
    final primaryColor = _hexToAssColor(style.color);
    final highlightColor = _hexToAssColor(hs.mainColor);
    final bool hasStroke = config.stroke.toLowerCase() != 'none';
    final String customStrokeAss = (strokeColorHex != null &&
            strokeColorHex.trim().isNotEmpty &&
            strokeColorHex.trim().toLowerCase() != '#000000')
        ? _hexToAssColor(strokeColorHex)
        : '&H00000000&';
    final outlineColor = hasStroke ? customStrokeAss : '&H00FFFFFF&';
    final shadowColor = '&H80000000&'; // 50% transparent black
    
    final width = project.width > 0 ? project.width : 1920;
    final height = project.height > 0 ? project.height : 1080;

    final double exportScale = height / 640.0;
    final double assFontSize = style.fontSize * exportScale;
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
    final int assBold = (style.fontWeight == 'bold' ||
                         style.fontWeight == '600' ||
                         style.fontWeight == '700' ||
                         style.fontWeight == '800' ||
                         style.fontWeight == '900')
        ? -1
        : 0;

    // Spacing
    final double assSpacing = (style.letterSpacing ?? 0.0) * exportScale;

    // Background box configuration
    final bool hasExplicitBackground = !AssColorUtils.isTransparentOrNone(config.background);
    final bool hasBackgroundBox = hasExplicitBackground || style.highlightBackground == true;
    final String finalBackColor = hasExplicitBackground
        ? AssColorUtils.resolveBackgroundAssColor(config.background!)
        : (style.highlightBackground == true ? highlightColor : shadowColor);
    final int borderStyle = hasBackgroundBox ? 3 : 1;
    final double finalOutlineWidth = hasBackgroundBox
        ? (outlineWidth > 0 ? outlineWidth : 6.0 * exportScale)
        : outlineWidth;
    final String finalOutlineColor = hasBackgroundBox ? finalBackColor : outlineColor;

    final buffer = StringBuffer();
    buffer.writeln('[Script Info]');
    buffer.writeln('; Script generated by CapStudio');
    buffer.writeln('Title: CapStudio Subtitles');
    buffer.writeln('ScriptType: v4.00+');
    buffer.writeln('PlayResX: $width');
    buffer.writeln('PlayResY: $height');
    buffer.writeln('ScaledBorderAndShadow: yes');
    buffer.writeln();

    final safeFontFamily = style.fontFamily.replaceAll(',', ' ').replaceAll('\r', '').replaceAll('\n', '').trim();
    final safeAssFontSize = assFontSize.toInt().clamp(1, 500);
    buffer.writeln('[V4+ Styles]');
    buffer.writeln('Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding');
    buffer.writeln('Style: Default,${safeFontFamily.isEmpty ? "Arial" : safeFontFamily},$safeAssFontSize,$primaryColor,$highlightColor,$finalOutlineColor,$finalBackColor,$assBold,0,0,0,100,100,${assSpacing.toStringAsFixed(1)},0,$borderStyle,${finalOutlineWidth.toStringAsFixed(1)},${shadowWidth.toStringAsFixed(1)},5,10,10,0,1');
    if (hookTitleConfig != null && hookTitleConfig.hasText) {
      final hookFont = hookTitleConfig.fontFamily
          .replaceAll(',', ' ')
          .replaceAll('\r', '')
          .replaceAll('\n', '')
          .trim();
      final hookBaseFontSize = 14.0 + (hookTitleConfig.sizePct.clamp(10.0, 100.0) / 100.0) * 32.0;
      final hookAssFontSize = (hookBaseFontSize * exportScale).round().clamp(10, 500);
      final hookPrimary = _hexToAssColor(hookTitleConfig.fontColorHex);
      final hookBg = AssColorUtils.resolveBackgroundAssColor(hookTitleConfig.backgroundColorHex);
      final hookBold = (hookTitleConfig.fontWeight == 'bold' ||
              hookTitleConfig.fontWeight == '700' ||
              hookTitleConfig.fontWeight == '800' ||
              hookTitleConfig.fontWeight == '900')
          ? -1
          : 0;
      final hookPadding = (12.0 * exportScale).clamp(4.0, 48.0);
      final hookMarginV = ((hookTitleConfig.positionYPct.clamp(2.0, 90.0) / 100.0) * height).round();
      buffer.writeln(
        'Style: HookTitle,${hookFont.isEmpty ? "Outfit" : hookFont},$hookAssFontSize,$hookPrimary,$hookPrimary,$hookBg,$hookBg,$hookBold,0,0,0,100,100,0.5,0,3,${hookPadding.toStringAsFixed(1)},0.0,8,40,40,$hookMarginV,1',
      );
    }
    buffer.writeln();

    buffer.writeln('[Events]');
    buffer.writeln('Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text');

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
        buffer.writeln('Dialogue: 1,0:00:00.00,$hookEndStr,HookTitle,,0000,0000,0000,,$hookFade$cleanHookText');
      }
    }

    for (final chunk in chunks) {
      if (chunk.words.isEmpty) continue;
      final visibleWords = chunk.words.where((w) => w.hidden != true).toList();
      if (visibleWords.isEmpty) continue;

      final start = _toAssTime(chunk.startTime);
      final end = _toAssTime(chunk.endTime);
      
      final pos = AssPositionUtils.calculatePosition(
        projectWidth: width.toDouble(),
        projectHeight: height.toDouble(),
        styleTop: style.top,
        styleLeft: style.left,
        fontFamily: style.fontFamily,
        fontSize: style.fontSize,
        fontWeight: style.fontWeight,
        letterSpacing: style.letterSpacing,
        words: visibleWords,
        textTransform: style.textTransform,
        punctuationEnabled: punctuationEnabled,
      );

      final text = _buildChunkTextWithAssTags(visibleWords, config, punctuationEnabled: punctuationEnabled);
      final posTag = '{\\an5\\pos(${pos.x.round()},${pos.y.round()})}';
      final speakerName = (chunk.speaker ?? '')
          .replaceAll(',', ' ')
          .replaceAll('{', '')
          .replaceAll('}', '')
          .replaceAll('\r', '')
          .replaceAll('\n', '')
          .trim();

      buffer.writeln('Dialogue: 0,$start,$end,Default,$speakerName,0000,0000,0000,,$posTag$text');
    }

    return buffer.toString();
  }

  // --- Helpers ---

  static String _buildChunkText(
    List<WordSchema> words,
    ProjectConfigSchema config, {
    bool punctuationEnabled = true,
  }) {
    final transformed = words.map((w) {
      String text = w.text ?? '';
      switch (config.style.textTransform) {
        case 'uppercase':
          text = text.toUpperCase();
          break;
        case 'capitalize':
          if (text.isNotEmpty) {
            text = text[0].toUpperCase() + text.substring(1);
          }
          break;
      }
      if (!punctuationEnabled) {
        text = text.replaceAll(RegExp(r'[.,!?;:"“”’‘—-]'), '');
      }

      if (w.emoji != null && w.emoji!.isNotEmpty && w.emoji != 'none') {
        final parsed = EmojiPackParser.parse(w.emoji!, '');
        if (text.isEmpty) {
          text = parsed.glyph;
        } else {
          text = '$text ${parsed.glyph}';
        }
      }

      return text;
    });
    return transformed.join(' ');
  }

  /// Builds the subtitle chunk text with inline ASS style tags for highlighting
  static String _buildChunkTextWithAssTags(
    List<WordSchema> words,
    ProjectConfigSchema config, {
    bool punctuationEnabled = true,
  }) {
    final hs = config.highlightStyle;
    final defaultColor = _hexToAssColor(config.style.color);
    
    final parts = <String>[];
    for (final w in words) {
      String text = w.text ?? '';
      text = text.replaceAll('{', '').replaceAll('}', '').replaceAll('\r', '').replaceAll('\n', '');
      switch (config.style.textTransform) {
        case 'uppercase': text = text.toUpperCase(); break;
        case 'capitalize':
          if (text.isNotEmpty) text = text[0].toUpperCase() + text.substring(1);
          break;
      }
      if (!punctuationEnabled) {
        text = text.replaceAll(RegExp(r'[.,!?;:"“”’‘—-]'), '');
      }

      if (w.emoji != null && w.emoji!.isNotEmpty && w.emoji != 'none') {
        final parsed = EmojiPackParser.parse(w.emoji!, '');
        if (text.isEmpty) {
          text = parsed.glyph;
        } else {
          text = '$text ${parsed.glyph}';
        }
      }

      if (w.className != null && w.className != 'none') {
        String colorCode = defaultColor;
        if (w.className == 'mainColor') colorCode = _hexToAssColor(hs.mainColor);
        if (w.className == 'secondColor') colorCode = _hexToAssColor(hs.secondColor);
        if (w.className == 'thirdColor') colorCode = _hexToAssColor(hs.thirdColor);
        parts.add('{\\c$colorCode}$text{\\c}');
      } else {
        parts.add(text);
      }
    }
    return parts.join(' ');
  }

  @visibleForTesting
  static String hexToAssColor(String hex) => _hexToAssColor(hex);

  /// Converts standard Hex color code to ASS format via [AssColorUtils].
  static String _hexToAssColor(String hex) => AssColorUtils.hexToAssColor(hex);

  // SRT format: HH:MM:SS,mmm
  static String _toSrtTime(double seconds) {
    if (seconds.isNaN || seconds.isInfinite || seconds < 0) seconds = 0;
    final totalMs = (seconds * 1000).round();
    final h = totalMs ~/ 3600000;
    final m = (totalMs % 3600000) ~/ 60000;
    final s = (totalMs % 60000) ~/ 1000;
    final ms = totalMs % 1000;
    return '${h.toString().padLeft(2, '0')}:${m.toString().padLeft(2, '0')}:${s.toString().padLeft(2, '0')},${ms.toString().padLeft(3, '0')}';
  }

  // VTT format: HH:MM:SS.mmm
  static String _toVttTime(double seconds) =>
      _toSrtTime(seconds).replaceAll(',', '.');

  /// Format time for ASS Subtitle format: H:MM:SS.cs
  static String _toAssTime(double seconds) {
    if (seconds.isNaN || seconds.isInfinite || seconds < 0) seconds = 0;
    final totalCs = (seconds * 100).round();
    final h = totalCs ~/ 360000;
    final m = (totalCs % 360000) ~/ 6000;
    final s = (totalCs % 6000) ~/ 100;
    final cs = totalCs % 100;
    return '$h:${m.toString().padLeft(2, '0')}:${s.toString().padLeft(2, '0')}.${cs.toString().padLeft(2, '0')}';
  }
}
