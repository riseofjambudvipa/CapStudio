import 'dart:math' as math;
import 'package:flutter/foundation.dart';

/// Represents an attached B-roll video or image overlay placed on the timeline.
///
/// In professional video editing, B-roll overlays
/// cut away from the talking head or appear as a picture-in-picture (PiP) window
/// during visual scenes, drastically improving viewer retention.
@immutable
class BRollClip {
  final String id;
  final String mediaPath;
  final double startTime;
  final double endTime;
  final String name;
  final String category;
  final bool isPictureInPicture;
  final String pipPosition; // 'top_right', 'top_left', 'bottom_right', 'bottom_left'
  final String layout; // 'fullscreen' | 'split_35_65' | 'split_50_50' | 'pip'
  final double volume; // 0.0 = muted, 1.0 = full volume
  final bool hasAudio;
  final String thumbnailPath;
  final String mediaType; // 'video' | 'image'
  final String fit; // 'cover' | 'contain' | 'fill'
  final String transitionIn; // 'fade' | 'slide_left' | 'slide_right' | 'slide_top' | 'slide_bottom' | 'zoom_in' | 'none'
  final String transitionOut; // 'fade' | 'slide_left' | 'slide_right' | 'slide_top' | 'slide_bottom' | 'zoom_in' | 'none'
  final double transitionDuration; // e.g. 0.35s
  final String transitionSound; // 'whoosh' | 'whoosh_fast' | 'pop' | 'none'
  final List<String> associatedKeywords;
  final List<int> associatedWordIds;

  const BRollClip({
    required this.id,
    required this.mediaPath,
    required this.startTime,
    required this.endTime,
    this.name = '',
    this.category = 'General',
    this.isPictureInPicture = false,
    this.pipPosition = 'top_right',
    this.layout = 'fullscreen',
    this.volume = 0.0,
    this.hasAudio = true,
    this.thumbnailPath = '',
    this.mediaType = 'video',
    this.fit = 'cover',
    this.transitionIn = 'fade',
    this.transitionOut = 'fade',
    this.transitionDuration = 0.35,
    this.transitionSound = 'whoosh',
    this.associatedKeywords = const [],
    this.associatedWordIds = const [],
  });

  /// Duration of the B-roll overlay in seconds
  double get duration =>
      (endTime.isNaN || startTime.isNaN || endTime <= startTime)
          ? 0.0
          : (endTime - startTime);

  /// Whether the attached media is a video file as opposed to a still image
  bool get isVideo {
    final lower = mediaPath.toLowerCase();
    if (lower.endsWith('.png') ||
        lower.endsWith('.jpg') ||
        lower.endsWith('.jpeg') ||
        lower.endsWith('.webp') ||
        lower.endsWith('.gif') ||
        lower.endsWith('.bmp')) {
      return false;
    }
    if (mediaType == 'image') return false;
    return lower.endsWith('.mp4') ||
        lower.endsWith('.mov') ||
        lower.endsWith('.webm') ||
        lower.endsWith('.mkv') ||
        lower.endsWith('.avi') ||
        mediaType == 'video';
  }

  /// Whether the attached media is a still image
  bool get isImage => !isVideo;

  /// Layout framing helpers
  bool get isFullscreen => (layout == 'fullscreen' || layout.isEmpty) && !isPictureInPicture;
  bool get isSplit3565 => layout == 'split_35_65';
  bool get isSplit5050 => layout == 'split_50_50';
  bool get isPip => isPictureInPicture || layout == 'pip';

  /// Whether this clip has active transitions
  bool get hasTransitionIn => transitionIn != 'none';
  bool get hasTransitionOut => transitionOut != 'none';

  BRollClip copyWith({
    String? id,
    String? mediaPath,
    double? startTime,
    double? endTime,
    String? name,
    String? category,
    bool? isPictureInPicture,
    String? pipPosition,
    String? layout,
    double? volume,
    bool? hasAudio,
    String? thumbnailPath,
    String? mediaType,
    String? fit,
    String? transitionIn,
    String? transitionOut,
    double? transitionDuration,
    String? transitionSound,
    List<String>? associatedKeywords,
    List<int>? associatedWordIds,
  }) {
    return BRollClip(
      id: id ?? this.id,
      mediaPath: mediaPath ?? this.mediaPath,
      startTime: startTime ?? this.startTime,
      endTime: endTime ?? this.endTime,
      name: name ?? this.name,
      category: category ?? this.category,
      isPictureInPicture: isPictureInPicture ?? this.isPictureInPicture,
      pipPosition: pipPosition ?? this.pipPosition,
      layout: layout ?? this.layout,
      volume: volume ?? this.volume,
      hasAudio: hasAudio ?? this.hasAudio,
      thumbnailPath: thumbnailPath ?? this.thumbnailPath,
      mediaType: mediaType ?? this.mediaType,
      fit: fit ?? this.fit,
      transitionIn: transitionIn ?? this.transitionIn,
      transitionOut: transitionOut ?? this.transitionOut,
      transitionDuration: transitionDuration ?? this.transitionDuration,
      transitionSound: transitionSound ?? this.transitionSound,
      associatedKeywords: associatedKeywords ?? this.associatedKeywords,
      associatedWordIds: associatedWordIds ?? this.associatedWordIds,
    );
  }

  Map<String, dynamic> toJson() => {
        'id': id,
        'mediaPath': mediaPath,
        'startTime': startTime,
        'endTime': endTime,
        'name': name,
        'category': category,
        'isPictureInPicture': isPictureInPicture,
        'pipPosition': pipPosition,
        'layout': layout,
        'volume': volume,
        'hasAudio': hasAudio,
        'thumbnailPath': thumbnailPath,
        'mediaType': mediaType,
        'fit': fit,
        'transitionIn': transitionIn,
        'transitionOut': transitionOut,
        'transitionDuration': transitionDuration,
        'transitionSound': transitionSound,
        'associatedKeywords': associatedKeywords,
        'associatedWordIds': associatedWordIds,
      };

  factory BRollClip.fromJson(Map<String, dynamic> json) {
    final rawStart = (json['startTime'] as num?)?.toDouble() ?? 0.0;
    final safeStart = (rawStart.isNaN || rawStart.isInfinite || rawStart < 0.0) ? 0.0 : rawStart;
    final rawEnd = (json['endTime'] as num?)?.toDouble() ?? safeStart;
    final safeEnd = (rawEnd.isNaN || rawEnd.isInfinite || rawEnd < safeStart) ? safeStart : rawEnd;
    final rawVol = (json['volume'] as num?)?.toDouble() ?? 0.0;
    final safeVol = (rawVol.isNaN || rawVol.isInfinite) ? 0.0 : rawVol.clamp(0.0, 1.0);

    final rawKeywords = json['associatedKeywords'];
    final keywords = rawKeywords is List
        ? rawKeywords.whereType<String>().toList()
        : const <String>[];

    final rawWordIds = json['associatedWordIds'];
    final wordIds = rawWordIds is List
        ? rawWordIds.whereType<num>().map((e) => e.toInt()).toList()
        : const <int>[];

    final path = json['mediaPath'] as String? ?? '';
    final defaultType = (path.toLowerCase().endsWith('.png') ||
            path.toLowerCase().endsWith('.jpg') ||
            path.toLowerCase().endsWith('.jpeg') ||
            path.toLowerCase().endsWith('.webp'))
        ? 'image'
        : 'video';

    return BRollClip(
      id: json['id'] as String? ?? '',
      mediaPath: path,
      startTime: safeStart,
      endTime: safeEnd,
      name: json['name'] as String? ?? '',
      category: json['category'] as String? ?? 'General',
      isPictureInPicture: json['isPictureInPicture'] as bool? ?? false,
      pipPosition: json['pipPosition'] as String? ?? 'top_right',
      layout: json['layout'] as String? ?? ((json['isPictureInPicture'] as bool? ?? false) ? 'pip' : 'fullscreen'),
      volume: safeVol,
      hasAudio: json['hasAudio'] as bool? ?? true,
      thumbnailPath: json['thumbnailPath'] as String? ?? '',
      mediaType: json['mediaType'] as String? ?? defaultType,
      fit: json['fit'] as String? ?? 'cover',
      transitionIn: json['transitionIn'] as String? ?? 'fade',
      transitionOut: json['transitionOut'] as String? ?? 'fade',
      transitionDuration: (json['transitionDuration'] as num?)?.toDouble() ?? 0.35,
      transitionSound: json['transitionSound'] as String? ?? 'whoosh',
      associatedKeywords: keywords,
      associatedWordIds: wordIds,
    );
  }

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is BRollClip &&
          runtimeType == other.runtimeType &&
          id == other.id &&
          mediaPath == other.mediaPath &&
          startTime == other.startTime &&
          endTime == other.endTime &&
          name == other.name &&
          category == other.category &&
          isPictureInPicture == other.isPictureInPicture &&
          pipPosition == other.pipPosition &&
          volume == other.volume &&
          hasAudio == other.hasAudio &&
          thumbnailPath == other.thumbnailPath &&
          mediaType == other.mediaType &&
          fit == other.fit &&
          transitionIn == other.transitionIn &&
          transitionOut == other.transitionOut &&
          transitionDuration == other.transitionDuration &&
          transitionSound == other.transitionSound;

  @override
  int get hashCode => Object.hash(
        id,
        mediaPath,
        startTime,
        endTime,
        name,
        category,
        isPictureInPicture,
        pipPosition,
        volume,
        hasAudio,
        thumbnailPath,
        mediaType,
        fit,
        transitionIn,
        transitionOut,
        transitionDuration,
        transitionSound,
      );
}

/// Curated stock B-roll asset specification.
@immutable
class BRollStockItem {
  final String id;
  final String title;
  final String category; // 'Cinematic', 'Business', 'Tech', 'Nature', 'Lifestyle', 'Abstract', 'Urban'
  final String type; // 'video' | 'image'
  final String thumbnailUrl;
  final String mediaUrl;
  final double defaultDuration; // default seconds (e.g. 3.0 to 5.0)
  final List<String> tags;

  const BRollStockItem({
    required this.id,
    required this.title,
    required this.category,
    required this.type,
    required this.thumbnailUrl,
    required this.mediaUrl,
    this.defaultDuration = 3.5,
    this.tags = const [],
  });

  Map<String, dynamic> toJson() => {
        'id': id,
        'title': title,
        'category': category,
        'type': type,
        'thumbnailUrl': thumbnailUrl,
        'mediaUrl': mediaUrl,
        'defaultDuration': defaultDuration,
        'tags': tags,
      };

  factory BRollStockItem.fromJson(Map<String, dynamic> json) => BRollStockItem(
        id: json['id'] as String? ?? '',
        title: json['title'] as String? ?? '',
        category: json['category'] as String? ?? 'General',
        type: json['type'] as String? ?? 'video',
        thumbnailUrl: json['thumbnailUrl'] as String? ?? '',
        mediaUrl: json['mediaUrl'] as String? ?? '',
        defaultDuration: (json['defaultDuration'] as num?)?.toDouble() ?? 3.5,
        tags: (json['tags'] is List) ? (json['tags'] as List).map((e) => e.toString()).toList() : const [],
      );
}

/// Timeline camera zoom keyframe interval applied during Live Preview and FFmpeg Export.
@immutable
class CameraZoomCue {
  final String id;
  final double startTime;
  final double endTime;
  final String presetId;

  const CameraZoomCue({
    required this.id,
    required this.startTime,
    required this.endTime,
    this.presetId = 'smooth_hold',
  });

  double get duration => math.max(0.05, endTime - startTime);

  /// Computes instantaneous camera zoom scale (>= 1.0) at timeline [time].
  static double scaleAt(List<CameraZoomCue> cues, double time) {
    for (final cue in cues) {
      if (time >= cue.startTime && time <= cue.endTime) {
        final d = cue.duration;
        final p = ((time - cue.startTime) / d).clamp(0.0, 1.0);
        return switch (cue.presetId) {
          'none' => 1.0,
          'punch_in' => p < 0.25 ? 1.0 + 0.35 * (p / 0.25) : 1.35,
          'snap_zoom' || 'zoom_snap_in' => 1.65,
          'slow_push_in' || 'ken_burns_zoom_in' || 'slow_zoom_in' => 1.0 + 0.20 * p,
          'snap_zoom_out' || 'zoom_snap_out' => p < 0.35 ? 1.50 - 0.50 * (p / 0.35) : 1.0,
          'slow_drift_out' || 'ken_burns_zoom_out' || 'slow_zoom_out' => 1.20 - 0.20 * p,
          'beat_pulse' || 'subtle_emphasis' =>
            1.0 + 0.16 * (1.0 - math.cos(4.0 * math.pi * p)) / 2.0,
          'keyword_pop' || 'arc_pan' => 1.0 + 0.28 * math.sin(math.pi * p),
          _ => 1.0 + 0.12 * p,
        };
      }
    }
    return 1.0;
  }

  /// FFmpeg expression evaluating instantaneous zoom factor within [startTime, endTime].
  String ffmpegZoomExpr() {
    final s = startTime.toStringAsFixed(3);
    final d = duration.toStringAsFixed(3);
    return switch (presetId) {
      'punch_in' => '1.0+0.35*min(1,(t-$s)/max(0.05,$d*0.25))',
      'snap_zoom' || 'zoom_snap_in' => '1.65',
      'slow_push_in' || 'ken_burns_zoom_in' || 'slow_zoom_in' => '1.0+0.20*(t-$s)/$d',
      'snap_zoom_out' || 'zoom_snap_out' => '1.50-0.50*min(1,(t-$s)/max(0.05,$d*0.35))',
      'slow_drift_out' || 'ken_burns_zoom_out' || 'slow_zoom_out' => '1.20-0.20*(t-$s)/$d',
      'beat_pulse' || 'subtle_emphasis' => '1.0+0.16*(1-cos(4*PI*(t-$s)/$d))/2',
      'keyword_pop' || 'arc_pan' => '1.0+0.28*sin(PI*(t-$s)/$d)',
      _ => '1.0+0.12*(t-$s)/$d',
    };
  }

  Map<String, dynamic> toJson() => {
        'id': id,
        'startTime': startTime,
        'endTime': endTime,
        'presetId': presetId,
      };

  factory CameraZoomCue.fromJson(Map<String, dynamic> json) {
    final rawStart = (json['startTime'] as num?)?.toDouble() ?? 0.0;
    final safeStart = rawStart.isNaN || rawStart < 0.0 ? 0.0 : rawStart;
    final rawEnd = (json['endTime'] as num?)?.toDouble() ?? safeStart;
    final safeEnd = rawEnd.isNaN || rawEnd < safeStart ? safeStart : rawEnd;
    return CameraZoomCue(
      id: json['id']?.toString() ?? '',
      startTime: safeStart,
      endTime: safeEnd,
      presetId: json['presetId']?.toString() ?? 'smooth_hold',
    );
  }

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is CameraZoomCue &&
          id == other.id &&
          startTime == other.startTime &&
          endTime == other.endTime &&
          presetId == other.presetId;

  @override
  int get hashCode => Object.hash(id, startTime, endTime, presetId);
}
