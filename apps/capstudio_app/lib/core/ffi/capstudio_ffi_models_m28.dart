// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

/// Typed response models for the 5 story blueprint, viral auto-edit, SEO pack, audiogram, and source-to-video C-ABI FFI endpoints (`#107–#111`).
class StoryBeatSpec {
  const StoryBeatSpec({
    required this.index,
    required this.label,
    required this.roomSet,
    required this.puppetRig,
    required this.cameraMotion,
    required this.tension,
    required this.ambienceCue,
    required this.sfxCue,
  });

  factory StoryBeatSpec.fromJson(Map<String, Object?> json) => StoryBeatSpec(
    index: _m28Int(json['index'], fallback: 1),
    label: _m28Str(json['label'], fallback: 'Beat'),
    roomSet: _m28Str(json['room_set'], fallback: 'Studio Stage'),
    puppetRig: _m28Str(json['puppet_rig'], fallback: 'Narrator Rig A'),
    cameraMotion: _m28Str(json['camera_motion'], fallback: 'Slow Push-In'),
    tension: _m28Double(json['tension'], fallback: 0.5).clamp(0.0, 1.0),
    ambienceCue: _m28Str(json['ambience_cue'], fallback: 'Room Tone'),
    sfxCue: _m28Str(json['sfx_cue'], fallback: 'Soft Whoosh'),
  );

  final int index;
  final String label;
  final String roomSet;
  final String puppetRig;
  final String cameraMotion;
  final double tension;
  final String ambienceCue;
  final String sfxCue;
}

class StoryBlueprintResult {
  const StoryBlueprintResult({
    required this.ok,
    this.title = '',
    this.genre = 'horror',
    this.language = 'en',
    this.skillBadge = 'SKILL.md · Apache-2.0',
    this.beats = const <StoryBeatSpec>[],
    this.isFallback = false,
    this.error,
  });

  factory StoryBlueprintResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m28Data(json);
    final List<Object?> rawBeats = d['beats'] is List<Object?>
        ? d['beats']! as List<Object?>
        : const <Object?>[];
    return StoryBlueprintResult(
      ok: json['ok'] == true,
      title: _m28Str(d['title']),
      genre: _m28Str(d['genre'], fallback: 'horror'),
      language: _m28Str(d['language'], fallback: 'en'),
      skillBadge: _m28Str(d['skill_badge'], fallback: 'SKILL.md · Apache-2.0'),
      beats: rawBeats
          .whereType<Map<String, Object?>>()
          .map(StoryBeatSpec.fromJson)
          .toList(growable: false),
      error: json['error'] as String?,
    );
  }

  /// Deterministic offline fallback when native `.so` is not loaded.
  factory StoryBlueprintResult.fallback(Map<String, Object?> req) {
    final String genre = _m28Str(req['genre'], fallback: 'horror').toLowerCase();
    final String title = _m28Str(req['title'], fallback: 'Untitled Story').trim();
    final String lang = _m28Str(req['language'], fallback: 'en');
    final int count = _m28Int(req['scene_count'], fallback: 6).clamp(3, 12);
    final _GenrePack pack = _genrePack(genre);
    final List<StoryBeatSpec> beats = List<StoryBeatSpec>.generate(count, (int i) {
      final double progress = count == 1 ? 1.0 : i / (count - 1);
      final double tension = (pack.baseTension + (1.0 - pack.baseTension) *
              (progress < 0.75 ? progress / 0.75 : 1.0 - (progress - 0.75) * 1.4))
          .clamp(0.12, 0.98);
      final String stage = i == 0
          ? 'Hook'
          : i == count - 1
              ? 'Resolution'
              : (i == (count * 2) ~/ 3 ? 'Climax' : 'Beat ${i + 1}');
      return StoryBeatSpec(
        index: i + 1,
        label: '$stage · ${pack.beatTags[i % pack.beatTags.length]}',
        roomSet: pack.rooms[i % pack.rooms.length],
        puppetRig: pack.rigs[i % pack.rigs.length],
        cameraMotion: pack.cameras[i % pack.cameras.length],
        tension: double.parse(tension.toStringAsFixed(2)),
        ambienceCue: pack.ambiences[i % pack.ambiences.length],
        sfxCue: pack.sfx[i % pack.sfx.length],
      );
    }, growable: false);
    return StoryBlueprintResult(
      ok: true,
      title: title.isEmpty ? 'Untitled Story' : title,
      genre: genre,
      language: lang,
      skillBadge: 'SKILL.md · Apache-2.0 · $genre',
      beats: beats,
      isFallback: true,
    );
  }

  final bool ok;
  final String title;
  final String genre;
  final String language;
  final String skillBadge;
  final List<StoryBeatSpec> beats;
  final bool isFallback;
  final String? error;
}

class ViralAutoEditResult {
  const ViralAutoEditResult({
    required this.ok,
    this.cutsPlanned = 0,
    this.zoomPunches = 0,
    this.emojiCues = 0,
    this.sfxHits = 0,
    this.silenceSavedSec = 0.0,
    this.hookScore = 0,
    this.isFallback = false,
    this.error,
  });

  factory ViralAutoEditResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m28Data(json);
    return ViralAutoEditResult(
      ok: json['ok'] == true,
      cutsPlanned: _m28Int(d['cuts_planned']),
      zoomPunches: _m28Int(d['zoom_punches']),
      emojiCues: _m28Int(d['emoji_cues']),
      sfxHits: _m28Int(d['sfx_hits']),
      silenceSavedSec: _m28Double(d['silence_saved_sec']),
      hookScore: _m28Int(d['hook_score']),
      error: json['error'] as String?,
    );
  }

  factory ViralAutoEditResult.fallback(Map<String, Object?> req) {
    final int scenes = _m28Int(req['scene_count'], fallback: 6).clamp(3, 12);
    return ViralAutoEditResult(
      ok: true,
      cutsPlanned: scenes * 2 + 1,
      zoomPunches: scenes,
      emojiCues: scenes + 2,
      sfxHits: scenes + 1,
      silenceSavedSec: double.parse((scenes * 1.4).toStringAsFixed(1)),
      hookScore: (82 + scenes).clamp(0, 99),
      isFallback: true,
    );
  }

  final bool ok;
  final int cutsPlanned;
  final int zoomPunches;
  final int emojiCues;
  final int sfxHits;
  final double silenceSavedSec;
  final int hookScore;
  final bool isFallback;
  final String? error;
}

class SeoPackResult {
  const SeoPackResult({
    required this.ok,
    this.titles = const <String>[],
    this.hashtags = const <String>[],
    this.chapters = const <String>[],
    this.isFallback = false,
    this.error,
  });

  factory SeoPackResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m28Data(json);
    return SeoPackResult(
      ok: json['ok'] == true,
      titles: _m28StrList(d['titles']),
      hashtags: _m28StrList(d['hashtags']),
      chapters: _m28StrList(d['chapters']),
      error: json['error'] as String?,
    );
  }

  factory SeoPackResult.fallback(Map<String, Object?> req) {
    final String title = _m28Str(req['title'], fallback: 'Midnight Attic').trim();
    final String genre = _m28Str(req['genre'], fallback: 'horror');
    final String clean = title.isEmpty ? 'Midnight Attic' : title;
    final String tag = genre.replaceAll('_', '');
    return SeoPackResult(
      ok: true,
      titles: <String>[
        '$clean: What Really Happened?',
        'The Truth Behind $clean ($genre)',
        'Do Not Watch "$clean" Alone',
      ],
      hashtags: <String>['#$tag', '#facelessvideo', '#capstudio', '#shorts'],
      chapters: <String>['00:00 Hook', '00:12 Setup', '00:34 Turning Point', '00:52 Reveal'],
      isFallback: true,
    );
  }

  final bool ok;
  final List<String> titles;
  final List<String> hashtags;
  final List<String> chapters;
  final bool isFallback;
  final String? error;
}

class AudiogramRecipeResult {
  const AudiogramRecipeResult({
    required this.ok,
    this.aspectRatio = '9:16',
    this.waveformStyle = 'circular_pulse',
    this.fps = 60,
    this.isFallback = false,
    this.error,
  });

  factory AudiogramRecipeResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m28Data(json);
    return AudiogramRecipeResult(
      ok: json['ok'] == true,
      aspectRatio: _m28Str(d['aspect_ratio'], fallback: '9:16'),
      waveformStyle: _m28Str(d['waveform_style'], fallback: 'circular_pulse'),
      fps: _m28Int(d['fps'], fallback: 60),
      error: json['error'] as String?,
    );
  }

  factory AudiogramRecipeResult.fallback(Map<String, Object?> req) =>
      AudiogramRecipeResult(
        ok: true,
        aspectRatio: _m28Str(req['aspect_ratio'], fallback: '9:16'),
        waveformStyle: _m28Str(req['waveform_style'], fallback: 'circular_pulse'),
        fps: _m28Int(req['fps'], fallback: 60),
        isFallback: true,
      );

  final bool ok;
  final String aspectRatio;
  final String waveformStyle;
  final int fps;
  final bool isFallback;
  final String? error;
}

class SourceToVideoResult {
  const SourceToVideoResult({
    required this.ok,
    this.sourceType = 'pdf',
    this.scenesExtracted = 0,
    this.estimatedSeconds = 0,
    this.isFallback = false,
    this.error,
  });

  factory SourceToVideoResult.fromJson(Map<String, Object?> json) {
    final Map<String, Object?> d = _m28Data(json);
    return SourceToVideoResult(
      ok: json['ok'] == true,
      sourceType: _m28Str(d['source_type'], fallback: 'pdf'),
      scenesExtracted: _m28Int(d['scenes_extracted']),
      estimatedSeconds: _m28Int(d['estimated_seconds']),
      error: json['error'] as String?,
    );
  }

  factory SourceToVideoResult.fallback(Map<String, Object?> req) =>
      SourceToVideoResult(
        ok: true,
        sourceType: _m28Str(req['source_type'], fallback: 'pdf'),
        scenesExtracted: _m28Int(req['scene_count'], fallback: 6),
        estimatedSeconds: _m28Int(req['scene_count'], fallback: 6) * 8,
        isFallback: true,
      );

  final bool ok;
  final String sourceType;
  final int scenesExtracted;
  final int estimatedSeconds;
  final bool isFallback;
  final String? error;
}

class _GenrePack {
  const _GenrePack(this.baseTension, this.beatTags, this.rooms, this.rigs, this.cameras, this.ambiences, this.sfx);
  final double baseTension;
  final List<String> beatTags, rooms, rigs, cameras, ambiences, sfx;
}

_GenrePack _genrePack(String genre) => switch (genre) {
      'documentary' => const _GenrePack(0.32, <String>['Archive Lead', 'Evidence', 'Witness', 'Reveal'], <String>['Newsroom Desk', 'Map Room', 'Archive Vault'], <String>['Anchor Rig', 'Silhouette Rig'], <String>['Ken Burns Pan', 'Slow Dolly', 'Macro Focus'], <String>['Tape Hum', 'City Rain'], <String>['Shutter Click', 'Paper Flip']),
      'explainer' => const _GenrePack(0.24, <String>['Question', 'Mental Model', 'Example', 'Takeaway'], <String>['Minimal Grid', 'Whiteboard Set', 'Glass Lab'], <String>['Stickman Pro', 'Hand Pointer'], <String>['Clean Zoom', 'Lateral Slide', 'Top-Down'], <String>['Studio Tone', 'Soft Lo-Fi'], <String>['Pop Tick', 'Swipe']),
      'motivation' => const _GenrePack(0.45, <String>['Struggle', 'Pivot', 'Discipline', 'Summit'], <String>['Dawn Rooftop', 'Track Lane', 'Quiet Study'], <String>['Hero Silhouette', 'Runner Rig'], <String>['Hero Tilt-Up', 'Push-In', 'Orbit'], <String>['Warm Drone', 'Wind Breeze'], <String>['Riser Hit', 'Heartbeat']),
      'kids_story' || 'kids story' => const _GenrePack(0.18, <String>['Wonder', 'Journey', 'Helper', 'Celebration'], <String>['Sunny Meadow', 'Treehouse', 'Starlit Hill'], <String>['Chibi Fox', 'Paper Bear'], <String>['Playful Bounce', 'Gentle Pan', 'Zoom Smile'], <String>['Birdsong', 'Music Box'], <String>['Chime Spark', 'Boing Pop']),
      _ => const _GenrePack(0.58, <String>['Omen', 'Echo', 'Shadow', 'Twist'], <String>['Dim Attic', 'Rainy Hallway', 'Foggy Cellar'], <String>['Lantern Figure', 'Shadow Rig'], <String>['Creep Push-In', 'Dutch Tilt', 'Whip Pan'], <String>['Low Drone', 'Clock Tick'], <String>['Floorboard Creak', 'Sub Drop']),
    };

Map<String, Object?> _m28Data(Map<String, Object?> json) =>
    json['data'] is Map<String, Object?> ? json['data']! as Map<String, Object?> : const <String, Object?>{};
String _m28Str(Object? v, {String fallback = ''}) => v is String ? v : fallback;
int _m28Int(Object? v, {int fallback = 0}) => v is num ? v.toInt() : fallback;
double _m28Double(Object? v, {double fallback = 0.0}) => v is num ? v.toDouble() : fallback;
List<String> _m28StrList(Object? v) => v is List<Object?> ? v.whereType<String>().toList(growable: false) : const <String>[];
