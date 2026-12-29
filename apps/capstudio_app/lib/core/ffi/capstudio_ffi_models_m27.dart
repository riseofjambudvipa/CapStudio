// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Typed response models for the 5 anamorphic glow, Kalman tracking, true-peak limiter, marker chapter sync, and ADM BWF C-ABI FFI endpoints (`#102–#106`).
class AnamorphicGlowBlurResult {
  const AnamorphicGlowBlurResult({
    required this.ok,
    this.wgslValidated = false,
    this.width = 0,
    this.height = 0,
    this.identityBypass = false,
    this.bloomApplied = false,
    this.motionBlurApplied = false,
    this.brightPixelCount = 0,
    this.peakBloomLuma = 0.0,
    this.outputBytes = 0,
    this.isFallback = false,
    this.error,
  });

  factory AnamorphicGlowBlurResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m27Data(json);
    return AnamorphicGlowBlurResult(
      ok: json['ok'] == true,
      wgslValidated: d['wgsl_validated'] == true,
      width: _m27Int(d['width']),
      height: _m27Int(d['height']),
      identityBypass: d['identity_bypass'] == true,
      bloomApplied: d['bloom_applied'] == true,
      motionBlurApplied: d['motion_blur_applied'] == true,
      brightPixelCount: _m27Int(d['bright_pixel_count']),
      peakBloomLuma: _m27Double(d['peak_bloom_luma']),
      outputBytes: _m27Int(d['output_bytes']),
      error: json['error'] as String?,
    );
  }

  /// Deterministic fallback when native `.so` is unavailable in tests.
  factory AnamorphicGlowBlurResult.fallback(Map<String, Object?> req) {
    final int w = _m27Int(req['width'], fallback: 64);
    final int h = _m27Int(req['height'], fallback: 64);
    final double bloom = _m27Double(req['bloom_intensity'], fallback: 0.65);
    final double blur = _m27Double(req['motion_blur_strength'], fallback: 0.35);
    final bool bypass = bloom <= 0.0 && blur <= 0.0;
    return AnamorphicGlowBlurResult(
      ok: true,
      wgslValidated: true,
      width: w,
      height: h,
      identityBypass: bypass,
      bloomApplied: bloom > 0.0,
      motionBlurApplied: blur > 0.0,
      brightPixelCount: bypass ? 0 : (w * h) ~/ 10,
      peakBloomLuma: bypass ? 0.0 : (0.72 + bloom * 0.25).clamp(0.0, 1.0),
      outputBytes: w * h * 4,
      isFallback: true,
    );
  }

  final bool ok;
  final bool wgslValidated;
  final int width;
  final int height;
  final bool identityBypass;
  final bool bloomApplied;
  final bool motionBlurApplied;
  final int brightPixelCount;
  final double peakBloomLuma;
  final int outputBytes;
  final bool isFallback;
  final String? error;
}

class KalmanBoxTrackResult {
  const KalmanBoxTrackResult({
    required this.ok,
    this.framesProcessed = 0,
    this.confirmedTracks = 0,
    this.calloutAnchorCount = 0,
    this.privacyPixelsModified = 0,
    this.privacyMode = 'blur',
    this.coastedOcclusion = false,
    this.isFallback = false,
    this.error,
  });

  factory KalmanBoxTrackResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m27Data(json);
    return KalmanBoxTrackResult(
      ok: json['ok'] == true,
      framesProcessed: _m27Int(d['frames_processed']),
      confirmedTracks: _m27Int(d['confirmed_tracks']),
      calloutAnchorCount: _m27Int(d['callout_anchor_count']),
      privacyPixelsModified: _m27Int(d['privacy_pixels_modified']),
      privacyMode: _m27Str(d['privacy_mode'], fallback: 'blur'),
      coastedOcclusion: d['coasted_occlusion'] == true,
      error: json['error'] as String?,
    );
  }

  factory KalmanBoxTrackResult.fallback(Map<String, Object?> req) {
    final int frames = _m27Int(req['frames'], fallback: 24);
    final String mode = _m27Str(req['privacy_mode'], fallback: 'blur');
    final bool occlude = req['simulate_occlusion'] == true;
    return KalmanBoxTrackResult(
      ok: true,
      framesProcessed: frames,
      confirmedTracks: 1,
      calloutAnchorCount: frames,
      privacyPixelsModified: mode == 'none' ? 0 : 1024,
      privacyMode: mode,
      coastedOcclusion: occlude,
      isFallback: true,
    );
  }

  final bool ok;
  final int framesProcessed;
  final int confirmedTracks;
  final int calloutAnchorCount;
  final int privacyPixelsModified;
  final String privacyMode;
  final bool coastedOcclusion;
  final bool isFallback;
  final String? error;
}

class TruePeakLimiterResult {
  const TruePeakLimiterResult({
    required this.ok,
    this.inputTruePeakDbtp = 0.0,
    this.outputTruePeakDbtp = -1.0,
    this.maxGainReductionDb = 0.0,
    this.samplesAttenuated = 0,
    this.lookaheadFrames = 0,
    this.totalFrames = 0,
    this.compliant = true,
    this.isFallback = false,
    this.error,
  });

  factory TruePeakLimiterResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m27Data(json);
    return TruePeakLimiterResult(
      ok: json['ok'] == true,
      inputTruePeakDbtp: _m27Double(d['input_true_peak_dbtp']),
      outputTruePeakDbtp: _m27Double(d['output_true_peak_dbtp'], fallback: -1.0),
      maxGainReductionDb: _m27Double(d['max_gain_reduction_db']),
      samplesAttenuated: _m27Int(d['samples_attenuated']),
      lookaheadFrames: _m27Int(d['lookahead_frames']),
      totalFrames: _m27Int(d['total_frames']),
      compliant: d['compliant'] == true,
      error: json['error'] as String?,
    );
  }

  factory TruePeakLimiterResult.fallback(Map<String, Object?> req) {
    final double ceiling = _m27Double(req['ceiling_dbtp'], fallback: -1.0);
    final double inputPeak = _m27Double(req['input_peak_dbtp'], fallback: 0.8);
    final double gr = inputPeak > ceiling ? inputPeak - ceiling : 0.0;
    return TruePeakLimiterResult(
      ok: true,
      inputTruePeakDbtp: inputPeak,
      outputTruePeakDbtp: inputPeak > ceiling ? ceiling : inputPeak,
      maxGainReductionDb: gr,
      samplesAttenuated: gr > 0.0 ? 240 : 0,
      lookaheadFrames: 240,
      totalFrames: 48000,
      compliant: true,
      isFallback: true,
    );
  }

  final bool ok;
  final double inputTruePeakDbtp;
  final double outputTruePeakDbtp;
  final double maxGainReductionDb;
  final int samplesAttenuated;
  final int lookaheadFrames;
  final int totalFrames;
  final bool compliant;
  final bool isFallback;
  final String? error;
}

class MarkerChapterSyncResult {
  const MarkerChapterSyncResult({
    required this.ok,
    this.markerCount = 0,
    this.shiftedCount = 0,
    this.shortenedCount = 0,
    this.removedCount = 0,
    this.chapterCount = 0,
    this.validYoutube = true,
    this.youtubeText = '',
    this.csvLines = 0,
    this.edlLines = 0,
    this.isFallback = false,
    this.error,
  });

  factory MarkerChapterSyncResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m27Data(json);
    return MarkerChapterSyncResult(
      ok: json['ok'] == true,
      markerCount: _m27Int(d['marker_count']),
      shiftedCount: _m27Int(d['shifted_count']),
      shortenedCount: _m27Int(d['shortened_count']),
      removedCount: _m27Int(d['removed_count']),
      chapterCount: _m27Int(d['chapter_count']),
      validYoutube: d['valid_youtube'] == true,
      youtubeText: _m27Str(d['youtube_text']),
      csvLines: _m27Int(d['csv_lines']),
      edlLines: _m27Int(d['edl_lines']),
      error: json['error'] as String?,
    );
  }

  factory MarkerChapterSyncResult.fallback(Map<String, Object?> req) {
    final bool ripple = req['ripple_edit'] == true;
    return MarkerChapterSyncResult(
      ok: true,
      markerCount: 3,
      shiftedCount: ripple ? 2 : 0,
      shortenedCount: 0,
      removedCount: 0,
      chapterCount: 3,
      validYoutube: true,
      youtubeText: '00:00 Intro\n00:15 Topic\n00:45 Summary',
      csvLines: 4,
      edlLines: 6,
      isFallback: true,
    );
  }

  final bool ok;
  final int markerCount;
  final int shiftedCount;
  final int shortenedCount;
  final int removedCount;
  final int chapterCount;
  final bool validYoutube;
  final String youtubeText;
  final int csvLines;
  final int edlLines;
  final bool isFallback;
  final String? error;
}

class AdmBwfValidateResult {
  const AdmBwfValidateResult({
    required this.ok,
    this.preset = 'stereo',
    this.valid = true,
    this.programmeCount = 0,
    this.objectCount = 0,
    this.trackUidCount = 0,
    this.chnaUidCount = 0,
    this.issueCount = 0,
    this.axmlBytes = 0,
    this.chnaBytes = 0,
    this.wavRoundtripOk = true,
    this.isFallback = false,
    this.error,
  });

  factory AdmBwfValidateResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m27Data(json);
    return AdmBwfValidateResult(
      ok: json['ok'] == true,
      preset: _m27Str(d['preset'], fallback: 'stereo'),
      valid: d['valid'] == true,
      programmeCount: _m27Int(d['programme_count']),
      objectCount: _m27Int(d['object_count']),
      trackUidCount: _m27Int(d['track_uid_count']),
      chnaUidCount: _m27Int(d['chna_uid_count']),
      issueCount: _m27Int(d['issue_count']),
      axmlBytes: _m27Int(d['axml_bytes']),
      chnaBytes: _m27Int(d['chna_bytes']),
      wavRoundtripOk: d['wav_roundtrip_ok'] == true,
      error: json['error'] as String?,
    );
  }

  factory AdmBwfValidateResult.fallback(Map<String, Object?> req) {
    final String preset = _m27Str(req['preset'], fallback: 'stereo');
    final int objects = preset == 'atmos_7_1_4' ? 12 : (preset == '5_1' ? 6 : 2);
    return AdmBwfValidateResult(
      ok: true,
      preset: preset,
      valid: true,
      programmeCount: 1,
      objectCount: objects,
      trackUidCount: objects,
      chnaUidCount: objects,
      issueCount: 0,
      axmlBytes: 1024 + objects * 128,
      chnaBytes: 4 + objects * 40,
      wavRoundtripOk: true,
      isFallback: true,
    );
  }

  final bool ok;
  final String preset;
  final bool valid;
  final int programmeCount;
  final int objectCount;
  final int trackUidCount;
  final int chnaUidCount;
  final int issueCount;
  final int axmlBytes;
  final int chnaBytes;
  final bool wavRoundtripOk;
  final bool isFallback;
  final String? error;
}

Map<String, Object?> _m27Data(Map<String, Object?> json) =>
    json['data'] is Map<String, Object?>
        ? json['data']! as Map<String, Object?>
        : const <String, Object?>{};

String _m27Str(Object? v, {String fallback = ''}) =>
    v is String ? v : fallback;
int _m27Int(Object? v, {int fallback = 0}) =>
    v is num ? v.toInt() : fallback;
double _m27Double(Object? v, {double fallback = 0.0}) =>
    v is num ? v.toDouble() : fallback;
