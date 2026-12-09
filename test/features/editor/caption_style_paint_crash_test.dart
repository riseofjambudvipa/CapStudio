import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/features/editor/caption_styles/caption_style_models.dart';
import 'package:capstudio/features/editor/caption_styles/caption_style_renderer.dart';
import 'package:capstudio/features/editor/domain/caption_engine.dart';
import '../../helpers/project_fixture.dart';

void main() {
  testWidgets('Test paint execution for all CapStudio templates', (tester) async {
    final chunk = Chunk(
      index: 0,
      startTime: 0.0,
      endTime: 2.0,
      words: [
        makeWord(wordId: 'w1', text: 'I', start: 0.0, end: 0.5),
        makeWord(wordId: 'w2', text: 'LOVED', start: 0.5, end: 1.0),
        makeWord(wordId: 'w3', text: 'SOLVING', start: 1.0, end: 1.5),
        makeWord(wordId: 'w4', text: 'LITTLE', start: 1.5, end: 2.0),
      ],
    );

    for (final template in ProjectTemplateType.values) {
      final key = GlobalKey();
      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Center(
              child: RepaintBoundary(
                key: key,
                child: CapTemplateRenderer(
                  templateType: template,
                  chunk: chunk,
                  currentTime: 1.2,
                  videoDuration: 10.0,
                  canvasSize: const Size(1920, 1080),
                ),
              ),
            ),
          ),
        ),
      );

      // Force painting
      final boundary = key.currentContext!.findRenderObject() as RenderRepaintBoundary;
      await boundary.toImage(pixelRatio: 1.0);

      expect(tester.takeException(), isNull, reason: 'Template $template threw an uncaught error!');
    }
  });
}
