part of 'editor_screen.dart';

extension _EditorScreenLayout on _EditorScreenState {
  Widget _buildPreviewVideoLayer(BoxFit fit) {
    return Consumer(
      builder: (context, ref, _) {
        final b = ref.watch(editorProvider.select((s) => s.videoBrightness));
        final c = ref.watch(editorProvider.select((s) => s.videoContrast));
        final sat = ref.watch(editorProvider.select((s) => s.videoSaturation));
        final temp = ref.watch(editorProvider.select((s) => s.videoTemperature));
        final zoomCues = ref.watch(editorProvider.select((s) => s.zoomCues));
        final t = ref.watch(editorProvider.select((s) => s.currentTime));
        final scale = CameraZoomCue.scaleAt(zoomCues, t);
        return ClipRect(
          child: Transform.scale(
            scale: scale,
            alignment: Alignment.center,
            child: ColorFiltered(
              colorFilter: VideoColorFilterUtils.calculateColorFilter(
                brightness: b,
                contrast: c,
                saturation: sat,
                temperature: temp,
              ),
              child: Video(controller: _videoController!, controls: null, fit: fit),
            ),
          ),
        );
      },
    );
  }

  // --- FULLSCREEN MODE ---
  Widget _buildFullscreenMode(Project project, List<Chunk> chunks, double aspectRatio) {
    return Scaffold(
      backgroundColor: AppTheme.background,
      body: MouseRegion(
        onHover: (_) => _showControls(),
        child: GestureDetector(
          onTap: _togglePlayback,
          child: Column(
            children: [
              Expanded(
                child: Center(
                  child: _videoController != null
                      ? AspectRatio(
                          aspectRatio: aspectRatio,
                          child: Stack(
                            children: [
                                if (_videoFit == BoxFit.contain)
                                  Positioned.fill(
                                    child: ClipRect(
                                      child: ImageFiltered(
                                        imageFilter: ImageFilter.blur(sigmaX: 28, sigmaY: 28),
                                        child: ColorFiltered(
                                          colorFilter: ColorFilter.mode(
                                            Colors.black.withValues(alpha: 0.35),
                                            BlendMode.darken,
                                          ),
                                          child: Video(controller: _videoController!, controls: null, fit: BoxFit.cover),
                                        ),
                                      ),
                                    ),
                                  ),
                              Positioned.fill(child: _buildPreviewVideoLayer(_videoFit)),
                              Positioned.fill(
                                child: Consumer(
                                  builder: (context, ref, child) {
                                    final currentTime = ref.watch(editorProvider.select((s) => s.currentTime));
                                    final retentionConfig = ref.watch(editorProvider.select((s) => s.retentionBarConfig));
                                    final hookTitleConfig = ref.watch(editorProvider.select((s) => s.hookTitleConfig));
                                    final safeZone = ref.watch(editorProvider.select((s) => s.safeZoneGuide));
                                    final bRollClips = ref.watch(editorProvider.select((s) => s.bRollClips));
                                    return Stack(
                                      fit: StackFit.expand,
                                      children: [
                                        BRollOverlay(
                                          currentTime: currentTime,
                                          bRollClips: bRollClips,
                                          videoWidth: project.width.toDouble(),
                                          videoHeight: project.height.toDouble(),
                                        ),
                                        SafeZoneOverlay(
                                          platform: safeZone,
                                          videoWidth: project.width.toDouble(),
                                          videoHeight: project.height.toDouble(),
                                        ),
                                        RetentionProgressBarOverlay(
                                          currentTime: currentTime,
                                          duration: project.duration,
                                          config: retentionConfig,
                                          scale: 1.8,
                                        ),
                                        HookTitleOverlay(
                                          currentTime: currentTime,
                                          config: hookTitleConfig,
                                          videoWidth: project.width.toDouble(),
                                          videoHeight: project.height.toDouble(),
                                        ),
                                        if (_captionsVisible)
                                          CaptionOverlay(
                                            chunks: chunks,
                                            currentTime: currentTime,
                                            config: project.config,
                                            scale: 1.8,
                                            videoWidth: project.width.toDouble(),
                                            videoHeight: project.height.toDouble(),
                                            isControlsVisible: _controlsVisible,
                                          ),
                                      ],
                                    );
                                  },
                                ),
                              ),
                            ],
                          ),
                        )
                      : CircularProgressIndicator(color: AppTheme.accentOrange),
                ),
              ),
              if (_controlsVisible)
                Padding(
                  padding: const EdgeInsets.fromLTRB(16, 0, 16, 12),
                  child: _buildVideoControls(project: project, isFullscreen: true),
                ),
            ],
          ),
        ),
      ),
    );
  }

  // --- HEADER BAR ---
  Widget _buildHeaderBar(Project project, bool isCompactWidth) {
    final headerBar = EditorHeaderBar(
      project: project,
      isCompactWidth: isCompactWidth,
      desktopSidebarOpen: _desktopSidebarOpen,
      onToggleSidebar: () {
        _updateLayout(() {
          _desktopSidebarOpen = !_desktopSidebarOpen;
        });
      },
      onSave: _handleSave,
      onExport: _showExportDialog,
      onBack: _cleanupAndExit,
    );

    if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
      return SafeArea(
        bottom: false,
        child: headerBar,
      );
    }
    return headerBar;
  }

  void _showExportDialog() {
    showExportProjectDialog(context);
  }

  double _computeMinTimelineHeight(double screenHeight) {
    if (screenHeight < 520) {
      return (screenHeight * 0.20).clamp(65.0, 95.0).toDouble();
    }
    return 100.0;
  }

  double _computeMaxTimelineHeight(double screenHeight, double minTimelineH) {
    if (screenHeight < 520) {
      return (screenHeight * 0.26).clamp(minTimelineH, 120.0).toDouble();
    }
    return 145.0;
  }

  // --- LANDSCAPE LAYOUT (side-by-side, resizable) ---
  Widget _buildLandscapeLayout(Project project, List<Chunk> chunks, double aspectRatio, AssetVerificationResult verification) {
    final mediaSize = MediaQuery.of(context).size;
    final screenWidth = mediaSize.width;
    final screenHeight = mediaSize.height;

    final minTimelineH = _computeMinTimelineHeight(screenHeight);
    final maxTimelineH = _computeMaxTimelineHeight(screenHeight, minTimelineH);
    final timelineSpan = math.max(1.0, maxTimelineH - minTimelineH);
    final effectiveTimelineHeight =
        minTimelineH + (_timelineResizeFactor.clamp(0.0, 1.0) * timelineSpan);

    // Balanced desktop split: compact studio minimum so controls & preview never get crushed
    final minStudioWidth = screenWidth < 900
        ? (screenWidth * 0.36).clamp(240.0, 380.0).toDouble()
        : (screenWidth * 0.34).clamp(320.0, 440.0).toDouble();
    final maxStudioWidth = math.max(
      minStudioWidth + 40.0,
      math.min(screenWidth * 0.58, screenWidth - 320.0),
    );
    final studioSpan = math.max(1.0, maxStudioWidth - minStudioWidth);
    final effectiveStudioWidth =
        minStudioWidth + (_sidebarResizeFactor.clamp(0.0, 1.0) * studioSpan);

    final theme = ref.watch(themeProvider);

    return Column(
      children: [
        Expanded(
          child: Stack(
            children: [
              Row(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  // LEFT AREA: Studio Workspace Card (EditorSidebar)
                  if (_desktopSidebarOpen) ...[
                    SizedBox(
                      width: effectiveStudioWidth,
                      child: Container(
                        margin: const EdgeInsets.fromLTRB(10, 10, 5, 10),
                        decoration: AppTheme.glassDecoration(
                          color: AppTheme.cardBg,
                          borderRadius: 16,
                          borderOpacity: 0.10,
                        ),
                        clipBehavior: Clip.antiAlias,
                        child: EditorSidebar(
                          onRetranscribe: executeRetranscribe,
                        ),
                      ),
                    ),
                    // Vertical Resizable Divider (Studio Workspace <-> Video Preview)
                    GestureDetector(
                      behavior: HitTestBehavior.translucent,
                      onHorizontalDragUpdate: (details) {
                        _updateLayout(() {
                          final nextW = (effectiveStudioWidth + details.delta.dx)
                              .clamp(minStudioWidth, maxStudioWidth);
                          _sidebarResizeFactor =
                              ((nextW - minStudioWidth) / studioSpan).clamp(0.0, 1.0);
                        });
                      },
                      child: MouseRegion(
                        cursor: SystemMouseCursors.resizeLeftRight,
                        child: Container(
                          width: 10,
                          color: AppTheme.transparent,
                          child: Center(
                            child: Container(
                              width: 3,
                              height: 28,
                              decoration: BoxDecoration(
                                color: AppTheme.mutedText.withValues(alpha: 0.35),
                                borderRadius: BorderRadius.circular(1.5),
                              ),
                            ),
                          ),
                        ),
                      ),
                    ),
                  ],
                  // RIGHT AREA: Video Preview Card
                  Expanded(
                    child: Container(
                      margin: EdgeInsets.fromLTRB(_desktopSidebarOpen ? 5 : 10, 10, 10, 10),
                      decoration: AppTheme.glassDecoration(
                        color: AppTheme.cardBg,
                        borderRadius: 16,
                        borderOpacity: 0.10,
                      ),
                      clipBehavior: Clip.antiAlias,
                      child: _buildVideoViewport(project, chunks, aspectRatio, verification),
                    ),
                  ),
                ],
              ),
              // Floating Sidebar Toggle Button: Stays in the exact same location whether sidebar is open or hidden!
              if (platform_utils.isDesktop)
                Positioned(
                  top: 18,
                  left: 26,
                  child: Tooltip(
                    message: _desktopSidebarOpen ? 'Hide Sidebar (◫)' : 'Show Sidebar (◫)',
                    child: Material(
                      color: Colors.transparent,
                      child: InkWell(
                        onTap: () {
                          _updateLayout(() {
                            _desktopSidebarOpen = !_desktopSidebarOpen;
                          });
                        },
                        borderRadius: BorderRadius.circular(8),
                        child: Container(
                          width: 36,
                          height: 36,
                          decoration: BoxDecoration(
                            color: AppTheme.cardBgElevated.withValues(alpha: 0.95),
                            borderRadius: BorderRadius.circular(8),
                            border: Border.all(
                              color: _desktopSidebarOpen
                                  ? theme.accentOrange.withValues(alpha: 0.45)
                                  : AppTheme.borderGlass,
                              width: 1.2,
                            ),
                            boxShadow: [
                              BoxShadow(
                                color: Colors.black.withValues(alpha: 0.18),
                                blurRadius: 6,
                                offset: const Offset(0, 2),
                              ),
                            ],
                          ),
                          child: Icon(
                            _desktopSidebarOpen ? Icons.view_sidebar : Icons.view_sidebar_outlined,
                            size: 19,
                            color: _desktopSidebarOpen
                                ? theme.accentOrange
                                : AppTheme.secondaryText,
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
            ],
          ),
        ),

        // OPTIONAL: Multi-Track Timeline (Collapsible bottom drawer)
        if (_showBottomTimeline) ...[
          // Horizontal Resizable Divider (Studio & Video <-> Timeline)
          GestureDetector(
            behavior: HitTestBehavior.translucent,
            onVerticalDragUpdate: (details) {
              _updateLayout(() {
                final nextH = (effectiveTimelineHeight - details.delta.dy)
                    .clamp(minTimelineH, maxTimelineH);
                _timelineResizeFactor =
                    ((nextH - minTimelineH) / timelineSpan).clamp(0.0, 1.0);
              });
            },
            child: MouseRegion(
              cursor: SystemMouseCursors.resizeUpDown,
              child: Container(
                height: 10,
                color: AppTheme.transparent,
                child: Center(
                  child: Container(
                    width: 28,
                    height: 3,
                    decoration: BoxDecoration(
                      color: AppTheme.mutedText.withValues(alpha: 0.35),
                      borderRadius: BorderRadius.circular(1.5),
                    ),
                  ),
                ),
              ),
            ),
          ),
          SizedBox(
            height: effectiveTimelineHeight,
            child: Consumer(
              builder: (context, ref, child) {
                final currentTime = ref.watch(editorProvider.select((s) => s.currentTime));
                final bgmConfig = ref.watch(editorProvider.select((s) => s.backgroundMusicConfig));
                final bRollClips = ref.watch(editorProvider.select((s) => s.bRollClips));
                final chapters = ref.watch(editorProvider.select((s) => s.chapters));
                return TimelineWidget(
                  words: project.words,
                  currentTime: currentTime,
                  duration: project.duration,
                  trimStart: project.trimStart,
                  trimEnd: project.trimEnd,
                  segments: project.segments,
                  backgroundMusic: bgmConfig,
                  bRollClips: bRollClips,
                  chapters: chapters,
                  isAudioMuted: _isMuted,
                  onToggleAudioMute: _toggleMute,
                  isCaptionsVisible: _captionsVisible,
                  onToggleCaptionsVisible: () {
                    _updateLayout(() {
                      _captionsVisible = !_captionsVisible;
                    });
                  },
                );
              },
            ),
          ),
        ],
      ],
    );
  }

  // --- PORTRAIT LAYOUT (embedded, resizable, no overlays) ---
  Widget _buildPortraitLayout(Project project, List<Chunk> chunks, double aspectRatio, AssetVerificationResult verification) {
    final screenWidth = MediaQuery.of(context).size.width;
    final isMobileLayout = screenWidth < 600 || !platform_utils.isDesktop;

    if (isMobileLayout) {
      return Consumer(
        builder: (context, ref, child) {
          final activeTab = ref.watch(editorProvider.select((s) => s.activeTab));
          final bool isKeyboardOpen = MediaQuery.of(context).viewInsets.bottom > 0;
          return _buildMobilePortraitLayout(project, chunks, aspectRatio, verification, activeTab, isKeyboardOpen);
        },
      );
    }

    return LayoutBuilder(
      builder: (context, constraints) {
        final availableHeight = constraints.maxHeight;
        return Consumer(
          builder: (context, ref, child) {
            final activeTab = ref.watch(editorProvider.select((s) => s.activeTab));
            final bool isKeyboardOpen = MediaQuery.of(context).viewInsets.bottom > 0;
            final minTimelineH = (availableHeight * 0.22).clamp(
              math.min(availableHeight * 0.28, 30.0),
              math.min(availableHeight * 0.35, 175.0),
            );
            final maxTimelineH = (availableHeight * 0.32).clamp(
              minTimelineH,
              math.max(minTimelineH, math.min(availableHeight * 0.45, 220.0)),
            );
            final timelineSpan = math.max(1.0, maxTimelineH - minTimelineH);
            final effectiveTimelineH =
                minTimelineH + (_timelineResizeFactor.clamp(0.0, 1.0) * timelineSpan);

            final minPortraitH = (availableHeight * 0.25).clamp(
              math.min(availableHeight * 0.35, 40.0),
              math.min(availableHeight * 0.45, 200.0),
            );
            final maxPortraitH = (availableHeight * 0.40).clamp(
              minPortraitH,
              math.max(minPortraitH, math.min(availableHeight * 0.55, 300.0)),
            );
            final portraitSpan = math.max(1.0, maxPortraitH - minPortraitH);
            final effectivePortraitH =
                minPortraitH + (_portraitSidebarResizeFactor.clamp(0.0, 1.0) * portraitSpan);

            return Column(
              children: [
            // Video viewport (takes remaining space)
            Expanded(
              child: _buildVideoViewport(project, chunks, aspectRatio, verification),
            ),
            if (!isKeyboardOpen) ...[
              // Horizontal Divider 1 (Video <-> Timeline)
              GestureDetector(
                behavior: HitTestBehavior.translucent,
                onVerticalDragUpdate: (details) {
                  _updateLayout(() {
                    final nextH = (effectiveTimelineH - details.delta.dy)
                        .clamp(minTimelineH, maxTimelineH);
                    _timelineResizeFactor =
                        ((nextH - minTimelineH) / timelineSpan).clamp(0.0, 1.0);
                  });
                },
                child: MouseRegion(
                  cursor: SystemMouseCursors.resizeUpDown,
                  child: Container(
                    height: 12,
                    color: AppTheme.transparent,
                    child: Stack(
                      alignment: Alignment.center,
                      children: [
                        Container(height: 1, color: AppTheme.borderGlass),
                        Container(
                          width: 24,
                          height: 3,
                          decoration: BoxDecoration(
                            color: AppTheme.mutedText.withValues(alpha: 0.35),
                            borderRadius: BorderRadius.circular(1.5),
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              ),
              // Timeline
              SizedBox(
                height: effectiveTimelineH,
                child: Consumer(
                  builder: (context, ref, child) {
                    final currentTime = ref.watch(editorProvider.select((s) => s.currentTime));
                    final bgmConfig = ref.watch(editorProvider.select((s) => s.backgroundMusicConfig));
                    final bRollClips = ref.watch(editorProvider.select((s) => s.bRollClips));
                    final chapters = ref.watch(editorProvider.select((s) => s.chapters));
                    return TimelineWidget(
                      words: project.words,
                      currentTime: currentTime,
                      duration: project.duration,
                      trimStart: project.trimStart,
                      trimEnd: project.trimEnd,
                      segments: project.segments,
                      backgroundMusic: bgmConfig,
                      bRollClips: bRollClips,
                      chapters: chapters,
                      isAudioMuted: _isMuted,
                      onToggleAudioMute: _toggleMute,
                      isCaptionsVisible: _captionsVisible,
                      onToggleCaptionsVisible: () {
                        _updateLayout(() {
                          _captionsVisible = !_captionsVisible;
                        });
                      },
                    );
                  }
                ),
              ),
            ],
            // Embedded Sidebar (only if open!)
            if (_mobileSidebarOpen) ...[
              if (!isKeyboardOpen) ...[
                // Horizontal Divider 2 (Timeline <-> Sidebar Panel)
                GestureDetector(
                  behavior: HitTestBehavior.translucent,
                  onVerticalDragUpdate: (details) {
                    _updateLayout(() {
                      final nextH = (effectivePortraitH - details.delta.dy)
                          .clamp(minPortraitH, maxPortraitH);
                      _portraitSidebarResizeFactor =
                          ((nextH - minPortraitH) / portraitSpan).clamp(0.0, 1.0);
                    });
                  },
                  child: MouseRegion(
                    cursor: SystemMouseCursors.resizeUpDown,
                    child: Container(
                      height: 12,
                      color: AppTheme.transparent,
                      child: Stack(
                        alignment: Alignment.center,
                        children: [
                          Container(height: 1, color: AppTheme.borderGlass),
                          Container(
                            width: 24,
                            height: 3,
                            decoration: BoxDecoration(
                              color: AppTheme.mutedText.withValues(alpha: 0.35),
                              borderRadius: BorderRadius.circular(1.5),
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              ],
              Builder(
                builder: (context) {
                  return SizedBox(
                    height: isKeyboardOpen
                        ? effectivePortraitH.clamp(math.min(effectivePortraitH, 60.0), 200.0).toDouble()
                        : effectivePortraitH,
                    child: Container(
                  decoration: AppTheme.glassDecoration(
                    color: AppTheme.cardBg.withValues(alpha: 0.55),
                    borderRadius: 0,
                    borderOpacity: 0.0,
                  ).copyWith(
                    border: Border(
                      top: BorderSide(
                        color: AppTheme.borderGlass,
                      ),
                    ),
                  ),
                  child: Column(
                    children: [
                      // Panel title + close button
                      Padding(
                        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
                        child: Row(
                          mainAxisAlignment: MainAxisAlignment.spaceBetween,
                          children: [
                            Expanded(
                              child: Text(
                                {
                                  EditorTab.caption: 'CAPTION EDITOR',
                                  EditorTab.style: 'THEME & STYLE',
                                  EditorTab.broll: 'B-ROLL & STOCK FOOTAGE',
                                  EditorTab.transcription: 'TRANSCRIPTION & STT',
                                  EditorTab.clipping: 'AI TOOLS STUDIO',
                                  EditorTab.effects: 'EFFECTS & CAMERA',
                                  EditorTab.hookTitle: 'HOOK TITLE STUDIO',
                                  EditorTab.debug: 'SYSTEM LOGS',
                                  EditorTab.export: 'EXPORT SETTINGS',
                                }[activeTab] ?? 'EDITOR',
                                style: TextStyle(
                                  fontSize: 10,
                                  fontWeight: FontWeight.w900,
                                  color: AppTheme.mutedText,
                                  letterSpacing: 2,
                                ),
                                overflow: TextOverflow.ellipsis,
                                maxLines: 1,
                              ),
                            ),
                            IconButton(
                              icon: const Icon(Icons.close, size: 16),
                              tooltip: 'Close',
                              padding: const EdgeInsets.all(8),
                              constraints: const BoxConstraints(minWidth: 36, minHeight: 36),
                              onPressed: () => _updateLayout(() => _mobileSidebarOpen = false),
                            ),
                          ],
                        ),
                      ),
                      Divider(color: AppTheme.dividerColor, height: 1),
                      // Sidebar Tab Content
                      Expanded(
                        child: EditorSidebar(
                          onRetranscribe: executeRetranscribe,
                        ),
                      ),
                    ],
                  ),
                ),
                  );
                },
              ),
            ],
          ],
          );
        },
      );
    },
  );
}

  Widget _buildMobilePortraitLayout(
    Project project,
    List<Chunk> chunks,
    double aspectRatio,
    AssetVerificationResult verification,
    EditorTab activeTab,
    bool isKeyboardOpen,
  ) {
    final canUndo = ref.watch(editorProvider.select((s) => s.canUndo));
    final canRedo = ref.watch(editorProvider.select((s) => s.canRedo));
    final currentTime = ref.watch(editorProvider.select((s) => s.currentTime));
    final isPlaying = ref.watch(editorProvider.select((s) => s.isPlaying));

    return Column(
      children: [
        // Upper: Video Preview Surface
        Expanded(
          flex: _mobileSidebarOpen ? 5 : 10,
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
            child: Center(
              child: AspectRatio(
                aspectRatio: aspectRatio,
                child: Container(
                  decoration: BoxDecoration(
                    color: AppTheme.surfaceDim,
                    borderRadius: BorderRadius.circular(16),
                    border: Border.all(color: AppTheme.borderGlass, width: 1.5),
                    boxShadow: [
                      BoxShadow(
                        color: Colors.black.withValues(alpha: 0.35),
                        blurRadius: 18,
                        spreadRadius: 2,
                      ),
                    ],
                  ),
                  clipBehavior: Clip.antiAlias,
                  child: Stack(
                    fit: StackFit.expand,
                    children: [
                      if (_videoController != null)
                        Positioned.fill(
                          child: GestureDetector(
                            onTap: _togglePlayback,
                            child: _buildPreviewVideoLayer(_videoFit),
                          ),
                        )
                      else
                        Center(child: CircularProgressIndicator(color: AppTheme.accentOrange)),

                      // Caption & Overlays
                      Positioned.fill(
                        child: IgnorePointer(
                          child: Consumer(
                            builder: (context, ref, child) {
                              final retentionConfig = ref.watch(editorProvider.select((s) => s.retentionBarConfig));
                              final hookTitleConfig = ref.watch(editorProvider.select((s) => s.hookTitleConfig));
                              final config = ref.watch(editorProvider.select((s) => s.project?.config));
                              final safeZone = ref.watch(editorProvider.select((s) => s.safeZoneGuide));
                              final bRollClips = ref.watch(editorProvider.select((s) => s.bRollClips));

                              return Stack(
                                fit: StackFit.expand,
                                children: [
                                  BRollOverlay(
                                    currentTime: currentTime,
                                    bRollClips: bRollClips,
                                    videoWidth: project.width.toDouble(),
                                    videoHeight: project.height.toDouble(),
                                  ),
                                  SafeZoneOverlay(
                                    platform: safeZone,
                                    videoWidth: project.width.toDouble(),
                                    videoHeight: project.height.toDouble(),
                                  ),
                                  RetentionProgressBarOverlay(
                                    currentTime: currentTime,
                                    duration: project.duration,
                                    config: retentionConfig,
                                    scale: 1.2,
                                  ),
                                  HookTitleOverlay(
                                    currentTime: currentTime,
                                    config: hookTitleConfig,
                                    videoWidth: project.width.toDouble(),
                                    videoHeight: project.height.toDouble(),
                                  ),
                                  if (config != null && _captionsVisible)
                                    CaptionOverlay(
                                      chunks: chunks,
                                      currentTime: currentTime,
                                      config: config,
                                      scale: 1.2,
                                      isControlsVisible: true,
                                      videoWidth: project.width.toDouble(),
                                      videoHeight: project.height.toDouble(),
                                    ),
                                ],
                              );
                            },
                          ),
                        ),
                      ),

                      // Center Play Button Overlay (when paused)
                      if (!isPlaying)
                        Center(
                          child: GestureDetector(
                            onTap: _togglePlayback,
                            child: Container(
                              width: 56,
                              height: 56,
                              decoration: BoxDecoration(
                                color: Colors.black.withValues(alpha: 0.45),
                                shape: BoxShape.circle,
                              ),
                              child: const Icon(
                                Icons.play_arrow_rounded,
                                color: Colors.white,
                                size: 38,
                              ),
                            ),
                          ),
                        ),

                      // Floating vertical action buttons on the right side of the video preview
                      Positioned(
                        right: 8,
                        top: 0,
                        bottom: 0,
                        child: Center(
                          child: FittedBox(
                            fit: BoxFit.scaleDown,
                            child: Container(
                              decoration: BoxDecoration(
                                color: Colors.black.withValues(alpha: 0.35),
                                borderRadius: BorderRadius.circular(24),
                                border: Border.all(
                                  color: Colors.white.withValues(alpha: 0.15),
                                  width: 1,
                                ),
                              ),
                              padding: const EdgeInsets.symmetric(vertical: 6, horizontal: 4),
                              child: Column(
                                mainAxisSize: MainAxisSize.min,
                                children: [
                                  IconButton(
                                    icon: const Icon(Icons.undo, size: 20),
                                    color: canUndo ? Colors.white : Colors.white38,
                                    tooltip: 'Undo',
                                    padding: const EdgeInsets.all(6),
                                    constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
                                    onPressed: canUndo ? () => ref.read(editorProvider.notifier).undo() : null,
                                  ),
                                  const SizedBox(height: 4),
                                  IconButton(
                                    icon: const Icon(Icons.redo, size: 20),
                                    color: canRedo ? Colors.white : Colors.white38,
                                    tooltip: 'Redo',
                                    padding: const EdgeInsets.all(6),
                                    constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
                                    onPressed: canRedo ? () => ref.read(editorProvider.notifier).redo() : null,
                                  ),
                                  const SizedBox(height: 4),
                                  IconButton(
                                    icon: Icon(_isMuted ? Icons.volume_off : Icons.volume_up_rounded, size: 20),
                                    color: Colors.white,
                                    tooltip: 'Audio / Volume',
                                    padding: const EdgeInsets.all(6),
                                    constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
                                    onPressed: _toggleMute,
                                  ),
                                  const SizedBox(height: 4),
                                  PopupMenuButton<String>(
                                    icon: const Icon(Icons.more_horiz_rounded, size: 20, color: Colors.white),
                                    tooltip: 'More',
                                    color: AppTheme.cardBgElevated,
                                    padding: const EdgeInsets.all(6),
                                    constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
                                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                                    onSelected: (val) {
                                      if (val == 'audio_studio') {
                                        _updateLayout(() => _showAudioStudio = !_showAudioStudio);
                                      } else if (val == 'clean_audio') {
                                        _updateLayout(() => _cleanAudio = !_cleanAudio);
                                      }
                                    },
                                    itemBuilder: (ctx) => [
                                      const PopupMenuItem(value: 'audio_studio', child: Text('Audio Studio')),
                                      const PopupMenuItem(value: 'clean_audio', child: Text('AI Clean Audio')),
                                    ],
                                  ),
                                ],
                              ),
                            ),
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ),
        ),

        // Scrubber bar below the video preview
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 2),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(
                '${TimeFormatUtils.formatSmartTime(currentTime)} / ${TimeFormatUtils.formatSmartTime(project.duration)}',
                style: TextStyle(
                  fontSize: 11,
                  fontWeight: FontWeight.w600,
                  color: AppTheme.secondaryText,
                ),
              ),
              SliderTheme(
                data: SliderThemeData(
                  trackHeight: 3,
                  thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 6),
                  activeTrackColor: AppTheme.accentOrange,
                  inactiveTrackColor: AppTheme.borderGlass,
                  thumbColor: AppTheme.accentOrange,
                  overlayShape: const RoundSliderOverlayShape(overlayRadius: 12),
                ),
                child: Slider(
                  value: currentTime.clamp(0.0, math.max(0.1, project.duration)),
                  max: math.max(0.1, project.duration),
                  onChanged: (val) {
                    ref.read(editorProvider.notifier).setCurrentTime(val);
                  },
                  onChangeEnd: (val) {
                    _player?.seek(Duration(milliseconds: (val * 1000).toInt()));
                  },
                ),
              ),
            ],
          ),
        ),

        // Bottom Sheet (when open)
        if (_mobileSidebarOpen)
          Expanded(
            flex: 6,
            child: _buildMobileBottomSheet(project, activeTab),
          ),
      ],
    );
  }

  Widget _buildMobileBottomSheet(Project project, EditorTab activeTab) {
    if (activeTab == EditorTab.style) {
      return _buildMobileStyleSheet(project);
    }

    final tabName = {
      EditorTab.caption: 'Captions',
      EditorTab.clipping: 'Magic',
      EditorTab.broll: 'B-rolls',
      EditorTab.trim: 'Trim',
      EditorTab.effects: 'More',
      EditorTab.transcription: 'Transcription',
      EditorTab.debug: 'Logs',
      EditorTab.export: 'Export',
    }[activeTab] ?? 'Editor';

    return Container(
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated,
        borderRadius: const BorderRadius.vertical(top: Radius.circular(16)),
        border: Border(top: BorderSide(color: AppTheme.borderGlass, width: 1)),
      ),
      child: Column(
        children: [
          Expanded(
            child: EditorSidebar(
              onRetranscribe: executeRetranscribe,
            ),
          ),
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
            decoration: BoxDecoration(
              border: Border(top: BorderSide(color: AppTheme.borderGlass, width: 1)),
            ),
            child: Row(
              children: [
                const Spacer(),
                Text(
                  tabName,
                  style: TextStyle(
                    fontSize: 14,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.primaryText,
                  ),
                ),
                const Spacer(),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: AppTheme.accentOrange,
                    foregroundColor: Colors.white,
                    elevation: 0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                    padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 8),
                  ),
                  onPressed: () => _updateLayout(() => _mobileSidebarOpen = false),
                  child: const Text('Done', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 13)),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildMobileStyleSheet(Project project) {
    final mobileCategories = [
      StyleCategory.all,
      StyleCategory.emojis,
      StyleCategory.classic,
      StyleCategory.storytelling,
    ];

    final filteredTemplates = allTemplates.where((t) {
      if (_mobileStyleCategory == StyleCategory.all) return true;
      return t.category == _mobileStyleCategory;
    }).toList();

    return Container(
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated,
        borderRadius: const BorderRadius.vertical(top: Radius.circular(16)),
        border: Border(top: BorderSide(color: AppTheme.borderGlass, width: 1)),
      ),
      child: Column(
        children: [
          const SizedBox(height: 10),
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 12),
            child: Row(
              children: mobileCategories.map((cat) {
                final isSelected = _mobileStyleCategory == cat;
                return Padding(
                  padding: const EdgeInsets.only(right: 6),
                  child: InkWell(
                    onTap: () {
                      _updateLayout(() => _mobileStyleCategory = cat);
                    },
                    borderRadius: BorderRadius.circular(8),
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 6),
                      decoration: BoxDecoration(
                        color: isSelected ? Colors.black : Colors.white.withValues(alpha: 0.1),
                        borderRadius: BorderRadius.circular(8),
                        border: Border.all(
                          color: isSelected ? Colors.transparent : AppTheme.borderGlass,
                          width: 1,
                        ),
                      ),
                      child: Text(
                        cat.displayName,
                        style: TextStyle(
                          fontSize: 12,
                          fontWeight: FontWeight.bold,
                          color: isSelected ? Colors.white : AppTheme.secondaryText,
                        ),
                      ),
                    ),
                  ),
                );
              }).toList(),
            ),
          ),
          const SizedBox(height: 10),
          Expanded(
            child: GridView.builder(
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 4),
              gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
                crossAxisCount: 2,
                crossAxisSpacing: 10,
                mainAxisSpacing: 10,
                childAspectRatio: 2.2,
              ),
              itemCount: filteredTemplates.length,
              itemBuilder: (context, index) {
                final template = filteredTemplates[index];
                return _buildMobilePresetCard(project, template);
              },
            ),
          ),
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
            decoration: BoxDecoration(
              border: Border(top: BorderSide(color: AppTheme.borderGlass, width: 1)),
            ),
            child: Row(
              children: [
                const Spacer(),
                Text(
                  'Style',
                  style: TextStyle(
                    fontSize: 14,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.primaryText,
                  ),
                ),
                const Spacer(),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: AppTheme.accentOrange,
                    foregroundColor: Colors.white,
                    elevation: 0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                    padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 8),
                  ),
                  onPressed: () => _updateLayout(() => _mobileSidebarOpen = false),
                  child: const Text('Done', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 13)),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildMobilePresetCard(Project project, StyleTemplate template) {
    Color parseHex(String hex) {
      final clean = hex.replaceAll('#', '');
      if (clean.length == 6) {
        final v = int.tryParse('0xFF$clean');
        if (v != null) return Color(v);
      } else if (clean.length == 8) {
        final v = int.tryParse('0x$clean');
        if (v != null) return Color(v);
      }
      return Colors.white;
    }

    final textColor = parseHex(template.color);

    return InkWell(
      onTap: () {
        final newConfig = template.toConfig(
          currentEmojiPack: project.config.emojiPack,
          existingSubs: project.config.subs,
        );
        ref.read(editorProvider.notifier).setFullConfig(newConfig);
      },
      borderRadius: BorderRadius.circular(10),
      child: Container(
        decoration: BoxDecoration(
          color: const Color(0xFF9E9E9E),
          borderRadius: BorderRadius.circular(10),
        ),
        child: Stack(
          children: [
            if (template.isNew)
              Positioned(
                top: 4,
                left: 4,
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                  decoration: BoxDecoration(
                    color: Colors.black,
                    borderRadius: BorderRadius.circular(4),
                  ),
                  child: const Text(
                    'New',
                    style: TextStyle(
                      color: Colors.white,
                      fontSize: 9,
                      fontWeight: FontWeight.bold,
                    ),
                  ),
                ),
              ),
            Center(
              child: Padding(
                padding: const EdgeInsets.symmetric(horizontal: 8),
                child: FittedBox(
                  fit: BoxFit.scaleDown,
                  child: Text(
                    template.name,
                    style: TextStyle(
                      fontFamily: template.fontFamily,
                      fontWeight: template.fontWeight == '900' ? FontWeight.w900 : FontWeight.bold,
                      fontSize: 16,
                      color: textColor,
                      shadows: template.shadow != 'none'
                          ? [
                              Shadow(
                                color: Colors.black.withValues(alpha: 0.6),
                                blurRadius: 4,
                                offset: const Offset(1, 1),
                              ),
                            ]
                          : null,
                    ),
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildVideoViewport(Project project, List<Chunk> chunks, double aspectRatio, AssetVerificationResult verification) {
    final isLandscape = MediaQuery.of(context).orientation == Orientation.landscape;
    final videoBrightness = ref.watch(editorProvider.select((s) => s.videoBrightness));
    final videoContrast = ref.watch(editorProvider.select((s) => s.videoContrast));
    final videoSaturation = ref.watch(editorProvider.select((s) => s.videoSaturation));
    final videoTemperature = ref.watch(editorProvider.select((s) => s.videoTemperature));

    return LayoutBuilder(
      builder: (context, constraints) {
        final bool canShowControls = _controlsVisible && constraints.maxHeight >= 70;

        return MouseRegion(
          onHover: (_) => _showControls(),
          child: Column(
            children: [
              // Top Bar of the Video Preview Card matching viral studio layout
              if (constraints.maxWidth >= 260 && (isLandscape || constraints.maxHeight >= 180))
                PreviewHeaderToolbar(
                  project: project,
                  onOpenAiTools: () => ref.read(editorProvider.notifier).setActiveTab(EditorTab.clipping),
                  onOpenAudioStudio: () => _updateLayout(() => _showAudioStudio = true),
                  isCleanAudio: _cleanAudio,
                  onToggleCleanAudio: (val) async {
                    _updateLayout(() => _cleanAudio = val);
                    final ext = await EditorExtendedPrefsService.instance.loadPrefs(project.projectId);
                    await EditorExtendedPrefsService.instance.savePrefs(
                      project.projectId,
                      ext.copyWith(cleanAudioEnabled: val),
                    );
                    if (context.mounted) {
                      ScaffoldMessenger.of(context).showSnackBar(
                        SnackBar(
                          content: Text(val ? 'AI Clean Audio / Denoise activated' : 'Clean Audio bypassed'),
                          backgroundColor: AppTheme.accentGreen,
                          duration: const Duration(seconds: 1),
                        ),
                      );
                    }
                  },
                  volume: _volume,
                  onVolumeChanged: (vol) => _setVolume(vol),
                  isTimelineActive: _showBottomTimeline,
                  onToggleTimeline: _toggleBottomTimeline,
                  brightness: videoBrightness,
                  contrast: videoContrast,
                  saturation: videoSaturation,
                  temperature: videoTemperature,
                  onColorsChanged: (b, c, s, t) {
                    ref.read(editorProvider.notifier).updateVideoColorGrading(
                      brightness: b,
                      contrast: c,
                      saturation: s,
                      temperature: t,
                    );
                  },
                  onCreateAiThumbnail: () => EditorPreviewActionsHelper.generateAiThumbnail(
                    context: context,
                    project: project,
                    onThumbnailUpdated: (p) => ref.read(editorProvider.notifier).setThumbnailPath(p),
                  ),
                  onUploadThumbnail: () => EditorPreviewActionsHelper.pickCustomThumbnail(
                    context: context,
                    project: project,
                    onThumbnailUpdated: (p) => ref.read(editorProvider.notifier).setThumbnailPath(p),
                  ),
                  onSelectThumbnailFromVideo: () => EditorPreviewActionsHelper.captureFrameAsThumbnail(
                    context: context,
                    project: project,
                    currentTime: ref.read(editorProvider).currentTime,
                    onThumbnailUpdated: (p) => ref.read(editorProvider.notifier).setThumbnailPath(p),
                  ),
                  onAddBrandLogo: () => EditorPreviewActionsHelper.pickBrandLogo(
                    context: context,
                    project: project,
                    onWatermarkClipCreated: (clip) => ref.read(editorProvider.notifier).addBRollClip(clip),
                  ),
                  onAddBrandText: () => EditorPreviewActionsHelper.promptBrandText(
                    context: context,
                    project: project,
                    onHookTitleUpdated: (cfg) => ref.read(editorProvider.notifier).updateHookTitleConfig(cfg),
                  ),
                ),

              // Audio Studio Full Panel or Video Surface
              if (_showAudioStudio)
                Expanded(
                  child: EditAudioStudioView(
                    onBack: () => _updateLayout(() => _showAudioStudio = false),
                    currentConfig: ref.watch(editorProvider.select((s) => s.backgroundMusicConfig)),
                    onApplyMusic: (config) {
                      ref.read(editorProvider.notifier).setBackgroundMusicConfig(config);
                    },
                  ),
                )
              else
                // Video Surface
                Expanded(
                  child: Center(
                    child: _videoController != null
                        ? GestureDetector(
                            onTap: _togglePlayback,
                            onSecondaryTapUp: (details) {
                              VideoPreviewContextMenu.show(
                                context,
                                position: details.globalPosition,
                                currentFit: _videoFit,
                                currentSpeed: _playbackRate,
                                onCropVideo: () {
                                  _setAspectRatio(9.0 / 16.0);
                                  ref.read(editorProvider.notifier).updateDimensions(1080, 1920);
                                  _updateLayout(() => _videoFit = BoxFit.cover);
                                  ScaffoldMessenger.of(context).showSnackBar(
                                    const SnackBar(
                                      content: Text('Video cropped to 9:16 Portrait (1080x1920)'),
                                      duration: Duration(seconds: 1),
                                    ),
                                  );
                                },
                                onReplaceVideo: () => _handleRelinkVideo(project),
                                onVideoFitChanged: (fit) {
                                  _updateLayout(() => _videoFit = fit);
                                },
                                onPlaybackSpeedChanged: (speed) {
                                  _updateLayout(() => _playbackRate = speed);
                                  _player?.setRate(speed);
                                },
                              );
                            },
                            child: Padding(
                              padding: const EdgeInsets.symmetric(vertical: 8, horizontal: 12),
                              child: AspectRatio(
                                aspectRatio: aspectRatio,
                                child: Container(
                                  decoration: BoxDecoration(
                                    color: AppTheme.surfaceDim,
                                    borderRadius: BorderRadius.circular(aspectRatio < 1.0 ? 16 : 8),
                                    border: Border.all(color: AppTheme.borderGlass, width: 1.5),
                                    boxShadow: [
                                      BoxShadow(color: Colors.black.withValues(alpha: 0.35), blurRadius: 20, spreadRadius: 2),
                                    ],
                                  ),
                                  clipBehavior: Clip.antiAlias,
                                  child: Stack(
                                    fit: StackFit.expand,
                                    children: [
                                      if (_videoFit == BoxFit.contain)
                                        Positioned.fill(
                                          child: ClipRect(
                                            child: ImageFiltered(
                                              imageFilter: ImageFilter.blur(sigmaX: 28, sigmaY: 28),
                                              child: ColorFiltered(
                                                colorFilter: ColorFilter.mode(
                                                  Colors.black.withValues(alpha: 0.35),
                                                  BlendMode.darken,
                                                ),
                                                child: Video(controller: _videoController!, controls: null, fit: BoxFit.cover),
                                              ),
                                            ),
                                          ),
                                        ),
                                      Positioned.fill(
                                        child: _buildPreviewVideoLayer(_videoFit),
                                      ),
                                  Positioned.fill(
                                    child: Consumer(
                                      builder: (context, ref, child) {
                                        final currentTime = ref.watch(editorProvider.select((s) => s.currentTime));
                                        final retentionConfig = ref.watch(editorProvider.select((s) => s.retentionBarConfig));
                                        final hookTitleConfig = ref.watch(editorProvider.select((s) => s.hookTitleConfig));
                                        final config = ref.watch(editorProvider.select((s) => s.project?.config));
                                        final safeZone = ref.watch(editorProvider.select((s) => s.safeZoneGuide));
                                        final bRollClips = ref.watch(editorProvider.select((s) => s.bRollClips));
                                        return Stack(
                                          fit: StackFit.expand,
                                          children: [
                                            BRollOverlay(
                                              currentTime: currentTime,
                                              bRollClips: bRollClips,
                                              videoWidth: project.width.toDouble(),
                                              videoHeight: project.height.toDouble(),
                                            ),
                                            SafeZoneOverlay(
                                              platform: safeZone,
                                              videoWidth: project.width.toDouble(),
                                              videoHeight: project.height.toDouble(),
                                            ),
                                            RetentionProgressBarOverlay(
                                              currentTime: currentTime,
                                              duration: project.duration,
                                              config: retentionConfig,
                                              scale: 1.2,
                                            ),
                                            HookTitleOverlay(
                                              currentTime: currentTime,
                                              config: hookTitleConfig,
                                              videoWidth: project.width.toDouble(),
                                              videoHeight: project.height.toDouble(),
                                            ),
                                            if (config != null && _captionsVisible)
                                              CaptionOverlay(
                                                chunks: chunks,
                                                currentTime: currentTime,
                                                config: config,
                                                scale: 1.2,
                                                allowDrag: true,
                                                isControlsVisible: _controlsVisible,
                                                onPositionChanged: (newTop) {
                                                  ref.read(editorProvider.notifier).updateCaptionTop(newTop);
                                                },
                                                onHorizontalPositionChanged: (newLeft) {
                                                  ref.read(editorProvider.notifier).updateCaptionLeft(newLeft);
                                                },
                                                onDragEnd: () {
                                                  ref.read(editorProvider.notifier).commitHistoryAndSave();
                                                },
                                                videoWidth: project.width.toDouble(),
                                                videoHeight: project.height.toDouble(),
                                              ),
                                            // Low res preview capsule badge
                                            Positioned(
                                              top: 10,
                                              left: 10,
                                              child: Container(
                                                padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                                                decoration: BoxDecoration(
                                                  color: Colors.black.withValues(alpha: 0.65),
                                                  borderRadius: BorderRadius.circular(4),
                                                  border: Border.all(
                                                    color: Colors.white.withValues(alpha: 0.15),
                                                    width: 0.5,
                                                  ),
                                                ),
                                                child: const Text(
                                                  'Preview',
                                                  style: TextStyle(
                                                    color: Colors.white,
                                                    fontSize: 9.5,
                                                    fontWeight: FontWeight.w600,
                                                    letterSpacing: 0.2,
                                                  ),
                                                ),
                                              ),
                                            ),
                                          ],
                                        );
                                      },
                                    ),
                                  ),
                                ],
                              ),
                            ),
                          ),
                        ),
                      )
                      : _playerInitFailed
                          ? Padding(
                              padding: const EdgeInsets.symmetric(horizontal: 16.0, vertical: 8.0),
                              child: Center(
                                child: SingleChildScrollView(
                                  child: Column(
                                    mainAxisAlignment: MainAxisAlignment.center,
                                    mainAxisSize: MainAxisSize.min,
                                    children: [
                                      Icon(Icons.broken_image_outlined, size: 36, color: AppTheme.accentRed),
                                      const SizedBox(height: 8),
                                      Text(
                                        _playerInitError,
                                        style: TextStyle(color: AppTheme.secondaryText, fontSize: 12, height: 1.3),
                                        textAlign: TextAlign.center,
                                      ),
                                      const SizedBox(height: 12),
                                      ElevatedButton.icon(
                                        icon: const Icon(Icons.link, size: 14),
                                        label: const Text('RELINK VIDEO FILE', style: TextStyle(fontSize: 12)),
                                        style: ElevatedButton.styleFrom(
                                          backgroundColor: AppTheme.accentOrange,
                                          foregroundColor: AppTheme.onAccentText,
                                          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
                                          shape: RoundedRectangleBorder(
                                            borderRadius: BorderRadius.circular(8),
                                          ),
                                        ),
                                        onPressed: () async {
                                          await _handleRelinkVideo(project);
                                        },
                                      ),
                                    ],
                                  ),
                                ),
                              ),
                            )
                          : CircularProgressIndicator(color: AppTheme.accentOrange),
                ),
              ),

              // Video Controls bar
              if (canShowControls)
                _buildVideoControls(
                  project: project,
                  currentAspectRatio: aspectRatio,
                  onAspectRatioChanged: _setAspectRatio,
                ),
            ],
          ),
        );
      },
    );
  }

  // --- VIDEO CONTROLS (seek bar, play/pause, volume, fullscreen) ---
  Widget _buildVideoControls({
    required Project project,
    bool isFullscreen = false,
    double? currentAspectRatio,
    ValueChanged<double>? onAspectRatioChanged,
  }) {
    return Consumer(
      builder: (context, ref, child) {
        final currentTime = ref.watch(editorProvider.select((s) => s.currentTime));
        final isPlaying = ref.watch(editorProvider.select((s) => s.isPlaying));
        final safeZone = ref.watch(editorProvider.select((s) => s.safeZoneGuide));
        final isProxyActive = ref.watch(editorProvider.select((s) => s.isProxyActive));
        final isGeneratingProxy = ref.watch(editorProvider.select((s) => s.isGeneratingProxy));
        final proxyProgress = ref.watch(editorProvider.select((s) => s.proxyProgress));
        return EditorVideoControls(
          project: project,
          currentTime: currentTime,
          isPlaying: isPlaying,
          volume: _volume,
          isMuted: _isMuted,
          playbackRate: _playbackRate,
          isFullscreen: isFullscreen,
          safeZoneGuide: safeZone,
          isProxyActive: isProxyActive,
          isGeneratingProxy: isGeneratingProxy,
          proxyProgress: proxyProgress,
          currentAspectRatio: currentAspectRatio,
          onAspectRatioChanged: onAspectRatioChanged,
          isCaptionsVisible: _captionsVisible,
          onToggleCaptionsVisible: () {
            _updateLayout(() {
              _captionsVisible = !_captionsVisible;
            });
          },
          videoFit: _videoFit,
          onVideoFitChanged: (fit) {
            _updateLayout(() {
              _videoFit = fit;
            });
          },
          onReplaceVideo: () => _handleRelinkVideo(project),
          onCropVideo: () {
            _setAspectRatio(9.0 / 16.0);
            ref.read(editorProvider.notifier).updateDimensions(1080, 1920);
            ScaffoldMessenger.of(context).showSnackBar(
              const SnackBar(content: Text('Video Crop tool active (9:16 Portrait)'), duration: Duration(seconds: 1)),
            );
          },
          onToggleProxy: () {
            ref.read(editorProvider.notifier).toggleProxyMode();
          },
          onSafeZoneChanged: (platform) {
            ref.read(editorProvider.notifier).setSafeZoneGuide(platform);
          },
          onTogglePlayback: _togglePlayback,
          onSeek: (val) {
            ref.read(editorProvider.notifier).setCurrentTime(val);
          },
          onSeekEnd: (val) {
            _player?.seek(Duration(milliseconds: (val * 1000).toInt()));
          },
          onToggleMute: _toggleMute,
          onSetVolume: _setVolume,
          onPlaybackRateChanged: (double rate) {
            _updateLayout(() {
              _playbackRate = rate;
            });
            _player?.setRate(rate);
          },
          onToggleFullscreen: () {
            _toggleFullscreenMode(currentAspectRatio ?? _getAspectRatio(project));
          },
        );
      },
    );
  }

  // --- KEYBOARD HINT BAR ---
  Widget _buildKeyboardHintBar() {
    return const EditorKeyboardHintBar();
  }

  Widget _buildRetranscribeOverlay() {
    return RetranscribeOverlayWidget(
      statusText: _retranscribeStatusText,
      progressValue: _retranscribeProgressVal,
    );
  }

  Future<void> _switchPlaybackMedia(Project project, bool isProxy, double currentTime) async {
    if (_player == null || kIsWeb || _isSwitchingProxy) return;
    _isSwitchingProxy = true;
    try {
      final proxyPath = VideoProxyService.instance.getProxyPath(
        project.projectId,
        project.videoPath,
      );
      final targetPath = (isProxy && File(proxyPath).existsSync())
          ? proxyPath
          : project.videoPath;
      final wasPlaying = ref.read(editorProvider).isPlaying;
      final formattedTargetPath = targetPath;
      await _player?.open(Media(formattedTargetPath), play: wasPlaying);
      final ms = (currentTime * 1000).toInt();
      await _player?.seek(Duration(milliseconds: ms));
      await _player?.setRate(_playbackRate);
      await _player?.setVolume(_volume * 100);
      LoggerService.instance.info('VideoProxy', 'Switched playback media (proxy: $isProxy, target: $targetPath)');
    } catch (e) {
      LoggerService.instance.error('VideoProxy', 'Failed switching playback media: $e');
    } finally {
      _isSwitchingProxy = false;
    }
  }
}
