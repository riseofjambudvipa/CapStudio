// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Live Rust AI Semantic Emoji & Permissive TTS Viseme FFI Bridge
// Module:      apps/capstudio_app/lib/features/editor/word_panel/ai_emoji_tts_ffi_bridge.dart
// Purpose:     Wires Rust C-ABI `capstudio_semantic_emoji_json` (Hinglish idiom
//              + Tier-2 semantic cosine emoji matching) and `capstudio_tts_viseme_json`
//              (permissive English/Hinglish G2P + 60fps Preston-Blair viseme lip-sync
//              with <150 MiB TTS RAM guard) with fail-closed offline fallback.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  Zero GPL backends (blocks espeak-ng/piper-tts/loqui); fail-closed.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import '../../../core/ffi/capstudio_engine_service.dart';
import 'word_panel_enrichment.dart';

/// A single matched emoji suggestion returned by Rust or offline fallback.
class SemanticEmojiHit {
  const SemanticEmojiHit({
    required this.shortcode,
    required this.emoji,
    required this.packId,
    required this.score,
  });

  final String shortcode;
  final String emoji;
  final String packId;
  final double score;
}

/// Result of a Rust `capstudio_semantic_emoji_json` or offline lookup.
class SemanticEmojiFfiResult {
  const SemanticEmojiFfiResult({
    required this.tier,
    required this.idiomCount,
    required this.hits,
    required this.usedLiveFfi,
    required this.statusLabel,
  });

  final String tier;
  final int idiomCount;
  final List<SemanticEmojiHit> hits;
  final bool usedLiveFfi;
  final String statusLabel;
}

/// A single 60fps Preston-Blair viseme keyframe for lip-sync preview.
class VisemeFrameSample {
  const VisemeFrameSample({
    required this.frameIndex,
    required this.timestampMs,
    required this.viseme,
    required this.weight,
  });

  final int frameIndex;
  final int timestampMs;
  final String viseme;
  final double weight;
}

/// Result of a Rust `capstudio_tts_viseme_json` or offline G2P viseme run.
class TtsVisemeFfiResult {
  const TtsVisemeFfiResult({
    required this.lexiconSize,
    required this.ttsRamCapMib,
    required this.phonemeCount,
    required this.visemeFrameCount,
    required this.visemes,
    required this.usedLiveFfi,
    required this.statusLabel,
    this.rejected = false,
  });

  final int lexiconSize;
  final int ttsRamCapMib;
  final int phonemeCount;
  final int visemeFrameCount;
  final List<VisemeFrameSample> visemes;
  final bool usedLiveFfi;
  final String statusLabel;
  final bool rejected;
}

/// Bridge connecting WordPanel UI controls to live Rust AI Emoji & TTS FFI.
class AiEmojiTtsFfiBridge {
  const AiEmojiTtsFfiBridge._();

  static const Set<String> _bannedGplBackends = <String>{
    'espeak',
    'espeak-ng',
    'piper',
    'piper-tts',
    'loqui',
  };

  static const Map<String, String> _shortcodeToGlyph = <String, String>{
    'fire': '🔥',
    'rocket': '🚀',
    'money_bag': '💰',
    'money': '💰',
    'paisa': '💰',
    'sparkles': '✨',
    'party_popper': '🎉',
    'mind_blown': '🤯',
    'clap': '👏',
    '100': '💯',
    'heart_eyes': '😍',
    'laughing': '😂',
    'trophy': '🏆',
    'warning': '⚠️',
    'light_bulb': '💡',
    'camera': '🎬',
    'music': '🎵',
    'bolt': '⚡',
    'star': '⭐',
  };

  static const List<Map<String, Object?>> _curatedEmbeddings =
      <Map<String, Object?>>[
    <String, Object?>{
      'shortcode': ':fire:',
      'pack_id': 'uhd_creator_pack',
      'vector': <double>[0.95, 0.20, 0.10, 0.05],
    },
    <String, Object?>{
      'shortcode': ':rocket:',
      'pack_id': 'uhd_creator_pack',
      'vector': <double>[0.20, 0.95, 0.15, 0.05],
    },
    <String, Object?>{
      'shortcode': ':money_bag:',
      'pack_id': 'uhd_creator_pack',
      'vector': <double>[0.10, 0.15, 0.96, 0.10],
    },
    <String, Object?>{
      'shortcode': ':sparkles:',
      'pack_id': 'uhd_creator_pack',
      'vector': <double>[0.10, 0.10, 0.15, 0.95],
    },
  ];

  /// Maps a Rust emoji shortcode (e.g. `:fire:` or `money_bag`) to a Unicode glyph.
  static String glyphForShortcode(String shortcode) {
    final String normalized = shortcode
        .trim()
        .toLowerCase()
        .replaceAll(':', '')
        .replaceAll('-', '_');
    return _shortcodeToGlyph[normalized] ?? '✨';
  }

  /// Derives a lightweight 4-D query vector from caption keywords for Tier-2 cosine fallback.
  static List<double> _queryVectorForCaption(String caption) {
    final String lower = caption.toLowerCase();
    final double energy = (lower.contains('fire') ||
            lower.contains('viral') ||
            lower.contains('mast') ||
            lower.contains('aag'))
        ? 0.95
        : 0.35;
    final double growth = (lower.contains('launch') ||
            lower.contains('fast') ||
            lower.contains('rocket') ||
            lower.contains('studio'))
        ? 0.95
        : 0.30;
    final double finance = (lower.contains('paisa') ||
            lower.contains('money') ||
            lower.contains('profit') ||
            lower.contains('vasool'))
        ? 0.95
        : 0.25;
    final double polish = (lower.contains('magic') ||
            lower.contains('sparkle') ||
            lower.contains('clean') ||
            lower.contains('pro'))
        ? 0.95
        : 0.40;
    return <double>[energy, growth, finance, polish];
  }

  /// Runs live Rust `capstudio_semantic_emoji_json` or falls back deterministically.
  static SemanticEmojiFfiResult matchCaptionEmoji(
    CapStudioEngineService? engine, {
    required String caption,
    int limit = 4,
  }) {
    final String trimmed = caption.trim();
    if (trimmed.isEmpty) {
      return const SemanticEmojiFfiResult(
        tier: 'Empty',
        idiomCount: 0,
        hits: <SemanticEmojiHit>[],
        usedLiveFfi: false,
        statusLabel: 'Caption text required for semantic emoji matching',
      );
    }

    if (engine != null && engine.isNativeLoaded) {
      try {
        final Map<String, Object?> raw = engine.semanticEmoji(<String, Object?>{
          'caption': trimmed,
          'embedding_dim': 4,
          'embeddings': _curatedEmbeddings,
          'query_embedding': _queryVectorForCaption(trimmed),
          'min_cosine_score': 0.50,
          'limit': limit.clamp(1, 8),
          'cloud_fallback_opt_in': false,
        });
        if (raw['ok'] == true) {
          final String tier = (raw['tier'] as String?) ?? 'Tier1Idiom';
          final int idiomCount = (raw['idiom_count'] as num?)?.toInt() ?? 0;
          final List<Object?> rawHits =
              (raw['hits'] as List<Object?>?) ?? const <Object?>[];
          final List<SemanticEmojiHit> hits = <SemanticEmojiHit>[];
          for (final Object? item in rawHits) {
            if (item is Map<Object?, Object?>) {
              final String sc = (item['shortcode'] as String?) ?? ':sparkles:';
              final String pack = (item['pack_id'] as String?) ?? 'builtin';
              final double score = (item['score'] as num?)?.toDouble() ?? 1.0;
              hits.add(
                SemanticEmojiHit(
                  shortcode: sc,
                  emoji: glyphForShortcode(sc),
                  packId: pack,
                  score: score,
                ),
              );
            }
          }
          return SemanticEmojiFfiResult(
            tier: tier,
            idiomCount: idiomCount,
            hits: hits,
            usedLiveFfi: true,
            statusLabel:
                'Rust FFI · $tier · ${hits.length} hits · $idiomCount idioms',
          );
        }
      } catch (_) {
        // Fall through to deterministic offline catalog below.
      }
    }

    final List<CustomEmojiOption> local =
        CustomEmojiCatalog.search(trimmed).take(limit.clamp(1, 8)).toList();
    final List<SemanticEmojiHit> fallbackHits = local.isEmpty
        ? const <SemanticEmojiHit>[
            SemanticEmojiHit(
              shortcode: ':sparkles:',
              emoji: '✨',
              packId: 'offline_catalog',
              score: 0.75,
            ),
          ]
        : local
            .map(
              (CustomEmojiOption e) => SemanticEmojiHit(
                shortcode: ':${e.label.toLowerCase().replaceAll(' ', '_')}:',
                emoji: e.symbol,
                packId: 'offline_catalog',
                score: 0.80,
              ),
            )
            .toList(growable: false);

    return SemanticEmojiFfiResult(
      tier: 'OfflineCatalog',
      idiomCount: 0,
      hits: fallbackHits,
      usedLiveFfi: false,
      statusLabel: 'Offline Fallback · ${fallbackHits.length} local matches',
    );
  }

  /// Runs live Rust `capstudio_tts_viseme_json` with Zero-GPL backend guard.
  static TtsVisemeFfiResult generateTtsVisemes(
    CapStudioEngineService? engine, {
    required String text,
    String language = 'hinglish',
    int totalDurationMs = 1500,
    String? backendId,
  }) {
    final String trimmed = text.trim();
    if (trimmed.isEmpty || totalDurationMs <= 0) {
      return const TtsVisemeFfiResult(
        lexiconSize: 0,
        ttsRamCapMib: 150,
        phonemeCount: 0,
        visemeFrameCount: 0,
        visemes: <VisemeFrameSample>[],
        usedLiveFfi: false,
        statusLabel: 'Rejected: text and positive duration required',
        rejected: true,
      );
    }

    final String? normalizedBackend = backendId?.trim().toLowerCase();
    if (normalizedBackend != null &&
        _bannedGplBackends.contains(normalizedBackend)) {
      if (engine != null && engine.isNativeLoaded) {
        final Map<String, Object?> resp = engine.ttsViseme(<String, Object?>{
          'text': trimmed,
          'language': language,
          'total_duration_ms': totalDurationMs,
          'backend_id': backendId,
        });
        final String err =
            (resp['error'] as String?) ?? 'Banned GPL TTS backend rejected';
        return TtsVisemeFfiResult(
          lexiconSize: 0,
          ttsRamCapMib: 150,
          phonemeCount: 0,
          visemeFrameCount: 0,
          visemes: const <VisemeFrameSample>[],
          usedLiveFfi: true,
          statusLabel: 'Blocked (Zero-GPL): $err',
          rejected: true,
        );
      }
      return TtsVisemeFfiResult(
        lexiconSize: 0,
        ttsRamCapMib: 150,
        phonemeCount: 0,
        visemeFrameCount: 0,
        visemes: const <VisemeFrameSample>[],
        usedLiveFfi: false,
        statusLabel: 'Blocked (Zero-GPL): $backendId is forbidden',
        rejected: true,
      );
    }

    if (engine != null && engine.isNativeLoaded) {
      try {
        final Map<String, Object?> req = <String, Object?>{
          'text': trimmed,
          'language': language,
          'total_duration_ms': totalDurationMs.clamp(200, 60000),
          if (backendId != null && backendId.trim().isNotEmpty)
            'backend_id': backendId.trim(),
        };
        final Map<String, Object?> raw = engine.ttsViseme(req);
        if (raw['ok'] == true) {
          final int lexiconSize = (raw['lexicon_size'] as num?)?.toInt() ?? 0;
          final int ramCap = (raw['tts_ram_cap_mib'] as num?)?.toInt() ?? 150;
          final int phonemes = (raw['phoneme_count'] as num?)?.toInt() ?? 0;
          final int frameCount =
              (raw['viseme_frame_count'] as num?)?.toInt() ?? 0;
          final List<Object?> rawVisemes =
              (raw['visemes'] as List<Object?>?) ?? const <Object?>[];
          final List<VisemeFrameSample> samples = <VisemeFrameSample>[];
          for (final Object? item in rawVisemes.take(24)) {
            if (item is Map<Object?, Object?>) {
              samples.add(
                VisemeFrameSample(
                  frameIndex: (item['frame_index'] as num?)?.toInt() ?? 0,
                  timestampMs: (item['timestamp_ms'] as num?)?.toInt() ?? 0,
                  viseme: (item['viseme'] as String?) ?? 'Rest',
                  weight: (item['weight'] as num?)?.toDouble() ?? 0.0,
                ),
              );
            }
          }
          return TtsVisemeFfiResult(
            lexiconSize: lexiconSize,
            ttsRamCapMib: ramCap,
            phonemeCount: phonemes,
            visemeFrameCount: frameCount,
            visemes: samples,
            usedLiveFfi: true,
            statusLabel:
                'Rust FFI · $phonemes phonemes · $frameCount frames @60fps · <=$ramCap MiB',
          );
        }
        return TtsVisemeFfiResult(
          lexiconSize: 0,
          ttsRamCapMib: 150,
          phonemeCount: 0,
          visemeFrameCount: 0,
          visemes: const <VisemeFrameSample>[],
          usedLiveFfi: true,
          statusLabel:
              'Rejected: ${(raw['error'] as String?) ?? 'invalid G2P input'}',
          rejected: true,
        );
      } catch (_) {
        // Fall through to deterministic offline estimate below.
      }
    }

    final int estFrames = ((totalDurationMs * 60) / 1000).round().clamp(1, 600);
    final int estPhonemes = trimmed.split(RegExp(r'\s+')).length * 3;
    return TtsVisemeFfiResult(
      lexiconSize: 0,
      ttsRamCapMib: 150,
      phonemeCount: estPhonemes,
      visemeFrameCount: estFrames,
      visemes: const <VisemeFrameSample>[
        VisemeFrameSample(
          frameIndex: 0,
          timestampMs: 0,
          viseme: 'Rest',
          weight: 0.0,
        ),
        VisemeFrameSample(
          frameIndex: 1,
          timestampMs: 16,
          viseme: 'OpenA',
          weight: 0.85,
        ),
      ],
      usedLiveFfi: false,
      statusLabel:
          'Offline Fallback · ~$estPhonemes phonemes · $estFrames frames @60fps',
    );
  }
}
