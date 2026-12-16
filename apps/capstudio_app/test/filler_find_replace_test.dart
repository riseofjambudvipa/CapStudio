// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/editor/word_panel/filler_find_replace.dart';
import 'package:capstudio_app/features/editor/word_panel/word_popover_sheet.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

List<CaptionWord> _sampleMultilingualWords() => const <CaptionWord>[
      CaptionWord(id: 'w1', text: 'Create', startMs: 0, endMs: 400),
      CaptionWord(id: 'w2', text: 'Um,', startMs: 400, endMs: 800),
      CaptionWord(id: 'w3', text: 'viral', startMs: 800, endMs: 1200),
      CaptionWord(id: 'w4', text: 'matlab', startMs: 1200, endMs: 1700),
      CaptionWord(id: 'w5', text: 'captions', startMs: 1700, endMs: 2200),
      CaptionWord(id: 'w6', text: 'haan!', startMs: 2200, endMs: 2600),
      CaptionWord(id: 'w7', text: 'fast', startMs: 2600, endMs: 3000),
    ];

void main() {
  group('FillerWordEngine — Multilingual Detection, Ripple Cut & Undo/Redo', () {
    test('detects English and Hinglish fillers with punctuation and custom words', () {
      final FillerWordEngine engine = FillerWordEngine();
      final List<CaptionWord> words = _sampleMultilingualWords();
      final List<FillerMatch> matches = engine.detect(words);

      expect(matches.length, 3);
      expect(matches.map((FillerMatch m) => m.normalizedToken).toList(), <String>[
        'um',
        'matlab',
        'haan',
      ]);
      expect(engine.computeTimeSavedMs(words), 1300);

      engine.addFillerWord('fast');
      expect(engine.detect(words).length, 4);
      engine.removeFillerWord('fast');
      expect(engine.detect(words).length, 3);
    });

    test('performs atomic ripple timestamp compaction and 1-click Undo/Redo', () {
      final EditorStudioController controller =
          EditorStudioController(initialWords: _sampleMultilingualWords());
      addTearDown(controller.dispose);
      final FillerWordEngine engine = FillerWordEngine();

      final RippleCutResult result = engine.rippleCutAll(controller);
      expect(result.removedCount, 3);
      expect(result.savedMs, 1300);
      expect(result.shiftedWordCount, 3);
      expect(controller.canUndo, isTrue);
      expect(engine.canUndo, isTrue);

      expect(
        controller.words.map((CaptionWord w) => w.text).toList(),
        <String>['Create', 'viral', 'captions', 'fast'],
      );
      expect(controller.words[0].startMs, 0);
      expect(controller.words[0].endMs, 400);
      expect(controller.words[1].startMs, 400);
      expect(controller.words[1].endMs, 800);
      expect(controller.words[2].startMs, 800);
      expect(controller.words[2].endMs, 1300);
      expect(controller.words[3].startMs, 1300);
      expect(controller.words[3].endMs, 1700);

      // 1-click Undo restores all 7 words and original timestamps.
      expect(engine.undoLastCut(controller), isTrue);
      expect(controller.words.length, 7);
      expect(controller.words[1].text, 'Um,');
      expect(controller.words[3].text, 'matlab');
      expect(controller.words[5].text, 'haan!');
      expect(controller.words[6].startMs, 2600);
      expect(controller.words[6].endMs, 3000);
      expect(engine.canRedo, isTrue);

      // 1-click Redo re-applies compacted timeline.
      expect(engine.redoLastCut(controller), isTrue);
      expect(controller.words.length, 4);
      expect(controller.words.last.endMs, 1700);
    });
  });

  group('TranscriptFindReplaceEngine — Literal, Regex & Invalid Regex Fail-Safe', () {
    test('supports literal find, case-sensitivity toggle, replaceOne, and Undo/Redo', () {
      final EditorStudioController controller = EditorStudioController(
        initialWords: const <CaptionWord>[
          CaptionWord(id: 'a', text: 'Cap', startMs: 0, endMs: 300),
          CaptionWord(id: 'b', text: 'cap', startMs: 300, endMs: 600),
          CaptionWord(id: 'c', text: 'Studio', startMs: 600, endMs: 1000),
        ],
      );
      addTearDown(controller.dispose);
      final TranscriptFindReplaceEngine engine = TranscriptFindReplaceEngine();

      final TranscriptFindResult insensitive = engine.find(
        controller.words,
        query: 'cap',
        caseSensitive: false,
      );
      expect(insensitive.isValid, isTrue);
      expect(insensitive.count, 2);
      expect(insensitive.matchIndices, <int>[0, 1]);

      final TranscriptFindResult sensitive = engine.find(
        controller.words,
        query: 'Cap',
        caseSensitive: true,
      );
      expect(sensitive.count, 1);
      expect(sensitive.matchIndices, <int>[0]);

      expect(
        engine.replaceOne(
          controller,
          query: 'cap',
          replacement: 'Pro',
          matchIndex: 1,
          caseSensitive: false,
        ),
        isTrue,
      );
      expect(controller.words[1].text, 'Pro');

      expect(engine.undo(controller), isTrue);
      expect(controller.words[1].text, 'cap');
      expect(engine.redo(controller), isTrue);
      expect(controller.words[1].text, 'Pro');
    });

    test('supports regex replaceAll and rejects invalid regex safely without crashing', () {
      final EditorStudioController controller = EditorStudioController(
        initialWords: const <CaptionWord>[
          CaptionWord(id: 'w1', text: 'v1', startMs: 0, endMs: 400),
          CaptionWord(id: 'w2', text: 'v22', startMs: 400, endMs: 800),
          CaptionWord(id: 'w3', text: 'launch', startMs: 800, endMs: 1200),
        ],
      );
      addTearDown(controller.dispose);
      final TranscriptFindReplaceEngine engine = TranscriptFindReplaceEngine();

      // Invalid regex must never throw.
      final TranscriptFindResult invalidFind = engine.find(
        controller.words,
        query: '[unclosed(',
        useRegex: true,
      );
      expect(invalidFind.isValid, isFalse);
      expect(invalidFind.errorMessage, contains('Invalid regex'));
      expect(invalidFind.matches, isEmpty);

      final ReplaceAllResult invalidReplace = engine.replaceAll(
        controller,
        query: '[unclosed(',
        replacement: 'X',
        useRegex: true,
      );
      expect(invalidReplace.isValid, isFalse);
      expect(invalidReplace.replacedCount, 0);
      expect(controller.words[0].text, 'v1');

      // Valid regex replaceAll + atomic Undo/Redo.
      final ReplaceAllResult validReplace = engine.replaceAll(
        controller,
        query: r'^v\d+$',
        replacement: 'release',
        useRegex: true,
      );
      expect(validReplace.isValid, isTrue);
      expect(validReplace.replacedCount, 2);
      expect(
        controller.words.map((CaptionWord w) => w.text).toList(),
        <String>['release', 'release', 'launch'],
      );

      expect(engine.undo(controller), isTrue);
      expect(
        controller.words.map((CaptionWord w) => w.text).toList(),
        <String>['v1', 'v22', 'launch'],
      );
      expect(engine.redo(controller), isTrue);
      expect(controller.words[0].text, 'release');
      expect(controller.words[1].text, 'release');
    });
  });

  group('WordStyleOverride & WordPopoverCard Callbacks', () {
    test('clamps emphasis scale to 0.8..1.6 and safely parses hex colors', () {
      const WordStyleOverride base = WordStyleOverride();
      expect(base.hasOverrides, isFalse);
      expect(WordStyleOverride.parseHexColor('#22D3EE'), isNotNull);
      expect(WordStyleOverride.parseHexColor('not-a-hex'), isNull);

      final WordStyleOverride clamped = base.copyWith(
        highlightHex: '#FBBF24',
        emphasisScale: 3.5,
        lineBreakBefore: true,
        emojiOverride: '🔥',
        sfxOverride: 'Impact Boom',
      );
      expect(clamped.clampedScale, 1.6);
      expect(clamped.hasOverrides, isTrue);
      expect(clamped.copyWith(emphasisScale: 0.1).clampedScale, 0.8);
    });

    testWidgets('invokes onChanged for highlight, scale, line break, emoji, SFX, and reset',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.reset);

      WordStyleOverride latest = const WordStyleOverride();
      bool resetCalled = false;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Center(
              child: WordPopoverCard(
                word: const CaptionWord(
                  id: 'w1',
                  text: 'Viral',
                  startMs: 400,
                  endMs: 900,
                ),
                onChanged: (WordStyleOverride next) => latest = next,
                onReset: () => resetCalled = true,
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.byKey(const ValueKey<String>('swatch_#FBBF24')));
      await tester.pumpAndSettle();
      expect(latest.highlightHex, '#FBBF24');

      await tester.tap(find.byKey(const ValueKey<String>('word_linebreak_toggle')));
      await tester.pumpAndSettle();
      expect(latest.lineBreakBefore, isTrue);

      await tester.tap(find.byKey(const ValueKey<String>('emoji_🔥')));
      await tester.pumpAndSettle();
      expect(latest.emojiOverride, '🔥');

      await tester.tap(find.byKey(const ValueKey<String>('sfx_Impact Boom')));
      await tester.pumpAndSettle();
      expect(latest.sfxOverride, 'Impact Boom');

      final Slider slider =
          tester.widget<Slider>(find.byKey(const ValueKey<String>('word_emphasis_slider')));
      slider.onChanged!(1.4);
      await tester.pumpAndSettle();
      expect(latest.emphasisScale, closeTo(1.4, 0.001));

      await tester.tap(find.text('Reset'));
      await tester.pumpAndSettle();
      expect(resetCalled, isTrue);
      expect(latest.hasOverrides, isFalse);
      expect(tester.takeException(), isNull);
    });
  });

  group('Responsive Zero-Overflow QA (120x240 to 3840x2160)', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(3840, 2160),
    ];

    for (final Size size in viewports) {
      testWidgets(
        'FillerFindReplaceDialog renders zero-overflow at '
        '${size.width.toInt()}x${size.height.toInt()}',
        (WidgetTester tester) async {
          tester.view.physicalSize = size;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.reset);

          final EditorStudioController controller =
              EditorStudioController(initialWords: _sampleMultilingualWords());
          addTearDown(controller.dispose);

          await tester.pumpWidget(
            MaterialApp(
              home: Scaffold(
                body: FillerFindReplaceDialog(controller: controller),
              ),
            ),
          );
          await tester.pumpAndSettle();
          expect(tester.takeException(), isNull);
        },
      );

      testWidgets(
        'WordPopoverCard renders zero-overflow at '
        '${size.width.toInt()}x${size.height.toInt()}',
        (WidgetTester tester) async {
          tester.view.physicalSize = size;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.reset);

          await tester.pumpWidget(
            MaterialApp(
              home: Scaffold(
                body: WordPopoverCard(
                  word: const CaptionWord(
                    id: 'w1',
                    text: 'CapStudio',
                    startMs: 0,
                    endMs: 600,
                  ),
                  onChanged: (WordStyleOverride _) {},
                ),
              ),
            ),
          );
          await tester.pumpAndSettle();
          expect(tester.takeException(), isNull);
        },
      );
    }

    testWidgets('FillerFindReplaceDialog interactive Filler Cut and Regex Find/Replace',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.reset);

      final EditorStudioController controller =
          EditorStudioController(initialWords: _sampleMultilingualWords());
      addTearDown(controller.dispose);

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: FillerFindReplaceDialog(controller: controller),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('1300 ms saved'), findsOneWidget);
      await tester.tap(find.text('Ripple Cut All'));
      await tester.pumpAndSettle();
      expect(controller.words.length, 4);

      await tester.tap(find.text('Find & Replace'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Regex'));
      await tester.pumpAndSettle();

      await tester.enterText(find.byType(TextField).first, '[bad(');
      await tester.pumpAndSettle();
      expect(find.text('Invalid regex'), findsOneWidget);

      await tester.enterText(find.byType(TextField).first, '^viral\$');
      await tester.enterText(find.byType(TextField).last, 'kinetic');
      await tester.pumpAndSettle();
      expect(find.text('1 matches'), findsOneWidget);

      await tester.tap(find.text('Replace All'));
      await tester.pumpAndSettle();
      expect(controller.words[1].text, 'kinetic');
      expect(tester.takeException(), isNull);
    });
  });
}
