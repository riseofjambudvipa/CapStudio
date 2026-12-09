// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter_test/flutter_test.dart';
import 'package:capstudio/core/audio/sfx_mapping_utils.dart';

void main() {
  group('SfxMappingUtils', () {
    test('maps money emojis and keywords to coin', () {
      expect(SfxMappingUtils.mapEmojiToSfx('💰'), 'coin');
      expect(SfxMappingUtils.mapEmojiToSfx('💵'), 'coin');
      expect(SfxMappingUtils.mapEmojiToSfx('💸'), 'coin');
      expect(SfxMappingUtils.mapEmojiToSfx('🪙'), 'coin');
      expect(SfxMappingUtils.mapEmojiToSfx(':money_bag:'), 'coin');
      expect(SfxMappingUtils.mapEmojiToSfx('cash_flow'), 'coin');
    });

    test('maps alert and bell emojis to bell', () {
      expect(SfxMappingUtils.mapEmojiToSfx('🔔'), 'bell');
      expect(SfxMappingUtils.mapEmojiToSfx('🛎️'), 'bell');
      expect(SfxMappingUtils.mapEmojiToSfx(':bell:'), 'bell');
    });

    test('maps fire and explosion emojis to boom', () {
      expect(SfxMappingUtils.mapEmojiToSfx('🔥'), 'boom');
      expect(SfxMappingUtils.mapEmojiToSfx('💥'), 'boom');
      expect(SfxMappingUtils.mapEmojiToSfx('💣'), 'boom');
      expect(SfxMappingUtils.mapEmojiToSfx(':fire:'), 'boom');
    });

    test('maps speed, rocket, and flash emojis to whoosh_fast', () {
      expect(SfxMappingUtils.mapEmojiToSfx('🚀'), 'whoosh_fast');
      expect(SfxMappingUtils.mapEmojiToSfx('⚡'), 'whoosh_fast');
      expect(SfxMappingUtils.mapEmojiToSfx(':rocket:'), 'whoosh_fast');
    });

    test('maps star and sparkle emojis to sparkle', () {
      expect(SfxMappingUtils.mapEmojiToSfx('✨'), 'sparkle');
      expect(SfxMappingUtils.mapEmojiToSfx('⭐'), 'sparkle');
      expect(SfxMappingUtils.mapEmojiToSfx(':sparkles:'), 'sparkle');
    });

    test('maps idea, bulb, puzzle, and target to ding', () {
      expect(SfxMappingUtils.mapEmojiToSfx('💡'), 'ding');
      expect(SfxMappingUtils.mapEmojiToSfx('🧩'), 'ding');
      expect(SfxMappingUtils.mapEmojiToSfx('🎯'), 'ding');
      expect(SfxMappingUtils.mapEmojiToSfx('brain_idea'), 'ding');
    });

    test('maps boxing and punch emojis to punch', () {
      expect(SfxMappingUtils.mapEmojiToSfx('🥊'), 'punch');
      expect(SfxMappingUtils.mapEmojiToSfx('👊'), 'punch');
    });

    test('maps trophies and success to level_up', () {
      expect(SfxMappingUtils.mapEmojiToSfx('🏆'), 'level_up');
      expect(SfxMappingUtils.mapEmojiToSfx('🎉'), 'level_up');
      expect(SfxMappingUtils.mapEmojiToSfx('✅'), 'level_up');
    });

    test('fallback returns pop for generic emojis', () {
      expect(SfxMappingUtils.mapEmojiToSfx('❤️'), 'pop');
      expect(SfxMappingUtils.mapEmojiToSfx('🐱'), 'pop');
      expect(SfxMappingUtils.mapEmojiToSfx('random_custom_sticker'), 'pop');
    });
  });
}
