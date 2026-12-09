part of 'editor_controller.dart';

/// Maximum undo/redo history entries kept per editor session.
const int _kMaxHistory = 50;

/// Shared state, deep-clone helpers, persistence, and session-level actions
/// for [EditorController]. Mixed in first so the other controller mixins can
/// rely on its members.
mixin EditorCoreMixin on StateNotifier<EditorState> {
  /// Riverpod reference — carried by [EditorController] for future needs.
  Ref get ref;

  final IsarService _dbService = IsarService.instance;
  final _uuid = const Uuid();

  // Undo/Redo Stacks
  final List<HistoryEntry> _history = [];
  int _historyIndex = -1;

  // Debounce timer for auto-save to prevent 60 writes/sec during slider drags
  Timer? _autoSaveTimer;

  bool _isDisposed = false;

  /// Initialize the controller with a loaded project and reset the history stack
  void setProject(Project project) {
    LoggerService.instance.info('EditorController',
        'Project "${project.name}" loaded into editor session. ID: ${project.projectId}. Words: ${project.words.length}');
    _history.clear();

    final clonedProject = _cloneProject(project);

    // Asynchronously verify video dimensions to repair legacy/incorrect dimensions (e.g. hardcoded 1920x1080 vertical videos)
    _verifyAndUpdateDimensions(clonedProject);

    // Initialize segments if missing (for legacy projects or newly created projects)
    if (clonedProject.segments == null || clonedProject.segments!.isEmpty) {
      final start = clonedProject.trimStart;
      final end = (clonedProject.trimEnd <= 0.0)
          ? clonedProject.duration
          : clonedProject.trimEnd;
      clonedProject.segments = [
        VideoSegmentSchema()
          ..start = start
          ..end = end > 0.2 ? end : 1.0
          ..isDeleted = false,
      ];
    }

    final initialRetentionConfig =
        RetentionProgressBarService.instance.getConfig(clonedProject.projectId);
    final initialBgmConfig =
        BackgroundMusicService.instance.getConfig(clonedProject.projectId);
    final initialHookTitleConfig =
        HookTitleService.instance.getConfig(clonedProject.projectId);
    final initialBRollClips =
        BRollStorageService.instance.getClips(clonedProject.projectId);
    final initialExtPrefs =
        EditorExtendedPrefsService.instance.getPrefs(clonedProject.projectId);
    final initialComments =
        ProjectCollaborationService.instance.getCommentsSync(clonedProject.projectId);
    const initialChapters = <VideoChapter>[];

    // Capture current references dynamically inside structural sharing memento
    final initialEntry = HistoryEntry(
      words: List<WordSchema>.from(
          clonedProject.words), // Structural sharing (shallow copy)
      config: _cloneConfig(clonedProject.config),
      trimStart: clonedProject.trimStart,
      trimEnd: clonedProject.trimEnd,
      segments: _cloneSegments(clonedProject.segments),
      retentionBarConfig: initialRetentionConfig,
      backgroundMusicConfig: initialBgmConfig,
      hookTitleConfig: initialHookTitleConfig,
      bRollClips: List<BRollClip>.from(initialBRollClips),
      videoBrightness: initialExtPrefs.videoBrightness,
      videoContrast: initialExtPrefs.videoContrast,
      videoSaturation: initialExtPrefs.videoSaturation,
      videoTemperature: initialExtPrefs.videoTemperature,
      coverFrameTime: initialExtPrefs.coverFrameTime,
      titleLineBackdrop: initialExtPrefs.titleLineBackdrop,
      titleLineDarkness: initialExtPrefs.titleLineDarkness,
      strokeColorHex: initialExtPrefs.strokeColorHex,
      emojiPosition: initialExtPrefs.emojiPosition,
      emojiMotion: initialExtPrefs.emojiMotion,
      captionAnimation: initialExtPrefs.captionAnimation,
      punctuationEnabled: initialExtPrefs.punctuationEnabled,
    );
    _history.add(initialEntry);
    _historyIndex = 0;

    state = EditorState(
      project: clonedProject,
      currentTime: clonedProject.trimStart,
      isPlaying: false,
      activeTab: EditorTab.caption,
      hasUnsavedChanges: false,
      revision: 1,
      retentionBarConfig: initialRetentionConfig,
      backgroundMusicConfig: initialBgmConfig,
      hookTitleConfig: initialHookTitleConfig,
      bRollClips: initialBRollClips,
      comments: initialComments,
      chapters: initialChapters,
      videoBrightness: initialExtPrefs.videoBrightness,
      videoContrast: initialExtPrefs.videoContrast,
      videoSaturation: initialExtPrefs.videoSaturation,
      videoTemperature: initialExtPrefs.videoTemperature,
      coverFrameTime: initialExtPrefs.coverFrameTime,
      titleLineBackdrop: initialExtPrefs.titleLineBackdrop,
      titleLineDarkness: initialExtPrefs.titleLineDarkness,
      strokeColorHex: initialExtPrefs.strokeColorHex,
      emojiPosition: initialExtPrefs.emojiPosition,
      emojiMotion: initialExtPrefs.emojiMotion,
      captionAnimation: initialExtPrefs.captionAnimation,
      punctuationEnabled: initialExtPrefs.punctuationEnabled,
      videoShadowId: 'none',
      textLabelType: 'none',
      textLabelText: '',
    );

    // Asynchronously load persisted config from storage if not already in cache
    RetentionProgressBarService.instance.loadConfig(clonedProject.projectId).then((loadedConfig) {
      if (!mounted) return;
      if (state.project?.projectId == clonedProject.projectId &&
          state.retentionBarConfig == initialRetentionConfig &&
          loadedConfig != state.retentionBarConfig) {
        state = state.copyWith(retentionBarConfig: loadedConfig);
        _syncInitialHistoryBaseline();
      }
    });

    // Asynchronously load persisted hook title config from storage
    HookTitleService.instance.loadConfig(clonedProject.projectId).then((loadedHook) {
      if (!mounted) return;
      if (state.project?.projectId == clonedProject.projectId &&
          state.hookTitleConfig == initialHookTitleConfig &&
          loadedHook != state.hookTitleConfig) {
        state = state.copyWith(hookTitleConfig: loadedHook);
        _syncInitialHistoryBaseline();
      }
    });

    // Asynchronously load persisted background music config from storage
    BackgroundMusicService.instance.loadConfig(clonedProject.projectId).then((loadedBgm) {
      if (!mounted) return;
      if (state.project?.projectId == clonedProject.projectId &&
          state.backgroundMusicConfig == initialBgmConfig &&
          loadedBgm != state.backgroundMusicConfig) {
        state = state.copyWith(backgroundMusicConfig: loadedBgm);
        _syncInitialHistoryBaseline();
      }
    });

    // Asynchronously load persisted B-roll clips from storage
    BRollStorageService.instance.loadClips(clonedProject.projectId).then((loadedClips) {
      if (!mounted) return;
      if (state.project?.projectId == clonedProject.projectId &&
          state.bRollClips.isEmpty &&
          loadedClips.isNotEmpty) {
        state = state.copyWith(bRollClips: loadedClips);
        _syncInitialHistoryBaseline();
      }
    });

    // Asynchronously load persisted extended editor preferences from storage
    EditorExtendedPrefsService.instance.loadPrefs(clonedProject.projectId).then((loadedPrefs) {
      if (!mounted) return;
      if (state.project?.projectId == clonedProject.projectId) {
        state = state.copyWith(
          videoBrightness: loadedPrefs.videoBrightness,
          videoContrast: loadedPrefs.videoContrast,
          videoSaturation: loadedPrefs.videoSaturation,
          videoTemperature: loadedPrefs.videoTemperature,
          coverFrameTime: loadedPrefs.coverFrameTime,
          titleLineBackdrop: loadedPrefs.titleLineBackdrop,
          titleLineDarkness: loadedPrefs.titleLineDarkness,
          strokeColorHex: loadedPrefs.strokeColorHex,
          emojiPosition: loadedPrefs.emojiPosition,
          emojiMotion: loadedPrefs.emojiMotion,
          captionAnimation: loadedPrefs.captionAnimation,
          punctuationEnabled: loadedPrefs.punctuationEnabled,
          zoomCues: loadedPrefs.zoomCues,
        );
        _syncInitialHistoryBaseline();
      }
    });

    // Asynchronously load persisted comments from storage if not already in cache
    ProjectCollaborationService.instance.getComments(clonedProject.projectId).then((loadedComments) {
      if (!mounted) return;
      if (state.project?.projectId == clonedProject.projectId &&
          state.comments.isEmpty &&
          loadedComments.isNotEmpty) {
        state = state.copyWith(comments: loadedComments);
      }
    });

    // Check if an editing proxy already exists for this video
    if (!kIsWeb) {
      VideoProxyService.instance.getProxyInfo(clonedProject.projectId, clonedProject.videoPath).then((info) {
        if (!mounted) return;
        if (state.project?.projectId == clonedProject.projectId && info.exists) {
          state = state.copyWith(isProxyActive: true);
        }
      });
    }
  }

  /// Synchronizes the initial history entry (_history[0]) when async project prefs finish loading
  /// before the user has performed any edits, preventing Undo from reverting to unloaded defaults.
  void _syncInitialHistoryBaseline() {
    final project = state.project;
    if (project == null || _history.length != 1 || _historyIndex != 0) return;
    _history[0] = HistoryEntry(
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
  }

  /// Persists current extended editor state fields into [EditorExtendedPrefsService].
  void _saveExtendedPrefs({bool? cleanAudioEnabled}) {
    final projectId = state.project?.projectId;
    if (projectId == null || projectId.isEmpty) return;
    final prev = EditorExtendedPrefsService.instance.getPrefs(projectId);
    EditorExtendedPrefsService.instance.savePrefs(
      projectId,
      EditorExtendedPrefs(
        strokeColorHex: state.strokeColorHex,
        emojiPosition: state.emojiPosition,
        emojiMotion: state.emojiMotion,
        captionAnimation: state.captionAnimation,
        punctuationEnabled: state.punctuationEnabled,
        videoBrightness: state.videoBrightness,
        videoContrast: state.videoContrast,
        videoSaturation: state.videoSaturation,
        videoTemperature: state.videoTemperature,
        coverFrameTime: state.coverFrameTime,
        titleLineBackdrop: state.titleLineBackdrop,
        titleLineDarkness: state.titleLineDarkness,
        cleanAudioEnabled: cleanAudioEnabled ?? prev.cleanAudioEnabled,
        zoomCues: state.zoomCues,
      ),
    );
  }

  // --- Playback Settings ---

  void setCurrentTime(double time) {
    state = state.copyWith(currentTime: time);
  }

  void setIsPlaying(bool playing) {
    state = state.copyWith(isPlaying: playing);
  }

  void setActiveTab(EditorTab tab) {
    if (tab == EditorTab.shortcuts) {
      if (state.activeTab != EditorTab.shortcuts) {
        state = state.copyWith(previousTab: state.activeTab, activeTab: tab);
      }
    } else {
      state = state.copyWith(activeTab: tab);
    }
  }

  void closeShortcuts() {
    if (state.activeTab == EditorTab.shortcuts) {
      state = state.copyWith(activeTab: state.previousTab);
    }
  }

  // --- Project Management ---

  /// Mark project status completed
  void markCompleted() {
    final project = state.project;
    if (project == null) return;

    final updated = _cloneProject(project);
    updated.status = 'completed';
    state = state.copyWith(
        project: updated,
        hasUnsavedChanges: true,
        revision: state.revision + 1);
    _autoSave();
  }

  /// Persist local changes to Isar database
  Future<void> saveProject() async {
    final project = state.project;
    if (project != null && _dbService.isInitialized) {
      LoggerService.instance.info('EditorController',
          'Saving project "${project.name}" dynamically to database.');
      _saveExtendedPrefs();
      await _dbService.saveProject(project);
      if (_isDisposed) return;
      if (state.project?.projectId == project.projectId) {
        state = state.copyWith(hasUnsavedChanges: false);
      }
      LoggerService.instance.info(
          'EditorController', 'Project "${project.name}" saved successfully.');
    }
  }

  void _autoSave() {
    _autoSaveTimer?.cancel();
    if (!SettingsService.instance.isInitialized || !SettingsService.instance.autoSaveEnabled) return;
    _autoSaveTimer = Timer(const Duration(seconds: 3), () async {
      final project = state.project;
      if (project != null && _dbService.isInitialized) {
        if (state.project?.projectId != project.projectId) return;
        LoggerService.instance.info('EditorController',
            'Debounced auto-saving project "${project.name}"...');
        await _dbService.saveProject(project);
        if (_isDisposed) return;
        if (state.project?.projectId == project.projectId) {
          state = state.copyWith(hasUnsavedChanges: false);
        }
      }
    });
  }

  void resetCjkPrompt() {
    if (_isDisposed) return;
    state = state.copyWith(showCjkFontPrompt: false);
  }

  /// Increments the findReplaceCounter so WordPanel knows to open the Find & Replace dialog.
  /// Called by the Ctrl+F keyboard shortcut in EditorScreen.
  void triggerFindReplace() {
    if (_isDisposed) return;
    state = state.copyWith(findReplaceCounter: state.findReplaceCounter + 1);
    LoggerService.instance.action('EditorController',
        'Find & Replace triggered via keyboard shortcut (counter: ${state.findReplaceCounter}).');
  }

  /// Explicitly flushes and awaits any pending unsaved changes to the database.
  /// Prevents race conditions and data loss when transitioning screens or closing.
  Future<void> flushSave() async {
    _autoSaveTimer?.cancel();
    final project = state.project;
    if (state.hasUnsavedChanges && project != null && _dbService.isInitialized) {
      try {
        _saveExtendedPrefs();
        await _dbService.saveProject(project);
        if (!_isDisposed) {
          state = state.copyWith(hasUnsavedChanges: false);
        }
        LoggerService.instance.info('EditorController', 'Successfully flushed unsaved changes for project "${project.name}"');
      } catch (e) {
        LoggerService.instance.debug('EditorCoreMixin: flushSave failed: $e');
      }
    }
  }

  @override
  void dispose() {
    _isDisposed = true;
    _autoSaveTimer?.cancel();
    final project = state.project;
    // Fire-and-forget final save: only attempt if Isar is still open.
    // The IsarService.close() call in _cleanTeardownAndExit() runs concurrently
    // with Flutter's disposal, so we must check isInitialized to avoid
    // writing to an already-closed database instance.
    if (state.hasUnsavedChanges &&
        project != null &&
        _dbService.isInitialized) {
      LoggerService.instance.info('EditorController',
          'Final save on dispose for project "${project.name}"...');
      _saveExtendedPrefs();
      unawaited(_dbService.saveProject(project).catchError((Object e) {
        LoggerService.instance.debug('EditorCoreMixin: Final save on dispose failed: $e');
      }));
    }
    WhisperService.instance.cancelActiveTranscription();
    super.dispose();
  }

  // --- Deep Cloning Helpers ---

  /// Delegates to [SchemaClones] for unified entity cloning.
  ///
  /// Structural sharing: `_cloneProject` maintains a shallow copy of the word
  /// list for fast history snapshotting on the hot edit path, while individual
  /// word mutation operations clone-then-replace modified elements.
  Project _cloneProject(Project p) {
    final clone = Project()
      ..id = p.id
      ..projectId = p.projectId
      ..name = p.name
      ..videoPath = p.videoPath
      ..duration = p.duration
      ..width = p.width
      ..height = p.height
      ..createdAt = p.createdAt
      ..trimStart = p.trimStart
      ..trimEnd = p.trimEnd
      ..status = p.status
      ..thumbnailPath = p.thumbnailPath
      ..config = _cloneConfig(p.config)
      ..words = List<WordSchema>.from(p
          .words) // Shallow copy for structural sharing — see class doc comment above
      ..segments = _cloneSegments(p.segments);
    return clone;
  }

  WordSchema _cloneWord(WordSchema w) => SchemaClones.cloneWord(w);

  ProjectConfigSchema _cloneConfig(ProjectConfigSchema c) =>
      SchemaClones.cloneConfig(c);

  List<VideoSegmentSchema> _cloneSegments(List<VideoSegmentSchema>? source) {
    if (source == null) return [];
    return source.map(SchemaClones.cloneSegment).toList();
  }

  Future<void> _verifyAndUpdateDimensions(Project project) async {
    if (kIsWeb) return;
    if (!kIsWeb &&
        (Platform.isAndroid ||
            Platform.isIOS ||
            Platform.environment.containsKey('FLUTTER_TEST'))) {
      return; // Skip ffprobe verification on mobile, web, and tests — dimensions from DB are sufficient
    }

    try {
      final metadata = await probeVideoMetadata(
        videoPath: project.videoPath,
        ffprobePath: FfmpegLocator.instance.resolveFfprobe(
          configured: SettingsService.instance.ffmpegCliPath,
        ),
      );
      if (_isDisposed) return;
      if (metadata == null) return;

      final w = metadata.width;
      final h = metadata.height;

      if (project.width != w || project.height != h) {
        LoggerService.instance.log(LogLevel.warning, 'EditorController',
            'Project dimensions mismatch detected for ${project.name}. DB: ${project.width}x${project.height}, Real: ${w}x$h. Repairing database record...');

        final currentProject = state.project;
        if (currentProject != null &&
            currentProject.projectId == project.projectId) {
          final updated = _cloneProject(currentProject);
          updated.width = w;
          updated.height = h;
          if (_dbService.isInitialized) {
            await _dbService.saveProject(updated);
            if (_isDisposed) return;
          }
          if (state.project?.projectId == project.projectId) {
            state =
                state.copyWith(project: updated, revision: state.revision + 1);
          }
        }
      }
    } catch (e) {
      if (e is ProcessException) {
        LoggerService.instance.log(
            LogLevel.warning,
            'EditorController',
            'ffprobe executable was not found in standard PATH or configured directories. '
                'Please install FFmpeg or configure its path in Settings to enable automatic video dimension verification. Detail: $e');
      } else {
        LoggerService.instance.log(LogLevel.error, 'EditorController',
            'Failed to verify project dimensions: $e');
      }
    }
  }

  /// Updates project dimensions immutably without clearing the undo/redo history stack.
  void updateDimensions(int width, int height) {
    final current = state.project;
    if (current == null) return;
    if (current.width == width && current.height == height) return;

    final updated = _cloneProject(current);
    updated.width = width;
    updated.height = height;

    if (_dbService.isInitialized) {
      unawaited(_dbService.saveProject(updated).catchError((Object e) {
        LoggerService.instance.debug('EditorCoreMixin: saveProject failed on dimension change: $e');
      }));
    }
    state = state.copyWith(project: updated, revision: state.revision + 1);
    LoggerService.instance.info('EditorController', 'Updated dimensions to $width x $height (history preserved)');
  }

  /// Updates project duration immutably without clearing the undo/redo history stack.
  void updateDuration(double duration) {
    final current = state.project;
    if (current == null) return;
    if ((current.duration - duration).abs() < 0.05) return;

    final updated = _cloneProject(current);
    updated.duration = duration;
    if (updated.trimEnd > duration || updated.trimEnd <= 0) {
      updated.trimEnd = duration;
    }

    // Clamp existing segments so they never extend past new duration
    if (updated.segments != null && updated.segments!.isNotEmpty) {
      final validSegments = <VideoSegmentSchema>[];
      for (final s in updated.segments!) {
        final start = (s.start ?? 0.0).clamp(0.0, duration);
        final end = (s.end ?? duration).clamp(start, duration);
        if (start < end) {
          validSegments.add(VideoSegmentSchema()
            ..start = start
            ..end = end
            ..isDeleted = s.isDeleted);
        }
      }
      if (validSegments.isEmpty) {
        validSegments.add(VideoSegmentSchema()
          ..start = 0.0
          ..end = duration
          ..isDeleted = false);
      }
      updated.segments = validSegments;
    }

    if (_dbService.isInitialized) {
      unawaited(_dbService.saveProject(updated).catchError((Object e) {
        LoggerService.instance.debug('EditorCoreMixin: saveProject failed on duration change: $e');
      }));
    }
    state = state.copyWith(project: updated, revision: state.revision + 1);
    LoggerService.instance.info('EditorController',
        'Updated duration to ${duration.toStringAsFixed(2)}s (segments clamped, history preserved)');
  }

  /// Sets the active platform safe-zone guide overlay (TikTok, Reels, Shorts, SMPTE)
  void setSafeZoneGuide(SafeZonePlatform platform) {
    state = state.copyWith(safeZoneGuide: platform);
    LoggerService.instance.action('EditorController', 'Set safe zone guide overlay to ${platform.name}');
  }

  /// Sets the active video chapters immutably.
  void setChapters(List<VideoChapter> chapters) {
    state = state.copyWith(chapters: List<VideoChapter>.from(chapters));
    LoggerService.instance.action('EditorController', 'Updated chapters (${chapters.length} markers)');
  }

  /// Toggles between editing proxy playback and full-resolution media playback.
  Future<void> toggleProxyMode() async {
    final proj = state.project;
    if (proj == null || kIsWeb) return;

    if (state.isProxyActive) {
      state = state.copyWith(isProxyActive: false);
      LoggerService.instance.action('EditorController', 'Switched playback to original media.');
    } else {
      final info = await VideoProxyService.instance.getProxyInfo(proj.projectId, proj.videoPath);
      if (info.exists) {
        state = state.copyWith(isProxyActive: true);
        LoggerService.instance.action('EditorController', 'Switched playback to 720p editing proxy.');
      } else {
        await generateProxy();
      }
    }
  }

  /// Generates a lightweight 720p editing proxy for high-resolution footage.
  Future<bool> generateProxy() async {
    final proj = state.project;
    if (proj == null || kIsWeb) return false;

    state = state.copyWith(isGeneratingProxy: true, proxyProgress: 0.0);
    LoggerService.instance.action('EditorController', 'Generating editing proxy for ${proj.projectId}...');

    try {
      final proxyPath = await VideoProxyService.instance.generateProxy(
        projectId: proj.projectId,
        sourceVideoPath: proj.videoPath,
        onProgress: (p) {
          state = state.copyWith(proxyProgress: p);
        },
      );

      if (proxyPath != null) {
        state = state.copyWith(
          isGeneratingProxy: false,
          proxyProgress: 1.0,
          isProxyActive: true,
        );
        LoggerService.instance.info('EditorController', 'Editing proxy ready: $proxyPath');
        return true;
      } else {
        state = state.copyWith(isGeneratingProxy: false);
        return false;
      }
    } catch (e) {
      state = state.copyWith(isGeneratingProxy: false);
      LoggerService.instance.error('EditorController', 'Failed to generate editing proxy: $e');
      return false;
    }
  }
}
