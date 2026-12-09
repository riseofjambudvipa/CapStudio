// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/features/editor/domain/caption_engine.dart';
import 'package:capstudio/features/editor/presentation/widgets/panels/word_panel/ai_custom_emoji_dialog.dart';
import '../../../../../../helpers/project_fixture.dart';

void main() {
  testWidgets('AiCustomEmojiDialog renders AI generation studio and switches to Classic mode', (tester) async {
    final word = makeWord(wordId: 'w_1', text: 'cat', start: 0.15, end: 0.50);
    final project = makeProject(words: [word]);
    final chunk = Chunk(index: 0, startTime: 0.15, endTime: 0.50, words: [word]);

    await tester.pumpWidget(
      ProviderScope(
        child: MaterialApp(
          home: Scaffold(
            body: AiCustomEmojiDialog(
              project: project,
              chunk: chunk,
              targetWord: word,
            ),
          ),
        ),
      ),
    );

    // Verify Title & Type selector
    expect(find.text('Type'), findsOneWidget);
    expect(find.text('Classic'), findsOneWidget);
    expect(find.text('AI Custom Emoji'), findsOneWidget);

    // Verify AI Studio elements
    expect(find.text('AI Emoji Generate'), findsOneWidget);
    expect(find.text('CLDR'), findsOneWidget);
    expect(find.text('Cute cat'), findsOneWidget);
    expect(find.text('Rocket ship'), findsOneWidget);
    expect(find.text('Attach Emoji'), findsOneWidget);

    // Switch to Classic mode
    await tester.tap(find.text('Classic'));
    await tester.pumpAndSettle();

    expect(find.text('Popular Classic Emojis'), findsOneWidget);
    expect(find.text('Browse All Emoji Packs'), findsOneWidget);
  });
}
