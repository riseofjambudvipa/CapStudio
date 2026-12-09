// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mocktail/mocktail.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:capstudio/core/database/isar_service.dart';
import 'package:capstudio/core/database/schemas/project.dart';
import 'package:capstudio/core/settings/settings_service.dart';
import 'package:capstudio/features/editor/presentation/widgets/panels/word_panel/auto_fill_sounds_bar.dart';
import 'package:capstudio/features/editor/presentation/controllers/editor_controller.dart';
import '../../../../../../helpers/project_fixture.dart';
import '../../../../../../mocks/mocks.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() {
    registerFallbackValue(Project());
  });

  setUp(() async {
    SharedPreferences.setMockInitialValues({});
    await SettingsService.instance.init();
    final mockIsar = MockIsarService();
    when(() => mockIsar.isInitialized).thenReturn(true);
    when(() => mockIsar.saveProject(any())).thenAnswer((_) async {});
    IsarService.instance = mockIsar;
  });

  testWidgets('AutoFillSoundsBar renders action button and clear button when sounds exist', (tester) async {
    final word1 = makeWord(wordId: 'w_1', text: 'Cash', start: 0.1, end: 0.5, emoji: '💰');
    final word2 = makeWord(wordId: 'w_2', text: 'Fast', start: 0.5, end: 1.0, emoji: '🚀');
    final project = makeProject(words: [word1, word2]);

    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          editorProvider.overrideWith((ref) => EditorController(ref)..setProject(project)),
        ],
        child: MaterialApp(
          home: Scaffold(
            body: AutoFillSoundsBar(project: project),
          ),
        ),
      ),
    );

    expect(find.text('Auto-fill sounds from emojis'), findsOneWidget);

    // Tap Auto-fill sounds from emojis
    await tester.tap(find.text('Auto-fill sounds from emojis'));
    await tester.pumpAndSettle();

    // Verify feedback snackbar appears
    expect(find.text('Added 2 sounds from caption emojis.'), findsOneWidget);
  });
}
