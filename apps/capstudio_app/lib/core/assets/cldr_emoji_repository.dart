// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

/// Metadata for one of the 153 supported CLDR emoji locales.
class CldrLocaleInfo {
  const CldrLocaleInfo({required this.code, required this.name});

  final String code;
  final String name;

  factory CldrLocaleInfo.fromJson(Map<String, dynamic> json) {
    return CldrLocaleInfo(
      code: json['code'] as String? ?? '',
      name: json['name'] as String? ?? '',
    );
  }
}

/// Ranked offline CLDR emoji search hit.
class CldrEmojiMatch {
  const CldrEmojiMatch({
    required this.codepoint,
    required this.glyph,
    required this.name,
    required this.keywords,
    required this.score,
  });

  final String codepoint;
  final String glyph;
  final String name;
  final List<String> keywords;
  final int score;
}

/// Offline 153-language CLDR split emoji repository backed by gzipped JSON assets.
class CldrEmojiRepository {
  CldrEmojiRepository({required this.byteLoader});

  final Future<Uint8List?> Function(String assetPath) byteLoader;

  List<CldrLocaleInfo>? _localesCache;
  final Map<String, Map<String, _CldrRawEntry>> _langCache = {};

  /// Creates a filesystem-backed repository rooted at [appRoot] (for CLI/tests/desktop).
  factory CldrEmojiRepository.fromDirectory(Directory appRoot) {
    return CldrEmojiRepository(
      byteLoader: (assetPath) async {
        final file = File('${appRoot.path}/$assetPath');
        if (!await file.exists()) return null;
        return file.readAsBytes();
      },
    );
  }

  /// Loads and caches all 153 CLDR locales from `assets/emojis/locales_manifest.json`.
  Future<List<CldrLocaleInfo>> loadLocales() async {
    if (_localesCache != null) return _localesCache!;
    final bytes = await byteLoader('assets/emojis/locales_manifest.json');
    if (bytes == null) return const [];
    final decoded = jsonDecode(utf8.decode(bytes)) as List<dynamic>;
    _localesCache = decoded
        .whereType<Map<String, dynamic>>()
        .map(CldrLocaleInfo.fromJson)
        .where((l) => l.code.isNotEmpty)
        .toList(growable: false);
    return _localesCache!;
  }

  /// Searches emojis in [localeCode] (e.g. `'en'`, `'hi'`, `'ar'`, `'ja'`).
  Future<List<CldrEmojiMatch>> search(
    String query, {
    String localeCode = 'en',
    int limit = 12,
  }) async {
    final normalized = query.trim().toLowerCase();
    if (normalized.isEmpty || limit <= 0) return const [];

    final table = await _loadLocaleTable(localeCode);
    if (table.isEmpty) return const [];

    final matches = <CldrEmojiMatch>[];
    table.forEach((codepoint, entry) {
      var score = 0;
      final nm = entry.name.toLowerCase();
      if (nm == normalized) {
        score = 100;
      } else if (nm.startsWith(normalized)) {
        score = 80;
      } else if (nm.contains(normalized)) {
        score = 60;
      }

      for (final kw in entry.keywords) {
        final lkw = kw.toLowerCase();
        if (lkw == normalized) {
          score = score < 95 ? 95 : score;
        } else if (lkw.startsWith(normalized)) {
          score = score < 70 ? 70 : score;
        } else if (lkw.contains(normalized)) {
          score = score < 45 ? 45 : score;
        }
      }

      if (score > 0) {
        matches.add(CldrEmojiMatch(
          codepoint: codepoint,
          glyph: codepointToGlyph(codepoint),
          name: entry.name,
          keywords: entry.keywords,
          score: score,
        ));
      }
    });

    matches.sort((a, b) {
      final byScore = b.score.compareTo(a.score);
      return byScore != 0 ? byScore : a.name.length.compareTo(b.name.length);
    });
    return matches.take(limit).toList(growable: false);
  }

  /// Converts a hyphen-delimited hex CLDR codepoint string (e.g. `1f525`) into Unicode text.
  static String codepointToGlyph(String codepoint) {
    final runes = <int>[];
    for (final hex in codepoint.split('-')) {
      final parsed = int.tryParse(hex, radix: 16);
      if (parsed != null) runes.add(parsed);
    }
    return String.fromCharCodes(runes);
  }

  Future<Map<String, _CldrRawEntry>> _loadLocaleTable(String localeCode) async {
    final safeCode = localeCode.replaceAll(RegExp(r'[^a-zA-Z0-9_\-]'), '');
    if (safeCode.isEmpty) return const {};
    if (_langCache.containsKey(safeCode)) return _langCache[safeCode]!;

    final gzBytes = await byteLoader('assets/emojis/langs/$safeCode.json.gz');
    if (gzBytes == null) return const {};

    final jsonBytes = gzip.decode(gzBytes);
    final decoded = jsonDecode(utf8.decode(jsonBytes)) as Map<String, dynamic>;
    final parsed = <String, _CldrRawEntry>{};
    decoded.forEach((codepoint, raw) {
      if (raw is Map<String, dynamic>) {
        final name = raw['nm'] as String? ?? '';
        final rawKw = raw['kw'] as List<dynamic>? ?? const [];
        parsed[codepoint] = _CldrRawEntry(
          name: name,
          keywords: rawKw.whereType<String>().toList(growable: false),
        );
      }
    });
    _langCache[safeCode] = parsed;
    return parsed;
  }
}

class _CldrRawEntry {
  const _CldrRawEntry({required this.name, required this.keywords});

  final String name;
  final List<String> keywords;
}
