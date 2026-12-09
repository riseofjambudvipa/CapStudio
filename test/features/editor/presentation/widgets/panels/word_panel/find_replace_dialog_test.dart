// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/features/editor/presentation/widgets/panels/word_panel/find_replace_dialog.dart';
import 'package:capstudio/features/editor/presentation/controllers/editor_controller.dart';
import '../../../../../../helpers/project_fixture.dart';

void main() {
  testWidgets('FindReplaceDialog renders find, replace, case sensitive checkbox and match counter', (tester) async {
    final word1 = makeWord(wordId: 'w_1', text: 'amazing', start: 0.15, end: 0.50);
    final word2 = makeWord(wordId: 'w_2', text: 'things', start: 0.51, end: 0.80);
    final project = makeProject(words: [word1, word2]);

    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          editorProvider.overrideWith((ref) => EditorController(ref)..setProject(project)),
        ],
        child: const MaterialApp(
          home: Scaffold(
            body: FindReplaceDialog(),
          ),
        ),
      ),
    );

    // Verify Title
    expect(find.text('Find & Replace'), findsOneWidget);

    // Verify Labels & Inputs
    expect(find.text('Find'), findsOneWidget);
    expect(find.text('Replace with'), findsOneWidget);
    expect(find.text('Case sensitive'), findsOneWidget);

    // Initially, find input is empty so count is 0 and button is disabled
    expect(find.text('Replace All (0)'), findsOneWidget);

    // Enter matching search query
    await tester.enterText(find.byType(TextField).first, 'amazing');
    await tester.pump();

    // Verify live match count updates to 1
    expect(find.text('Replace All (1)'), findsOneWidget);

    // Toggle case sensitive with uppercase mismatch
    await tester.enterText(find.byType(TextField).first, 'AMAZING');
    await tester.pump();
    expect(find.text('Replace All (1)'), findsOneWidget); // Case insensitive by default

    // Tap Case sensitive checkbox
    await tester.tap(find.text('Case sensitive'));
    await tester.pump();
    expect(find.text('Replace All (0)'), findsOneWidget); // Mismatch when case sensitive

    // Cancel button is present
    expect(find.text('Cancel'), findsOneWidget);
  });
}
