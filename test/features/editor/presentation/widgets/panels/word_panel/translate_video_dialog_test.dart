// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/features/editor/presentation/widgets/panels/word_panel/translate_video_dialog.dart';
import '../../../../../../helpers/project_fixture.dart';

void main() {
  testWidgets('TranslateVideoDialog renders language dropdown, toggles, and Translate action', (tester) async {
    final word1 = makeWord(wordId: 'w_1', text: 'When', start: 0.15, end: 0.50);
    final word2 = makeWord(wordId: 'w_2', text: 'younger', start: 0.51, end: 1.00);
    final project = makeProject(words: [word1, word2]);

    await tester.pumpWidget(
      ProviderScope(
        child: MaterialApp(
          home: Scaffold(
            body: TranslateVideoDialog(project: project),
          ),
        ),
      ),
    );

    // Verify Title & Close
    expect(find.text('Translate your video'), findsOneWidget);
    expect(find.byIcon(Icons.close), findsOneWidget);

    // Verify Controls
    expect(find.text('Language'), findsOneWidget);
    expect(find.text('French'), findsOneWidget);
    expect(find.text('FR'), findsOneWidget);
    expect(find.text('Translate Caption'), findsOneWidget);
    expect(find.text('Translate Voice'), findsOneWidget);

    // Verify Footer Buttons
    expect(find.text('Cancel'), findsOneWidget);
    expect(find.text('Translate'), findsOneWidget);
    expect(find.text('+1'), findsOneWidget);
  });
}
