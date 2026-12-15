// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Word Panel Emoji & Auto-SFX Enrichment Engine
// Module:      apps/capstudio_app/lib/features/editor/word_panel/word_panel_enrichment.dart
// Purpose:     Multilingual (English + Hindi/Hinglish) offline/AI Custom Emoji
//              matcher and deterministic round-robin Auto-Fill Sounds planner.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  Zero hardcoded OS paths; zero network dependencies; deterministic.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import '../editor_studio_controller.dart';

/// Offline / AI-suggested custom emoji or UHD sticker option.
class CustomEmojiOption {
  /// Creates a custom emoji option.
  const CustomEmojiOption({
    required this.symbol,
    required this.label,
    required this.keywords,
    required this.packName,
  });

  final String symbol;
  final String label;
  final List<String> keywords;
  final String packName;
}

/// Multilingual (English + Hindi/Hinglish) offline + AI custom emoji matcher.
class CustomEmojiCatalog {
  const CustomEmojiCatalog._();

  static const List<CustomEmojiOption> entries = <CustomEmojiOption>[
    CustomEmojiOption(
      symbol: '🚀',
      label: 'Launch Rocket',
      keywords: <String>['rocket', 'launch', 'build', 'grow', 'tezi', 'viral'],
      packName: '3D Glossy UHD',
    ),
    CustomEmojiOption(
      symbol: '🔥',
      label: 'Viral Flame',
      keywords: <String>['fire', 'hot', 'viral', 'aag', 'trend', 'dhamaka'],
      packName: '3D Glossy UHD',
    ),
    CustomEmojiOption(
      symbol: '⚡',
      label: 'Fast Bolt',
      keywords: <String>['fast', 'bolt', 'speed', 'kinetic', 'bijli', 'quick'],
      packName: 'Neon Cyber UHD',
    ),
    CustomEmojiOption(
      symbol: '🎬',
      label: 'Studio Clapper',
      keywords: <String>['video', 'film', 'studio', 'caption', 'edit', 'cut'],
      packName: 'Creator Studio UHD',
    ),
    CustomEmojiOption(
      symbol: '💡',
      label: 'Idea Bulb',
      keywords: <String>['idea', 'tip', 'trick', 'secret', 'soch', 'smart'],
      packName: 'Creator Studio UHD',
    ),
    CustomEmojiOption(
      symbol: '💰',
      label: 'Revenue Bag',
      keywords: <String>['money', 'paisa', 'income', 'profit', 'growth', 'roi'],
      packName: 'Finance Pro UHD',
    ),
    CustomEmojiOption(
      symbol: '🎯',
      label: 'Target Hit',
      keywords: <String>['goal', 'focus', 'target', 'nishana', 'hook', 'win'],
      packName: 'Creator Studio UHD',
    ),
    CustomEmojiOption(
      symbol: '✨',
      label: 'Magic Spark',
      keywords: <String>['magic', 'ai', 'spark', 'clean', 'chamak', 'pro'],
      packName: '3D Glossy UHD',
    ),
  ];

  /// Searches [entries] by English or Hindi/Hinglish keyword, ranked by hits.
  static List<CustomEmojiOption> search(String query) {
    final String q = query.trim().toLowerCase();
    if (q.isEmpty) {
      return entries;
    }
    final List<String> tokens = q
        .split(RegExp(r'\s+'))
        .where((String t) => t.isNotEmpty)
        .toList();
    final List<(int, CustomEmojiOption)> scored = <(int, CustomEmojiOption)>[];
    for (final CustomEmojiOption item in entries) {
      int hits = 0;
      if (item.label.toLowerCase().contains(q) || item.symbol.contains(q)) {
        hits += 2;
      }
      for (final String token in tokens) {
        if (item.keywords.any((String kw) => kw == token)) {
          hits += 3;
        } else if (item.keywords
            .any((String kw) => kw.contains(token) || token.contains(kw))) {
          hits += 1;
        }
      }
      if (hits > 0) {
        scored.add((hits, item));
      }
    }
    scored.sort((a, b) => b.$1.compareTo(a.$1));
    return scored.map((e) => e.$2).toList(growable: false);
  }

  /// Generates a deterministic AI custom emoji suggestion for a user prompt.
  static CustomEmojiOption synthesizeFromPrompt(String prompt) {
    final String clean = prompt.trim();
    if (clean.isEmpty) {
      return entries.last;
    }
    final List<CustomEmojiOption> matches = search(clean);
    if (matches.isNotEmpty) {
      return CustomEmojiOption(
        symbol: matches.first.symbol,
        label: 'AI: ${clean.length > 24 ? clean.substring(0, 24) : clean}',
        keywords: matches.first.keywords,
        packName: 'AI Custom Sticker',
      );
    }
    final int idx = clean.codeUnits.fold<int>(0, (int a, int b) => a + b) %
        entries.length;
    return CustomEmojiOption(
      symbol: entries[idx].symbol,
      label: 'AI: ${clean.length > 24 ? clean.substring(0, 24) : clean}',
      keywords: <String>[clean.toLowerCase()],
      packName: 'AI Custom Sticker',
    );
  }
}

/// Curated Auto-Fill Sounds presets for Captiono-style kinetic word SFX.
enum AutoFillSfxPreset { viralPop, cinematicImpact, typewriterClick, minimalClean }

/// Deterministic round-robin Auto-Fill Sounds assignment engine.
class AutoFillSoundsPlanner {
  const AutoFillSoundsPlanner._();

  static const Map<AutoFillSfxPreset, List<String>> _pools =
      <AutoFillSfxPreset, List<String>>{
    AutoFillSfxPreset.viralPop: <String>[
      'Soft Pop',
      'Pop Crisp',
      'Whoosh Soft',
      'Spark Chime',
    ],
    AutoFillSfxPreset.cinematicImpact: <String>[
      'Impact Boom',
      'Sub Drop',
      'Riser Hit',
      'Whoosh Deep',
    ],
    AutoFillSfxPreset.typewriterClick: <String>[
      'Key Click A',
      'Key Click B',
      'Mechanical Tap',
      'Carriage Bell',
    ],
    AutoFillSfxPreset.minimalClean: <String>[
      'Subtle Tick',
      'Air Swish',
      'Soft Ping',
    ],
  };

  /// Display label for [preset].
  static String labelFor(AutoFillSfxPreset preset) {
    switch (preset) {
      case AutoFillSfxPreset.viralPop:
        return 'Viral Pop';
      case AutoFillSfxPreset.cinematicImpact:
        return 'Cinematic Impact';
      case AutoFillSfxPreset.typewriterClick:
        return 'Typewriter Click';
      case AutoFillSfxPreset.minimalClean:
        return 'Minimal Clean';
    }
  }

  /// Plans non-repeating round-robin SFX cues for [words] at [density] (0.25–1.0).
  static Map<String, String> planForWords(
    List<CaptionWord> words, {
    required AutoFillSfxPreset preset,
    double density = 1.0,
  }) {
    if (words.isEmpty) {
      return const <String, String>{};
    }
    final double clampedDensity = density.clamp(0.25, 1.0);
    final int stride = clampedDensity >= 0.9
        ? 1
        : (clampedDensity >= 0.5 ? 2 : 3);
    final List<String> pool = _pools[preset] ?? _pools[AutoFillSfxPreset.viralPop]!;
    final Map<String, String> plan = <String, String>{};
    int poolIdx = 0;

    for (int i = 0; i < words.length; i++) {
      final CaptionWord word = words[i];
      if (i % stride == 0 && word.text.trim().length > 1) {
        plan[word.id] = pool[poolIdx % pool.length];
        poolIdx++;
      } else {
        plan[word.id] = '';
      }
    }
    return plan;
  }
}
