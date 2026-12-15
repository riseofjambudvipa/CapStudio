// SPDX-License-Identifier: Apache-2.0

import 'package:capstudio_app/features/editor/caption_overlay.dart';
import 'package:capstudio_app/features/editor/caption_style_registry.dart';
import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/editor/editor_studio_screen.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('CaptionStyleRegistry (120 Kinetic Caption Styles)', () {
    test('contains exactly 120 unique styles evenly spanning all 10 categories', () {
      final List<KineticCaptionStyle> all = CaptionStyleRegistry.allStyles;
      expect(all.length, equals(120));
      expect(CaptionStyleRegistry.categories.length, equals(10));

      final Set<String> uniqueIds = all.map((KineticCaptionStyle s) => s.id).toSet();
      expect(uniqueIds.length, equals(120));

      for (final CaptionStyleCategory cat in CaptionStyleRegistry.categories) {
        final List<KineticCaptionStyle> inCat =
            CaptionStyleRegistry.filter(category: cat);
        expect(inCat.length, equals(12), reason: 'Category ${cat.label} should have 12 styles');
        for (final KineticCaptionStyle style in inCat) {
          expect(style.name.trim(), isNotEmpty);
          expect(style.defaultSfx.trim(), isNotEmpty);
        }
      }
    });

    test('filters by query and category (positive & negative cases)', () {
      final List<KineticCaptionStyle> devanagari = CaptionStyleRegistry.filter(
        category: CaptionStyleCategory.devanagariPro,
        query: 'lucknow',
      );
      expect(devanagari.length, equals(1));
      expect(devanagari.first.name, equals('Lucknow Heritage'));

      final List<KineticCaptionStyle> sfxMatch =
          CaptionStyleRegistry.filter(query: 'keystroke');
      expect(sfxMatch, isNotEmpty);

      // Negative: unmatched query returns empty list.
      expect(CaptionStyleRegistry.filter(query: 'nonexistent_xyz_999'), isEmpty);

      // Negative: unknown ID falls back cleanly to defaultStyle.
      expect(
        CaptionStyleRegistry.byId('does_not_exist').id,
        equals(CaptionStyleRegistry.defaultStyle.id),
      );
    });
  });

  group('EditorStudioController (Word CRUD, Auto-SFX, Undo/Redo, SRT)', () {
    test('supports full word CRUD and rejects invalid negative operations', () {
      final EditorStudioController ctrl = EditorStudioController();
      addTearDown(ctrl.dispose);

      final int initialCount = ctrl.words.length;

      // Negative: empty or whitespace word is rejected.
      expect(ctrl.addWord(text: '   '), isNull);
      expect(ctrl.words.length, equals(initialCount));

      // Positive: add word.
      final CaptionWord? added =
          ctrl.addWord(text: 'Launch', durationMs: 600, emoji: '🔥');
      expect(added, isNotNull);
      expect(ctrl.words.length, equals(initialCount + 1));

      // Positive: update text, emoji, and SFX.
      expect(
        ctrl.updateWord(
          added!.id,
          text: 'Shipped',
          emoji: '✅',
          sfx: 'Pop Crisp',
        ),
        isTrue,
      );
      expect(ctrl.words.last.text, equals('Shipped'));
      expect(ctrl.words.last.emoji, equals('✅'));
      expect(ctrl.words.last.sfx, equals('Pop Crisp'));

      // Negative: update unknown ID or empty text fails safely.
      expect(ctrl.updateWord('unknown_id', text: 'Test'), isFalse);
      expect(ctrl.updateWord(added.id, text: '  '), isFalse);

      // Positive: split word into two timed tokens.
      final int beforeSplit = ctrl.words.length;
      expect(ctrl.splitWord(added.id), isTrue);
      expect(ctrl.words.length, equals(beforeSplit + 1));

      // Negative: split unknown ID fails.
      expect(ctrl.splitWord('missing_id'), isFalse);

      // Positive & negative delete.
      expect(ctrl.deleteWord(added.id), isTrue);
      expect(ctrl.deleteWord('missing_id'), isFalse);
    });

    test('assigns Auto-SFX, restores state via Undo/Redo, and exports valid SRT', () {
      final EditorStudioController ctrl = EditorStudioController(
        initialWords: const <CaptionWord>[
          CaptionWord(id: 'a1', text: 'Boom!', startMs: 0, endMs: 500),
          CaptionWord(id: 'a2', text: 'Hello', startMs: 500, endMs: 1100, emoji: '👋'),
          CaptionWord(id: 'a3', text: 'world', startMs: 1100, endMs: 1650),
        ],
      );
      addTearDown(ctrl.dispose);

      // Negative: undo/redo on empty stack return false.
      expect(ctrl.canUndo, isFalse);
      expect(ctrl.undo(), isFalse);
      expect(ctrl.redo(), isFalse);

      // Enable Auto-Fill SFX and verify every word receives an SFX cue.
      expect(ctrl.sfxAssignedCount, equals(0));
      ctrl.toggleAutoFillSfx(true);
      expect(ctrl.autoFillSfx, isTrue);
      expect(ctrl.sfxAssignedCount, equals(3));
      expect(ctrl.words[0].sfx, equals('Impact Boom'));
      expect(ctrl.words[1].sfx, equals('Pop Crisp'));

      // Undo restores pre-Auto-SFX state; Redo re-applies it.
      expect(ctrl.undo(), isTrue);
      expect(ctrl.autoFillSfx, isFalse);
      expect(ctrl.sfxAssignedCount, equals(0));

      expect(ctrl.redo(), isTrue);
      expect(ctrl.autoFillSfx, isTrue);
      expect(ctrl.sfxAssignedCount, equals(3));

      // Customizer clamping bounds.
      ctrl.setFontScale(5.0);
      expect(ctrl.fontScale, equals(2.0));
      ctrl.setFontScale(0.1);
      expect(ctrl.fontScale, equals(0.6));
      ctrl.setStrokeWidth(99.0);
      expect(ctrl.strokeWidth, equals(8.0));

      // Valid SubRip .srt export.
      ctrl.setUppercase(false);
      final String srt = ctrl.exportSrt(wordsPerCue: 2);
      expect(srt, contains('1\n00:00:00,000 --> 00:00:01,100\nBoom! Hello 👋'));
      expect(srt, contains('2\n00:00:01,100 --> 00:00:01,650\nworld'));

      // Negative: empty word list yields empty SRT.
      final EditorStudioController emptyCtrl =
          EditorStudioController(initialWords: const <CaptionWord>[]);
      addTearDown(emptyCtrl.dispose);
      expect(emptyCtrl.exportSrt(), isEmpty);
    });
  });

  for (final Size size in const <Size>[
    Size(120, 240),
    Size(360, 640),
    Size(1280, 720),
    Size(1920, 1080),
    Size(3840, 2160),
  ]) {
    testWidgets(
      'EditorStudioScreen renders with zero RenderFlex overflow at '
      '${size.width.toInt()}x${size.height.toInt()}',
      (WidgetTester tester) async {
        tester.view.physicalSize = size;
        tester.view.devicePixelRatio = 1.0;
        addTearDown(tester.view.resetPhysicalSize);
        addTearDown(tester.view.resetDevicePixelRatio);

        await tester.pumpWidget(
          const MaterialApp(home: EditorStudioScreen()),
        );
        await tester.pumpAndSettle();

        expect(find.byKey(const Key('editor_preview_canvas')), findsOneWidget);
        expect(find.byType(CaptionOverlay), findsOneWidget);
        expect(find.byType(EmojiMotionAnimator), findsOneWidget);
        expect(find.byKey(const Key('editor_style_search_field')), findsOneWidget);
        expect(tester.takeException(), isNull);
      },
    );
  }

  testWidgets(
    'EditorStudioScreen interacts with 120-style search, Auto-SFX, and SRT dialog',
    (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      final EditorStudioController controller = EditorStudioController();
      addTearDown(controller.dispose);

      await tester.pumpWidget(
        MaterialApp(home: EditorStudioScreen(controller: controller)),
      );
      await tester.pumpAndSettle();

      expect(find.text('120 matching styles'), findsOneWidget);

      await tester.enterText(
        find.byKey(const Key('editor_style_search_field')),
        'Cyber Cyan',
      );
      await tester.pumpAndSettle();
      expect(find.text('1 matching styles'), findsOneWidget);

      await tester.tap(find.byKey(const Key('editor_style_card_neon_cyber_cyber_cyan')));
      await tester.pumpAndSettle();
      expect(controller.selectedStyle.id, equals('neon_cyber_cyber_cyan'));

      await tester.tap(find.byKey(const Key('editor_srt_button')));
      await tester.pumpAndSettle();
      expect(find.byKey(const Key('editor_srt_preview_text')), findsOneWidget);
      expect(tester.takeException(), isNull);
    },
  );
}
