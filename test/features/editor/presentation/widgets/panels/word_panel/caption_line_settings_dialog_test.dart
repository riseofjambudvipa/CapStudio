// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/features/editor/domain/caption_engine.dart';
import 'package:capstudio/features/editor/presentation/widgets/panels/word_panel/caption_line_settings_dialog.dart';
import '../../../../../../helpers/project_fixture.dart';

void main() {
  testWidgets('CaptionLineSettingsDialog renders size, position, style, and bulk actions', (tester) async {
    final word1 = makeWord(wordId: 'w_1', text: 'When', start: 0.15, end: 0.50);
    final word2 = makeWord(wordId: 'w_2', text: 'I', start: 0.51, end: 0.80);
    final project = makeProject(words: [word1, word2]);
    final chunk = Chunk(index: 0, startTime: 0.15, endTime: 0.80, words: [word1, word2]);

    await tester.pumpWidget(
      ProviderScope(
        child: MaterialApp(
          home: Scaffold(
            body: CaptionLineSettingsDialog(
              project: project,
              chunk: chunk,
              chunkIndex: 0,
            ),
          ),
        ),
      ),
    );

    // Verify Title
    expect(find.text('Caption Line'), findsOneWidget);

    // Verify Options & Controls
    expect(find.text('Size'), findsOneWidget);
    expect(find.text('Position Y'), findsOneWidget);
    expect(find.text('Style'), findsOneWidget);
    expect(find.text('Emphasize text'), findsOneWidget);

    // Verify Actions
    expect(find.text('Apply to All Lines'), findsOneWidget);
    expect(find.text('Reset All Lines'), findsOneWidget);
    expect(find.text('Reset'), findsOneWidget);
    expect(find.text('Delete Line'), findsOneWidget);
  });
}
