import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart' show rootBundle;
import 'package:path/path.dart' as p;

import '../logger/logger_service.dart';
import '../assets/asset_path_service.dart';
import '../settings/settings_service.dart';
import 'emoji_model.dart';

export 'emoji_model.dart';

class EmojiService {
  EmojiService._internal();
  static final EmojiService instance = EmojiService._internal();

  @visibleForTesting
  void resetForTesting() {
    _emojis = []; _assetsBaseDirectory = null; _metadataFilePath = null;
    _groupIndex.clear(); _glyphIndex = {}; _unicodeIndex.clear(); _unicodeToIndex.clear();
    _baseEmojis = []; _variationsIndex.clear(); _multilingualSearchIndex.clear();
    _sortedKeywordKeys.clear(); _existingPackFiles.clear();
  }

  void setEmojisForTesting(List<EmojiModel> emojis) {
    _emojis = emojis;
    _buildIndexes();
  }

  List<EmojiModel> _emojis = [];
  String? _assetsBaseDirectory;
  String? _metadataFilePath;
  String? _currentLanguageLocale;
  static List<Map<String, String>>? _cachedLocalesManifest;

  /// Loads an emoji JSON asset from Flutter's rootBundle first, falling back to
  /// the sidecar `assets/emojis/` directory on disk if running in sidecar/CLI/test mode.
  Future<String> _loadEmojiAssetString(String relativeUnderEmojis) async {
    try {
      final str = await rootBundle.loadString('assets/emojis/$relativeUnderEmojis');
      if (str.isNotEmpty) return str;
    } catch (_) {
      // Fall through to disk check below.
    }
    if (!kIsWeb) {
      final candidates = <String>[
        if (_assetsBaseDirectory != null && _assetsBaseDirectory!.isNotEmpty)
          p.join(_assetsBaseDirectory!, relativeUnderEmojis),
        if (AssetPathService.instance.isInitialized)
          p.join(AssetPathService.instance.emojisDir, relativeUnderEmojis),
        p.join(Directory.current.path, 'assets', 'emojis', relativeUnderEmojis),
      ];
      for (final cand in candidates) {
        final file = File(cand);
        if (file.existsSync()) {
          return file.readAsString();
        }
      }
    }
    throw Exception('Emoji asset not found: assets/emojis/$relativeUnderEmojis');
  }

  // Search Indexes
  final Map<String, List<EmojiModel>> _groupIndex = {};
  Map<String, EmojiModel> _glyphIndex = {};
  final Map<String, EmojiModel> _unicodeIndex = {};
  final Map<String, int> _unicodeToIndex = {};
  List<EmojiModel> _baseEmojis = [];
  final Map<String, List<EmojiModel>> _variationsIndex = {};
  final Map<String, Map<String, List<int>>> _multilingualSearchIndex = {};
  final Map<String, List<String>> _sortedKeywordKeys = {};
  final Map<String, Map<String, String>> _existingPackFiles = {};

  bool get isLoaded => _emojis.isNotEmpty;
  List<EmojiModel> get baseEmojis => _baseEmojis;
  List<EmojiModel> get allEmojis => _emojis;

  String get metadataFilePath => _metadataFilePath ?? p.join(AssetPathService.instance.emojisDir, 'emoji_base.json');

  /// Find EmojiModel by its exact emoji character glyph or prefix (e.g. '🎁' or 'microsoftAnimated:🎁')
  /// Uses O(1) hash-map lookup via [_glyphIndex].
  EmojiModel? findByGlyph(String glyph) {
    final parsed = EmojiPackParser.parse(glyph, '');
    return _glyphIndex[parsed.glyph];
  }

  /// Retrieves complete details for a given [EmojiModel]. Since the compiled registry
  /// maintains all attributes in memory, this returns immediately wrapped in a Future
  /// for interface consistency.
  Future<EmojiModel> getFullDetails(EmojiModel model) async {
    return model;
  }

  /// Set of non-content UI symbols, technical badges, keycaps, and blood types
  /// that must be excluded from automated contextual caption placement.
  static const Set<String> kIneligibleAutoGlyphs = {
    '🆕', '🆗', '🆒', '🆖', '🆑', '🅿️', '🆙', '🆚', '🆔', '🈁', '🈂️', '🅰️', '🅱️', '🆎', '🅾️',
    '#️⃣', '*️⃣', '0️⃣', '1️⃣', '2️⃣', '3️⃣', '4️⃣', '5️⃣', '6️⃣', '7️⃣', '8️⃣', '9️⃣', '🔟',
    '▪️', '▫️', '◾', '◽', '◼️', '◻️', '⬛', '⬜', '🟥', '🟧', '🟨', '🟩', '🟦', '🟪', '🟫',
    '🔴', '🟠', '🟡', '🟢', '🔵', '🟣', '🟤', '⚫', '⚪', '〰️', '➰', '➿', '〽️', '🔘', '🔳', '🔲',
    '✖️', '➕', '➖', '➗', '©️', '®️', '™️', '🔚', '🔙', '🔛', '🔝', '🔜',
  };

  /// Returns true if a glyph is eligible for automatic contextual caption placement.
  bool isEligibleViralEmoji(String glyph) {
    final parsed = EmojiPackParser.parse(glyph, '');
    final cleanGlyph = parsed.glyph.trim();
    if (cleanGlyph.isEmpty) return false;
    return !kIneligibleAutoGlyphs.contains(cleanGlyph);
  }

  /// Checks if the emoji is a custom sticker path
  bool isCustomSticker(String emoji) {
    return emoji.contains('/') || emoji.contains('\\');
  }

  /// Checks if a pack is installed (downloaded) on the local disk.
  /// Returns true if we have scanned files for this pack on disk.
  bool isPackInstalled(String packId) {
    final filenames = _existingPackFiles[packId];
    return filenames != null && filenames.isNotEmpty;
  }

  /// Checks if an emoji's asset for the specified pack actually exists on local disk
  bool hasAssetOnDisk(EmojiModel emoji, String packId) {
    if (emoji.group == 'Custom Stickers') return true;
    final filename = emoji.styles[packId];
    if (filename == null || filename.isEmpty) {
      final isAnimated = packId.contains('Animated');
      final ext = isAnimated ? 'webp' : 'png';
      final unicode = emoji.unicode;
      
      final candidates = [
        '$unicode.$ext', 'emoji_u$unicode.$ext', '$unicode.png', '$unicode.gif',
        if (unicode.contains('-fe0f')) '${unicode.replaceAll('-fe0f', '')}.$ext',
        if (unicode.contains('-fe0f')) 'emoji_u${unicode.replaceAll('-fe0f', '')}.$ext',
      ];
      
      final fileMap = _existingPackFiles[packId];
      if (fileMap == null) return false;
      
      for (final cand in candidates) {
        if (fileMap.containsKey(cand.toLowerCase())) {
          return true;
        }
      }
      return false;
    }
    
    final fileMap = _existingPackFiles[packId];
    if (fileMap == null) return false;
    // Strip any directory path prefix (e.g. "618x618/") from the mapping before checking disk cache
    final cleanFilename = p.basename(filename).toLowerCase();
    if (fileMap.containsKey(cleanFilename)) return true;
    final nameWithoutExt = p.basenameWithoutExtension(cleanFilename);
    return fileMap.containsKey('$nameWithoutExt.png') ||
        fileMap.containsKey('$nameWithoutExt.gif') ||
        fileMap.containsKey('$nameWithoutExt.webp');
  }

  static Future<Map<String, Map<String, String>>> _scanExistingFilesIsolate(String assetsBaseDir) async {
    final Map<String, Map<String, String>> existingPackFiles = {};
    if (assetsBaseDir.isEmpty) return existingPackFiles;
    
    final packs = ['googleAnimated', 'googleNonAnimated', 'microsoftAnimated', 'microsoftNonAnimated', 'openmoji'];
    
    for (final packId in packs) {
      final folderName = _mapPackIdToFolderStatic(packId);
      var dirPath = p.join(assetsBaseDir, folderName);
      var dir = Directory(dirPath);
      if (!dir.existsSync()) {
        dirPath = p.join(assetsBaseDir, packId);
        dir = Directory(dirPath);
      }
      
      if (dir.existsSync()) {
        // Map: lowercase basename -> relative subpath from pack dir root
        // e.g. '1f600.png' -> 'Smileys & Emotion/1f600.png'
        final Map<String, String> fileMap = {};
        try {
          final entities = dir.listSync(recursive: true);
          for (final entity in entities) {
            if (entity is File) {
              final baseName = p.basename(entity.path).toLowerCase();
              final relPath = p.relative(entity.path, from: dirPath);
              fileMap[baseName] = relPath;
            }
          }
          existingPackFiles[packId] = fileMap;
        } catch (e) {
          LoggerService.instance.log(LogLevel.warning, 'EmojiService',
              'Failed to scan pack files for $packId: $e');
        }
      }
    }
    return existingPackFiles;
  }

  Future<void> _scanExistingFiles(String assetsBaseDir) async {
    _existingPackFiles.clear();
    if (assetsBaseDir.isEmpty) return;
    
    try {
      final result = await compute(_scanExistingFilesIsolate, assetsBaseDir);
      _existingPackFiles.addAll(result);
      LoggerService.instance.log(LogLevel.info, 'EmojiService', 'Scanned emoji packs in background isolate. Total files matched: ${result.values.fold<int>(0, (sum, set) => sum + set.length)}');
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'EmojiService', 'Failed to scan emoji packs in isolate: $e');
    }
  }

  /// Invalidates and re-scans the cache of existing files for a specific pack
  Future<void> invalidatePackCache(String packId) async {
    final baseDir = _assetsBaseDirectory;
    if (baseDir == null || baseDir.isEmpty) return;

    final folderName = _mapPackIdToFolder(packId);
    var dirPath = p.join(baseDir, folderName);
    var dir = Directory(dirPath);
    if (!await dir.exists()) {
      dirPath = p.join(baseDir, packId);
      dir = Directory(dirPath);
    }

    if (await dir.exists()) {
      final Map<String, String> fileMap = {};
      try {
        await for (final entity in dir.list(recursive: true)) {
          if (entity is File) {
            final baseName = p.basename(entity.path).toLowerCase();
            final relPath = p.relative(entity.path, from: dirPath);
            fileMap[baseName] = relPath;
          }
        }
        _existingPackFiles[packId] = fileMap;
        LoggerService.instance.log(LogLevel.info, 'EmojiService', 'Cache invalidated and re-scanned for pack $packId: ${fileMap.length} files.');
      } catch (e) {
        LoggerService.instance.log(LogLevel.warning, 'EmojiService', 'Failed to re-scan for pack $packId: $e');
      }
    } else {
      _existingPackFiles.remove(packId);
    }
  }

  static List<EmojiModel> _parseEmojisIsolate(Map<String, String> params) {
    final baseList = json.decode(params['base']!) as List<dynamic>;
    final langMap = json.decode(params['lang']!) as Map<String, dynamic>;
    
    final List<EmojiModel> list = [];
    for (final item in baseList) {
      final mapItem = item as Map<String, dynamic>;
      final unicode = mapItem['u'] as String;
      
      final langEntry = langMap[unicode] as Map<String, dynamic>?;
      final name = langEntry?['nm'] as String? ?? unicode.replaceAll('-', ' ');
      final keywordsList = (langEntry?['kw'] is List) ? (langEntry!['kw'] as List<dynamic>) : null;
      final keywords = keywordsList != null 
          ? List<String>.from(keywordsList) 
          : [name];
          
      list.add(EmojiModel.fromBaseJson(mapItem, name: name, keywords: keywords));
    }
    return list;
  }

  /// Load comprehensive JSON database and setup multilingual indexes
  Future<void> loadMetadata(String metadataFilePath, String assetsBaseDir) async {
    if (isLoaded) {
      return;
    }
    _assetsBaseDirectory = AssetPathService.instance.isInitialized
        ? AssetPathService.instance.emojisDir
        : assetsBaseDir;
    _metadataFilePath = metadataFilePath;
    
    final stopwatch = Stopwatch()..start();
    
    // 1. Scan existing files on disk first (not on web)
    if (!kIsWeb) {
      await _scanExistingFiles(assetsBaseDir);
    }
    
    // 2. Load and parse the base structural JSON and localized names/keywords
    try {
      final baseJsonStr = await _loadEmojiAssetString('emoji_base.json');
      
      final activeLocale = activeSearchLocale;
      _currentLanguageLocale = activeLocale;
      String langJsonStr;
      try {
        langJsonStr = await _loadEmojiAssetString('langs/$activeLocale.json');
      } catch (e) {
        LoggerService.instance.log(LogLevel.warning, 'EmojiService',
            'Failed to load active locale $activeLocale: $e');
        try {
          langJsonStr = await _loadEmojiAssetString('langs/en.json');
        } catch (e) {
          LoggerService.instance.log(LogLevel.error, 'EmojiService', 'Failed to load fallback English lang file: $e');
          langJsonStr = '{}';
        }
      }
      
      final parseParams = {
        'base': baseJsonStr,
        'lang': langJsonStr,
      };
      
      _emojis = await compute(_parseEmojisIsolate, parseParams);
      LoggerService.instance.log(LogLevel.info, 'EmojiService', 'Loaded ${_emojis.length} emojis from split-database in ${stopwatch.elapsedMilliseconds}ms.');
    } catch (e, stack) {
      LoggerService.instance.log(LogLevel.error, 'EmojiService', 'Failed to load split-database: $e', stackTrace: stack);
      _emojis = [];
    }
    
    // 3. Auto scan user custom stickers directory
    if (!kIsWeb) {
      String customDir;
      if (AssetPathService.instance.isInitialized) {
        customDir = AssetPathService.instance.customStickersDir;
      } else {
        customDir = p.join(p.dirname(assetsBaseDir), 'custom_stickers');
      }
      final bundledCustomDir = p.join(Directory.current.path, 'assets', 'custom_stickers');
      await scanCustomStickers(customDir, secondaryDirectory: bundledCustomDir);
    } else {
      _buildIndexes();
    }
    
    // Asynchronously preload top world languages into multilingual CLDR index
    unawaited(preloadCoreLocales());
    
    LoggerService.instance.log(LogLevel.info, 'EmojiService', 'Emoji indexing completed. Total loaded: ${_emojis.length}');
  }

  /// Top 12 global languages pre-indexed for instant zero-latency CLDR search
  static const List<String> kCoreGlobalLocales = [
    'en', 'es', 'hi', 'fr', 'de', 'pt', 'ru', 'ja', 'zh', 'ar', 'it', 'ko',
  ];

  /// Exact case-sensitive filenames for mixed-case / regional / script CLDR locales in `assets/emojis/langs/`.
  static const Map<String, String> _kCanonicalMixedCaseLocales = {
    'de-ch': 'de-CH',
    'en-001': 'en-001',
    'en-au': 'en-AU',
    'en-ca': 'en-CA',
    'en-gb': 'en-GB',
    'en-in': 'en-IN',
    'es-419': 'es-419',
    'es-mx': 'es-MX',
    'es-us': 'es-US',
    'ff-adlm': 'ff-Adlm',
    'fr-ca': 'fr-CA',
    'ha-ne': 'ha-NE',
    'hi-latn': 'hi-Latn',
    'kk-arab': 'kk-Arab',
    'pa-arab': 'pa-Arab',
    'pt-pt': 'pt-PT',
    'sr-cyrl-ba': 'sr-Cyrl-BA',
    'sr-latn': 'sr-Latn',
    'sr-latn-ba': 'sr-Latn-BA',
    'sw-ke': 'sw-KE',
    'yo-bj': 'yo-BJ',
    'yue-hans': 'yue-Hans',
    'zh-hant': 'zh-Hant',
    'zh-hant-hk': 'zh-Hant-HK',
    'zh-tw': 'zh-Hant',
    'zh-hk': 'zh-Hant-HK',
  };

  /// Resolves any raw locale tag (e.g. 'zh_Hant', 'pt-pt', 'hi_Latn', 'en_US')
  /// to the canonical CLDR filename stem in `assets/emojis/langs/<stem>.json`.
  static String resolveCanonicalLocaleCode(String raw) {
    final norm = raw.trim().replaceAll('_', '-').toLowerCase();
    if (norm.isEmpty || norm == 'auto') return 'en';
    if (_kCanonicalMixedCaseLocales.containsKey(norm)) {
      return _kCanonicalMixedCaseLocales[norm]!;
    }
    final parts = norm.split('-');
    if (parts.length >= 2) {
      final twoPart = '${parts[0]}-${parts[1]}';
      if (_kCanonicalMixedCaseLocales.containsKey(twoPart)) {
        return _kCanonicalMixedCaseLocales[twoPart]!;
      }
    }
    return parts.first;
  }

  /// Preloads the core world languages into the inverted index.
  Future<void> preloadCoreLocales() async {
    for (final loc in kCoreGlobalLocales) {
      if (!_multilingualSearchIndex.containsKey(loc)) {
        await ensureLocaleLoaded(loc);
      }
    }
  }

  /// Load and parse a specific language file dynamically, update all emojis in place,
  /// and rebuild search indexes. This runs in under 5ms.
  Future<void> setLanguage(String locale) async {
    // Try the full locale code first (e.g. 'zh-Hant', 'pt-PT'), then fall back
    // to the base language code (e.g. 'zh', 'pt'), then fall back to English.
    // Build without duplicates: normalise underscores to hyphens, then strip to
    // base code only if it differs from the already-normalised full code.
    final canonical = resolveCanonicalLocaleCode(locale);
    final normalised = locale.trim().replaceAll('_', '-');
    final base = canonical.split('-')[0].toLowerCase();
    final candidates = <String>{
      canonical,
      if (normalised.isNotEmpty && normalised.toLowerCase() != 'auto') normalised,
      base,
    }.toList();

    LoggerService.instance.log(LogLevel.info, 'EmojiService',
        'Changing emoji language. Trying candidates: $candidates');

    String? langJson;
    String loadedCandidate = 'en';
    for (final candidate in candidates) {
      try {
        langJson = await _loadEmojiAssetString('langs/$candidate.json');
        loadedCandidate = candidate;
        LoggerService.instance.log(LogLevel.info, 'EmojiService',
            'Loaded emoji lang file: $candidate.json');
        break;
      } catch (e) {
        LoggerService.instance.log(LogLevel.warning, 'EmojiService',
            'Failed to load locale candidate $candidate: $e');
        // continue to next candidate
      }
    }

    if (langJson == null) {
      try {
        langJson = await _loadEmojiAssetString('langs/en.json');
        loadedCandidate = 'en';
        LoggerService.instance.log(LogLevel.warning, 'EmojiService',
            'All locale candidates failed. Fell back to en.json');
      } catch (e) {
        LoggerService.instance.log(LogLevel.error, 'EmojiService',
            'Failed to load fallback English language file: $e');
        return;
      }
    }

    try {
      final Map<String, dynamic> langMap = json.decode(langJson) as Map<String, dynamic>;

      for (var i = 0; i < _emojis.length; i++) {
        final oldModel = _emojis[i];
        final unicode = oldModel.unicode;
        if (oldModel.group == 'Custom Stickers') {
          continue; // Keep custom stickers untouched
        }

        final langEntry = langMap[unicode] as Map<String, dynamic>?;
        final rawName = (langEntry?['nm'] as String?)?.trim() ?? '';
        final newName = rawName.isNotEmpty
            ? rawName
            : (oldModel.name.isNotEmpty ? oldModel.name : unicode.replaceAll('-', ' '));
        final keywordsList = (langEntry?['kw'] is List) ? (langEntry!['kw'] as List<dynamic>) : null;
        final parsedKw = keywordsList != null
            ? List<String>.from(keywordsList.map((e) => e.toString()).where((s) => s.trim().isNotEmpty))
            : <String>[];
        final newKeywords = parsedKw.isNotEmpty
            ? parsedKw
            : (oldModel.keywords.isNotEmpty ? oldModel.keywords : [newName]);

        _emojis[i] = EmojiModel(
          unicode: oldModel.unicode,
          glyph: oldModel.glyph,
          name: newName.toLowerCase(),
          keywords: newKeywords,
          group: oldModel.group,
          styles: oldModel.styles,
          shortcodes: oldModel.shortcodes,
          parentUnicode: oldModel.parentUnicode,
        );
      }

      _currentLanguageLocale = loadedCandidate;
      _buildIndexes(loadedCandidate);
      unawaited(ensureLocaleLoaded('en'));
      LoggerService.instance.log(LogLevel.info, 'EmojiService',
          'Emoji search language updated to $loadedCandidate and indexes rebuilt.');
    } catch (e, stack) {
      LoggerService.instance.log(LogLevel.error, 'EmojiService',
          'Failed to update emoji language: $e', stackTrace: stack);
    }
  }

  /// Loads the generated locales manifest from assets/emojis/locales_manifest.json.
  ///
  /// Returns an ordered list of locale records, each with:
  ///   - 'code': the CLDR locale code (e.g. 'zh-Hant', 'pt-PT')
  ///   - 'name': the locale's native display name (e.g. '中文 (繁體)')
  ///
  /// This is the authoritative source for which locales are available and their
  /// display names. The settings screen reads this list to build its dropdown.
  /// No locale list is hardcoded anywhere in Dart.
  static Future<List<Map<String, String>>> loadLocalesManifest() async {
    if (_cachedLocalesManifest != null && _cachedLocalesManifest!.isNotEmpty) {
      return _cachedLocalesManifest!;
    }
    try {
      final raw = await instance._loadEmojiAssetString('locales_manifest.json');
      final decoded = json.decode(raw) as List<dynamic>;
      final list = decoded
          .cast<Map<String, dynamic>>()
          .map((e) => {
                'code': e['code'] as String,
                'name': e['name'] as String,
              })
          .toList();
      _cachedLocalesManifest = list;
      return list;
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'EmojiService',
          'Failed to load locales manifest: $e');
      // Hard fallback: return English only so the dropdown is never empty
      return [
        {'code': 'auto', 'name': 'Auto (System Language)'},
        {'code': 'en', 'name': 'English'},
      ];
    }
  }



  /// Builds O(1) lookup tables, base emoji list, variations map, and inverted search index
  void _buildIndexes([String? targetLocaleOverride]) {
    _groupIndex.clear();
    _glyphIndex = {};
    _unicodeIndex.clear();
    _unicodeToIndex.clear();
    _baseEmojis = [];
    _variationsIndex.clear();

    final activeLocale = targetLocaleOverride ?? _currentLanguageLocale ?? activeSearchLocale;
    final localeMap = <String, List<int>>{};
    _multilingualSearchIndex[activeLocale] = localeMap;

    for (int i = 0; i < _emojis.length; i++) {
      final emoji = _emojis[i];
      _glyphIndex[emoji.glyph] = emoji;
      _unicodeIndex[emoji.unicode] = emoji;
      _unicodeToIndex[emoji.unicode] = i;

      // Group / Category Index
      final groupKey = emoji.group.toLowerCase();
      _groupIndex.putIfAbsent(groupKey, () => []).add(emoji);

      // Base Emojis vs. Variations
      if (emoji.parentUnicode == null) {
        _baseEmojis.add(emoji);
      } else {
        _variationsIndex.putIfAbsent(emoji.parentUnicode!, () => []).add(emoji);
      }

      if (emoji.group == 'Custom Stickers') {
        // Index custom stickers under activeLocale
        for (final kw in emoji.keywords) {
          final cleanKw = kw.toLowerCase().trim();
          if (cleanKw.isNotEmpty) {
            localeMap.putIfAbsent(cleanKw, () => []).add(i);
          }
        }
        continue;
      }

      // Build Inverted Search Index for active locale
      // 1. Index all keywords
      for (final kw in emoji.keywords) {
        final cleanKw = kw.toLowerCase().trim();
        if (cleanKw.isNotEmpty) {
          localeMap.putIfAbsent(cleanKw, () => []).add(i);
        }
      }

      // 2. Index words from localized name as keywords
      final cleanName = emoji.name.toLowerCase().trim();
      if (cleanName.isNotEmpty) {
        // Index the full name
        localeMap.putIfAbsent(cleanName, () => []).add(i);
        
        // Index individual words in the name
        final words = cleanName.split(RegExp(r'[\s:,\-_]'));
        for (final w in words) {
          final cleanW = w.trim();
          if (cleanW.length > 1) {
            localeMap.putIfAbsent(cleanW, () => []).add(i);
          }
        }
      }
    }

    // Maintain a sorted array of dictionary keys per locale for O(log N) prefix lookups.
    _sortedKeywordKeys[activeLocale] = localeMap.keys.toList()..sort();
  }

  /// Get the active search language locale.
  /// Reads manual override from settings, falling back to system locale or English.
  String get activeSearchLocale {
    if (SettingsService.instance.isInitialized) {
      try {
        final override = SettingsService.instance.emojiSearchLanguage;
        if (override != 'auto' && override.isNotEmpty) {
          return resolveCanonicalLocaleCode(override);
        }
      } catch (e) {
        LoggerService.instance.log(LogLevel.debug, 'EmojiService',
            'Failed to read emojiSearchLanguage setting: $e');
      }
    }
    
    if (kIsWeb) {
      try {
        final webTag = PlatformDispatcher.instance.locale.toLanguageTag();
        return resolveCanonicalLocaleCode(webTag);
      } catch (_) {
        return 'en';
      }
    }
    try {
      return resolveCanonicalLocaleCode(Platform.localeName);
    } catch (e) {
      LoggerService.instance.log(LogLevel.warning, 'EmojiService',
          'Failed to read system locale: $e');
      return 'en';
    }
  }

  /// Dynamically loads and indexes an additional CLDR language file (`assets/emojis/langs/<locale>.json`)
  /// on-demand into [_multilingualSearchIndex] without overriding active state.
  Future<void> ensureLocaleLoaded(String locale) async {
    final cleanLocale = resolveCanonicalLocaleCode(locale);
    if (cleanLocale.isEmpty || _multilingualSearchIndex.containsKey(cleanLocale)) {
      return;
    }
    if (_emojis.isEmpty) return;

    try {
      String jsonStr;
      try {
        jsonStr = await _loadEmojiAssetString('langs/$cleanLocale.json');
      } catch (_) {
        final baseLocale = cleanLocale.split('-').first.toLowerCase();
        jsonStr = await _loadEmojiAssetString('langs/$baseLocale.json');
      }
      final Map<String, dynamic> langMap = json.decode(jsonStr) as Map<String, dynamic>;

      final localeMap = <String, List<int>>{};
      for (final entry in langMap.entries) {
        final unicode = entry.key;
        final idx = _unicodeToIndex[unicode];
        if (idx == null) continue;

        final data = entry.value as Map<String, dynamic>?;
        if (data == null) continue;

        final nm = (data['nm'] as String? ?? '').toLowerCase().trim();
        if (nm.isNotEmpty) {
          localeMap.putIfAbsent(nm, () => []).add(idx);
          final words = nm.split(RegExp(r'[\s:,\-_]'));
          for (final w in words) {
            final cw = w.trim();
            if (cw.length > 1) {
              localeMap.putIfAbsent(cw, () => []).add(idx);
            }
          }
        }

        final kwList = (data['kw'] is List) ? (data['kw'] as List<dynamic>) : null;
        if (kwList != null) {
          for (final kw in kwList) {
            final ckw = (kw as String).toLowerCase().trim();
            if (ckw.isNotEmpty) {
              localeMap.putIfAbsent(ckw, () => []).add(idx);
            }
          }
        }
      }

      _multilingualSearchIndex[cleanLocale] = localeMap;
      _sortedKeywordKeys[cleanLocale] = localeMap.keys.toList()..sort();
      LoggerService.instance.log(LogLevel.info, 'EmojiService',
          'Indexed CLDR locale "$cleanLocale" (${localeMap.length} keywords).');
    } catch (e) {
      LoggerService.instance.log(LogLevel.warning, 'EmojiService',
          'Could not load CLDR locale "$cleanLocale": $e');
    }
  }

  /// Search emojis by keyword query using the comprehensive multilingual inverted search index.
  /// Supports exact, lemmatized, reverse prefix, and autocomplete matching across 150+ CLDR world languages.
  List<EmojiModel> search(String query, {String? locale, int limit = 50, bool filterIneligible = false}) {
    if (_emojis.isEmpty) return const [];
    final cleanQuery = query.toLowerCase().trim();
    if (cleanQuery.isEmpty) return const [];

    final Set<EmojiModel> results = {};

    // 1. Direct glyph match (e.g. pasted emoji)
    final directMatch = findByGlyph(cleanQuery);
    if (directMatch != null) {
      if (!filterIneligible || !kIneligibleAutoGlyphs.contains(directMatch.glyph)) {
        results.add(directMatch);
      }
    }

    // 2. Query lemmatization / stemming variants (plural, gerund, past tense)
    final queryVariants = <String>[cleanQuery];
    if (cleanQuery.endsWith('ies') && cleanQuery.length > 3) {
      queryVariants.add('${cleanQuery.substring(0, cleanQuery.length - 3)}y');
    } else if (cleanQuery.endsWith('es') && cleanQuery.length > 3) {
      queryVariants.add(cleanQuery.substring(0, cleanQuery.length - 2));
    } else if (cleanQuery.endsWith('s') && cleanQuery.length > 2 && !cleanQuery.endsWith('ss')) {
      queryVariants.add(cleanQuery.substring(0, cleanQuery.length - 1));
    }
    if (cleanQuery.endsWith('ing') && cleanQuery.length > 4) {
      queryVariants.add(cleanQuery.substring(0, cleanQuery.length - 3));
      queryVariants.add('${cleanQuery.substring(0, cleanQuery.length - 3)}e');
    }
    if (cleanQuery.endsWith('ed') && cleanQuery.length > 3) {
      queryVariants.add(cleanQuery.substring(0, cleanQuery.length - 2));
      queryVariants.add(cleanQuery.substring(0, cleanQuery.length - 1));
    }

    // Helper to query a specific locale index
    void searchInLocale(Map<String, List<int>> locIdx, String locKey) {
      // Exact matches for original query and all lemmatized stems
      for (final qv in queryVariants) {
        final exactMatches = locIdx[qv];
        if (exactMatches != null) {
          for (final idx in exactMatches) {
            if (idx >= 0 && idx < _emojis.length) {
              final model = _emojis[idx];
              if (!filterIneligible || !kIneligibleAutoGlyphs.contains(model.glyph)) {
                results.add(model);
              }
            }
          }
        }
        if (results.length >= limit) return;
      }

      // Autocomplete forward prefix binary search (only for queries >= 4 chars to prevent short-word collisions)
      if (results.length < limit && cleanQuery.length >= 4) {
        final sortedKeys = _sortedKeywordKeys[locKey] ?? const <String>[];
        if (sortedKeys.isNotEmpty) {
          int low = 0, high = sortedKeys.length - 1, first = -1;
          while (low <= high) {
            final mid = low + ((high - low) >> 1);
            if (sortedKeys[mid].compareTo(cleanQuery) >= 0) {
              first = mid;
              high = mid - 1;
            } else {
              low = mid + 1;
            }
          }
          if (first >= 0) {
            for (int k = first; k < sortedKeys.length; k++) {
              final keyword = sortedKeys[k];
              if (!keyword.startsWith(cleanQuery)) break;
              if (keyword == cleanQuery) continue;
              final matches = locIdx[keyword];
              if (matches != null) {
                for (final idx in matches) {
                  if (idx >= 0 && idx < _emojis.length) {
                    final model = _emojis[idx];
                    if (!filterIneligible || !kIneligibleAutoGlyphs.contains(model.glyph)) {
                      results.add(model);
                    }
                  }
                }
              }
              if (results.length >= limit) break;
            }
          }
        }
      }
    }

    // Determine target locale
    final rawTarget = locale ?? activeSearchLocale;
    final targetLocale = resolveCanonicalLocaleCode(rawTarget);
    var localeIndex = _multilingualSearchIndex[targetLocale] ??
        _multilingualSearchIndex[targetLocale.split('-').first.toLowerCase()];
    var effectiveLocale = targetLocale;
    if (localeIndex == null && _multilingualSearchIndex.isNotEmpty) {
      final firstEntry = _multilingualSearchIndex.entries.first;
      effectiveLocale = firstEntry.key;
      localeIndex = firstEntry.value;
    }

    if (localeIndex != null) {
      searchInLocale(localeIndex, effectiveLocale);
    }

    // Universal fallback: if target language yielded few or no results, query English CLDR index
    if (results.length < limit && effectiveLocale != 'en') {
      final enIndex = _multilingualSearchIndex['en'];
      if (enIndex != null) {
        searchInLocale(enIndex, 'en');
      }
    }

    // Global multi-locale search: search across all other loaded CLDR languages (only for queries >= 4 chars)
    if (results.length < limit && cleanQuery.length >= 4) {
      for (final entry in _multilingualSearchIndex.entries) {
        if (entry.key == effectiveLocale || entry.key == 'en') continue;
        searchInLocale(entry.value, entry.key);
        if (results.length >= limit) break;
      }
    }

    // Substring check on localized names (only for queries >= 4 chars)
    if (results.length < limit && cleanQuery.length >= 4) {
      for (final emoji in _emojis) {
        final nameInLang = emoji.name;
        if (nameInLang.contains(cleanQuery)) {
          results.add(emoji);
        }
        if (results.length >= limit) break;
      }
    }

    return results.toList();
  }

  /// Get all emojis in a group (e.g. 'activities', 'smileys & emotion')
  List<EmojiModel> getByGroup(String group) {
    final groupKey = group.toLowerCase().trim();
    return _groupIndex[groupKey] ?? const [];
  }

  /// Get variations for a given base emoji
  List<EmojiModel> getVariations(EmojiModel emoji) {
    return _variationsIndex[emoji.unicode] ?? const [];
  }

  static String _mapPackIdToFolderStatic(String packId) {
    if (packId == 'googleAnimated') return p.join('google_noto_emojis_animated_pack', '512x512');
    if (packId == 'googleNonAnimated') return p.join('google_noto_emojis_non_animated_pack', '512x512');
    if (packId == 'microsoftAnimated') return p.join('microsoft_fluentui_emoji_animated_pack', '256x256');
    if (packId == 'microsoftNonAnimated') return p.join('microsoft_fluentui_emoji_non_animated_pack', '256x256');
    if (packId == 'openmoji') return p.join('openmoji_non_animated_pack', '618x618');
    return packId;
  }

  String _mapPackIdToFolder(String packId) => _mapPackIdToFolderStatic(packId);

  /// Resolves the absolute disk path of the emoji based on pack selection
  EmojiAsset? getAssetPath(EmojiModel emoji, String packId) {
    if (emoji.group == 'Custom Stickers') {
      return EmojiAsset(
        packId: 'custom',
        filename: emoji.styles['custom'] ?? '',
        absolutePath: emoji.glyph,
      );
    }
    if (_assetsBaseDirectory == null) return null;

    var filename = emoji.styles[packId];
    if (filename == null || filename.isEmpty) {
      final isAnimated = packId.contains('Animated');
      final ext = isAnimated ? 'webp' : 'png';
      final unicode = emoji.unicode;
      
      final candidates = [
        '$unicode.$ext', 'emoji_u$unicode.$ext', '$unicode.png', '$unicode.gif',
        if (unicode.contains('-fe0f')) '${unicode.replaceAll('-fe0f', '')}.$ext',
        if (unicode.contains('-fe0f')) 'emoji_u${unicode.replaceAll('-fe0f', '')}.$ext',
      ];
      
      final fileMap = _existingPackFiles[packId];
      if (fileMap != null) {
        for (final cand in candidates) {
          if (fileMap.containsKey(cand.toLowerCase())) {
            filename = cand;
            break;
          }
        }
      }
      filename ??= '$unicode.$ext'; // default fallback
    }

    final folderName = _mapPackIdToFolder(packId);
    final cleanFilename = p.basename(filename);

    // Look up the relative subpath (e.g. 'Smileys & Emotion/1f600.png') from the scan cache.
    // This handles the category-subfolder layout introduced after the emoji reorganization.
    final fileMap = _existingPackFiles[packId];
    var relSubPath = fileMap?[cleanFilename.toLowerCase()];
    if (relSubPath == null && fileMap != null) {
      final nameWithoutExt = p.basenameWithoutExtension(cleanFilename).toLowerCase();
      relSubPath = fileMap['$nameWithoutExt.png'] ??
          fileMap['$nameWithoutExt.gif'] ??
          fileMap['$nameWithoutExt.webp'];
    }

    String targetPath;
    if (relSubPath != null) {
      // Found in scan: use the exact relative subpath (includes category folder)
      targetPath = p.join(_assetsBaseDirectory!, folderName, relSubPath);
    } else {
      // Not in scan cache: fall back to flat path (handles test environments and
      // packs that are not yet organised into category subfolders)
      targetPath = p.join(_assetsBaseDirectory!, folderName, cleanFilename);
      // Secondary fallback: raw packId folder (for test environments)
      final mappedDir = Directory(p.join(_assetsBaseDirectory!, folderName));
      if (!mappedDir.existsSync()) {
        targetPath = p.join(_assetsBaseDirectory!, packId, cleanFilename);
      }
    }

    return EmojiAsset(
      packId: packId,
      filename: cleanFilename,
      absolutePath: targetPath,
    );
  }

  static Future<List<EmojiModel>> _scanCustomStickersIsolate(String directoryPath) async {
    final List<EmojiModel> customEmojis = [];
    final dir = Directory(directoryPath);
    if (!dir.existsSync()) {
      try {
        dir.createSync(recursive: true);
      } catch (e) {
        LoggerService.instance.log(LogLevel.warning, 'EmojiService',
            'Failed to create stickers directory: $e');
      }
      return customEmojis;
    }
    
    try {
      final entities = dir.listSync(recursive: true);
      for (final entity in entities) {
        if (entity is File) {
          final ext = p.extension(entity.path).toLowerCase();
          if (ext == '.png' || ext == '.jpg' || ext == '.jpeg' || ext == '.webp' || ext == '.gif') {
            final filename = p.basename(entity.path);
            final nameWithoutExt = p.basenameWithoutExtension(entity.path);
            
            customEmojis.add(EmojiModel(
              unicode: '',
              glyph: entity.path,
              name: nameWithoutExt.toLowerCase(),
              keywords: [nameWithoutExt.toLowerCase(), 'custom', 'sticker'],
              group: 'Custom Stickers',
              styles: {for (final p in ['googleAnimated', 'googleNonAnimated', 'microsoftAnimated', 'microsoftNonAnimated', 'openmoji', 'custom']) p: filename},
              shortcodes: [nameWithoutExt.toLowerCase()],
              parentUnicode: null,
            ));
          }
        }
      }
    } catch (e) {
      LoggerService.instance.log(LogLevel.warning, 'EmojiService',
          'Failed to scan custom stickers: $e');
    }
    return customEmojis;
  }

  /// Scans the local user stickers folder and registers png/jpg/gif assets as searchable EmojiModels.
  /// Also checks optional secondary directories (e.g. bundled assets/custom_stickers) and copies
  /// missing starter stickers over if primary directory is accessible.
  Future<void> scanCustomStickers(String directoryPath, {String? secondaryDirectory}) async {
    LoggerService.instance.log(LogLevel.info, 'EmojiService', 'Scanning custom stickers in background: $directoryPath');
    try {
      final dirsToScan = <String>[directoryPath];
      if (secondaryDirectory != null && secondaryDirectory.isNotEmpty && secondaryDirectory != directoryPath) {
        final secDir = Directory(secondaryDirectory);
        if (secDir.existsSync()) {
          dirsToScan.add(secondaryDirectory);
          // If primary exists, copy over any bundled starter stickers not yet in primary
          final primDir = Directory(directoryPath);
          if (primDir.existsSync()) {
            try {
              for (final entity in secDir.listSync()) {
                if (entity is File && !p.basename(entity.path).startsWith('.')) {
                  final dest = File(p.join(directoryPath, p.basename(entity.path)));
                  if (!dest.existsSync()) {
                    entity.copySync(dest.path);
                  }
                }
              }
            } catch (e) {
              LoggerService.instance.log(LogLevel.warning, 'EmojiService', 'Could not copy starter stickers: $e');
            }
          }
        }
      }

      final combined = <EmojiModel>[];
      for (final dir in dirsToScan) {
        final result = await compute(_scanCustomStickersIsolate, dir);
        combined.addAll(result);
      }
      
      _emojis.removeWhere((e) => e.group == 'Custom Stickers');
      final existingGlyphs = _emojis.map((e) => e.glyph).toSet();
      
      for (final model in combined) {
        if (!existingGlyphs.contains(model.glyph)) {
          _emojis.add(model);
          existingGlyphs.add(model.glyph);
        }
      }

      _buildIndexes();
      LoggerService.instance.log(LogLevel.info, 'EmojiService', 'Registered custom stickers. Total emojis registered: ${_emojis.length}');
    } catch (e, stackTrace) {
      LoggerService.instance.log(LogLevel.error, 'EmojiService', 'Failed to scan custom stickers: $e', stackTrace: stackTrace);
    }
  }

  /// Resolves a sticker glyph or path string to a valid, existing absolute file path.
  /// Checks direct path, normalized path, and lookup in customStickersDir / bundled assets.
  /// Returns null if the file cannot be located on disk or on web.
  static String? resolveStickerPath(String? glyph) {
    if (kIsWeb || glyph == null || glyph.isEmpty) return null;
    try {
      final direct = File(glyph);
      if (direct.existsSync()) return direct.path;
      final norm = File(p.normalize(glyph));
      if (norm.existsSync()) return norm.path;

      final baseName = p.basename(glyph);
      if (AssetPathService.instance.isInitialized) {
        final inCustom = File(p.join(AssetPathService.instance.customStickersDir, baseName));
        if (inCustom.existsSync()) return inCustom.path;
        final inAssetsRoot = File(p.join(AssetPathService.instance.assetsRoot, 'custom_stickers', baseName));
        if (inAssetsRoot.existsSync()) return inAssetsRoot.path;
      }
      final bundled = File(p.join(Directory.current.path, 'assets', 'custom_stickers', baseName));
      if (bundled.existsSync()) return bundled.path;
    } catch (e) {
      LoggerService.instance.debug('EmojiService: resolveStickerPath failed: $e');
    }
    return null;
  }
}
