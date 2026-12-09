import 'dart:math' as math;
import '../../../core/database/schemas/word.dart';
import '../../../core/video/b_roll_models.dart';
import '../../../core/video/stock_media_service.dart';
import '../../../core/video/transcript_ai_enrichment_service.dart';

/// Represents a detected visual concept or scene where B-roll footage enhances viewer retention.
///
/// Backwards-compatible with legacy callers while enriched with scene bounds,
/// word IDs, and confidence score.
class BRollCue {
  final String keyword;
  final String category;
  final String searchTopic;
  final double startTime;
  final double endTime;
  final String contextSentence;
  final List<String> matchedWords;
  final double confidence;

  const BRollCue({
    required this.keyword,
    required this.category,
    required this.searchTopic,
    required this.startTime,
    required this.endTime,
    required this.contextSentence,
    this.matchedWords = const [],
    this.confidence = 1.0,
  });

  /// Duration of this B-roll cue in seconds
  double get duration => (endTime - startTime).clamp(0.0, 120.0);

  /// Deep link to free stock video search on Pexels (legacy support)
  String get pexelsUrl =>
      'https://www.pexels.com/search/videos/${Uri.encodeComponent(searchTopic)}/';

  /// Deep link to free stock video search on Pixabay (legacy support)
  String get pixabayUrl =>
      'https://pixabay.com/videos/search/${Uri.encodeComponent(searchTopic)}/';
}

/// Service that analyzes spoken transcript to detect visual b-roll opportunities,
/// chunk natural scenes, and generate AI Magic B-Roll.
class BRollSuggestionService {
  BRollSuggestionService._();
  static final BRollSuggestionService instance = BRollSuggestionService._();

  static String _removeDiacritics(String str) {
    const withDia = 'ÀÁÂÃÄÅàáâãäåÈÉÊËèéêëÌÍÎÏìíîïÒÓÔÕÖØòóôõöøÙÚÛÜùúûüÑñÇçÝýÿ';
    const withoutDia = 'AAAAAAaaaaaaEEEEeeeeIIIIiiiiOOOOOOooooooUUUUuuuuNnCcYyy';
    var res = str;
    for (int i = 0; i < withDia.length; i++) {
      res = res.replaceAll(withDia[i], withoutDia[i]);
    }
    return res;
  }

  // Curated visual dictionary mapping concept keywords to categories & stock topics
  static const Map<String, ({String category, String searchTopic})> _visualKeywords = {
    // Finance & Business
    'money': (category: 'Finance', searchTopic: 'cash money finance'),
    'cash': (category: 'Finance', searchTopic: 'cash counting'),
    'dollar': (category: 'Finance', searchTopic: 'dollars money'),
    'crypto': (category: 'Finance', searchTopic: 'cryptocurrency bitcoin'),
    'bitcoin': (category: 'Finance', searchTopic: 'bitcoin trading'),
    'profit': (category: 'Business', searchTopic: 'business growth chart'),
    'revenue': (category: 'Business', searchTopic: 'business analytics dashboard'),
    'investment': (category: 'Finance', searchTopic: 'stock market investing'),
    'rich': (category: 'Lifestyle', searchTopic: 'luxury lifestyle success'),
    'sales': (category: 'Business', searchTopic: 'handshake business deal'),
    'marketing': (category: 'Business', searchTopic: 'social media marketing office'),
    'wealth': (category: 'Finance', searchTopic: 'gold bullion vault wealth'),
    'market': (category: 'Business', searchTopic: 'financial stock market'),
    'dinero': (category: 'Finance', searchTopic: 'cash money finance'),
    'plata': (category: 'Finance', searchTopic: 'cash money finance'),
    'billetes': (category: 'Finance', searchTopic: 'cash counting'),
    'dolares': (category: 'Finance', searchTopic: 'dollars money'),
    'cripto': (category: 'Finance', searchTopic: 'cryptocurrency bitcoin'),
    'inversion': (category: 'Finance', searchTopic: 'stock market investing'),
    'beneficio': (category: 'Business', searchTopic: 'business growth chart'),
    'ganancia': (category: 'Business', searchTopic: 'business growth chart'),
    'negocio': (category: 'Business', searchTopic: 'handshake business deal'),
    'ventas': (category: 'Business', searchTopic: 'business analytics dashboard'),
    'argent': (category: 'Finance', searchTopic: 'cash money finance'),
    'billets': (category: 'Finance', searchTopic: 'cash counting'),
    'investissement': (category: 'Finance', searchTopic: 'stock market investing'),
    'benefice': (category: 'Business', searchTopic: 'business growth chart'),
    'entreprise': (category: 'Business', searchTopic: 'handshake business deal'),
    'vente': (category: 'Business', searchTopic: 'business analytics dashboard'),
    'geld': (category: 'Finance', searchTopic: 'cash money finance'),
    'bargeld': (category: 'Finance', searchTopic: 'cash counting'),
    'krypto': (category: 'Finance', searchTopic: 'cryptocurrency bitcoin'),
    'investition': (category: 'Finance', searchTopic: 'stock market investing'),
    'gewinn': (category: 'Business', searchTopic: 'business growth chart'),
    'umsatz': (category: 'Business', searchTopic: 'business analytics dashboard'),
    'vermogen': (category: 'Lifestyle', searchTopic: 'luxury lifestyle success'),
    'verkauf': (category: 'Business', searchTopic: 'handshake business deal'),
    'dinheiro': (category: 'Finance', searchTopic: 'cash money finance'),
    'grana': (category: 'Finance', searchTopic: 'cash money finance'),
    'investimento': (category: 'Finance', searchTopic: 'stock market investing'),
    'lucro': (category: 'Business', searchTopic: 'business growth chart'),
    'receita': (category: 'Business', searchTopic: 'business analytics dashboard'),
    'soldi': (category: 'Finance', searchTopic: 'cash money finance'),
    'denaro': (category: 'Finance', searchTopic: 'cash money finance'),
    'contanti': (category: 'Finance', searchTopic: 'cash counting'),
    'guadagno': (category: 'Business', searchTopic: 'business growth chart'),
    'profitto': (category: 'Business', searchTopic: 'business growth chart'),
    'affari': (category: 'Business', searchTopic: 'handshake business deal'),
    'paisa': (category: 'Finance', searchTopic: 'cash money finance'),
    'paise': (category: 'Finance', searchTopic: 'cash counting'),
    'dhan': (category: 'Finance', searchTopic: 'wealth gold'),
    'vyapar': (category: 'Business', searchTopic: 'handshake business deal'),

    // Technology & Coding
    'coding': (category: 'Tech', searchTopic: 'software engineer coding laptop'),
    'code': (category: 'Tech', searchTopic: 'matrix code screen programming'),
    'developer': (category: 'Tech', searchTopic: 'programmer working dark room'),
    'computer': (category: 'Tech', searchTopic: 'futuristic computer setup desk'),
    'software': (category: 'Tech', searchTopic: 'developer writing software code'),
    'hardware': (category: 'Tech', searchTopic: 'cpu motherboard technology'),
    'laptop': (category: 'Tech', searchTopic: 'modern laptop glowing desk'),
    'ai': (category: 'Tech', searchTopic: 'artificial intelligence neural network'),
    'robot': (category: 'Tech', searchTopic: 'humanoid robot technology future'),
    'algorithm': (category: 'Tech', searchTopic: 'cyber data streams flowing'),
    'programacion': (category: 'Tech', searchTopic: 'software engineer coding laptop'),
    'codigo': (category: 'Tech', searchTopic: 'matrix code screen programming'),
    'desarrollador': (category: 'Tech', searchTopic: 'programmer working dark room'),
    'computadora': (category: 'Tech', searchTopic: 'futuristic computer setup desk'),
    'ordenador': (category: 'Tech', searchTopic: 'futuristic computer setup desk'),
    'ia': (category: 'Tech', searchTopic: 'artificial intelligence neural network'),
    'robótica': (category: 'Tech', searchTopic: 'humanoid robot technology future'),
    'robotica': (category: 'Tech', searchTopic: 'humanoid robot technology future'),
    'inteligencia': (category: 'Tech', searchTopic: 'artificial intelligence neural network'),
    'programmation': (category: 'Tech', searchTopic: 'software engineer coding laptop'),
    'developpeur': (category: 'Tech', searchTopic: 'programmer working dark room'),
    'ordinateur': (category: 'Tech', searchTopic: 'futuristic computer setup desk'),
    'programmierung': (category: 'Tech', searchTopic: 'software engineer coding laptop'),
    'entwickler': (category: 'Tech', searchTopic: 'programmer working dark room'),
    'programacao': (category: 'Tech', searchTopic: 'software engineer coding laptop'),
    'desenvolvedor': (category: 'Tech', searchTopic: 'programmer working dark room'),
    'computador': (category: 'Tech', searchTopic: 'futuristic computer setup desk'),
    'programmazione': (category: 'Tech', searchTopic: 'software engineer coding laptop'),
    'sviluppatore': (category: 'Tech', searchTopic: 'programmer working dark room'),

    // Creativity, Learning, Craft & Puzzle Concepts (Script Matching)
    'puzzle': (category: 'Growth', searchTopic: 'puzzle solving logic'),
    'puzzles': (category: 'Growth', searchTopic: 'puzzle solving logic'),
    'solving': (category: 'Growth', searchTopic: 'puzzle solving logic'),
    'solve': (category: 'Growth', searchTopic: 'puzzle solving logic'),
    'building': (category: 'Craft', searchTopic: 'building things craft hands'),
    'build': (category: 'Craft', searchTopic: 'building things craft hands'),
    'scratch': (category: 'Craft', searchTopic: 'building from scratch workshop'),
    'craft': (category: 'Craft', searchTopic: 'craft workshop handmade'),
    'ideas': (category: 'Ideas', searchTopic: 'new ideas lightbulb creative'),
    'idea': (category: 'Ideas', searchTopic: 'new ideas lightbulb creative'),
    'learning': (category: 'Ideas', searchTopic: 'student learning notes studying'),
    'learn': (category: 'Ideas', searchTopic: 'student learning notes studying'),
    'curiosity': (category: 'Growth', searchTopic: 'curiosity exploration wonder'),
    'passion': (category: 'Growth', searchTopic: 'passion creating art creativity'),
    'creating': (category: 'Growth', searchTopic: 'passion creating art creativity'),
    'create': (category: 'Growth', searchTopic: 'passion creating art creativity'),
    'creativity': (category: 'Growth', searchTopic: 'creative design art workspace'),
    'sharing': (category: 'Business', searchTopic: 'sharing team collaboration'),
    'discovered': (category: 'Growth', searchTopic: 'scientific discovery wonder'),
    'discovery': (category: 'Growth', searchTopic: 'scientific discovery wonder'),
    'approaches': (category: 'Growth', searchTopic: 'different approaches compass direction'),

    // Growth, Achievement & Metrics
    'rocket': (category: 'Growth', searchTopic: 'rocket launch space speed'),
    'growth': (category: 'Growth', searchTopic: 'growing plant sprout time lapse'),
    'scale': (category: 'Growth', searchTopic: 'scaling mountain peak triumph'),
    'climb': (category: 'Growth', searchTopic: 'rock climber reaching summit'),
    'fast': (category: 'Speed', searchTopic: 'supercar acceleration speedometer'),
    'speed': (category: 'Speed', searchTopic: 'hyperlapse city light trails speed'),
    'win': (category: 'Achievement', searchTopic: 'confetti celebration victory crowd'),
    'success': (category: 'Achievement', searchTopic: 'celebrating champion gold trophy'),
    'trophy': (category: 'Achievement', searchTopic: 'golden trophy victory winner'),
    'target': (category: 'Strategy', searchTopic: 'bullseye archery target arrow'),
    'cohete': (category: 'Growth', searchTopic: 'rocket launch space speed'),
    'crecimiento': (category: 'Growth', searchTopic: 'growing plant sprout time lapse'),
    'escalar': (category: 'Growth', searchTopic: 'rock climber reaching summit'),
    'rapido': (category: 'Speed', searchTopic: 'supercar acceleration speedometer'),
    'velocidad': (category: 'Speed', searchTopic: 'hyperlapse city light trails speed'),
    'ganar': (category: 'Achievement', searchTopic: 'confetti celebration victory crowd'),
    'exito': (category: 'Achievement', searchTopic: 'celebrating champion gold podium trophy'),
    'trofeo': (category: 'Achievement', searchTopic: 'golden trophy victory winner'),
    'meta': (category: 'Strategy', searchTopic: 'bullseye archery target arrow'),
    'fusee': (category: 'Growth', searchTopic: 'rocket launch space speed'),
    'croissance': (category: 'Growth', searchTopic: 'growing plant sprout time lapse'),
    'succes': (category: 'Achievement', searchTopic: 'celebrating champion gold trophy'),
    'victoire': (category: 'Achievement', searchTopic: 'confetti celebration victory crowd'),
    'rakete': (category: 'Growth', searchTopic: 'rocket launch space speed'),
    'wachstum': (category: 'Growth', searchTopic: 'growing plant sprout time lapse'),
    'erfolg': (category: 'Achievement', searchTopic: 'celebrating champion gold trophy'),
    'sieg': (category: 'Achievement', searchTopic: 'confetti celebration victory crowd'),
    'foguete': (category: 'Growth', searchTopic: 'rocket launch space speed'),
    'crescimento': (category: 'Growth', searchTopic: 'growing plant sprout time lapse'),
    'sucesso': (category: 'Achievement', searchTopic: 'celebrating champion gold trophy'),
    'vitoria': (category: 'Achievement', searchTopic: 'confetti celebration victory crowd'),
    'razzo': (category: 'Growth', searchTopic: 'rocket launch space speed'),
    'crescita': (category: 'Growth', searchTopic: 'growing plant sprout time lapse'),
    'successo': (category: 'Achievement', searchTopic: 'celebrating champion gold trophy'),
    'vittoria': (category: 'Achievement', searchTopic: 'confetti celebration victory crowd'),

    // Travel, Lifestyle & Nature
    'travel': (category: 'Travel', searchTopic: 'travel tropical beach aerial plane'),
    'vacation': (category: 'Travel', searchTopic: 'tropical resort turquoise water paradise'),
    'ocean': (category: 'Nature', searchTopic: 'ocean waves aerial drone blue water'),
    'beach': (category: 'Nature', searchTopic: 'sunny tropical white sand beach'),
    'mountain': (category: 'Nature', searchTopic: 'majestic snowy mountain peak drone'),
    'forest': (category: 'Nature', searchTopic: 'sunlight streaming through lush green forest'),
    'coffee': (category: 'Lifestyle', searchTopic: 'barista pouring espresso coffee art cafe'),
    'workout': (category: 'Fitness', searchTopic: 'athlete intense gym workout training'),
    'gym': (category: 'Fitness', searchTopic: 'bodybuilder lifting weights gym power'),
    'viaje': (category: 'Travel', searchTopic: 'airplane travel tropical vacation'),
    'vacaciones': (category: 'Travel', searchTopic: 'tropical resort turquoise water paradise'),
    'playa': (category: 'Nature', searchTopic: 'sunny tropical white sand beach'),
    'montana': (category: 'Nature', searchTopic: 'majestic snowy mountain peak drone'),
    'bosque': (category: 'Nature', searchTopic: 'sunlight streaming through lush green forest'),
    'cafe': (category: 'Lifestyle', searchTopic: 'barista pouring espresso coffee art cafe'),
    'entrenamiento': (category: 'Fitness', searchTopic: 'athlete intense gym workout training'),
    'gimnasio': (category: 'Fitness', searchTopic: 'bodybuilder lifting weights gym power'),
    'voyage': (category: 'Travel', searchTopic: 'airplane travel tropical vacation'),
    'vacances': (category: 'Travel', searchTopic: 'tropical resort turquoise water paradise'),
    'plage': (category: 'Nature', searchTopic: 'sunny tropical white sand beach'),
    'montagne': (category: 'Nature', searchTopic: 'majestic snowy mountain peak drone'),
    'foret': (category: 'Nature', searchTopic: 'sunlight streaming through lush green forest'),
    'reisen': (category: 'Travel', searchTopic: 'airplane travel tropical vacation'),
    'urlaub': (category: 'Travel', searchTopic: 'tropical resort turquoise water paradise'),
    'strand': (category: 'Nature', searchTopic: 'sunny tropical white sand beach'),
    'berg': (category: 'Nature', searchTopic: 'majestic snowy mountain peak drone'),
    'wald': (category: 'Nature', searchTopic: 'sunlight streaming through lush green forest'),
    'kaffee': (category: 'Lifestyle', searchTopic: 'barista pouring espresso coffee art cafe'),
    'viagem': (category: 'Travel', searchTopic: 'airplane travel tropical vacation'),
    'ferias': (category: 'Travel', searchTopic: 'tropical resort turquoise water paradise'),
    'praia': (category: 'Nature', searchTopic: 'sunny tropical white sand beach'),
    'montanha': (category: 'Nature', searchTopic: 'majestic snowy mountain peak drone'),
    'floresta': (category: 'Nature', searchTopic: 'sunlight streaming through lush green forest'),
    'academia': (category: 'Fitness', searchTopic: 'bodybuilder lifting weights gym power'),
    'viaggio': (category: 'Travel', searchTopic: 'airplane travel tropical vacation'),
    'vacanza': (category: 'Travel', searchTopic: 'tropical resort turquoise water paradise'),
    'spiaggia': (category: 'Nature', searchTopic: 'sunny tropical white sand beach'),
    'montagna': (category: 'Nature', searchTopic: 'majestic snowy mountain peak drone'),
    'foresta': (category: 'Nature', searchTopic: 'sunlight streaming through lush green forest'),
    'caffe': (category: 'Lifestyle', searchTopic: 'barista pouring espresso coffee art cafe'),
    'palestra': (category: 'Fitness', searchTopic: 'bodybuilder lifting weights gym power'),
  };

  /// Curated stock library pre-configured for instant offline insertion.
  static List<BRollStockItem> get stockMediaLibrary => StockMediaService.curatedStockLibrary;

  /// Detects visual cue opportunities from transcript words.
  ///
  /// Guarantees at least [minGapBetweenCues] seconds spacing between consecutive
  /// cues to prevent visual clutter and maintain clean viewer pacing.
  List<BRollCue> suggestBRoll(
    List<WordSchema> words, {
    double minGapBetweenCues = 4.0,
  }) {
    if (words.isEmpty) return const [];

    final List<BRollCue> detectedCues = [];
    double lastCueEndTime = -100.0;

    for (int i = 0; i < words.length; i++) {
      final wordObj = words[i];
      final rawText = wordObj.text;
      if (rawText == null || rawText.isEmpty) continue;

      // Clean punctuation & normalize
      final cleaned = _removeDiacritics(
        rawText
            .toLowerCase()
            .replaceAll(RegExp(r'''[^\w\s\u00C0-\u024F\u0900-\u097F]'''), '')
            .trim(),
      );

      if (cleaned.isEmpty) continue;

      final match = _visualKeywords[cleaned];
      if (match != null) {
        final start = wordObj.start ?? 0.0;
        final wordEnd = wordObj.end ?? start;
        // Verify minimum time gap spacing from previous cue
        if (start - lastCueEndTime >= minGapBetweenCues) {
          final end = math.max(start + 2.5, wordEnd + 2.0);

          // Extract context sentence surrounding this visual keyword
          final sentenceStart = math.max(0, i - 4);
          final sentenceEnd = math.min(words.length, i + 5);
          final contextWords = words
              .sublist(sentenceStart, sentenceEnd)
              .map((w) => w.text ?? '')
              .where((t) => t.isNotEmpty)
              .join(' ');

          detectedCues.add(
            BRollCue(
              keyword: cleaned,
              category: match.category,
              searchTopic: match.searchTopic,
              startTime: start,
              endTime: end,
              contextSentence: contextWords,
              matchedWords: [rawText],
            ),
          );

          lastCueEndTime = end;
        }
      }
    }

    return detectedCues;
  }

  /// Smart scene segmentation algorithm.
  ///
  /// Divides spoken transcript into natural visual scenes based on:
  /// - Full grammatical sentence terminators ('.', '!', '?', '。', '۔')
  /// - Natural speech pauses and clause bounds for extended runs
  /// - Bounded duration (minimum 1.5s, target 10.0s)
  List<({double startTime, double endTime, String text, List<WordSchema> words})> chunkTranscriptScenes(
    List<WordSchema> words, {
    double minSceneDuration = 1.5,
    double maxSceneDuration = 10.0,
  }) {
    if (words.isEmpty) return const [];

    final scenes = <({double startTime, double endTime, String text, List<WordSchema> words})>[];
    final currentBatch = <WordSchema>[];
    double batchStart = words.first.start ?? 0.0;

    for (int i = 0; i < words.length; i++) {
      final currentWord = words[i];
      final currentStart = currentWord.start ?? 0.0;
      final currentEnd = currentWord.end ?? currentStart;
      final rawText = (currentWord.text ?? '').trim();
      if (currentBatch.isEmpty) {
        batchStart = currentStart;
      }
      currentBatch.add(currentWord);

      final currentDuration = currentEnd - batchStart;
      final isLastWord = i == words.length - 1;

      // Sentence terminators ('.', '!', '?')
      final hasTerminator = rawText.endsWith('.') ||
          rawText.endsWith('!') ||
          rawText.endsWith('?') ||
          rawText.endsWith('۔') ||
          rawText.endsWith('。');

      bool hasLongPause = false;
      if (!isLastWord) {
        final nextWord = words[i + 1];
        final nextStart = nextWord.start ?? currentEnd;
        if (nextStart - currentEnd >= 0.75) {
          hasLongPause = true;
        }
      }

      // Break primarily on full sentence terminators; break on clauses or pauses only if scene is long
      final isSentenceEnd = hasTerminator && currentDuration >= minSceneDuration;
      final isClauseBreak = (rawText.endsWith(',') || rawText.endsWith(';') || hasLongPause) &&
          currentDuration >= maxSceneDuration;
      final isForceBreak = currentDuration >= 14.0;

      if (isLastWord || isSentenceEnd || isClauseBreak || isForceBreak) {
        final sceneText = currentBatch.map((w) => w.text ?? '').join(' ');
        scenes.add((
          startTime: batchStart,
          endTime: currentEnd,
          text: sceneText,
          words: List.unmodifiable(currentBatch),
        ));
        currentBatch.clear();
      }
    }

    return scenes;
  }

  /// Advanced multi-language AI Magic B-Roll auto-generator.
  ///
  /// Uses [TranscriptAiEnrichmentService] to analyze speech across any language,
  /// extract narrative scene queries, and dynamically match high-resolution
  /// stock media clips to visual scenes.
  Future<List<BRollClip>> autoGenerateAiMagicBRoll({
    required List<WordSchema> words,
    required double projectDuration,
    String? language,
    double minSpacingSeconds = 4.0,
  }) async {
    if (words.isEmpty || projectDuration <= 1.0) return const [];

    final enrichment = await TranscriptAiEnrichmentService.instance.enrichTranscript(
      words: words,
      videoDuration: projectDuration,
      language: language,
    );

    final generatedClips = <BRollClip>[];
    double lastPlacedEnd = 0.0;
    int fallbackIndex = 0;

    for (final scene in enrichment.scenes) {
      if (scene.startTime - lastPlacedEnd < minSpacingSeconds) continue;

      // Find best stock match from curated stock library using multi-tag scoring
      BRollStockItem? matchedStock;
      final q1 = scene.mainKeyword.toLowerCase();
      final q2 = scene.liveContentQuery.toLowerCase();
      final placedUrls = generatedClips.map((c) => c.mediaPath).toSet();
      int bestScore = 0;

      for (final item in stockMediaLibrary) {
        int score = 0;
        final itemCat = item.category.toLowerCase();
        if (itemCat == q1 || q1.contains(itemCat)) score += 5;
        for (final tag in item.tags) {
          final t = tag.toLowerCase().trim();
          if (t.length < 3) continue;
          if (q1.contains(t)) score += 4;
          if (q2.contains(t)) score += 3;
        }
        // Small penalty if already placed in this project to maximize visual variety
        if (placedUrls.contains(item.mediaUrl)) {
          score -= 3;
        }
        if (score > bestScore) {
          bestScore = score;
          matchedStock = item;
        }
      }
      matchedStock ??= stockMediaLibrary[fallbackIndex % stockMediaLibrary.length];
      fallbackIndex++;

      final clipStart = scene.startTime;
      final clipEnd = math.min(
        projectDuration,
        clipStart + matchedStock.defaultDuration,
      );

      if (clipEnd <= clipStart) continue;

      final isPip = (generatedClips.length % 3 == 2);
      final pipPositions = ['top_right', 'top_left', 'bottom_right'];
      final pipPos = pipPositions[generatedClips.length % pipPositions.length];

      generatedClips.add(
        BRollClip(
          id: 'broll_ai_${DateTime.now().microsecondsSinceEpoch}_${generatedClips.length}',
          mediaPath: matchedStock.mediaUrl,
          startTime: clipStart,
          endTime: clipEnd,
          name: matchedStock.title,
          category: matchedStock.category,
          isPictureInPicture: isPip,
          pipPosition: pipPos,
          volume: 0.0,
          hasAudio: false,
          thumbnailPath: matchedStock.thumbnailUrl,
          mediaType: matchedStock.type,
          transitionIn: 'fade',
          transitionOut: 'fade',
          transitionDuration: 0.35,
          transitionSound: 'whoosh',
          associatedKeywords: [scene.mainKeyword],
        ),
      );

      lastPlacedEnd = clipEnd;
    }

    // If AI found fewer scenes than expected, combine with deterministic generator
    if (generatedClips.isEmpty) {
      return autoGenerateMagicBRoll(
        words: words,
        projectDuration: projectDuration,
      );
    }

    return generatedClips;
  }

  /// AI Magic B-Roll auto-generator.
  ///
  /// Intelligently scans transcript scenes, selects appropriate stock clips from
  /// the catalog (or user imports), and returns evenly spaced, non-overlapping
  /// professional B-roll overlays across the timeline.
  List<BRollClip> autoGenerateMagicBRoll({
    required List<WordSchema> words,
    required double projectDuration,
    List<BRollStockItem>? availableStock,
    double targetCoveragePercent = 0.25, // aim for ~25% broll cutaway coverage
    double minSpacingSeconds = 5.0,
  }) {
    if (words.isEmpty || projectDuration <= 1.0) return const [];

    final stock = (availableStock != null && availableStock.isNotEmpty)
        ? availableStock
        : stockMediaLibrary;

    final cues = suggestBRoll(words, minGapBetweenCues: minSpacingSeconds);
    final generatedClips = <BRollClip>[];
    double lastPlacedEnd = 0.0;
    int stockIndex = 0;

    // 1. First priority: place clips aligned to detected visual keyword cues
    for (final cue in cues) {
      if (cue.startTime - lastPlacedEnd < minSpacingSeconds) continue;

      final matchedStock = stock.firstWhere(
        (item) =>
            item.category.toLowerCase() == cue.category.toLowerCase() ||
            item.tags.any((tag) => cue.searchTopic.toLowerCase().contains(tag)),
        orElse: () => stock[stockIndex % stock.length],
      );
      stockIndex++;

      final clipStart = cue.startTime;
      final clipEnd = math.min(
        projectDuration,
        clipStart + matchedStock.defaultDuration,
      );

      if (clipEnd <= clipStart) continue;

      // Alternate between cutaway (70%) and subtle PiP (30%)
      final isPip = (generatedClips.length % 3 == 2);
      final pipPositions = ['top_right', 'top_left', 'bottom_right'];
      final pipPos = pipPositions[generatedClips.length % pipPositions.length];

      generatedClips.add(
        BRollClip(
          id: 'broll_magic_${DateTime.now().microsecondsSinceEpoch}_${generatedClips.length}',
          mediaPath: matchedStock.mediaUrl,
          startTime: clipStart,
          endTime: clipEnd,
          name: matchedStock.title,
          category: matchedStock.category,
          isPictureInPicture: isPip,
          pipPosition: pipPos,
          volume: 0.0,
          hasAudio: false,
          thumbnailPath: matchedStock.thumbnailUrl,
          mediaType: matchedStock.type,
          transitionIn: 'fade',
          transitionOut: 'fade',
          transitionDuration: 0.35,
          transitionSound: 'whoosh',
          associatedKeywords: [cue.keyword],
        ),
      );

      lastPlacedEnd = clipEnd;
    }

    // 2. If video has low cue density, fill pacing gaps using natural scene chunks
    if (generatedClips.isEmpty ||
        (generatedClips.length < (projectDuration / 15.0).floor())) {
      final scenes = chunkTranscriptScenes(words);
      for (final scene in scenes) {
        if (scene.startTime - lastPlacedEnd >= minSpacingSeconds &&
            (scene.startTime + 3.0) <= projectDuration) {
          final matchedStock = stock[stockIndex % stock.length];
          stockIndex++;

          final clipStart = scene.startTime;
          final clipEnd = math.min(projectDuration, clipStart + matchedStock.defaultDuration);

          final isPip = (generatedClips.length % 3 == 2);
          final pipPositions = ['top_right', 'top_left', 'bottom_right'];
          final pipPos = pipPositions[generatedClips.length % pipPositions.length];

          generatedClips.add(
            BRollClip(
              id: 'broll_magic_scene_${DateTime.now().microsecondsSinceEpoch}_${generatedClips.length}',
              mediaPath: matchedStock.mediaUrl,
              startTime: clipStart,
              endTime: clipEnd,
              name: matchedStock.title,
              category: matchedStock.category,
              isPictureInPicture: isPip,
              pipPosition: pipPos,
              volume: 0.0,
              hasAudio: false,
              thumbnailPath: matchedStock.thumbnailUrl,
              mediaType: matchedStock.type,
              transitionIn: 'fade',
              transitionOut: 'fade',
              transitionDuration: 0.35,
              transitionSound: 'whoosh',
              associatedKeywords: [matchedStock.category],
            ),
          );

          lastPlacedEnd = clipEnd;
        }
      }
    }

    return generatedClips;
  }
}
