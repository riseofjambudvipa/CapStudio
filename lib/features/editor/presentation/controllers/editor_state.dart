import '../../../../core/database/schemas/project.dart';
import '../../domain/caption_engine.dart';
import '../../../../core/video/retention_progress_bar_models.dart';
import '../../../../core/video/background_music_models.dart';
import '../../../../core/video/b_roll_models.dart';
import '../../../../core/video/chapter_models.dart';
import '../../../../core/video/hook_title_models.dart';
import '../../../../core/collaboration/project_comment.dart';
import '../widgets/safe_zone_overlay.dart';

enum EditorTab {
  caption,
  style,
  broll,
  transcription,
  export,
  trim,
  debug,
  shortcuts,
  clipping,
  hookTitle,
  effects;

  String get value => name;

  String get displayName => switch (this) {
    EditorTab.caption => 'Captions',
    EditorTab.style => 'Styles',
    EditorTab.broll => 'B-rolls',
    EditorTab.transcription => 'Transcription',
    EditorTab.export => 'Export',
    EditorTab.trim => 'Trim',
    EditorTab.debug => 'Debug',
    EditorTab.shortcuts => 'Shortcuts',
    EditorTab.clipping => 'AI Tools',
    EditorTab.hookTitle => 'Hook Title',
    EditorTab.effects => 'Effects',
  };
}

class EditorState {
  final Project? project;
  final double currentTime;
  final bool isPlaying;
  final EditorTab activeTab;
  final EditorTab previousTab;
  final bool hasUnsavedChanges;
  final bool showCjkFontPrompt;
  final int revision;
  /// Incremented each time Ctrl+F is pressed; WordPanel watches this to open Find & Replace.
  final int findReplaceCounter;
  final bool canUndo;
  final bool canRedo;
  final RetentionProgressBarConfig retentionBarConfig;
  final BackgroundMusicConfig backgroundMusicConfig;
  final HookTitleConfig hookTitleConfig;
  final List<BRollClip> bRollClips;
  final List<ProjectComment> comments;
  final SafeZonePlatform safeZoneGuide;
  final bool isProxyActive;
  final bool isGeneratingProxy;
  final double proxyProgress;
  final List<VideoChapter> chapters;
  final double videoBrightness;
  final double videoContrast;
  final double videoSaturation;
  final double videoTemperature;
  final double? coverFrameTime;
  final String titleLineBackdrop;
  final double titleLineDarkness;
  final String strokeColorHex;
  final String emojiPosition;
  final String emojiMotion;
  final String captionAnimation;
  final bool punctuationEnabled;
  final String textLabelType;
  final String textLabelText;
  final String videoShadowId;
  final List<CameraZoomCue> zoomCues;

  const EditorState({
    this.project,
    this.currentTime = 0.0,
    this.isPlaying = false,
    this.activeTab = EditorTab.caption,
    this.previousTab = EditorTab.caption,
    this.hasUnsavedChanges = false,
    this.showCjkFontPrompt = false,
    this.revision = 0,
    this.findReplaceCounter = 0,
    this.canUndo = false,
    this.canRedo = false,
    this.retentionBarConfig = const RetentionProgressBarConfig(),
    this.backgroundMusicConfig = const BackgroundMusicConfig(),
    this.hookTitleConfig = const HookTitleConfig(),
    this.bRollClips = const [],
    this.comments = const [],
    this.safeZoneGuide = SafeZonePlatform.none,
    this.isProxyActive = false,
    this.isGeneratingProxy = false,
    this.proxyProgress = 0.0,
    this.chapters = const [],
    this.videoBrightness = 1.0,
    this.videoContrast = 1.0,
    this.videoSaturation = 1.0,
    this.videoTemperature = 1.0,
    this.coverFrameTime,
    this.titleLineBackdrop = 'solid',
    this.titleLineDarkness = 0.70,
    this.strokeColorHex = '#000000',
    this.emojiPosition = 'top',
    this.emojiMotion = 'auto',
    this.captionAnimation = 'auto',
    this.punctuationEnabled = true,
    this.textLabelType = 'none',
    this.textLabelText = '',
    this.videoShadowId = 'none',
    this.zoomCues = const [],
  });

  EditorState copyWith({
    Object? project = const Object(),
    double? currentTime,
    bool? isPlaying,
    EditorTab? activeTab,
    EditorTab? previousTab,
    bool? hasUnsavedChanges,
    bool? showCjkFontPrompt,
    int? revision,
    int? findReplaceCounter,
    bool? canUndo,
    bool? canRedo,
    RetentionProgressBarConfig? retentionBarConfig,
    BackgroundMusicConfig? backgroundMusicConfig,
    HookTitleConfig? hookTitleConfig,
    List<BRollClip>? bRollClips,
    List<ProjectComment>? comments,
    SafeZonePlatform? safeZoneGuide,
    bool? isProxyActive,
    bool? isGeneratingProxy,
    double? proxyProgress,
    List<VideoChapter>? chapters,
    double? videoBrightness,
    double? videoContrast,
    double? videoSaturation,
    double? videoTemperature,
    Object? coverFrameTime = const Object(),
    String? titleLineBackdrop,
    double? titleLineDarkness,
    String? strokeColorHex,
    String? emojiPosition,
    String? emojiMotion,
    String? captionAnimation,
    bool? punctuationEnabled,
    String? textLabelType,
    String? textLabelText,
    String? videoShadowId,
    List<CameraZoomCue>? zoomCues,
  }) {
    return EditorState(
      project: project == const Object() ? this.project : (project as Project?),
      currentTime: currentTime ?? this.currentTime,
      isPlaying: isPlaying ?? this.isPlaying,
      activeTab: activeTab ?? this.activeTab,
      previousTab: previousTab ?? this.previousTab,
      hasUnsavedChanges: hasUnsavedChanges ?? this.hasUnsavedChanges,
      showCjkFontPrompt: showCjkFontPrompt ?? this.showCjkFontPrompt,
      revision: revision ?? this.revision,
      findReplaceCounter: findReplaceCounter ?? this.findReplaceCounter,
      canUndo: canUndo ?? this.canUndo,
      canRedo: canRedo ?? this.canRedo,
      retentionBarConfig: retentionBarConfig ?? this.retentionBarConfig,
      backgroundMusicConfig: backgroundMusicConfig ?? this.backgroundMusicConfig,
      hookTitleConfig: hookTitleConfig ?? this.hookTitleConfig,
      bRollClips: bRollClips ?? this.bRollClips,
      comments: comments ?? this.comments,
      safeZoneGuide: safeZoneGuide ?? this.safeZoneGuide,
      isProxyActive: isProxyActive ?? this.isProxyActive,
      isGeneratingProxy: isGeneratingProxy ?? this.isGeneratingProxy,
      proxyProgress: proxyProgress ?? this.proxyProgress,
      chapters: chapters ?? this.chapters,
      videoBrightness: videoBrightness ?? this.videoBrightness,
      videoContrast: videoContrast ?? this.videoContrast,
      videoSaturation: videoSaturation ?? this.videoSaturation,
      videoTemperature: videoTemperature ?? this.videoTemperature,
      coverFrameTime: coverFrameTime == const Object() ? this.coverFrameTime : (coverFrameTime as double?),
      titleLineBackdrop: titleLineBackdrop ?? this.titleLineBackdrop,
      titleLineDarkness: titleLineDarkness ?? this.titleLineDarkness,
      strokeColorHex: strokeColorHex ?? this.strokeColorHex,
      emojiPosition: emojiPosition ?? this.emojiPosition,
      emojiMotion: emojiMotion ?? this.emojiMotion,
      captionAnimation: captionAnimation ?? this.captionAnimation,
      punctuationEnabled: punctuationEnabled ?? this.punctuationEnabled,
      textLabelType: textLabelType ?? this.textLabelType,
      textLabelText: textLabelText ?? this.textLabelText,
      videoShadowId: videoShadowId ?? this.videoShadowId,
      zoomCues: zoomCues ?? this.zoomCues,
    );
  }

  Set<int> get titleChunkIndices {
    final proj = project;
    if (proj == null || proj.words.isEmpty) return const {};
    final chunks = CaptionEngine.buildChunks(
      proj.words,
      proj.segments,
      proj.trimStart,
      proj.trimEnd > 0 ? proj.trimEnd : proj.duration,
      proj.config.subs.chunkSize,
      proj.config.subs.chunkLineMaxLength,
      includeHidden: true,
    );
    final indices = <int>{};
    for (int i = 0; i < chunks.length; i++) {
      if (chunks[i].words.any((w) => w.type == 'title')) {
        indices.add(i);
      }
    }
    return indices;
  }
}

