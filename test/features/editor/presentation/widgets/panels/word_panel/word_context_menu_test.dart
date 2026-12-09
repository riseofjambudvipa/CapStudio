// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/features/editor/presentation/widgets/panels/word_panel/word_context_menu.dart';
import '../../../../../../helpers/project_fixture.dart';

void main() {
  testWidgets('WordContextMenu renders swatches, timing inputs, and all 7 context actions', (tester) async {
    final word = makeWord(wordId: 'w_101', text: 'amazing', start: 4.52, end: 4.76);
    final project = makeProject(words: [word]);
    bool closed = false;

    await tester.pumpWidget(
      ProviderScope(
        child: MaterialApp(
          home: Scaffold(
            body: WordContextMenu(
              project: project,
              word: word,
              onClose: () => closed = true,
            ),
          ),
        ),
      ),
    );

    // Verify Header
    expect(find.text('Highlight Color'), findsOneWidget);
    expect(find.text('Ctrl+\nH/J/K/N'), findsOneWidget);

    // Verify Timing
    expect(find.text('4.52 - 4.76'), findsOneWidget);

    // Verify all 7 context menu actions
    expect(find.text('Add line break'), findsOneWidget);
    expect(find.text('Move to next line'), findsOneWidget);
    expect(find.text('Split into new line'), findsOneWidget);
    expect(find.text('Speaker'), findsOneWidget);
    expect(find.text('Add sound'), findsOneWidget);
    expect(find.text('Add word'), findsOneWidget);
    expect(find.text('Remove word'), findsOneWidget);

    // Verify keyboard shortcuts displayed
    expect(find.text('Ctrl+B'), findsOneWidget);
    expect(find.text('Ctrl+>'), findsOneWidget);
    expect(find.text('Ctrl+L'), findsOneWidget);
    expect(find.text('Ctrl+I'), findsOneWidget);
    expect(find.text('Ctrl+D'), findsOneWidget);

    // Test close button
    await tester.tap(find.byIcon(Icons.close));
    await tester.pump();
    expect(closed, isTrue);
  });
}
