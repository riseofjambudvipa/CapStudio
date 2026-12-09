import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/core/database/schemas/word.dart';
import 'package:capstudio/features/editor/domain/b_roll_service.dart';

void main() {
  group('BRollSuggestionService Tests', () {
    test('suggestBRoll detects visual keywords and creates well-spaced cues', () {
      final words = <WordSchema>[
        WordSchema()..wordId = '1'..text = 'Here'..start = 0.0..end = 0.4,
        WordSchema()..wordId = '2'..text = 'is'..start = 0.4..end = 0.6,
        WordSchema()..wordId = '3'..text = 'how'..start = 0.6..end = 0.8,
        WordSchema()..wordId = '4'..text = 'we'..start = 0.8..end = 1.0,
        WordSchema()..wordId = '5'..text = 'make'..start = 1.0..end = 1.3,
        WordSchema()..wordId = '6'..text = 'money'..start = 1.3..end = 1.7, // Visual cue 1: money
        WordSchema()..wordId = '7'..text = 'with'..start = 1.7..end = 2.0,
        WordSchema()..wordId = '8'..text = 'coding'..start = 2.0..end = 2.4, // Too close (< 4s), should be skipped

        // Visual cue 2 at 10.0s
        WordSchema()..wordId = '9'..text = 'Our'..start = 9.5..end = 9.8,
        WordSchema()..wordId = '10'..text = 'rocket'..start = 10.0..end = 10.5, // Visual cue 2: rocket
        WordSchema()..wordId = '11'..text = 'growth'..start = 10.5..end = 11.0,
      ];

      final cues = BRollSuggestionService.instance.suggestBRoll(words, minGapBetweenCues: 4.0);

      expect(cues.length, equals(2));

      // Cue 1
      expect(cues[0].keyword, equals('money'));
      expect(cues[0].category, equals('Finance'));
      expect(cues[0].startTime, equals(1.3));
      expect(cues[0].pexelsUrl, contains('pexels.com/search/videos'));

      // Cue 2
      expect(cues[1].keyword, equals('rocket'));
      expect(cues[1].category, equals('Growth'));
      expect(cues[1].startTime, equals(10.0));
      expect(cues[1].pixabayUrl, contains('pixabay.com/videos/search'));
    });

    test('suggestBRoll handles empty input gracefully', () {
      final cues = BRollSuggestionService.instance.suggestBRoll([]);
      expect(cues, isEmpty);
    });

    test('suggestBRoll detects multilingual keywords in Spanish, French, German, Italian, Portuguese, and Hindi', () {
      final words = <WordSchema>[
        // Spanish with punctuation & accent
        WordSchema()..wordId = 's1'..text = '¡Tenemos'..start = 1.0..end = 1.4,
        WordSchema()..wordId = 's2'..text = 'éxito!'..start = 1.4..end = 1.8, // Spanish: éxito (accented) -> Achievement
        // French
        WordSchema()..wordId = 'f1'..text = 'Notre'..start = 11.0..end = 11.3,
        WordSchema()..wordId = 'f2'..text = 'voyage'..start = 11.3..end = 11.8, // French: voyage -> Travel
        // German
        WordSchema()..wordId = 'g1'..text = 'Grosser'..start = 21.0..end = 21.4,
        WordSchema()..wordId = 'g2'..text = 'Geld'..start = 21.4..end = 21.8, // German: geld -> Finance
        // Portuguese
        WordSchema()..wordId = 'p1'..text = 'Mais'..start = 31.0..end = 31.3,
        WordSchema()..wordId = 'p2'..text = 'sucesso'..start = 31.3..end = 31.8, // Portuguese: sucesso -> Achievement
        // Italian
        WordSchema()..wordId = 'i1'..text = 'Buon'..start = 41.0..end = 41.3,
        WordSchema()..wordId = 'i2'..text = 'viaggio'..start = 41.3..end = 41.8, // Italian: viaggio -> Travel
        // Hindi
        WordSchema()..wordId = 'h1'..text = 'Bahut'..start = 51.0..end = 51.3,
        WordSchema()..wordId = 'h2'..text = 'paise'..start = 51.3..end = 51.8, // Hindi: paise -> Finance
      ];

      final cues = BRollSuggestionService.instance.suggestBRoll(words, minGapBetweenCues: 4.0);

      expect(cues.length, equals(6));

      // Spanish cue: éxito
      expect(cues[0].category, equals('Achievement'));
      expect(cues[0].searchTopic, contains('podium'));

      // French cue: voyage
      expect(cues[1].category, equals('Travel'));
      expect(cues[1].searchTopic, contains('airplane travel'));

      // German cue: geld
      expect(cues[2].category, equals('Finance'));
      expect(cues[2].searchTopic, contains('cash money'));

      // Portuguese cue: sucesso
      expect(cues[3].category, equals('Achievement'));

      // Italian cue: viaggio
      expect(cues[4].category, equals('Travel'));

      // Hindi cue: paise
      expect(cues[5].category, equals('Finance'));
    });

    test('chunkTranscriptScenes groups full sentences on terminators without splitting on commas', () {
      final demoWords = <WordSchema>[
        // Sentence 1 with comma
        WordSchema()..text = 'When'..start = 0.58..end = 0.66,
        WordSchema()..text = 'I'..start = 0.74..end = 0.77,
        WordSchema()..text = 'was'..start = 0.77..end = 0.88,
        WordSchema()..text = 'younger,'..start = 0.93..end = 1.35,
        WordSchema()..text = 'I'..start = 1.63..end = 1.69,
        WordSchema()..text = 'loved'..start = 1.87..end = 2.25,
        WordSchema()..text = 'solving'..start = 2.35..end = 2.75,
        WordSchema()..text = 'little'..start = 2.85..end = 3.04,
        WordSchema()..text = 'puzzles'..start = 3.08..end = 3.62,
        WordSchema()..text = 'and'..start = 3.97..end = 4.04,
        WordSchema()..text = 'building'..start = 4.20..end = 4.50,
        WordSchema()..text = 'things'..start = 4.62..end = 4.82,
        WordSchema()..text = 'from'..start = 4.86..end = 5.01,
        WordSchema()..text = 'scratch.'..start = 5.01..end = 5.58,

        // Sentence 2 with commas
        WordSchema()..text = 'Even'..start = 6.04..end = 6.16,
        WordSchema()..text = 'today,'..start = 6.21..end = 6.50,
        WordSchema()..text = 'I'..start = 6.92..end = 7.00,
        WordSchema()..text = 'enjoy'..start = 7.03..end = 7.37,
        WordSchema()..text = 'learning'..start = 7.42..end = 7.82,
        WordSchema()..text = 'new'..start = 7.85..end = 8.16,
        WordSchema()..text = 'ideas,'..start = 8.21..end = 8.85,
        WordSchema()..text = 'trying'..start = 9.20..end = 9.54,
        WordSchema()..text = 'different'..start = 9.57..end = 10.02,
        WordSchema()..text = 'approaches,'..start = 10.06..end = 10.94,
        WordSchema()..text = 'and'..start = 10.97..end = 11.02,
        WordSchema()..text = 'sharing'..start = 11.05..end = 11.50,
        WordSchema()..text = 'what'..start = 11.52..end = 11.68,
        WordSchema()..text = "I've"..start = 11.68..end = 11.82,
        WordSchema()..text = 'discovered'..start = 11.83..end = 12.46,
        WordSchema()..text = 'with'..start = 12.56..end = 12.72,
        WordSchema()..text = 'others.'..start = 12.72..end = 13.02,

        // Sentence 3
        WordSchema()..text = 'That'..start = 14.01..end = 14.25,
        WordSchema()..text = 'curiosity'..start = 14.25..end = 15.03,
        WordSchema()..text = 'eventually'..start = 15.28..end = 15.91,
        WordSchema()..text = 'turned'..start = 16.01..end = 16.39,
        WordSchema()..text = 'into'..start = 16.42..end = 16.71,
        WordSchema()..text = 'a'..start = 16.76..end = 16.82,
        WordSchema()..text = 'passion'..start = 16.82..end = 17.44,
        WordSchema()..text = 'for'..start = 17.53..end = 17.69,
        WordSchema()..text = 'creating.'..start = 17.70..end = 18.07,
      ];

      final scenes = BRollSuggestionService.instance.chunkTranscriptScenes(demoWords);

      expect(scenes.length, equals(3));
      expect(scenes[0].text, contains('younger, I loved solving little puzzles and building things from scratch.'));
      expect(scenes[1].text, contains('Even today, I enjoy learning new ideas, trying different approaches, and sharing what'));
      expect(scenes[2].text, contains('That curiosity eventually turned into a passion for creating.'));
    });

    test('autoGenerateMagicBRoll accurately pairs cues with curated stock media', () {
      final words = <WordSchema>[
        WordSchema()..text = 'Solving'..start = 1.0..end = 1.4,
        WordSchema()..text = 'puzzles'..start = 1.4..end = 1.8,
        WordSchema()..text = 'and'..start = 1.8..end = 2.0,
        WordSchema()..text = 'building.'..start = 2.0..end = 2.4,
        WordSchema()..text = 'New'..start = 10.0..end = 10.4,
        WordSchema()..text = 'ideas'..start = 10.4..end = 10.8,
        WordSchema()..text = 'matter.'..start = 10.8..end = 11.2,
      ];

      final clips = BRollSuggestionService.instance.autoGenerateMagicBRoll(
        words: words,
        projectDuration: 20.0,
        minSpacingSeconds: 4.0,
      );

      expect(clips.isNotEmpty, isTrue);
      expect(clips.first.mediaPath, isNotEmpty);
    });
  });
}
