// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter_test/flutter_test.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:mocktail/mocktail.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:capstudio/core/database/schemas/project.dart';
import 'package:capstudio/core/database/schemas/word.dart';
import 'package:capstudio/core/database/isar_service.dart';
import 'package:capstudio/core/settings/settings_service.dart';
import 'package:capstudio/features/editor/presentation/controllers/editor_controller.dart';
import '../../../../mocks/mocks.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  group('EditorController Auto-fill sounds & Find-Replace Operations', () {
    late ProviderContainer container;
    late EditorController controller;
    late Project testProject;
    late MockIsarService mockIsarService;

    setUpAll(() {
      registerFallbackValue(Project());
    });

    setUp(() async {
      SharedPreferences.setMockInitialValues({});
      await SettingsService.instance.init();

      mockIsarService = MockIsarService();
      when(() => mockIsarService.isInitialized).thenReturn(true);
      when(() => mockIsarService.saveProject(any())).thenAnswer((_) async {});
      IsarService.instance = mockIsarService;

      container = ProviderContainer();
      controller = container.read(editorProvider.notifier);

      testProject = Project()
        ..projectId = 'proj_test_sfx'
        ..name = 'SFX Test Project'
        ..videoPath = 'test.mp4'
        ..duration = 10.0
        ..width = 1080
        ..height = 1920
        ..words = [
          WordSchema()
            ..wordId = 'w1'
            ..text = 'Hello'
            ..start = 0.0
            ..end = 0.5
            ..emoji = '💰',
          WordSchema()
            ..wordId = 'w2'
            ..text = 'Rocket'
            ..start = 0.5
            ..end = 1.0
            ..emoji = '🚀',
          WordSchema()
            ..wordId = 'w3'
            ..text = 'Idea'
            ..start = 1.0
            ..end = 1.5
            ..emoji = '💡',
          WordSchema()
            ..wordId = 'w4'
            ..text = 'Plain'
            ..start = 1.5
            ..end = 2.0,
        ];

      controller.setProject(testProject);
    });

    tearDown(() async {
      await Future<void>.delayed(Duration.zero);
      container.dispose();
    });

    test('autoFillSoundsFromEmojis maps emojis to appropriate sound effects', () {
      final count = controller.autoFillSoundsFromEmojis();
      expect(count, 3);

      final words = controller.state.project!.words;
      expect(words[0].soundEffect, 'coin');
      expect(words[0].soundVolume, 100);

      expect(words[1].soundEffect, 'whoosh_fast');
      expect(words[1].soundVolume, 100);

      expect(words[2].soundEffect, 'ding');
      expect(words[2].soundVolume, 100);

      expect(words[3].soundEffect, isNull);
    });

    test('clearAllEmojiSounds removes all sound effects', () {
      controller.autoFillSoundsFromEmojis();
      expect(controller.state.project!.words[0].soundEffect, isNotNull);

      final cleared = controller.clearAllEmojiSounds();
      expect(cleared, 3);

      for (final w in controller.state.project!.words) {
        expect(w.soundEffect, isNull);
      }
    });

    test('findAndReplaceText respects caseSensitive flag', () {
      final countInsensitive = controller.findAndReplaceText('hello', 'Greetings', caseSensitive: false);
      expect(countInsensitive, 1);
      expect(controller.state.project!.words[0].text, 'Greetings');

      // Now with case-sensitive where case does not match
      final countSensitiveMismatch = controller.findAndReplaceText('rocket', 'Missile', caseSensitive: true);
      expect(countSensitiveMismatch, 0);
      expect(controller.state.project!.words[1].text, 'Rocket');

      // Now with case-sensitive where case matches
      final countSensitiveMatch = controller.findAndReplaceText('Rocket', 'Missile', caseSensitive: true);
      expect(countSensitiveMatch, 1);
      expect(controller.state.project!.words[1].text, 'Missile');
    });
  });
}
