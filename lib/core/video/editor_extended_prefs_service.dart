// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'package:shared_preferences/shared_preferences.dart';
import '../logger/logger_service.dart';
import 'b_roll_models.dart';

/// Immutable configuration model for extended per-project editor settings
/// (custom stroke color, emoji placement/motion, caption animation override,
/// punctuation toggle, video color grading, cover frame, title backdrop, and clean audio).
class EditorExtendedPrefs {
  final String strokeColorHex;
  final String emojiPosition;
  final String emojiMotion;
  final String captionAnimation;
  final bool punctuationEnabled;
  final double videoBrightness;
  final double videoContrast;
  final double videoSaturation;
  final double videoTemperature;
  final double? coverFrameTime;
  final String titleLineBackdrop;
  final double titleLineDarkness;
  final bool cleanAudioEnabled;
  final List<CameraZoomCue> zoomCues;

  const EditorExtendedPrefs({
    this.strokeColorHex = '#000000',
    this.emojiPosition = 'top',
    this.emojiMotion = 'auto',
    this.captionAnimation = 'auto',
    this.punctuationEnabled = true,
    this.videoBrightness = 1.0,
    this.videoContrast = 1.0,
    this.videoSaturation = 1.0,
    this.videoTemperature = 1.0,
    this.coverFrameTime,
    this.titleLineBackdrop = 'solid',
    this.titleLineDarkness = 0.70,
    this.cleanAudioEnabled = false,
    this.zoomCues = const [],
  });

  EditorExtendedPrefs copyWith({
    String? strokeColorHex,
    String? emojiPosition,
    String? emojiMotion,
    String? captionAnimation,
    bool? punctuationEnabled,
    double? videoBrightness,
    double? videoContrast,
    double? videoSaturation,
    double? videoTemperature,
    double? coverFrameTime,
    String? titleLineBackdrop,
    double? titleLineDarkness,
    bool? cleanAudioEnabled,
    List<CameraZoomCue>? zoomCues,
  }) {
    return EditorExtendedPrefs(
      strokeColorHex: strokeColorHex ?? this.strokeColorHex,
      emojiPosition: emojiPosition ?? this.emojiPosition,
      emojiMotion: emojiMotion ?? this.emojiMotion,
      captionAnimation: captionAnimation ?? this.captionAnimation,
      punctuationEnabled: punctuationEnabled ?? this.punctuationEnabled,
      videoBrightness: videoBrightness ?? this.videoBrightness,
      videoContrast: videoContrast ?? this.videoContrast,
      videoSaturation: videoSaturation ?? this.videoSaturation,
      videoTemperature: videoTemperature ?? this.videoTemperature,
      coverFrameTime: coverFrameTime ?? this.coverFrameTime,
      titleLineBackdrop: titleLineBackdrop ?? this.titleLineBackdrop,
      titleLineDarkness: titleLineDarkness ?? this.titleLineDarkness,
      cleanAudioEnabled: cleanAudioEnabled ?? this.cleanAudioEnabled,
      zoomCues: zoomCues ?? this.zoomCues,
    );
  }

  Map<String, dynamic> toJson() => {
        'strokeColorHex': strokeColorHex,
        'emojiPosition': emojiPosition,
        'emojiMotion': emojiMotion,
        'captionAnimation': captionAnimation,
        'punctuationEnabled': punctuationEnabled,
        'videoBrightness': videoBrightness,
        'videoContrast': videoContrast,
        'videoSaturation': videoSaturation,
        'videoTemperature': videoTemperature,
        'coverFrameTime': coverFrameTime,
        'titleLineBackdrop': titleLineBackdrop,
        'titleLineDarkness': titleLineDarkness,
        'cleanAudioEnabled': cleanAudioEnabled,
        'zoomCues': zoomCues.map((e) => e.toJson()).toList(),
      };

  factory EditorExtendedPrefs.fromJson(Map<String, dynamic> json) {
    final rawCover = (json['coverFrameTime'] as num?)?.toDouble();
    return EditorExtendedPrefs(
      strokeColorHex: json['strokeColorHex']?.toString() ?? '#000000',
      emojiPosition: json['emojiPosition']?.toString() ?? 'top',
      emojiMotion: json['emojiMotion']?.toString() ?? 'auto',
      captionAnimation: json['captionAnimation']?.toString() ?? 'auto',
      punctuationEnabled: json['punctuationEnabled'] as bool? ?? true,
      videoBrightness:
          ((json['videoBrightness'] as num?)?.toDouble() ?? 1.0).clamp(0.0, 2.0),
      videoContrast:
          ((json['videoContrast'] as num?)?.toDouble() ?? 1.0).clamp(0.0, 2.0),
      videoSaturation:
          ((json['videoSaturation'] as num?)?.toDouble() ?? 1.0).clamp(0.0, 2.0),
      videoTemperature:
          ((json['videoTemperature'] as num?)?.toDouble() ?? 1.0).clamp(0.0, 2.0),
      coverFrameTime: (rawCover != null && !rawCover.isNaN && rawCover >= 0.0)
          ? rawCover
          : null,
      titleLineBackdrop: json['titleLineBackdrop']?.toString() ?? 'solid',
      titleLineDarkness:
          ((json['titleLineDarkness'] as num?)?.toDouble() ?? 0.70).clamp(0.0, 1.0),
      cleanAudioEnabled: json['cleanAudioEnabled'] as bool? ?? false,
      zoomCues: (json['zoomCues'] is List)
          ? (json['zoomCues'] as List)
              .whereType<Map<dynamic, dynamic>>()
              .map((e) => CameraZoomCue.fromJson(Map<String, dynamic>.from(e)))
              .toList()
          : const [],
    );
  }
}

/// Service managing per-project persistence of [EditorExtendedPrefs] in [SharedPreferences].
class EditorExtendedPrefsService {
  EditorExtendedPrefsService._();
  static final EditorExtendedPrefsService instance =
      EditorExtendedPrefsService._();

  static const String _prefPrefix = 'capstudio_ext_prefs_';
  final Map<String, EditorExtendedPrefs> _cache = {};

  /// Synchronously returns cached preferences for [projectId], or defaults if not cached.
  EditorExtendedPrefs getPrefs(String projectId) {
    if (projectId.isEmpty) return const EditorExtendedPrefs();
    return _cache[projectId] ?? const EditorExtendedPrefs();
  }

  /// Asynchronously loads preferences for [projectId] from [SharedPreferences].
  Future<EditorExtendedPrefs> loadPrefs(String projectId) async {
    if (projectId.isEmpty) return const EditorExtendedPrefs();

    try {
      final prefs = await SharedPreferences.getInstance();
      final raw = prefs.getString('$_prefPrefix$projectId');
      if (raw != null && raw.isNotEmpty) {
        final dynamic decoded = jsonDecode(raw);
        if (decoded is Map) {
          final parsed =
              EditorExtendedPrefs.fromJson(Map<String, dynamic>.from(decoded));
          _cache[projectId] = parsed;
          return parsed;
        }
      }
    } catch (e) {
      LoggerService.instance.log(
        LogLevel.warning,
        'EditorExtendedPrefsService',
        'Failed to load extended editor prefs for $projectId: $e',
      );
    }

    const fallback = EditorExtendedPrefs();
    _cache[projectId] = fallback;
    return fallback;
  }

  /// Persists [prefs] for [projectId] into memory cache and [SharedPreferences].
  Future<void> savePrefs(String projectId, EditorExtendedPrefs prefs) async {
    if (projectId.isEmpty) return;
    _cache[projectId] = prefs;

    try {
      final sp = await SharedPreferences.getInstance();
      await sp.setString('$_prefPrefix$projectId', jsonEncode(prefs.toJson()));
    } catch (e) {
      LoggerService.instance.log(
        LogLevel.error,
        'EditorExtendedPrefsService',
        'Failed to save extended editor prefs for $projectId: $e',
      );
    }
  }

  void clearCache() {
    _cache.clear();
  }
}
