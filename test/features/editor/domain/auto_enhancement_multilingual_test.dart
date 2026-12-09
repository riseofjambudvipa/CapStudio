// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/core/database/schemas/word.dart';
import 'package:capstudio/core/fonts/font_service.dart';
import 'package:capstudio/core/video/transcript_ai_enrichment_service.dart';
import 'package:capstudio/features/editor/domain/auto_enhancement_service.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  group('Multilingual AutoEnhancement & Universal Localization Tests', () {
    test('Detects speech hesitations across Spanish, French, German, Hindi, Portuguese, Italian, Russian, Japanese, Arabic', () {
      final words = [
        WordSchema()..text = 'Este'..start = 0.0..end = 0.5,
        WordSchema()..text = 'video'..start = 0.5..end = 1.0,
        WordSchema()..text = 'euh'..start = 1.0..end = 1.4,
        WordSchema()..text = 'est'..start = 1.4..end = 1.8,
        WordSchema()..text = 'ähm'..start = 1.8..end = 2.2,
        WordSchema()..text = 'sehr'..start = 2.2..end = 2.6,
        WordSchema()..text = 'मतलब'..start = 2.6..end = 3.0,
        WordSchema()..text = 'bahut'..start = 3.0..end = 3.4,
        WordSchema()..text = 'né'..start = 3.4..end = 3.8,
        WordSchema()..text = 'legal'..start = 3.8..end = 4.2,
        WordSchema()..text = 'cioè'..start = 4.2..end = 4.6,
        WordSchema()..text = 'bello'..start = 4.6..end = 5.0,
        WordSchema()..text = 'короче'..start = 5.0..end = 5.4,
        WordSchema()..text = 'хорошо'..start = 5.4..end = 5.8,
        WordSchema()..text = 'あの'..start = 5.8..end = 6.2,
        WordSchema()..text = 'すごい'..start = 6.2..end = 6.6,
        WordSchema()..text = 'يعني'..start = 6.6..end = 7.0,
        WordSchema()..text = 'ممتاز'..start = 7.0..end = 7.4,
      ];

      final removed = AutoEnhancementService.instance.removeFillerWords(words);
      expect(removed, equals(9));

      // Words 0, 2, 4, 6, 8, 10, 12, 14, 16 must be marked hidden
      expect(words[0].hidden, isTrue); // Este
      expect(words[1].hidden, isNot(true)); // video
      expect(words[2].hidden, isTrue); // euh
      expect(words[4].hidden, isTrue); // ähm
      expect(words[6].hidden, isTrue); // मतलब
      expect(words[8].hidden, isTrue); // né
      expect(words[10].hidden, isTrue); // cioè
      expect(words[12].hidden, isTrue); // короче
      expect(words[14].hidden, isTrue); // あの
      expect(words[16].hidden, isTrue); // يعني

      final restored = AutoEnhancementService.instance.restoreFillerWords(words);
      expect(restored, equals(9));
      expect(words[0].hidden, isFalse);
    });

    test('FontService suggests matching native Google Noto fonts for world languages', () {
      final fs = FontService.instance;
      expect(fs.suggestFontForLanguage('hi'), equals('Noto Sans Devanagari'));
      expect(fs.suggestFontForLanguage('mr'), equals('Noto Sans Devanagari'));
      expect(fs.suggestFontForLanguage('ar'), equals('Noto Sans Arabic'));
      expect(fs.suggestFontForLanguage('ur'), equals('Noto Nastaliq Urdu'));
      expect(fs.suggestFontForLanguage('ja'), equals('Noto Sans JP'));
      expect(fs.suggestFontForLanguage('ko'), equals('Noto Sans KR'));
      expect(fs.suggestFontForLanguage('zh'), equals('Noto Sans SC'));
      expect(fs.suggestFontForLanguage('zh-TW'), equals('Noto Sans TC'));
      expect(fs.suggestFontForLanguage('th'), equals('Noto Sans Thai'));
      expect(fs.suggestFontForLanguage('he'), equals('Noto Sans Hebrew'));
      expect(fs.suggestFontForLanguage('ta'), equals('Noto Sans Tamil'));
      expect(fs.suggestFontForLanguage('te'), equals('Noto Sans Telugu'));
      expect(fs.suggestFontForLanguage('bn'), equals('Noto Sans Bengali'));
      expect(fs.suggestFontForLanguage('es'), equals('Montserrat'));
      expect(fs.suggestFontForLanguage('fr'), equals('Montserrat'));
      expect(fs.suggestFontForLanguage('de'), equals('Montserrat'));
      expect(fs.suggestFontForLanguage('en'), equals('Montserrat'));
    });

    test('TranscriptAiEnrichmentService synthesizes dynamic opening clause without hardcoded scratch override', () async {
      final words = [
        WordSchema()..text = 'When'..start = 0.0..end = 0.3,
        WordSchema()..text = 'I'..start = 0.3..end = 0.5,
        WordSchema()..text = 'was'..start = 0.5..end = 0.7,
        WordSchema()..text = 'younger,'..start = 0.7..end = 1.2,
        WordSchema()..text = 'I'..start = 1.2..end = 1.4,
        WordSchema()..text = 'loved'..start = 1.4..end = 1.7,
        WordSchema()..text = 'scratch'..start = 1.7..end = 2.0,
      ];

      final result = await TranscriptAiEnrichmentService.instance.enrichTranscript(
        words: words,
        videoDuration: 10.0,
      );

      // Verify it synthesizes the opening clause "WHEN I WAS YOUNGER" instead of artificial "WHY I BUILD FROM SCRATCH"
      expect(result.hookTitle, isNot(equals('WHY I BUILD FROM SCRATCH')));
      expect(result.hookTitle, equals('WHEN I WAS YOUNGER'));
    });
  });
}
