part of 'editor_controller.dart';

class HistoryEntry {
  final List<WordSchema> words;
  final ProjectConfigSchema config;
  final double trimStart;
  final double trimEnd;
  final List<VideoSegmentSchema> segments;
  final RetentionProgressBarConfig retentionBarConfig;
  final BackgroundMusicConfig backgroundMusicConfig;
  final HookTitleConfig hookTitleConfig;
  final List<BRollClip> bRollClips;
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

  const HistoryEntry({
    required this.words,
    required this.config,
    required this.trimStart,
    required this.trimEnd,
    required this.segments,
    this.retentionBarConfig = const RetentionProgressBarConfig(),
    this.backgroundMusicConfig = const BackgroundMusicConfig(),
    this.hookTitleConfig = const HookTitleConfig(),
    this.bRollClips = const [],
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
  });
}

/// Undo/redo history management for [EditorController]. Depends on the shared
/// state and clone helpers from [EditorCoreMixin].
mixin EditorHistoryMixin on EditorCoreMixin {
  // --- History Management (Undo / Redo) ---

  /// Depth counter for continuous gestures (slider/trim-handle drags). While
  /// > 0, [_recordChange] still bumps the revision so the UI previews live,
  /// but suppresses per-tick history entries — the gesture end collapses the
  /// whole drag into a single undo step instead of dozens.
  int _historyBatchDepth = 0;

  /// Begin a continuous gesture (e.g. a slider or trim-handle drag). Every
  /// change during the gesture keeps updating state and revision for live
  /// preview, but per-tick history entries are suppressed. Pair with
  /// [endHistoryBatch] — a drag is one undo step, not one per tick.
  void beginHistoryBatch() {
    _historyBatchDepth++;
  }

  /// End a continuous gesture begun with [beginHistoryBatch]. When the last
  /// nested batch ends, records a single history entry and triggers the
  /// debounced auto-save.
  void endHistoryBatch() {
    if (_historyBatchDepth <= 0) return;
    _historyBatchDepth--;
    if (_historyBatchDepth == 0) {
      _recordChange();
      _saveExtendedPrefs();
      _autoSave();
      LoggerService.instance.action('EditorController', 'Committed gesture changes to history and triggered auto-save.');
    }
  }

  void _recordChange() {
    final project = state.project;
    if (project == null) return;

    // During a continuous gesture, skip per-tick history entries — the batch
    // end records one entry for the whole drag. Revision still bumps so
    // providers rebuild for live preview.
    if (_historyBatchDepth > 0) {
      state = state.copyWith(
        revision: state.revision + 1,
        canUndo: _historyIndex > 0,
        canRedo: _historyIndex < _history.length - 1,
      );
      return;
    }

    // Remove any redo history beyond the current index
    if (_historyIndex < _history.length - 1) {
      _history.removeRange(_historyIndex + 1, _history.length);
    }

    // Shallow copy the words list (structural sharing)
    // Individual words are treated as immutable and only cloned when modified
    final entry = HistoryEntry(
      words: List<WordSchema>.from(project.words),
      config: _cloneConfig(project.config),
      trimStart: project.trimStart,
      trimEnd: project.trimEnd,
      segments: _cloneSegments(project.segments),
      retentionBarConfig: state.retentionBarConfig,
      backgroundMusicConfig: state.backgroundMusicConfig,
      hookTitleConfig: state.hookTitleConfig,
      bRollClips: List<BRollClip>.from(state.bRollClips),
      videoBrightness: state.videoBrightness,
      videoContrast: state.videoContrast,
      videoSaturation: state.videoSaturation,
      videoTemperature: state.videoTemperature,
      coverFrameTime: state.coverFrameTime,
      titleLineBackdrop: state.titleLineBackdrop,
      titleLineDarkness: state.titleLineDarkness,
      strokeColorHex: state.strokeColorHex,
      emojiPosition: state.emojiPosition,
      emojiMotion: state.emojiMotion,
      captionAnimation: state.captionAnimation,
      punctuationEnabled: state.punctuationEnabled,
    );

    _history.add(entry);
    if (_history.length > _kMaxHistory) {
      _history.removeAt(0);
    }
    _historyIndex = _history.length - 1;

    state = state.copyWith(
      revision: state.revision + 1,
      canUndo: _historyIndex > 0,
      canRedo: _historyIndex < _history.length - 1,
    );
  }

  void _restoreHistoryEntry(HistoryEntry entry, Project project) {
    final restored = _cloneProject(project);
    restored.words = List<WordSchema>.from(entry.words);
    restored.config = _cloneConfig(entry.config);
    restored.trimStart = entry.trimStart;
    restored.trimEnd = entry.trimEnd;
    restored.segments = _cloneSegments(entry.segments);

    state = state.copyWith(
      project: restored,
      retentionBarConfig: entry.retentionBarConfig,
      backgroundMusicConfig: entry.backgroundMusicConfig,
      hookTitleConfig: entry.hookTitleConfig,
      bRollClips: List<BRollClip>.from(entry.bRollClips),
      videoBrightness: entry.videoBrightness,
      videoContrast: entry.videoContrast,
      videoSaturation: entry.videoSaturation,
      videoTemperature: entry.videoTemperature,
      coverFrameTime: entry.coverFrameTime,
      titleLineBackdrop: entry.titleLineBackdrop,
      titleLineDarkness: entry.titleLineDarkness,
      strokeColorHex: entry.strokeColorHex,
      emojiPosition: entry.emojiPosition,
      emojiMotion: entry.emojiMotion,
      captionAnimation: entry.captionAnimation,
      punctuationEnabled: entry.punctuationEnabled,
      hasUnsavedChanges: true,
      revision: state.revision + 1,
      canUndo: _historyIndex > 0,
      canRedo: _historyIndex < _history.length - 1,
    );

    final projectId = restored.projectId;
    if (projectId.isNotEmpty) {
      RetentionProgressBarService.instance.saveConfig(projectId, entry.retentionBarConfig);
      BackgroundMusicService.instance.saveConfig(projectId, entry.backgroundMusicConfig);
      HookTitleService.instance.saveConfig(projectId, entry.hookTitleConfig);
      BRollStorageService.instance.saveClips(projectId, entry.bRollClips);
      _saveExtendedPrefs();
    }
    _autoSave();
  }

  void undo() {
    final project = state.project;
    if (project == null || _historyIndex <= 0) return;

    _historyIndex--;
    final prevEntry = _history[_historyIndex];
    LoggerService.instance.action('EditorController', 'Executed Undo operation. Moving to index $_historyIndex / ${_history.length - 1}.');
    _restoreHistoryEntry(prevEntry, project);
  }

  void redo() {
    final project = state.project;
    if (project == null || _historyIndex >= _history.length - 1) return;

    _historyIndex++;
    final nextEntry = _history[_historyIndex];
    LoggerService.instance.action('EditorController', 'Executed Redo operation. Moving to index $_historyIndex / ${_history.length - 1}.');
    _restoreHistoryEntry(nextEntry, project);
  }

  /// Commits a history step and triggers database write.
  /// Used after quiet operations (e.g. at the end of a drag).
  void commitHistoryAndSave() {
    final project = state.project;
    if (project == null) return;
    _recordChange();
    _saveExtendedPrefs();
    _autoSave();
    LoggerService.instance.action('EditorController', 'Committed quiet timeline changes to history and triggered auto-save.');
  }
}
