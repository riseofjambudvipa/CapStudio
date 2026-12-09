import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/features/editor/caption_styles/caption_style_models.dart';
import 'package:capstudio/features/editor/caption_styles/caption_style_renderer.dart';
import 'package:capstudio/features/editor/caption_styles/caption_style_registry.dart';
import 'package:capstudio/core/database/schemas/word.dart';
import 'package:capstudio/features/editor/domain/caption_engine.dart';

WordSchema _w(String text, double start, double end) {
  return WordSchema()
    ..text = text
    ..start = start
    ..end = end;
}

void main() {
  testWidgets('StyleCardPreview renders CapStudio templates cleanly', (tester) async {
    final sampleChunk1 = Chunk(
      index: 0,
      startTime: 0.0,
      endTime: 1.2,
      words: [
        _w('The', 0.0, 0.2),
        _w('boy', 0.2, 0.4),
        _w('accidentally', 0.4, 0.8),
        _w('slips,', 0.8, 1.2),
      ],
    );

    final sampleChunk2 = Chunk(
      index: 0,
      startTime: 0.0,
      endTime: 2.0,
      words: [
        _w('The', 0.0, 0.2),
        _w('boy', 0.2, 0.4),
        _w('accidentally', 0.4, 0.8),
        _w('slips,', 0.8, 1.0),
        _w('but', 1.0, 1.2),
        _w('he', 1.2, 1.4),
        _w('falls', 1.4, 1.7),
        _w('into', 1.7, 2.0),
      ],
    );

    final testTypes = [
      ProjectTemplateType.textBoxAnimation,
      ProjectTemplateType.popular_1,
      ProjectTemplateType.borderProgress,
      ProjectTemplateType.music_8,
      ProjectTemplateType.proStamp,
      ProjectTemplateType.musicBox,
      ProjectTemplateType.popularColoredMoveEffect2,
      ProjectTemplateType.standardOpacityRed,
      ProjectTemplateType.music_1,
      ProjectTemplateType.shadowProgress,
    ];

    for (final type in testTypes) {
      final cue = buildProjectTemplateCue(type);
      final chunk = cue.lines.length >= 2 ? sampleChunk2 : sampleChunk1;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Center(
              child: SizedBox(
                width: 170,
                height: 96,
                child: FittedBox(
                  fit: BoxFit.contain,
                  child: CapTemplateRenderer(
                    templateType: type,
                    chunk: chunk,
                    currentTime: 0.5,
                    canvasSize: const Size(650, 755),
                    videoDuration: 15.0,
                  ),
                ),
              ),
            ),
          ),
        ),
      );

      expect(tester.takeException(), isNull, reason: 'Template $type threw an exception');
    }
  });
}
