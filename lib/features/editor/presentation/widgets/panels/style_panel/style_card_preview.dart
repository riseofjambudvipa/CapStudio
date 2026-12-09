import 'package:flutter/material.dart';
import '../../../../../../core/database/schemas/word.dart';
import '../../../../../../core/utils/color_utils.dart';
import '../../../../caption_styles/caption_style_models.dart';
import '../../../../caption_styles/caption_style_renderer.dart';
import '../../../../caption_styles/caption_style_registry.dart';
import '../../../../domain/caption_engine.dart';
import '../../../../domain/style_templates.dart';

WordSchema _createWord(String text, double start, double end) {
  return WordSchema()
    ..text = text
    ..start = start
    ..end = end;
}

/// CapStudio Native Template Card Preview Widget.
///
/// Faithfully renders the real CapStudio subtitle preview with authentic fonts,
/// equalizers, progress shapes, and animations using CapStudio's canonical
/// sample text: "The boy accidentally slips," (where "accidentally" is the active word).
class StyleCardPreview extends StatelessWidget {
  final ProjectTemplateType templateType;
  final StyleTemplate template;
  final bool hasSfx;

  const StyleCardPreview({
    super.key,
    required this.templateType,
    required this.template,
    this.hasSfx = false,
  });

  static final Chunk _sampleChunk1Line = Chunk(
    index: 0,
    startTime: 0.0,
    endTime: 1.0,
    words: [
      _createWord('The', 0.0, 0.25),
      _createWord('boy', 0.25, 0.70),
      _createWord('slips', 0.70, 1.0),
    ],
  );

  static final Chunk _sampleChunk2Lines = Chunk(
    index: 0,
    startTime: 0.0,
    endTime: 1.0,
    words: [
      _createWord('The', 0.0, 0.16),
      _createWord('boy', 0.16, 0.36),
      _createWord('slips,', 0.36, 0.54),
      _createWord('but', 0.54, 0.68),
      _createWord('he', 0.68, 0.82),
      _createWord('falls', 0.82, 1.0),
    ],
  );

  static final Chunk _sampleChunk3Lines = Chunk(
    index: 0,
    startTime: 0.0,
    endTime: 1.0,
    words: [
      _createWord('In', 0.0, 0.12),
      _createWord('front', 0.12, 0.24),
      _createWord('of', 0.24, 0.34),
      _createWord('him', 0.34, 0.45),
      _createWord('The', 0.45, 0.56),
      _createWord('boy', 0.56, 0.72),
      _createWord('slips', 0.72, 0.86),
      _createWord('fast', 0.86, 1.0),
    ],
  );

  @override
  Widget build(BuildContext context) {
    final cue = buildProjectTemplateCue(templateType);
    final int lineCount = cue.lines.length;

    Chunk chunk;
    double sampleTime;

    if (lineCount >= 3) {
      chunk = _sampleChunk3Lines;
      sampleTime = 0.62;
    } else if (lineCount == 2) {
      chunk = _sampleChunk2Lines;
      sampleTime = 0.45;
    } else {
      chunk = _sampleChunk1Line;
      sampleTime = 0.45;
    }

    final isLight = Theme.of(context).brightness == Brightness.light;
    final mainTextLuminance =
        ColorUtils.fromHex(template.color, fallback: Colors.white).computeLuminance();
    final bgHex = (template.background ?? '').trim().toLowerCase();
    final hasExplicitBg = bgHex.isNotEmpty && bgHex != 'none' && bgHex != 'transparent';
    final isLightTextWithoutBg = mainTextLuminance > 0.55 && !hasExplicitBg;
    final isDarkTextWithoutBg = mainTextLuminance < 0.22 && !hasExplicitBg;

    // Keep tiles transparent & airy: only apply ultra-subtle translucent scrims when ink would otherwise disappear.
    final Color? subtleWash = isLight
        ? (isLightTextWithoutBg ? const Color(0xFF1A1E28).withValues(alpha: 0.34) : null)
        : (isDarkTextWithoutBg ? Colors.white.withValues(alpha: 0.14) : null);

    return Container(
      decoration: subtleWash != null
          ? BoxDecoration(
              color: subtleWash,
              borderRadius: BorderRadius.circular(8),
            )
          : null,
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
      child: Center(
        child: FittedBox(
          fit: BoxFit.contain,
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
            child: CapTemplateRenderer(
              templateType: templateType,
              chunk: chunk,
              currentTime: sampleTime,
              canvasSize: const Size(650, 755),
              videoDuration: 15.0,
              configOverride: template.toConfig(),
              isCardPreview: true,
              scaleFactorOverride: 1.08,
            ),
          ),
        ),
      ),
    );
  }
}
