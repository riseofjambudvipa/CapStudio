// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:capstudio/core/database/schemas/word.dart';
import 'package:capstudio/core/emoji/emoji_service.dart';
import 'package:capstudio/core/video/transcript_ai_enrichment_service.dart';
import 'package:capstudio/core/settings/settings_service.dart';
import 'package:capstudio/features/editor/domain/auto_enhancement_service.dart';
import 'package:capstudio/features/editor/domain/b_roll_service.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  List<WordSchema> buildSampleTranscript() {
    return [
      WordSchema()
        ..wordId = 'w0'
        ..text = 'When'
        ..start = 0.58
        ..end = 0.66,
      WordSchema()
        ..wordId = 'w1'
        ..text = 'I'
        ..start = 0.74
        ..end = 0.77,
      WordSchema()
        ..wordId = 'w2'
        ..text = 'was'
        ..start = 0.77
        ..end = 0.88,
      WordSchema()
        ..wordId = 'w3'
        ..text = 'younger,'
        ..start = 0.93
        ..end = 1.35,
      WordSchema()
        ..wordId = 'w4'
        ..text = 'I'
        ..start = 1.64
        ..end = 1.69,
      WordSchema()
        ..wordId = 'w5'
        ..text = 'loved'
        ..start = 1.88
        ..end = 2.25,
      WordSchema()
        ..wordId = 'w6'
        ..text = 'solving'
        ..start = 2.35
        ..end = 2.75,
      WordSchema()
        ..wordId = 'w7'
        ..text = 'little'
        ..start = 2.85
        ..end = 3.04,
      WordSchema()
        ..wordId = 'w8'
        ..text = 'puzzles'
        ..start = 3.09
        ..end = 3.62,
      WordSchema()
        ..wordId = 'w9'
        ..text = 'and'
        ..start = 3.97
        ..end = 4.04,
      WordSchema()
        ..wordId = 'w10'
        ..text = 'building'
        ..start = 4.21
        ..end = 4.50,
      WordSchema()
        ..wordId = 'w11'
        ..text = 'things'
        ..start = 4.62
        ..end = 4.82,
      WordSchema()
        ..wordId = 'w12'
        ..text = 'from'
        ..start = 4.86
        ..end = 5.02,
      WordSchema()
        ..wordId = 'w13'
        ..text = 'scratch.'
        ..start = 5.02
        ..end = 5.58,
      WordSchema()
        ..wordId = 'w14'
        ..text = 'That'
        ..start = 14.02
        ..end = 14.26,
      WordSchema()
        ..wordId = 'w15'
        ..text = 'curiosity'
        ..start = 14.26
        ..end = 15.04,
      WordSchema()
        ..wordId = 'w16'
        ..text = 'turned'
        ..start = 16.02
        ..end = 16.40,
      WordSchema()
        ..wordId = 'w17'
        ..text = 'into'
        ..start = 16.43
        ..end = 16.71,
      WordSchema()
        ..wordId = 'w18'
        ..text = 'a'
        ..start = 16.76
        ..end = 16.82,
      WordSchema()
        ..wordId = 'w19'
        ..text = 'passion'
        ..start = 16.82
        ..end = 17.45,
      WordSchema()
        ..wordId = 'w20'
        ..text = 'for'
        ..start = 17.54
        ..end = 17.70,
      WordSchema()
        ..wordId = 'w21'
        ..text = 'creating.'
        ..start = 17.70
        ..end = 18.08,
    ];
  }

  setUp(() async {
    SharedPreferences.setMockInitialValues({});
    await SettingsService.instance.init();
    await SettingsService.instance.clearAllApiKeys();
    TranscriptAiEnrichmentService.instance.customHttpClient = null;
    EmojiService.instance.setEmojisForTesting([
      const EmojiModel(
        unicode: '1f9e9',
        glyph: '🧩',
        name: 'puzzle piece',
        keywords: ['puzzle', 'puzzles', 'piece', 'clue', 'game', 'solving'],
        group: 'Activities',
        styles: {},
        shortcodes: ['puzzle'],
      ),
      const EmojiModel(
        unicode: '1f3d7',
        glyph: '🏗️',
        name: 'building construction',
        keywords: ['building', 'construction', 'crane'],
        group: 'Travel & Places',
        styles: {},
        shortcodes: ['building_construction'],
      ),
      const EmojiModel(
        unicode: '1f525',
        glyph: '🔥',
        name: 'fire',
        keywords: ['fire', 'flame', 'hot'],
        group: 'Travel & Places',
        styles: {},
        shortcodes: ['fire'],
      ),
    ]);
  });

  group('TranscriptAiEnrichmentService Offline Semantic Tests', () {
    test('enrichTranscript handles empty words gracefully', () async {
      final result = await TranscriptAiEnrichmentService.instance.enrichTranscript(
        words: [],
        videoDuration: 0.0,
      );

      expect(result.scenes, isEmpty);
      expect(result.emojis, isEmpty);
      expect(result.highlights, isEmpty);
      expect(result.isAiGenerated, isFalse);
    });

    test('offline heuristic produces structured scenes, stock queries, emojis, and highlights', () async {
      final words = buildSampleTranscript();
      final result = await TranscriptAiEnrichmentService.instance.enrichTranscript(
        words: words,
        videoDuration: 18.08,
      );

      expect(result.scenes.isNotEmpty, isTrue);
      expect(result.hookTitle, equals('WHEN I WAS YOUNGER'));
      expect(result.providerUsed, 'offline_heuristic');

      // Check scene content queries
      final firstScene = result.scenes.first;
      expect(firstScene.liveContentQuery, isNotEmpty);
      expect(firstScene.suggestedZoomType, anyOf('Smooth Hold', 'Steady In', 'Fast Hold'));

      // Check emojis contain expected universal glyphs
      final emojiGlyphs = result.emojis.map((e) => e.emoji).toList();
      expect(emojiGlyphs, contains('🧩')); // for puzzle

      // Check highlights contain key concept words
      final highlightIndices = result.highlightIndices;
      expect(highlightIndices.isNotEmpty, isTrue);
    });
  });

  group('TranscriptAiEnrichmentService Mock LLM API Tests', () {
    test('successfully parses JSON response from OpenAI/Groq compatible endpoint', () async {
      await SettingsService.instance.setGroqApiKey('gsk_mock_valid_key');

      final mockResponse = jsonEncode({
        'choices': [
          {
            'message': {
              'content': jsonEncode({
                'hookTitle': 'WHY I BUILD FROM SCRATCH',
                'scenes': [
                  {
                    'startTime': 0.0,
                    'endTime': 5.58,
                    'mainKeyword': 'child hands solving wooden puzzle',
                    'liveContentQuery': 'kid building blocks floor',
                    'liveContentQueryAlt': 'child assembling puzzle pieces',
                    'brollDescription': 'Close-up of young hands assembling wooden blocks',
                    'suggestedZoomType': 'Smooth Hold',
                    'aiImageDescription': 'Wooden puzzle on a table',
                  },
                  {
                    'startTime': 14.02,
                    'endTime': 18.08,
                    'mainKeyword': 'hands building creative model',
                    'liveContentQuery': 'DIY project workbench',
                    'liveContentQueryAlt': 'hands building wooden craft',
                    'brollDescription': 'Crafting a model from scratch',
                    'suggestedZoomType': 'Fast Hold',
                    'aiImageDescription': 'Model craft table',
                  }
                ],
                'emojis': [
                  {'wordIndex': 8, 'emoji': '🧩', 'reason': 'puzzle'},
                  {'wordIndex': 10, 'emoji': '🏗️', 'reason': 'building'},
                  {'wordIndex': 19, 'emoji': '❤️', 'reason': 'passion'}
                ],
                'highlights': [
                  {'wordIndex': 8, 'colorRole': 'secondColor'},
                  {'wordIndex': 10, 'colorRole': 'secondColor'},
                  {'wordIndex': 19, 'colorRole': 'secondColor'}
                ]
              })
            }
          }
        ]
      });

      TranscriptAiEnrichmentService.instance.customHttpClient = MockClient((request) async {
        expect(request.headers['Authorization'], 'Bearer gsk_mock_valid_key');
        return http.Response(mockResponse, 200, headers: {'content-type': 'application/json'});
      });

      final words = buildSampleTranscript();
      final result = await TranscriptAiEnrichmentService.instance.enrichTranscript(
        words: words,
        videoDuration: 18.08,
      );

      expect(result.isAiGenerated, isTrue);
      expect(result.providerUsed, 'groq');
      expect(result.hookTitle, 'WHY I BUILD FROM SCRATCH');
      expect(result.scenes.length, 2);
      expect(result.scenes[0].liveContentQuery, 'kid building blocks floor');
      expect(result.emojis.length, 3);
      expect(result.emojis[0].emoji, '🧩');
      expect(result.emojis[1].emoji, '🏗️');
      expect(result.highlights.length, 3);
    });

    test('gracefully falls back to offline heuristics when API returns 500', () async {
      await SettingsService.instance.setGroqApiKey('gsk_mock_failing_key');

      TranscriptAiEnrichmentService.instance.customHttpClient = MockClient((request) async {
        return http.Response('Internal Server Error', 500);
      });

      final words = buildSampleTranscript();
      final result = await TranscriptAiEnrichmentService.instance.enrichTranscript(
        words: words,
        videoDuration: 18.08,
      );

      expect(result.isAiGenerated, isFalse);
      expect(result.providerUsed, 'offline_heuristic');
      expect(result.scenes.isNotEmpty, isTrue);
    });
  });

  group('AutoEnhancementService and BRollService AI Integration', () {
    test('autoApplyAiEmojis assigns emojis using enrichment service', () async {
      final words = buildSampleTranscript();
      final count = await AutoEnhancementService.instance.autoApplyAiEmojis(
        words,
        pack: 'notoColorEmoji',
        videoDuration: 18.08,
      );

      expect(count, greaterThan(0));
      final wordsWithEmoji = words.where((w) => w.emoji != null && w.emoji!.isNotEmpty).toList();
      expect(wordsWithEmoji.isNotEmpty, isTrue);
      expect(wordsWithEmoji.any((w) => w.emoji!.contains('🧩')), isTrue);
    });

    test('autoApplyAiHighlights sets secondColor on key words', () async {
      final words = buildSampleTranscript();
      final count = await AutoEnhancementService.instance.autoApplyAiHighlights(
        words,
        videoDuration: 18.08,
      );

      expect(count, greaterThan(0));
      final highlighted = words.where((w) => w.className == 'secondColor').toList();
      expect(highlighted.isNotEmpty, isTrue);
      expect(highlighted.any((w) => (w.text ?? '').contains('puzzle')), isTrue);
    });

    test('autoGenerateAiMagicBRoll creates clips with stock media matches', () async {
      final words = buildSampleTranscript();
      final clips = await BRollSuggestionService.instance.autoGenerateAiMagicBRoll(
        words: words,
        projectDuration: 18.08,
      );

      expect(clips.isNotEmpty, isTrue);
      for (final clip in clips) {
        expect(clip.mediaPath, isNotEmpty);
        expect(clip.startTime, greaterThanOrEqualTo(0.0));
        expect(clip.endTime, greaterThan(clip.startTime));
      }
    });
  });
}
