import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/core/database/schemas/word.dart';
import 'package:capstudio/core/emoji/emoji_service.dart';
import 'package:capstudio/features/editor/domain/auto_enhancement_service.dart';

void main() {
  group('AutoEnhancementService Tests', () {
    late AutoEnhancementService service;

    setUp(() {
      service = AutoEnhancementService.instance;
      EmojiService.instance.setEmojisForTesting([
        const EmojiModel(
          unicode: '1f525',
          glyph: '🔥',
          name: 'fire',
          keywords: ['fire', 'flame', 'hot'],
          group: 'Travel & Places',
          styles: {},
          shortcodes: ['fire'],
        ),
        const EmojiModel(
          unicode: '1f4b0',
          glyph: '💰',
          name: 'money bag',
          keywords: ['money', 'bag', 'dollar', 'cash'],
          group: 'Objects',
          styles: {},
          shortcodes: ['moneybag'],
        ),
        const EmojiModel(
          unicode: '1f440',
          glyph: '👀',
          name: 'eyes',
          keywords: ['look', 'eyes', 'see'],
          group: 'People & Body',
          styles: {},
          shortcodes: ['eyes'],
        ),
        const EmojiModel(
          unicode: '1f3c6',
          glyph: '🏆',
          name: 'trophy',
          keywords: ['trophy', 'win', 'winner'],
          group: 'Activities',
          styles: {},
          shortcodes: ['trophy'],
        ),
      ]);
    });

    test('should auto-assign magic emojis to matching keywords with spacing', () {
      final words = [
        WordSchema()..text = 'This',
        WordSchema()..text = 'is',
        WordSchema()..text = 'fire', // should match 🔥
        WordSchema()..text = 'and',
        WordSchema()..text = 'hot',  // skipped due to spacing (within 4 words)
        WordSchema()..text = 'new',
        WordSchema()..text = 'money', // should match 💰
      ];

      final count = service.autoApplyEmojis(words, minWordSpacing: 3);

      expect(count, 2);
      expect(words[2].emoji, contains('🔥'));
      expect(words[6].emoji, contains('💰'));
    });

    test('should auto-assign magic SFX to matching keywords with time gap', () {
      final words = [
        WordSchema()..text = 'Look'..start = 1.0,  // should match pop
        WordSchema()..text = 'at'..start = 1.5,
        WordSchema()..text = 'this'..start = 2.0,
        WordSchema()..text = 'fast'..start = 2.5,  // skipped (gap < 3.0s)
        WordSchema()..text = 'dollar'..start = 5.0, // should match coin
      ];

      final count = service.autoApplySfx(words, minTimeGapSec: 3.0);

      expect(count, 2);
      expect(words[0].soundEffect, contains('pop'));
      expect(words[4].soundEffect, contains('coin'));
    });

    test('should detect and remove filler words', () {
      final words = [
        WordSchema()..text = 'Um'..hidden = false,
        WordSchema()..text = 'so'..hidden = false,
        WordSchema()..text = 'basically'..hidden = false,
        WordSchema()..text = 'we'..hidden = false,
        WordSchema()..text = 'did'..hidden = false,
        WordSchema()..text = 'it'..hidden = false,
      ];

      final detected = service.countFillerWords(words);
      expect(detected, 2);

      final removed = service.removeFillerWords(words);
      expect(removed, 2);
      expect(words[0].hidden, isTrue); // 'Um' hidden
      expect(words[1].hidden, isFalse);
      expect(words[2].hidden, isTrue); // 'basically' hidden
      expect(words[3].hidden, isFalse);
    });

    test('should never assign emojis to stop words like when, i, was and should prioritize punch words', () {
      EmojiService.instance.setEmojisForTesting([
        const EmojiModel(
          unicode: '1f9e9',
          glyph: '🧩',
          name: 'puzzle piece',
          keywords: ['puzzle', 'puzzles', 'piece', 'clue'],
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
      ]);

      final words = [
        WordSchema()..text = 'When',
        WordSchema()..text = 'I',
        WordSchema()..text = 'was',
        WordSchema()..text = 'younger,',
        WordSchema()..text = 'I',
        WordSchema()..text = 'loved',
        WordSchema()..text = 'solving',
        WordSchema()..text = 'little',
        WordSchema()..text = 'puzzles',
        WordSchema()..text = 'and',
        WordSchema()..text = 'building',
      ];

      final count = service.autoApplyEmojis(words, minWordSpacing: 2);

      // 'When', 'I', 'was' must NEVER receive emojis
      expect(words[0].emoji, isNull);
      expect(words[1].emoji, isNull);
      expect(words[2].emoji, isNull);

      // 'puzzles' and 'building' should be matched
      expect(words[8].emoji, contains('🧩'));
      expect(words[10].emoji, contains('🏗️'));
      expect(count, 2);
    });

    test('should never assign emojis to weak verbs or ui badges like turned and new', () {
      EmojiService.instance.setEmojisForTesting([
        const EmojiModel(
          unicode: '1f195',
          glyph: '🆕',
          name: 'new button',
          keywords: ['new', 'button'],
          group: 'Symbols',
          styles: {},
          shortcodes: ['new'],
        ),
        const EmojiModel(
          unicode: '1f6de',
          glyph: '🛞',
          name: 'wheel',
          keywords: ['wheel', 'turn', 'tire'],
          group: 'Travel & Places',
          styles: {},
          shortcodes: ['wheel'],
        ),
        const EmojiModel(
          unicode: '1f4a1',
          glyph: '💡',
          name: 'light bulb',
          keywords: ['idea', 'ideas', 'light', 'bulb'],
          group: 'Objects',
          styles: {},
          shortcodes: ['bulb'],
        ),
        const EmojiModel(
          unicode: '1f525',
          glyph: '🔥',
          name: 'fire',
          keywords: ['passion', 'fire', 'hot'],
          group: 'Travel & Places',
          styles: {},
          shortcodes: ['fire'],
        ),
      ]);

      final words = [
        WordSchema()..text = 'learning',
        WordSchema()..text = 'new',
        WordSchema()..text = 'ideas',
        WordSchema()..text = 'eventually',
        WordSchema()..text = 'turned',
        WordSchema()..text = 'into',
        WordSchema()..text = 'a',
        WordSchema()..text = 'passion',
      ];

      final count = service.autoApplyEmojis(words, minWordSpacing: 2);

      // 'new' and 'turned' must NEVER receive emojis (no 🆕 button, no 🛞 wheel)
      expect(words[1].emoji, isNull);
      expect(words[4].emoji, isNull);

      // 'ideas' and 'passion' should receive punch emojis (💡, 🔥)
      expect(words[2].emoji, contains('💡'));
      expect(words[7].emoji, contains('🔥'));
      expect(count, 2);
    });

    test('should clear all emojis and SFX cleanly', () {
      final words = [
        WordSchema()..text = 'Test'..emoji = 'notoColorEmoji:🔥'..soundEffect = 'coin:100',
        WordSchema()..text = 'Two'..emoji = 'notoColorEmoji:🚀'..soundEffect = 'pop:80',
      ];

      expect(service.clearAllEmojis(words), 2);
      expect(words[0].emoji, isNull);
      expect(words[1].emoji, isNull);

      expect(service.clearAllSfx(words), 2);
      expect(words[0].soundEffect, isNull);
      expect(words[1].soundEffect, isNull);
    });
  });
}
