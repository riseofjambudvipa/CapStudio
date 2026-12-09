import '../logger/logger_service.dart';
// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import '../emoji/emoji_service.dart';

/// Semantic audio mapping utilities for matching caption emojis and stickers to bundled SFX.
class SfxMappingUtils {
  // === Categorized Unicode Emoji Sets for Direct SFX Resolution ===

  /// Money, cash, coins, wealth, banking, finance, gold -> 'coin'
  static const Set<String> kCoinEmojis = {
    '💰', '💵', '💸', '🪙', '🤑', '💳', '🏦', '💎', '💹', '🏧',
    '🏷️', '💶', '💷', '💴', '🧾', '💍', '💼', '📈', '👛', '👝',
  };

  /// Fire, explosion, bombs, blasts, volcanos, fireworks -> 'boom'
  static const Set<String> kBoomEmojis = {
    '🔥', '💥', '💣', '🧨', '🌋', '☄️', '🌩️', '🎆', '🎇',
  };

  /// Rockets, speed, fast vehicles, running, airflow, racing -> 'whoosh_fast'
  static const Set<String> kWhooshEmojis = {
    '🚀', '🏎️', '🏎', '✈️', '💨', '🛸', '🏃', '🏃‍♂️', '🏃‍♀️', '🚄',
    '🚅', '🏍️', '🚴', '🚴‍♂️', '🚴‍♀️', '🛹', '🛼', '🏂', '🌪️', '🌀',
    '⚡', '🏹', '🎿',
  };

  /// Bells, chimes, alarms, timers, rings, alerts, horns, sirens -> 'bell'
  static const Set<String> kBellEmojis = {
    '🔔', '🛎️', '⏰', '⏱️', '⏳', '⌛', '📢', '🚨', '🔊', '📣',
    '📻', '🎙️', '🎺', '🥁', '📯', '⏲️',
  };

  /// Ideas, puzzles, brains, targets, keys, discoveries, notes -> 'ding'
  static const Set<String> kDingEmojis = {
    '💡', '🧩', '🎯', '🧠', '🧐', '🔍', '🔎', '🔑', '🗝️', '📝',
    '✏️', '🧪', '🔬', '🔭', '📡', '📍', '📌', '🔮', '📖', '📚',
  };

  /// Combat, fists, boxing, swords, strikes, hammers -> 'punch'
  static const Set<String> kPunchEmojis = {
    '🥊', '👊', '🤜', '🤛', '⚔️', '🗡️', '🤺', '🛡️', '🥋', '🤼',
    '🔨', '⛏️', '🪓', '🪚',
  };

  /// Trophies, medals, awards, celebrations, parties, crowns, level up -> 'level_up'
  static const Set<String> kLevelUpEmojis = {
    '🏆', '🥇', '🥈', '🥉', '👑', '🎖️', '🏅', '🎉', '🥳', '🎊',
    '✅', '🎈', '🍾', '🥂', '🍻', '🎗️', '🙌', '👏',
    '🎁', '🎓',
  };

  /// Glitches, robots, bugs, errors, warnings, skulls, danger -> 'glitch'
  static const Set<String> kGlitchEmojis = {
    '🤖', '👾', '⚠️', '❌', '🚫', '💀', '☠️', '🛑', '⛔', '☣️',
    '☢️', '🚷', '🚯', '🪲', '🕷️', '🧟', '🧛', '👻', '🛸',
  };

  /// Cameras, photography, film, cinema, snapshots -> 'camera_click'
  static const Set<String> kCameraEmojis = {
    '📸', '📷', '📹', '🎥', '🎬', '📽️', '🎞️', '🖼️', '📱',
  };

  /// Sparkles, magic, wands, cosmic shines, wonder -> 'sparkle'
  static const Set<String> kSparkleEmojis = {
    '✨', '⭐', '🪄', '💫', '🔮', '🌠', '🎇', '🌟', '💎', '🌈', '🦄',
  };

  /// Cute, hearts, balloons, bubbles, pets, smileys -> 'pop'
  static const Set<String> kPopEmojis = {
    '❤️', '💖', '💕', '💗', '💓', '💞', '💘', '🎈', '🍭', '🐱',
    '🐶', '👶', '🫧', '🍿', '😍', '🥰', '😊', '😋', '🤩',
  };

  /// Maps an EmojiModel directly using its Unicode glyph, keywords, or group.
  static String? mapEmojiModelToSfx(EmojiModel model) {
    // 1. Direct Glyph Set Resolution
    final sfxByGlyph = _matchGlyphSet(model.glyph);
    if (sfxByGlyph != null) return sfxByGlyph;

    // 2. Keyword matching fallback for sticker or multi-locale models
    for (final kw in model.keywords) {
      final k = kw.toLowerCase();
      if (k.contains('money') || k.contains('cash') || k.contains('coin') ||
          k.contains('dollar') || k.contains('wealth') || k.contains('bank')) {
        return 'coin';
      }
      if (k.contains('fire') || k.contains('flame') || k.contains('boom') ||
          k.contains('explosion') || k.contains('bomb')) {
        return 'boom';
      }
      if (k.contains('rocket') || k.contains('speed') || k.contains('fast') ||
          k.contains('quick') || k.contains('plane')) {
        return 'whoosh_fast';
      }
      if (k.contains('bell') || k.contains('alarm') || k.contains('ring') ||
          k.contains('alert') || k.contains('timer')) {
        return 'bell';
      }
      if (k.contains('idea') || k.contains('puzzle') || k.contains('bulb') ||
          k.contains('brain') || k.contains('target')) {
        return 'ding';
      }
      if (k.contains('punch') || k.contains('boxing') || k.contains('fight') ||
          k.contains('hit')) {
        return 'punch';
      }
      if (k.contains('trophy') || k.contains('medal') || k.contains('award') ||
          k.contains('celebrat') || k.contains('win') || k.contains('winner')) {
        return 'level_up';
      }
      if (k.contains('sparkle') || k.contains('star') || k.contains('magic') ||
          k.contains('shine')) {
        return 'sparkle';
      }
      if (k.contains('camera') || k.contains('photo') || k.contains('film')) {
        return 'camera_click';
      }
      if (k.contains('warning') || k.contains('error') || k.contains('bug') ||
          k.contains('glitch') || k.contains('robot')) {
        return 'glitch';
      }
    }

    // 3. High-level Emoji Group / Category Fallback
    final cat = model.group.toLowerCase();
    if (cat.contains('activities')) return 'level_up';
    if (cat.contains('travel')) return 'whoosh_fast';

    return null;
  }

  /// Maps an emoji glyph, shortcode, or custom sticker identifier to the best-matching sound effect.
  static String mapEmojiToSfx(String emoji) {
    final parsed = EmojiPackParser.parse(emoji, '');
    final cleanGlyph = parsed.glyph.trim();

    // 1. Direct Glyph Set Resolution
    final direct = _matchGlyphSet(cleanGlyph);
    if (direct != null) return direct;

    // 2. Multi-character sub-glyph scan (handles compound emojis / skin tones)
    for (final char in cleanGlyph.runes) {
      final single = String.fromCharCode(char);
      final singleMatch = _matchGlyphSet(single);
      if (singleMatch != null) return singleMatch;
    }

    // 3. Shortcode / identifier text matching (e.g. :money_bag:, cash_flow, :fire:)
    final clean = emoji.toLowerCase().replaceAll(':', '').replaceAll('_', ' ').trim();
    if (clean.contains('money') || clean.contains('cash') || clean.contains('coin') ||
        clean.contains('dollar') || clean.contains('wealth') || clean.contains('bank')) {
      return 'coin';
    }
    if (clean.contains('bell') || clean.contains('alarm') || clean.contains('ring') ||
        clean.contains('alert')) {
      return 'bell';
    }
    if (clean.contains('fire') || clean.contains('flame') || clean.contains('boom') ||
        clean.contains('explosion') || clean.contains('bomb')) {
      return 'boom';
    }
    if (clean.contains('rocket') || clean.contains('speed') || clean.contains('fast') ||
        clean.contains('quick') || clean.contains('flash')) {
      return 'whoosh_fast';
    }
    if (clean.contains('sparkle') || clean.contains('star') || clean.contains('magic') ||
        clean.contains('shine')) {
      return 'sparkle';
    }
    if (clean.contains('idea') || clean.contains('puzzle') || clean.contains('brain') ||
        clean.contains('bulb') || clean.contains('target')) {
      return 'ding';
    }
    if (clean.contains('punch') || clean.contains('boxing') || clean.contains('fight') ||
        clean.contains('hit')) {
      return 'punch';
    }
    if (clean.contains('trophy') || clean.contains('win') || clean.contains('winner') ||
        clean.contains('celebrat')) {
      return 'level_up';
    }
    if (clean.contains('warning') || clean.contains('error') || clean.contains('bug') ||
        clean.contains('glitch') || clean.contains('robot')) {
      return 'glitch';
    }
    if (clean.contains('camera') || clean.contains('photo') || clean.contains('film')) {
      return 'camera_click';
    }

    // 4. Fallback to loaded EmojiService model lookup
    try {
      final model = EmojiService.instance.findByGlyph(cleanGlyph);
      if (model != null) {
        final modelSfx = mapEmojiModelToSfx(model);
        if (modelSfx != null) return modelSfx;
      }
    } catch (e) { LoggerService.instance.debug('Non-fatal fallback catch: $e'); }

    // Universal default for caption emojis
    return 'pop';
  }

  static String? _matchGlyphSet(String glyph) {
    if (glyph.isEmpty) return null;
    if (kCoinEmojis.contains(glyph)) return 'coin';
    if (kBoomEmojis.contains(glyph)) return 'boom';
    if (kWhooshEmojis.contains(glyph)) return 'whoosh_fast';
    if (kBellEmojis.contains(glyph)) return 'bell';
    if (kDingEmojis.contains(glyph)) return 'ding';
    if (kPunchEmojis.contains(glyph)) return 'punch';
    if (kSparkleEmojis.contains(glyph)) return 'sparkle';
    if (kLevelUpEmojis.contains(glyph)) return 'level_up';
    if (kGlitchEmojis.contains(glyph)) return 'glitch';
    if (kCameraEmojis.contains(glyph)) return 'camera_click';
    if (kSparkleEmojis.contains(glyph)) return 'sparkle';
    if (kPopEmojis.contains(glyph)) return 'pop';
    return null;
  }
}
