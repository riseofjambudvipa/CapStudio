// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Single placed roll segment from `capstudio_multi_roll_plan_json` (`#112`).
class MultiRollPlacementItem {
  const MultiRollPlacementItem({
    required this.id,
    required this.rollKind,
    required this.trackIndex,
    required this.startMs,
    required this.endMs,
    required this.cutStyle,
    required this.audioOffsetMs,
    required this.sfxCue,
  });

  final String id;
  final String rollKind;
  final int trackIndex;
  final int startMs;
  final int endMs;
  final String cutStyle;
  final int audioOffsetMs;
  final String sfxCue;

  factory MultiRollPlacementItem.fromMap(Map<String, Object?> m) {
    return MultiRollPlacementItem(
      id: (m['id'] ?? 'roll_01').toString(),
      rollKind: (m['roll_kind'] ?? 'b_roll').toString(),
      trackIndex: (m['track_index'] as num?)?.toInt() ?? 2,
      startMs: (m['start_ms'] as num?)?.toInt() ?? 0,
      endMs: (m['end_ms'] as num?)?.toInt() ?? 2000,
      cutStyle: (m['cut_style'] ?? 'hard_cut').toString(),
      audioOffsetMs: (m['audio_offset_ms'] as num?)?.toInt() ?? 0,
      sfxCue: (m['sfx_cue'] ?? '').toString(),
    );
  }
}

/// Result of `capstudio_multi_roll_plan_json` (`#112`).
class MultiRollPlanResult {
  const MultiRollPlanResult({
    required this.ok,
    required this.nativeBacked,
    required this.title,
    required this.preset,
    required this.aspectRatio,
    required this.retentionScore,
    required this.bRollPct,
    required this.vRollPct,
    required this.jCutCount,
    required this.lCutCount,
    required this.sRollCueCount,
    required this.placements,
  });

  final bool ok;
  final bool nativeBacked;
  final String title;
  final String preset;
  final String aspectRatio;
  final int retentionScore;
  final double bRollPct;
  final double vRollPct;
  final int jCutCount;
  final int lCutCount;
  final int sRollCueCount;
  final List<MultiRollPlacementItem> placements;

  factory MultiRollPlanResult.fromJson(Map<String, Object?> envelope) {
    final Map<String, Object?> data =
        (envelope['data'] as Map<Object?, Object?>?)?.cast<String, Object?>() ??
            const <String, Object?>{};
    final Map<String, Object?> stats =
        (data['stats'] as Map<Object?, Object?>?)?.cast<String, Object?>() ??
            const <String, Object?>{};
    final List<Object?> raw =
        (data['placements'] as List<Object?>?) ?? const <Object?>[];
    return MultiRollPlanResult(
      ok: envelope['ok'] == true,
      nativeBacked: true,
      title: (data['title'] ?? 'Multi-Roll Edit').toString(),
      preset: (data['preset'] ?? 'viral_short').toString(),
      aspectRatio: (data['aspect_ratio'] ?? '9:16').toString(),
      retentionScore: (stats['retention_score_0_100'] as num?)?.toInt() ?? 88,
      bRollPct: (stats['b_roll_pct'] as num?)?.toDouble() ?? 40.0,
      vRollPct: (stats['v_roll_pct'] as num?)?.toDouble() ?? 25.0,
      jCutCount: (stats['j_cut_count'] as num?)?.toInt() ?? 1,
      lCutCount: (stats['l_cut_count'] as num?)?.toInt() ?? 1,
      sRollCueCount: (stats['s_roll_cue_count'] as num?)?.toInt() ?? 3,
      placements: raw
          .whereType<Map<Object?, Object?>>()
          .map((Map<Object?, Object?> e) =>
              MultiRollPlacementItem.fromMap(e.cast<String, Object?>()))
          .toList(growable: false),
    );
  }

  factory MultiRollPlanResult.fallback(Map<String, Object?> req) {
    final String preset = (req['preset'] ?? 'viral_short').toString();
    return MultiRollPlanResult(
      ok: true,
      nativeBacked: false,
      title: (req['title'] ?? 'Multi-Roll Edit').toString(),
      preset: preset,
      aspectRatio: preset == 'viral_short' ? '9:16' : '16:9',
      retentionScore: 92,
      bRollPct: 40.0,
      vRollPct: 24.0,
      jCutCount: 2,
      lCutCount: 1,
      sRollCueCount: 4,
      placements: const <MultiRollPlacementItem>[
        MultiRollPlacementItem(
          id: 'aroll_01',
          rollKind: 'a_roll',
          trackIndex: 1,
          startMs: 0,
          endMs: 14000,
          cutStyle: 'hard_cut',
          audioOffsetMs: 0,
          sfxCue: 'room_tone_clean',
        ),
        MultiRollPlacementItem(
          id: 'broll_02',
          rollKind: 'b_roll',
          trackIndex: 2,
          startMs: 0,
          endMs: 2800,
          cutStyle: 'j_cut',
          audioOffsetMs: -250,
          sfxCue: 'soft_whoosh_in',
        ),
      ],
    );
  }
}

/// Result of `capstudio_temporal_magic_erase_json` (`#113`).
class TemporalMagicEraseResult {
  const TemporalMagicEraseResult({
    required this.ok,
    required this.nativeBacked,
    required this.totalMaskedPixels,
    required this.temporalFilledPixels,
    required this.spatialFallbackPixels,
    required this.neighborsUsed,
    required this.meanCollarGain,
  });

  final bool ok;
  final bool nativeBacked;
  final int totalMaskedPixels;
  final int temporalFilledPixels;
  final int spatialFallbackPixels;
  final int neighborsUsed;
  final double meanCollarGain;

  factory TemporalMagicEraseResult.fromJson(Map<String, Object?> envelope) {
    final Map<String, Object?> d =
        (envelope['data'] as Map<Object?, Object?>?)?.cast<String, Object?>() ??
            const <String, Object?>{};
    return TemporalMagicEraseResult(
      ok: envelope['ok'] == true,
      nativeBacked: true,
      totalMaskedPixels: (d['total_masked_pixels'] as num?)?.toInt() ?? 0,
      temporalFilledPixels: (d['temporal_filled_pixels'] as num?)?.toInt() ?? 0,
      spatialFallbackPixels:
          (d['spatial_fallback_pixels'] as num?)?.toInt() ?? 0,
      neighborsUsed: (d['neighbors_used'] as num?)?.toInt() ?? 0,
      meanCollarGain: (d['mean_collar_gain'] as num?)?.toDouble() ?? 1.0,
    );
  }

  factory TemporalMagicEraseResult.fallback() {
    return const TemporalMagicEraseResult(
      ok: true,
      nativeBacked: false,
      totalMaskedPixels: 64,
      temporalFilledPixels: 64,
      spatialFallbackPixels: 0,
      neighborsUsed: 1,
      meanCollarGain: 1.0,
    );
  }
}

/// Result of `capstudio_viral_fx_pack_json` (`#114`).
class ViralFxPackResult {
  const ViralFxPackResult({
    required this.ok,
    required this.nativeBacked,
    required this.wgslValidated,
    required this.preset,
    required this.activeEffectCount,
    required this.meanAbsDeltaRgb,
    required this.identityBypass,
  });

  final bool ok;
  final bool nativeBacked;
  final bool wgslValidated;
  final String preset;
  final int activeEffectCount;
  final double meanAbsDeltaRgb;
  final bool identityBypass;

  factory ViralFxPackResult.fromJson(
    Map<String, Object?> envelope,
    String preset,
  ) {
    final Map<String, Object?> d =
        (envelope['data'] as Map<Object?, Object?>?)?.cast<String, Object?>() ??
            const <String, Object?>{};
    return ViralFxPackResult(
      ok: envelope['ok'] == true,
      nativeBacked: true,
      wgslValidated: envelope['wgsl_validated'] == true,
      preset: preset,
      activeEffectCount: (d['active_effect_count'] as num?)?.toInt() ?? 0,
      meanAbsDeltaRgb: (d['mean_abs_delta_rgb'] as num?)?.toDouble() ?? 0.0,
      identityBypass: d['identity_bypass'] == true,
    );
  }

  factory ViralFxPackResult.fallback(String preset) {
    return ViralFxPackResult(
      ok: true,
      nativeBacked: false,
      wgslValidated: true,
      preset: preset,
      activeEffectCount: preset == 'none' ? 0 : 2,
      meanAbsDeltaRgb: preset == 'none' ? 0.0 : 14.2,
      identityBypass: preset == 'none',
    );
  }
}
