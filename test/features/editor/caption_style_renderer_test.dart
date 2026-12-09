import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/features/editor/caption_styles/caption_style_models.dart';
import 'package:capstudio/features/editor/caption_styles/caption_style_renderer.dart';
import 'package:capstudio/features/editor/domain/caption_engine.dart';
import '../../helpers/project_fixture.dart';

void main() {
  testWidgets('CapTemplateRenderer handles templates with negative spacing without crashing', (tester) async {
    final chunk = Chunk(
      index: 0,
      startTime: 0.0,
      endTime: 2.0,
      words: [
        makeWord(wordId: 'w1', text: 'HELLO', start: 0.0, end: 1.0),
        makeWord(wordId: 'w2', text: 'WORLD', start: 1.0, end: 2.0),
      ],
    );

    // Test templates that have negative spacing in their registry definition
    final templatesToTest = [
      ProjectTemplateType.retroPixel,      // spacing: -4.0
      ProjectTemplateType.boxedImpact,     // spacing: -2.0
      ProjectTemplateType.emberSoftGlow,   // spacing: -1.0
      ProjectTemplateType.straightForward, // spacing: -3.0
      ProjectTemplateType.boldStatement,   // spacing: -8.0
      ProjectTemplateType.echo,            // spacing: 0.0
    ];

    for (final template in templatesToTest) {
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Center(
              child: CapTemplateRenderer(
                templateType: template,
                chunk: chunk,
                currentTime: 0.5,
                videoDuration: 10.0,
                canvasSize: const Size(1920, 1080),
              ),
            ),
          ),
        ),
      );

      // Verify no ErrorWidget (red screen) was created
      expect(find.byType(ErrorWidget), findsNothing, reason: 'Template $template threw an uncaught error!');
      expect(tester.takeException(), isNull, reason: 'Template $template threw an assertion or runtime exception!');
    }
  });
}
