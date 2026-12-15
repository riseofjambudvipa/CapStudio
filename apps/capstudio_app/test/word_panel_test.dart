// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:capstudio_app/features/editor/editor_studio_controller.dart';
import 'package:capstudio_app/features/editor/word_panel/word_panel_engine.dart';
import 'package:capstudio_app/features/editor/word_panel/word_panel_screen.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

void main() {
  group('TranscriptionQualityAnalyzer', () {
    test('handles empty word list cleanly with score 0', () {
      final TranscriptionQualityReport report =
          TranscriptionQualityAnalyzer.analyze(const <CaptionWord>[]);
      expect(report.score, 0);
      expect(report.grade, TranscriptionQualityGrade.needsReview);
      expect(report.wordCount, 0);
      expect(report.hints, isNotEmpty);
    });

    test('penalizes overlaps, micro-words, and long gaps accurately', () {
      const List<CaptionWord> flawed = <CaptionWord>[
        CaptionWord(id: '1', text: 'Hi', startMs: 0, endMs: 50),
        CaptionWord(id: '2', text: 'Overlap', startMs: 30, endMs: 500),
        CaptionWord(id: '3', text: 'AfterGap', startMs: 3000, endMs: 3500),
      ];
      final TranscriptionQualityReport report =
          TranscriptionQualityAnalyzer.analyze(flawed);
      expect(report.overlapCount, 1);
      expect(report.microWordCount, 1);
      expect(report.longGapCount, 1);
      expect(report.score, lessThan(85));
    });

    test('scores clean default words as Studio Ready', () {
      final TranscriptionQualityReport report =
          TranscriptionQualityAnalyzer.analyze(kDefaultEditorWords);
      expect(report.overlapCount, 0);
      expect(report.score, greaterThanOrEqualTo(85));
      expect(report.grade, TranscriptionQualityGrade.studio);
      expect(report.sfxCoveragePercent, greaterThan(0));
    });
  });

  group('ChapterGenerator', () {
    test('rejects empty words or invalid minChapterMs', () {
      expect(ChapterGenerator.generate(const <CaptionWord>[]), isEmpty);
      expect(
        ChapterGenerator.generate(kDefaultEditorWords, minChapterMs: 500),
        isEmpty,
      );
    });

    test('detects multilingual Hindi/English shifts and starts at 00:00', () {
      const List<CaptionWord> transcript = <CaptionWord>[
        CaptionWord(id: 'w1', text: 'Welcome', startMs: 500, endMs: 1200),
        CaptionWord(id: 'w2', text: 'creators', startMs: 1200, endMs: 2000),
        CaptionWord(id: 'w3', text: 'pehla', startMs: 12000, endMs: 12600),
        CaptionWord(id: 'w4', text: 'step', startMs: 12600, endMs: 13200),
        CaptionWord(id: 'w5', text: 'finally', startMs: 28000, endMs: 28800),
        CaptionWord(id: 'w6', text: 'export', startMs: 28800, endMs: 29500),
      ];
      final List<ChapterMarker> chapters =
          ChapterGenerator.generate(transcript, minChapterMs: 10000);
      expect(chapters.length, 3);
      expect(chapters.first.timestamp, '00:00');
      expect(chapters.first.title, 'Intro');
      expect(chapters[1].timestamp, '00:12');
      expect(chapters[2].timestamp, '00:28');

      final String yt = ChapterMarker.formatForYouTube(chapters);
      expect(yt, contains('00:00 Intro'));
      expect(yt, contains('00:12 Pehla step'));
      expect(yt, contains('00:28 Finally export'));
    });
  });

  group('CustomEmojiCatalog & AutoFillSoundsPlanner', () {
    test('searches English and Hindi/Hinglish keywords and synthesizes AI emoji',
        () {
      final List<CustomEmojiOption> hindi = CustomEmojiCatalog.search('aag');
      expect(hindi, isNotEmpty);
      expect(hindi.first.symbol, '🔥');

      final CustomEmojiOption ai =
          CustomEmojiCatalog.synthesizeFromPrompt('paisa growth');
      expect(ai.symbol, '💰');
      expect(ai.packName, 'AI Custom Sticker');
    });

    test('plans non-repeating round-robin SFX cues across words', () {
      expect(
        AutoFillSoundsPlanner.planForWords(
          const <CaptionWord>[],
          preset: AutoFillSfxPreset.viralPop,
        ),
        isEmpty,
      );
      final Map<String, String> plan = AutoFillSoundsPlanner.planForWords(
        kDefaultEditorWords,
        preset: AutoFillSfxPreset.typewriterClick,
        density: 1.0,
      );
      expect(plan.length, kDefaultEditorWords.length);
      expect(plan['w1'], isNotEmpty);
      expect(plan['w1'], isNot(equals(plan['w2'])));
    });
  });

  group('WordPanelScreen Responsive Zero-Overflow & Interaction QA', () {
    const List<Size> viewports = <Size>[
      Size(120, 240),
      Size(360, 640),
      Size(1280, 720),
      Size(1920, 1080),
      Size(3840, 2160),
    ];

    for (final Size size in viewports) {
      testWidgets(
        'renders with zero RenderFlex overflow at '
        '${size.width.toInt()}x${size.height.toInt()}',
        (WidgetTester tester) async {
          tester.view.physicalSize = size;
          tester.view.devicePixelRatio = 1.0;
          addTearDown(tester.view.reset);

          await tester.pumpWidget(
            const MaterialApp(home: Scaffold(body: WordPanelScreen())),
          );
          await tester.pumpAndSettle();
          expect(tester.takeException(), isNull);
        },
      );
    }

    testWidgets('applies Auto-SFX, opens AI Custom Emoji dialog, and updates word',
        (WidgetTester tester) async {
      tester.view.physicalSize = const Size(1280, 720);
      tester.view.devicePixelRatio = 1.0;
      addTearDown(tester.view.reset);

      final EditorStudioController controller = EditorStudioController();
      addTearDown(controller.dispose);

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(body: WordPanelScreen(controller: controller)),
        ),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.text('Apply Auto-SFX'));
      await tester.pumpAndSettle();
      expect(find.textContaining('Applied Viral Pop'), findsOneWidget);

      await tester.tap(find.text('Emoji').first);
      await tester.pumpAndSettle();
      expect(find.textContaining('AI Custom Emoji ·'), findsOneWidget);

      await tester.tap(find.text('Synthesize AI Custom Emoji'));
      await tester.pumpAndSettle();
      expect(find.textContaining('Attached'), findsOneWidget);
      expect(tester.takeException(), isNull);
    });
  });
}
