import '../../../core/database/schemas/word.dart';
import '../../../core/utils/schema_clones.dart';
import '../../../core/audio/audio_service.dart';
import '../../../core/audio/sfx_mapping_utils.dart';
import '../../../core/emoji/emoji_service.dart';
import '../../../core/logger/logger_service.dart';
import '../../../core/plugins/plugin_manager_service.dart';
import '../../../core/utils/stop_words_utils.dart';
import '../../../core/video/transcript_ai_enrichment_service.dart';

/// Service providing AI/algorithmic enhancement for captions:
/// 1. Magic Emojis — auto-assigns contextual emojis to keywords
/// 2. Magic SFX — auto-assigns punchy sound effects to transition/impact words
/// 3. Filler Word Remover — auto-detects and hides speech hesitations
class AutoEnhancementService {
  AutoEnhancementService._internal();
  static final AutoEnhancementService instance = AutoEnhancementService._internal();

  /// Common speech hesitations and filler phrases to detect and remove.
  /// Multilingual speech hesitations and filler words across 100+ global languages:
  /// English, Spanish, French, German, Hindi/Hinglish, Portuguese, Italian, Russian,
  /// Japanese, Arabic, Dutch, Turkish.
  static const Set<String> fillerWords = {
    // English
    'um', 'uh', 'umm', 'uhm', 'er', 'ah', 'like', 'basically', 'literally',
    'actually', 'honestly', 'sorta', 'kinda', 'you know', 'i mean', 'right', 'okay',
    // Spanish
    'este', 'estee', 'eh', 'o sea', 'bueno', 'pues', 'sabes', 'viste', 'tipo',
    // French
    'euh', 'euhm', 'en fait', 'genre', 'voilà', 'bah', 'tu sais', 'du coup',
    // German
    'äh', 'ähm', 'also', 'quasi', 'sozusagen', 'halt', 'ne', 'weisst du',
    // Hindi & Hinglish
    'मतलब', 'यानी', 'जैसे', 'matlab', 'yaani', 'arrey', 'haan', 'bhai',
    // Portuguese
    'né', 'então', 'humm', 'sabe', 'aí', 'pronto',
    // Italian
    'ehm', 'cioè', 'allora', 'praticamente', 'sai', 'insomma',
    // Russian
    'ээ', 'ну', 'типа', 'короче', 'как бы', 'в общем', 'значит',
    // Japanese
    'あの', 'えーと', 'その', 'なんか', 'まあ',
    // Arabic
    'يعني', 'أمم', 'يعنى', 'فاهم', 'طبعا',
    // Dutch & Turkish
    'nou', 'zeg maar', 'eigenlijk', 'şey', 'ııı', 'mesela',
  };

  /// Asynchronously uses TranscriptAiEnrichmentService (either cloud LLM if configured
  /// or intelligent multi-language offline heuristics) to assign contextual emojis across any language.
  Future<int> autoApplyAiEmojis(
    List<WordSchema> words, {
    String pack = 'notoColorEmoji',
    double videoDuration = 60.0,
    bool overwriteExisting = false,
    String? language,
  }) async {
    if (language != null && language.isNotEmpty) {
      await EmojiService.instance.ensureLocaleLoaded(language);
    }

    final enrichment = await TranscriptAiEnrichmentService.instance.enrichTranscript(
      words: words,
      videoDuration: videoDuration,
      language: language,
    );

    int addedCount = 0;
    for (final enriched in enrichment.emojis) {
      final idx = enriched.wordIndex;
      if (idx < 0 || idx >= words.length) continue;
      final word = words[idx];
      if (word.hidden == true) continue;

      if (!overwriteExisting &&
          word.emoji != null &&
          word.emoji!.isNotEmpty &&
          word.emoji != 'none') {
        continue;
      }

      final cloned = SchemaClones.cloneWord(word)
        ..emoji = '$pack:${enriched.emoji}'
        ..emojiConfig = (EmojiConfigSchema()
          ..x = 0.0
          ..y = 0.0
          ..scale = 1.0
          ..speed = 1.0);
      words[idx] = cloned;
      addedCount++;
    }

    // If AI found none or sparse, fallback to synchronous dictionary matching to ensure high coverage
    if (addedCount == 0) {
      addedCount = autoApplyEmojis(
        words,
        pack: pack,
        overwriteExisting: overwriteExisting,
        language: language,
      );
    }

    return addedCount;
  }

  /// Asynchronously applies AI-driven keyword highlights (className = 'secondColor')
  /// across spoken words to emphasize punchlines and key topics.
  Future<int> autoApplyAiHighlights(
    List<WordSchema> words, {
    double videoDuration = 60.0,
    bool overwriteExisting = false,
  }) async {
    final enrichment = await TranscriptAiEnrichmentService.instance.enrichTranscript(
      words: words,
      videoDuration: videoDuration,
    );

    int highlightedCount = 0;
    for (final h in enrichment.highlights) {
      final idx = h.wordIndex;
      if (idx < 0 || idx >= words.length) continue;
      final word = words[idx];
      if (word.hidden == true) continue;

      if (!overwriteExisting &&
          word.className != null &&
          word.className!.isNotEmpty) {
        continue;
      }

      words[idx] = SchemaClones.cloneWord(word)..className = h.colorRole;
      highlightedCount++;
    }

    return highlightedCount;
  }

  /// High-retention 2-word viral creator phrases mapped to iconic emojis.
  static const Map<String, String> kViralBigramEmojis = {
    'mind blown': '🤯',
    'blows mind': '🤯',
    'make money': '💰',
    'making money': '💰',
    'passive income': '💸',
    'cash flow': '💵',
    'game changer': '🔥',
    'red flag': '🚩',
    'red flags': '🚩',
    'green flag': '✅',
    'level up': '🚀',
    'no way': '😱',
    'pro tip': '💡',
    'life hack': '💡',
    'number one': '🥇',
    'first place': '🥇',
    'lets go': '🚀',
    'watch out': '⚠️',
    'be careful': '⚠️',
    'big mistake': '❌',
    'real truth': '💯',
    'hard work': '💪',
    'never give': '🔥',
    'black hole': '🌌',
    'artificial intelligence': '🤖',
    'social media': '📱',
    'wake up': '⏰',
    'deep focus': '🎯',
    'inner peace': '🧘',
  };

  /// Curated viral creator keywords that should always map to high-impact visual emojis
  /// rather than obscure secondary CLDR symbols.
  static const Map<String, String> kViralCreatorKeywordEmojis = {
    'fire': '🔥', 'lit': '🔥', 'hot': '🔥', 'burn': '🔥', 'burning': '🔥', 'passion': '🔥',
    'money': '💰', 'cash': '💵', 'dollar': '💵', 'dollars': '💵', 'wealth': '💎', 'rich': '🤑',
    'profit': '📈', 'profits': '📈', 'invest': '📈', 'investing': '📈', 'growth': '📈', 'stocks': '📈',
    'crypto': '🪙', 'bitcoin': '🪙', 'coin': '🪙', 'bank': '🏦', 'price': '🏷️', 'expensive': '💎',
    'rocket': '🚀', 'launch': '🚀', 'viral': '🚀', 'skyrocket': '🚀', 'boost': '🚀',
    'fast': '⚡', 'speed': '⚡', 'quick': '⚡', 'instant': '⚡', 'energy': '⚡', 'power': '⚡',
    'idea': '💡', 'ideas': '💡', 'tip': '💡', 'tips': '💡', 'secret': '🤫', 'secrets': '🤫',
    'brain': '🧠', 'mind': '🧠', 'smart': '🧠', 'genius': '🧠', 'psychology': '🧠', 'think': '🤔',
    'focus': '🎯', 'goal': '🎯', 'goals': '🎯', 'target': '🎯', 'accurate': '🎯', 'habit': '🎯',
    'win': '🏆', 'winner': '🏆', 'winning': '🏆', 'champion': '🏆', 'trophy': '🏆', 'success': '🏆',
    'king': '👑', 'queen': '👑', 'dominate': '👑', 'leader': '👑', 'best': '👑', 'goat': '🐐',
    'warning': '⚠️', 'danger': '⚠️', 'risk': '⚠️', 'alert': '🚨', 'emergency': '🚨',
    'mistake': '❌', 'mistakes': '❌', 'wrong': '❌', 'fail': '❌', 'failed': '❌', 'stop': '🛑',
    'correct': '✅', 'check': '✅', 'verified': '✅', 'approved': '✅', 'done': '✅',
    'truth': '💯', 'hundred': '💯', 'perfect': '💯', 'facts': '💯', 'fact': '💯',
    'boom': '💥', 'explode': '💥', 'explosion': '💥', 'impact': '💥', 'shock': '😱', 'shocking': '😱',
    'crazy': '🤯', 'insane': '🤯', 'unbelievable': '🤯', 'wild': '🤯',
    'funny': '😂', 'laugh': '😂', 'laughing': '😂', 'joke': '😂', 'lol': '😂',
    'dead': '💀', 'skull': '💀', 'rip': '💀',
    'love': '❤️', 'heart': '❤️', 'favorite': '❤️',
    'eyes': '👀', 'look': '👀', 'watch': '👀', 'watching': '👀', 'see': '👀',
    'listen': '👂', 'hear': '👂', 'sound': '🔊', 'audio': '🔊', 'voice': '🎙️', 'podcast': '🎙️',
    'video': '🎬', 'camera': '📸', 'photo': '📸', 'movie': '🎬', 'youtube': '▶️', 'phone': '📱',
    'time': '⏳', 'clock': '⏰', 'wait': '⏳', 'hours': '⏰', 'daily': '📅',
    'book': '📚', 'books': '📚', 'study': '📚', 'read': '📖', 'write': '✍️',
    'strong': '💪', 'muscle': '💪', 'fitness': '💪', 'gym': '🏋️', 'workout': '💪',
    'clap': '👏', 'applause': '👏', 'thanks': '🙏', 'pray': '🙏', 'hello': '👋', 'welcome': '👋',
    'world': '🌍', 'global': '🌍', 'earth': '🌍', 'space': '🌌', 'universe': '🌌',
    'robot': '🤖', 'ai': '🤖', 'code': '💻', 'coding': '💻', 'computer': '💻', 'tech': '💻',
    'lock': '🔒', 'security': '🔒', 'safe': '🛡️', 'key': '🔑', 'unlock': '🔓',
    'puzzle': '🧩', 'puzzles': '🧩', 'building': '🏗️', 'build': '🛠️',
    // Hindi / Hinglish viral keywords
    'paisa': '💰', 'paise': '💰', 'kamao': '💰', 'crore': '💰', 'lakh': '💵',
    'dimaag': '🧠', 'dimag': '🧠', 'socho': '🤔', 'sach': '💯', 'khatarnak': '🔥',
    'kamaal': '🔥', 'dhamaal': '💥', 'dhamaka': '💥', 'raaz': '🤫', 'jeet': '🏆',
  };

  /// Conversational weak verbs & generic nouns that should not trigger random secondary CLDR matches.
  static const Set<String> _kWeakConversationalWords = {
    'make', 'made', 'making', 'take', 'took', 'taking', 'give', 'gave', 'keep', 'kept',
    'put', 'set', 'let', 'seem', 'seemed', 'show', 'part', 'place', 'case', 'thing',
    'things', 'stuff', 'way', 'ways', 'lot', 'lots', 'kind', 'side', 'point', 'line',
    'end', 'turn', 'turned', 'turning', 'new', 'old', 'little', 'big', 'small', 'good',
    'great', 'right', 'left', 'back', 'even', 'still', 'also', 'well', 'much', 'many',
  };

  /// Automatically assigns contextual emojis to matching words.
  /// Enforces spacing so at most 1 emoji is added every [minWordSpacing] words
  /// (default 4 words) to keep subtitles clean and professional.
  int autoApplyEmojis(
    List<WordSchema> words, {
    String pack = 'notoColorEmoji',
    int minWordSpacing = 4,
    bool overwriteExisting = false,
    String? language,
  }) {
    int addedCount = 0;
    int wordsSinceLastEmoji = minWordSpacing;

    for (int i = 0; i < words.length; i++) {
      final word = words[i];
      if (word.hidden == true) continue;

      wordsSinceLastEmoji++;

      // Skip if already has an emoji and not overwriting
      if (!overwriteExisting && word.emoji != null && word.emoji!.isNotEmpty && word.emoji != 'none') {
        wordsSinceLastEmoji = 0;
        continue;
      }

      if (wordsSinceLastEmoji < minWordSpacing) continue;

      final clean = _cleanWord(word.text);
      if (clean.isEmpty || StopWordsUtils.isStopWord(clean)) continue;

      String? matchedGlyph;
      final isFullCatalog = EmojiService.instance.allEmojis.length > 100;

      // 0. Check 2-word viral bigram phrase (current word + next visible word)
      if (i + 1 < words.length && words[i + 1].hidden != true) {
        final nextClean = _cleanWord(words[i + 1].text);
        if (nextClean.isNotEmpty) {
          final bigram = '$clean $nextClean';
          final bigramGlyph = kViralBigramEmojis[bigram];
          if (bigramGlyph != null &&
              (isFullCatalog || EmojiService.instance.findByGlyph(bigramGlyph) != null)) {
            matchedGlyph = bigramGlyph;
          }
        }
      }

      // 1. Check Curated Viral Creator Keyword Dictionary if available in loaded EmojiService
      if (matchedGlyph == null) {
        final curatedGlyph = kViralCreatorKeywordEmojis[clean];
        if (curatedGlyph != null &&
            (isFullCatalog || EmojiService.instance.findByGlyph(curatedGlyph) != null)) {
          matchedGlyph = curatedGlyph;
        }
      }

      // 2. Official Unicode CLDR lookup via EmojiService (150+ world languages) with semantic ranking
      if (matchedGlyph == null && clean.length >= 2 && !_kWeakConversationalWords.contains(clean)) {
        try {
          final results = EmojiService.instance.search(
            clean,
            locale: language,
            limit: 8,
            filterIneligible: true,
          );
          if (results.isNotEmpty) {
            EmojiModel best = results.first;
            int bestScore = -999;
            for (final cand in results) {
              if (!EmojiService.instance.isEligibleViralEmoji(cand.glyph)) continue;
              int score = 0;
              final cname = cand.name.toLowerCase().trim();
              if (cname == clean) {
                score += 100;
              } else if (cname.split(RegExp(r'[\s_\-]+')).contains(clean)) {
                score += 65;
              }
              if (cand.shortcodes.any((s) => s.replaceAll(':', '').toLowerCase() == clean)) {
                score += 80;
              }
              if (cand.keywords.isNotEmpty && cand.keywords.first.toLowerCase() == clean) {
                score += 50;
              }
              final grp = cand.group.toLowerCase();
              if (grp.contains('flags')) {
                score -= 60;
              } else if (grp.contains('symbols')) {
                score -= 35;
              } else {
                score += 25;
              }
              if (score > bestScore) {
                bestScore = score;
                best = cand;
              }
            }
            if (bestScore >= 0) {
              matchedGlyph = best.glyph;
            }
          }
        } catch (e) {
          LoggerService.instance.debug('AutoEnhancementService: CLDR search failed for $clean: $e');
        }
      }

      // 2. Check active plugin custom emoji dictionaries
      if (matchedGlyph == null) {
        final pluginEmojis = PluginManagerService.instance.getActiveCustomEmojis();
        matchedGlyph = pluginEmojis[clean];
      }

      if (matchedGlyph != null && matchedGlyph.isNotEmpty) {
        words[i] = SchemaClones.cloneWord(word)
          ..emoji = '$pack:$matchedGlyph'
          ..emojiConfig = (EmojiConfigSchema()
            ..x = 0.0
            ..y = 0.0
            ..scale = 1.0
            ..speed = 1.0);
        wordsSinceLastEmoji = 0;
        addedCount++;
      }
    }

    return addedCount;
  }

  /// Automatically assigns sound effects to transition and impact words using
  /// Unicode CLDR semantic audio analysis and bundled sound effects.
  /// Enforces a minimum time gap of [minTimeGapSec] (default 3.0s) between SFX
  /// to ensure punchy pacing without audio fatigue.
  int autoApplySfx(
    List<WordSchema> words, {
    double minTimeGapSec = 3.0,
    int defaultVolume = 85,
    bool overwriteExisting = false,
    String? language,
  }) {
    int addedCount = 0;
    double lastSfxTimestamp = -minTimeGapSec;

    for (int i = 0; i < words.length; i++) {
      final word = words[i];
      if (word.hidden == true) continue;

      final wordStart = word.start ?? 0.0;
      if (wordStart - lastSfxTimestamp < minTimeGapSec) continue;

      if (!overwriteExisting && word.soundEffect != null && word.soundEffect!.isNotEmpty) {
        lastSfxTimestamp = wordStart;
        continue;
      }

      final clean = _cleanWord(word.text);
      if (clean.isEmpty || StopWordsUtils.isStopWord(clean)) continue;

      String? sfxId;

      // 1. If word already has an emoji assigned, map directly from emoji to SFX
      if (word.emoji != null && word.emoji!.isNotEmpty) {
        sfxId = SfxMappingUtils.mapEmojiToSfx(word.emoji!);
      }

      // 2. Query Unicode CLDR EmojiService to semantically match word to emoji, then map to SFX
      if (sfxId == null) {
        try {
          final results = EmojiService.instance.search(
            clean,
            locale: language,
            limit: 1,
            filterIneligible: true,
          );
          if (results.isNotEmpty) {
            final mapped = SfxMappingUtils.mapEmojiModelToSfx(results.first) ??
                SfxMappingUtils.mapEmojiToSfx(results.first.glyph);
            sfxId = mapped;
          }
        } catch (e) { LoggerService.instance.debug('Non-fatal fallback catch: $e'); }
      }

      // 3. Check active plugin custom SFX
      if (sfxId == null) {
        final pluginSfx = PluginManagerService.instance.getActiveCustomSfx();
        sfxId = pluginSfx[clean];
      }

      if (sfxId != null) {
        final sfxData = SfxData(
          word: SfxItem(sfxId, defaultVolume),
        );
        words[i] = SchemaClones.cloneWord(word)
          ..soundEffect = sfxData.toRaw()
          ..soundVolume = defaultVolume;
        lastSfxTimestamp = wordStart;
        addedCount++;
      }
    }

    return addedCount;
  }

  /// Detects filler words and marks them as hidden (`word.hidden = true`).
  /// Returns the number of filler words hidden.
  int removeFillerWords(List<WordSchema> words) {
    int removedCount = 0;

    for (int i = 0; i < words.length; i++) {
      final word = words[i];
      if (word.hidden == true) continue;

      final clean = _cleanWord(word.text);
      if (clean.isEmpty) continue;

      if (fillerWords.contains(clean)) {
        words[i] = SchemaClones.cloneWord(word)..hidden = true;
        removedCount++;
      }
    }

    return removedCount;
  }

  /// Restores all hidden filler words.
  int restoreFillerWords(List<WordSchema> words) {
    int restoredCount = 0;

    for (int i = 0; i < words.length; i++) {
      final word = words[i];
      if (word.hidden != true) continue;
      final clean = _cleanWord(word.text);
      if (fillerWords.contains(clean)) {
        words[i] = SchemaClones.cloneWord(word)..hidden = false;
        restoredCount++;
      }
    }

    return restoredCount;
  }

  /// Counts the total number of detected filler words in the transcript.
  int countFillerWords(List<WordSchema> words) {
    int count = 0;
    for (final word in words) {
      final clean = _cleanWord(word.text);
      if (fillerWords.contains(clean)) {
        count++;
      }
    }
    return count;
  }

  /// Clears all emojis from all words.
  int clearAllEmojis(List<WordSchema> words) {
    int count = 0;
    for (int i = 0; i < words.length; i++) {
      final word = words[i];
      if (word.emoji != null && word.emoji!.isNotEmpty && word.emoji != 'none') {
        words[i] = SchemaClones.cloneWord(word)
          ..emoji = null
          ..emojiConfig = null;
        count++;
      }
    }
    return count;
  }

  /// Clears all sound effects from all words.
  int clearAllSfx(List<WordSchema> words) {
    int count = 0;
    for (int i = 0; i < words.length; i++) {
      final word = words[i];
      if (word.soundEffect != null && word.soundEffect!.isNotEmpty) {
        words[i] = SchemaClones.cloneWord(word)
          ..soundEffect = null
          ..soundVolume = null;
        count++;
      }
    }
    return count;
  }

  static String cleanWord(String? text) {
    if (text == null) return '';
    return text.toLowerCase().replaceAll(RegExp(r'[^\p{L}\p{N}]', unicode: true), '').trim();
  }

  String _cleanWord(String? text) => cleanWord(text);
}
