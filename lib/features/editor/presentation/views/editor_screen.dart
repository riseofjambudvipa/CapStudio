import 'dart:async';
import 'dart:io';
import 'dart:ui' show ImageFilter;
import 'dart:math' as math;
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';
import 'package:path/path.dart' as p;
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:media_kit/media_kit.dart';
import 'package:media_kit_video/media_kit_video.dart';
import '../../../../core/utils/platform_utils.dart' as platform_utils;

import '../../../../app/theme.dart';
import '../../../../app/theme_provider.dart';
import '../../../../core/database/isar_service.dart';
import '../../../../core/video/b_roll_models.dart';
import '../../../../core/video/video_relink_service.dart';
import '../../../../core/video/video_web_helper.dart';
import '../../../../core/video/video_proxy_service.dart';
import '../../../../core/video/editor_extended_prefs_service.dart';
import '../../../../core/database/schemas/project.dart';
import '../../../../core/emoji/emoji_service.dart';
import '../../../../core/logger/logger_service.dart';
import '../../../../core/assets/asset_path_service.dart';
import '../../../../core/assets/asset_verification_service.dart';
import '../../../../core/utils/time_format_utils.dart';
import '../../domain/caption_engine.dart';
import '../../domain/style_templates.dart';
import '../controllers/editor_controller.dart';
import '../controllers/editor_sfx_helper.dart';
import '../controllers/editor_state.dart';
import '../widgets/caption_overlay.dart';
import '../widgets/b_roll_overlay.dart';
import '../widgets/hook_title_overlay.dart';
import '../widgets/retention_progress_bar_overlay.dart';
import '../widgets/safe_zone_overlay.dart';
import '../widgets/editor_sidebar.dart';
import '../widgets/timeline_widget.dart';
import '../widgets/shortcuts_panel.dart';
import '../widgets/editor_video_controls.dart';
import '../widgets/editor_header_bar.dart';
import '../widgets/editor_keyboard_hint_bar.dart';
import '../widgets/editor_player_error_view.dart';
import '../widgets/retranscribe_overlay_widget.dart';
import '../widgets/editor_keyboard_shortcuts.dart';
import '../widgets/editor_mobile_bottom_dock.dart';
import '../../../exporter/presentation/widgets/export_dialog_helper.dart';
import '../widgets/preview/preview_header_toolbar.dart';
import '../widgets/preview/edit_audio_studio_view.dart';
import '../widgets/preview/video_color_filter_utils.dart';
import '../widgets/preview/editor_preview_actions_helper.dart';
import '../widgets/preview/video_preview_context_menu.dart';
import '../../../../l10n/app_localizations.dart';

part 'editor_screen_layout.dart';

class EditorScreen extends ConsumerStatefulWidget {
  final String projectId;
  const EditorScreen({super.key, required this.projectId});

  @override
  ConsumerState<EditorScreen> createState() => _EditorScreenState();
}

class _EditorScreenState extends ConsumerState<EditorScreen> {
  // Media Kit Player variables
  Player? _player;
  VideoController? _videoController;
  
  // Flag to handle media kit init errors gracefully
  bool _playerInitFailed = false;
  String _playerInitError = '';

  // Timing tracking for SFX triggers
  final EditorSfxPlaybackHelper _sfxHelper = EditorSfxPlaybackHelper();

  // Subscription to sync state changes back to video player
  ProviderSubscription<EditorState>? _editorStateSubscription;
  
  // Stream subscriptions for proper cleanup
  StreamSubscription<Duration>? _positionSubscription;
  StreamSubscription<bool>? _playingSubscription;
  StreamSubscription<int?>? _widthSubscription;
  StreamSubscription<int?>? _heightSubscription;
  StreamSubscription<Duration>? _durationSubscription;
  StreamSubscription<String>? _errorSubscription;

  // Re-transcribe progress status
  bool _isRetranscribing = false;
  double _retranscribeProgressVal = 0.0;
  String _retranscribeStatusText = '';

  // Custom fullscreen state
  bool _isFullscreen = false;
  bool _isCleaningUp = false;

  // Video controls auto-hide
  bool _controlsVisible = true;
  Timer? _controlsHideTimer;

  // Volume and proxy state
  double _volume = 1.0;
  bool _isMuted = false;
  double _playbackRate = 1.0;
  bool _isSwitchingProxy = false;

  // Memoized chunks cache
  List<Chunk>? _cachedChunks;
  int _lastChunkRevision = -1;

  // Keyboard focus
  final FocusNode _keyboardFocusNode = FocusNode();

  // Desktop sidebar panel open state
  bool _desktopSidebarOpen = true;

  // Mobile sidebar bottom sheet state
  bool _mobileSidebarOpen = false;
  StyleCategory _mobileStyleCategory = StyleCategory.emojis;

  // Normalized draggable panel resize factors (0.0 = min default, 1.0 = max)
  double _sidebarResizeFactor = 0.25;
  double _timelineResizeFactor = 0.0;
  double _portraitSidebarResizeFactor = 0.35;
  bool _captionsVisible = true;
  BoxFit _videoFit = BoxFit.cover;

  // Modern Viral AI Studio: Timeline toggle, Audio Studio, and Video Color Filters
  bool _showBottomTimeline = false;
  double? _aspectRatioOverride;
  bool _showAudioStudio = false;
  bool _cleanAudio = false;

  void _toggleBottomTimeline() {
    _updateLayout(() {
      _showBottomTimeline = !_showBottomTimeline;
    });
  }

  void _setAspectRatio(double ratio) {
    _updateLayout(() {
      _aspectRatioOverride = ratio;
    });
  }

  @override
  void initState() {
    super.initState();
    if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
      SystemChrome.setPreferredOrientations([
        DeviceOrientation.portraitUp,
        DeviceOrientation.portraitDown,
        DeviceOrientation.landscapeLeft,
        DeviceOrientation.landscapeRight,
      ]);
      _updateSystemUiMode();
    }
    _loadProjectAndInitPlayer();
    _startControlsHideTimer();
  }

  void _startControlsHideTimer() {
    _controlsHideTimer?.cancel();
    _controlsHideTimer = Timer(const Duration(seconds: 4), () {
      if (mounted && _controlsVisible && (_player?.state.playing ?? false)) {
        setState(() {
          _controlsVisible = false;
        });
      }
    });
  }

  void _updateLayout(VoidCallback fn) {
    if (mounted) {
      setState(fn);
    }
  }

  void _showControls() {
    setState(() {
      _controlsVisible = true;
    });
    _startControlsHideTimer();
  }

  Future<void> _loadProjectAndInitPlayer() async {
    try {
      // 1. Fetch project from Isar database (with retries for busy database handles)
      Project? project;
      int retries = 5;
      Object? lastError;
      while (retries > 0) {
        try {
          if (!IsarService.instance.isInitialized) {
            await IsarService.instance.init();
          }
          project = await IsarService.instance.getProject(widget.projectId);
          break; // Success!
        } catch (e) {
          lastError = e;
          retries--;
          if (retries == 0) break;
          await Future<void>.delayed(const Duration(milliseconds: 250));
        }
      }

      if (!mounted) return;
      if (project == null) {
        setState(() {
          _playerInitFailed = true;
          _playerInitError = lastError != null 
              ? 'Database error: $lastError' 
              : 'Project not found in database.';
        });
        return;
      }

      final resolvedProject = project;

      // 2. Set project in Editor state manager
      ref.read(editorProvider.notifier).setProject(resolvedProject);

      if (!EmojiService.instance.isLoaded) {
        try {
          final emojisDir = AssetPathService.instance.emojisDir;
          final metadataPath = p.join(emojisDir, 'emoji_base.json');
          await EmojiService.instance.loadMetadata(metadataPath, emojisDir);
        } catch (e) {
          LoggerService.instance.log(LogLevel.warning, 'EditorScreen', 'Failed to preload emoji metadata: $e');
        }
      }
      if (!mounted) return;

      // 3. Validate video file exists
      if (!kIsWeb) {
        final videoFile = File(resolvedProject.videoPath);
        if (!await videoFile.exists()) {
          if (!mounted) return;
          setState(() {
            _playerInitFailed = true;
            _playerInitError = 'Video file not found:\n${resolvedProject.videoPath}\n\nThe file may have been moved or deleted.';
          });
          return;
        }
      }
      if (!mounted) return;

      // 4. Initialize media_kit Player
      if (!kIsWeb && Platform.environment.containsKey('FLUTTER_TEST')) {
        // In tests, we do not initialize the real native media_kit Player to avoid native loading crashes.
      } else {
        final isMacOS = !kIsWeb && Platform.isMacOS;
        final player = Player(
          configuration: const PlayerConfiguration(
            bufferSize: 32 * 1024 * 1024,
            logLevel: MPVLogLevel.warn,
          ),
        );

        final initialProxy = ref.read(editorProvider).isProxyActive;
        final proxyPath = VideoProxyService.instance.getProxyPath(
          resolvedProject.projectId,
          resolvedProject.videoPath,
        );
        final shouldUseProxy = initialProxy && !kIsWeb && File(proxyPath).existsSync();
        final mediaPath = kIsWeb
            ? resolveWebVideoUrl(resolvedProject.videoPath)
            : (shouldUseProxy ? proxyPath : resolvedProject.videoPath);

        final String formattedMediaPath;
        if (kIsWeb) {
          formattedMediaPath = resolveWebVideoUrl(resolvedProject.videoPath);
        } else {
          formattedMediaPath = mediaPath;
        }

        // Register VideoController texture binding with mpv BEFORE opening media
        final controller = VideoController(
          player,
          configuration: VideoControllerConfiguration(
            enableHardwareAcceleration: !isMacOS,
          ),
        );

        if (mounted) {
          setState(() {
            _player = player;
            _videoController = controller;
          });
        }

        await player.open(Media(formattedMediaPath), play: false);
        if (!mounted) return;
        await player.setVolume(_volume * 100);
        if (!mounted) return;

        // Force-render first frame on preview texture while paused
        final initialSeekMs = (resolvedProject.trimStart * 1000).toInt();
        await player.seek(Duration(milliseconds: initialSeekMs > 0 ? initialSeekMs : 1));
        if (initialSeekMs == 0) {
          await player.seek(Duration.zero);
        }

        // Listen to position stream to drive playback timelines
        _positionSubscription = player.stream.position.listen((pos) {
          final currentTime = pos.inMilliseconds / 1000.0;
          if (!mounted) return;

          final proj = ref.read(editorProvider).project;
          if (proj != null && proj.segments != null && proj.segments!.isNotEmpty) {
            double? nextActiveStart;
            bool currentIsDeleted = false;

            for (int i = 0; i < proj.segments!.length; i++) {
              final seg = proj.segments![i];
              final segStart = seg.start ?? 0.0;
              final segEnd = seg.end ?? 0.0;
              final isDel = seg.isDeleted ?? false;

              if (currentTime >= segStart && currentTime < segEnd) {
                if (isDel) {
                  currentIsDeleted = true;
                  for (int j = i + 1; j < proj.segments!.length; j++) {
                    final nextSeg = proj.segments![j];
                    if (!(nextSeg.isDeleted ?? false)) {
                      nextActiveStart = nextSeg.start;
                      break;
                    }
                  }
                  break;
                }
              }
            }

            if (currentIsDeleted) {
              if (nextActiveStart != null) {
                player.seek(Duration(milliseconds: (nextActiveStart * 1000).toInt()));
                ref.read(editorProvider.notifier).setCurrentTime(nextActiveStart);
              } else {
                // If there are no subsequent active segments, pause player at end of last active segment
                player.pause();
                double lastActiveEnd = 0.0;
                for (final seg in (proj.segments ?? <VideoSegmentSchema>[])) {
                  if (seg.isDeleted != true && seg.end != null) {
                    lastActiveEnd = math.max(lastActiveEnd, seg.end!);
                  }
                }
                player.seek(Duration(milliseconds: (lastActiveEnd * 1000).toInt()));
                ref.read(editorProvider.notifier).setCurrentTime(lastActiveEnd);
              }
              return;
            }
          }

          ref.read(editorProvider.notifier).setCurrentTime(currentTime);
          _sfxHelper.checkAndPlayWordSfx(
            currentTime: currentTime,
            project: ref.read(editorProvider).project,
            isPlaying: ref.read(editorProvider).isPlaying,
          );
        });

        // Listen to player playing stream
        _playingSubscription = player.stream.playing.listen((playing) {
          if (mounted) {
            ref.read(editorProvider.notifier).setIsPlaying(playing);
            if (playing) {
              _startControlsHideTimer();
            } else {
              _controlsHideTimer?.cancel();
              setState(() {
                _controlsVisible = true;
              });
            }
          }
        });

        _widthSubscription = player.stream.width.listen((w) {
          if (mounted) {
            _updateProjectDimensionsIfNecessary();
            setState(() {});
          }
        });
        _heightSubscription = player.stream.height.listen((h) {
          if (mounted) {
            _updateProjectDimensionsIfNecessary();
            setState(() {});
          }
        });
        _durationSubscription = player.stream.duration.listen((dur) {
          if (dur > Duration.zero && mounted) {
            _updateProjectDurationIfNecessary();
            if (!ref.read(editorProvider).isPlaying) {
              final initialSeekMs = (resolvedProject.trimStart * 1000).toInt();
              player.seek(Duration(milliseconds: initialSeekMs > 0 ? initialSeekMs : 1));
            }
          }
        });
        _errorSubscription = player.stream.error.listen((err) {
          LoggerService.instance.log(LogLevel.warning, 'MediaKit', 'Player stream error: $err');
        });

        if (!mounted) return;
        await player.setRate(_playbackRate);
      }

      // 5. Setup state synchronization (seeks timeline -> seeks video, proxy switches)
      _editorStateSubscription = ref.listenManual<EditorState>(
        editorProvider,
        (previous, next) {
          if (next.project == null || _player == null) return;
          
          if (previous != null && previous.isProxyActive != next.isProxyActive) {
            _switchPlaybackMedia(next.project!, next.isProxyActive, next.currentTime);
          }

          // Only seek player if currentTime actually changed (manual seek/scrub/jump)
          if (previous != null && 
              (next.currentTime - previous.currentTime).abs() > 0.02 &&
              !next.isPlaying) {
            final ms = (next.currentTime * 1000).toInt();
            _player?.seek(Duration(milliseconds: ms));
          }

          // Sync programmatic play/pause requests from state
          if (previous != null && previous.isPlaying != next.isPlaying) {
            if (next.isPlaying && !(_player?.state.playing ?? false)) {
              _player?.play();
            } else if (!next.isPlaying && (_player?.state.playing ?? false)) {
              _player?.pause();
            }
          }
        },
      );

    } catch (e) {
      LoggerService.instance.error('MediaKit', 'MediaKit initialization failed: $e');
      _player = null;
      _videoController = null;
      final errStr = e.toString().toLowerCase();
      String friendlyError;
      if (errStr.contains('libmpv') || errStr.contains('mpv')) {
        friendlyError = 'Video decoder (libmpv) failed to load.\nOn macOS: Code signature verification or permissions issue.\nOn Windows: Download VC++ Runtime.\nOn Linux: Run "sudo apt install libmpv-dev"';
      } else if (errStr.contains('format') || errStr.contains('codec')) {
        friendlyError = 'Video format not supported.\nTry converting to MP4 H.264 first.';
      } else if (errStr.contains('permission')) {
        friendlyError = 'Permission denied reading video file.\nCheck file permissions.';
      } else {
        friendlyError = 'Video player failed: $e\n\nYou can still edit captions without preview.';
      }
      if (mounted) {
        setState(() {
          _playerInitFailed = true;
          _playerInitError = friendlyError;
        });
      }
    }
  }

  Future<void> _handleRelinkVideo(Project project) async {
    final selectedPath = await VideoRelinkService.instance.pickVideoFile();
    if (selectedPath == null || !mounted) return;

    setState(() {
      _playerInitError = 'Validating and relinking video file...';
    });

    final result = await VideoRelinkService.instance.validateAndRelink(
      project: project,
      newPath: selectedPath,
      onSave: () async {
        await IsarService.instance.saveProject(project);
      },
      onReload: (updatedProject) {
        ref.read(editorProvider.notifier).setProject(updatedProject);
      },
    );

    if (!mounted) return;
    final l10n = AppLocalizations.of(context);

    if (result.success) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(result.warningMessage ?? (l10n?.videoRelinkedSuccess ?? 'Video relinked successfully!')),
          backgroundColor: AppTheme.accentGreen,
        ),
      );
      setState(() {
        _playerInitFailed = false;
        _playerInitError = '';
        _player = null;
        _videoController = null;
      });
      await _loadProjectAndInitPlayer();
    } else {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(result.errorMessage ?? (l10n?.errorRelinkVideoFailed ?? 'Failed to relink video.')),
          backgroundColor: AppTheme.accentRed,
        ),
      );
      setState(() {
        _playerInitFailed = true;
        _playerInitError = result.errorMessage ?? 'Relink validation failed.';
      });
    }
  }
  /// Memoized chunk building — only recompute when the project actually
  /// changed. Uses EditorState.revision (bumped on every project mutation —
  /// see editor_controller.dart) rather than a hand-enumerated field hash,
  /// so this can't silently go stale when new fields are added later.
  List<Chunk> _buildChunksMemoized(Project project, int revision) {
    if (revision == _lastChunkRevision && _cachedChunks != null) {
      return _cachedChunks!;
    }

    _cachedChunks = CaptionEngine.buildChunks(
      project.words,
      project.segments,
      project.trimStart,
      project.trimEnd,
      project.config.subs.chunkSize,
      project.config.subs.chunkLineMaxLength,
    );
    _lastChunkRevision = revision;
    return _cachedChunks!;
  }

  void _updateSystemUiMode() {
    if (kIsWeb) return;
    if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
      Future.microtask(() {
        SystemChrome.setEnabledSystemUIMode(SystemUiMode.immersiveSticky);
      });
    }
  }

  /// Stops and disposes the media player, managing platform lifecycle requirements.
  Future<void> _disposePlayer(Player player, {bool withPause = false}) async {
    if (withPause) {
      try { await player.pause(); } catch (e) { LoggerService.instance.debug('Player pause error: $e'); }
    }
    try { await player.stop(); } catch (e) { LoggerService.instance.debug('Player stop error: $e'); }

    // Allow native background render thread to finish pending frame before dispose
    await Future<void>.delayed(const Duration(milliseconds: 50));

    // On Windows, skip player.dispose() to prevent native precompiled DLL mutex collision during rapid teardown.
    if (kIsWeb || (!kIsWeb && !Platform.isWindows)) {
      try { await player.dispose(); } catch (e) { LoggerService.instance.debug('Player dispose error: $e'); }
    }
  }

  Future<void> _cleanupAndExit() async {
    if (_isCleaningUp) return;
    if (mounted) setState(() => _isCleaningUp = true);

    _controlsHideTimer?.cancel();
    _editorStateSubscription?.close();
    await _positionSubscription?.cancel();
    await _playingSubscription?.cancel();
    await _widthSubscription?.cancel();
    await _heightSubscription?.cancel();
    await _durationSubscription?.cancel();
    await _errorSubscription?.cancel();

    final playerToDispose = _player;
    if (playerToDispose != null) {
      await _disposePlayer(playerToDispose);
      _player = null;
      _videoController = null;
    }
    if (mounted) context.go('/');
  }

  @override
  void dispose() {
    if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
      SystemChrome.setEnabledSystemUIMode(SystemUiMode.immersiveSticky);
      SystemChrome.setPreferredOrientations(DeviceOrientation.values);
    } else if (_isFullscreen) {
      SystemChrome.setEnabledSystemUIMode(SystemUiMode.edgeToEdge);
    }
    _editorStateSubscription?.close();
    _positionSubscription?.cancel();
    _playingSubscription?.cancel();
    _widthSubscription?.cancel();
    _heightSubscription?.cancel();
    _durationSubscription?.cancel();
    _errorSubscription?.cancel();
    _controlsHideTimer?.cancel();
    _keyboardFocusNode.dispose();
    final playerToDispose = _player;
    if (playerToDispose != null) {
      unawaited(_disposePlayer(playerToDispose, withPause: true));
    }
    super.dispose();
  }

  Future<void> _togglePlayback() async {
    if (_player == null) return;
    if (ref.read(editorProvider).isPlaying) {
      await _player?.pause();
    } else {
      await _player?.play();
    }
  }

  void _seekRelative(double seconds) {
    final state = ref.read(editorProvider);
    final project = state.project;
    if (project == null) return;
    final newTime = (state.currentTime + seconds).clamp(0.0, math.max(0.0, project.duration)).toDouble();
    ref.read(editorProvider.notifier).setCurrentTime(newTime);
    _player?.seek(Duration(milliseconds: (newTime * 1000).toInt()));
  }

  void _setVolume(double vol) {
    setState(() {
      _volume = vol.clamp(0.0, 1.0);
      _isMuted = _volume == 0;
    });
    _player?.setVolume(_volume * 100);
  }

  void _toggleMute() {
    if (_isMuted) {
      _setVolume(_volume > 0 ? _volume : 1.0);
    } else {
      setState(() {
        _isMuted = true;
      });
      _player?.setVolume(0);
    }
  }

  void _toggleFullscreenMode(double aspectRatio) {
    setState(() {
      _isFullscreen = !_isFullscreen;
      if (_isFullscreen) {
        SystemChrome.setEnabledSystemUIMode(SystemUiMode.immersiveSticky);
        if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
          if (aspectRatio > 1.0) {
            SystemChrome.setPreferredOrientations([
              DeviceOrientation.landscapeLeft,
              DeviceOrientation.landscapeRight,
            ]);
          } else {
            SystemChrome.setPreferredOrientations([
              DeviceOrientation.portraitUp,
              DeviceOrientation.portraitDown,
            ]);
          }
        }
      } else {
        SystemChrome.setEnabledSystemUIMode(!kIsWeb && (Platform.isAndroid || Platform.isIOS)
            ? SystemUiMode.immersiveSticky
            : SystemUiMode.edgeToEdge);
        if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
          SystemChrome.setPreferredOrientations([
            DeviceOrientation.portraitUp,
            DeviceOrientation.portraitDown,
            DeviceOrientation.landscapeLeft,
            DeviceOrientation.landscapeRight,
          ]);
        }
      }
    });
  }

  Future<void> _handleSave() async {
    final l10n = AppLocalizations.of(context);
    await ref.read(editorProvider.notifier).saveProject();
    if (mounted) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(l10n?.projectSavedSuccess ?? 'Project saved successfully.'),
          duration: const Duration(seconds: 1),
        ),
      );
    }
  }

  double _getAspectRatio(Project project) {
    if (_aspectRatioOverride != null) {
      return _aspectRatioOverride!;
    }
    if (project.width > 0 && project.height > 0) {
      return project.width / project.height;
    }
    if (_videoController != null) {
      final w = _videoController!.player.state.width;
      final h = _videoController!.player.state.height;
      if (w != null && h != null && w > 0 && h > 0) return w / h;
    }
    final nameOrPath = '${project.name} ${project.videoPath}'.toLowerCase();
    if (nameOrPath.contains('portrait') || nameOrPath.contains('protrait')) {
      return 9 / 16;
    }
    return 16 / 9;
  }

  Future<void> _updateProjectDimensionsIfNecessary() async {
    final player = _player;
    if (player == null) return;
    final w = player.state.width;
    final h = player.state.height;
    if (w == null || h == null || w <= 0 || h <= 0) return;

    final proj = ref.read(editorProvider).project;
    if (proj == null) return;
    // Preserve 9:16 vertical canvas dimensions for forked shorts & vertical projects
    if (proj.width > 0 && proj.height > 0 && proj.width < proj.height) return;

    if (proj.width != w || proj.height != h) {
      LoggerService.instance.log(LogLevel.info, 'EditorScreen',
          'Correcting project dimensions to media player: $w x $h');
      ref.read(editorProvider.notifier).updateDimensions(w, h);
    }
  }

  Future<void> _updateProjectDurationIfNecessary() async {
    final player = _player;
    if (player == null) return;
    final dur = player.state.duration;
    if (dur <= Duration.zero) return;
    final durSeconds = dur.inMilliseconds / 1000.0;
    if (durSeconds <= 0.1) return;

    final proj = ref.read(editorProvider).project;
    if (proj == null) return;
    if ((proj.duration - durSeconds).abs() > 0.1) {
      LoggerService.instance.log(LogLevel.info, 'EditorScreen',
          'Correcting project duration to media player: ${durSeconds.toStringAsFixed(2)}s (was ${proj.duration.toStringAsFixed(2)}s)');
      ref.read(editorProvider.notifier).updateDuration(durSeconds);
    }
  }

  @override
  Widget build(BuildContext context) {
    // Watch the project's revision counter to force rebuild when captions,
    // styles, trim boundaries, or highlight settings change. Otherwise, since
    // the Project reference is mutated in-place, the outer build() would
    // never rebuild, leading to a stale chunks list in the video viewport.
    final revision = ref.watch(editorProvider.select((s) => s.revision));
    final project = ref.watch(editorProvider.select((s) => s.project));
    final activeTab = ref.watch(editorProvider.select((s) => s.activeTab));
    final verification = ref.watch(assetVerificationProvider);
    final theme = ref.watch(themeProvider);

    if (project == null) {
      if (_playerInitFailed) {
        return EditorPlayerErrorView(errorMessage: _playerInitError);
      }
      return Scaffold(
        body: Center(child: CircularProgressIndicator(color: theme.accentOrange)),
      );
    }

    final chunks = _buildChunksMemoized(project, revision);
    final aspectRatio = _getAspectRatio(project);
    final screenWidth = MediaQuery.of(context).size.width;
    final isCompactWidth = screenWidth < 600;
    final isLandscape = MediaQuery.of(context).orientation == Orientation.landscape;

    if (_isFullscreen) {
      return _buildFullscreenMode(project, chunks, aspectRatio);
    }

    return PopScope(
      canPop: false,
      onPopInvokedWithResult: (didPop, result) async {
        if (didPop) return;
        await _cleanupAndExit();
      },
      child: EditorKeyboardShortcuts(
      focusNode: _keyboardFocusNode,
      player: _player,
      togglePlayback: _togglePlayback,
      handleSave: _handleSave,
      seekRelative: _seekRelative,
      isFullscreen: _isFullscreen,
      onFullscreenChanged: (val) {
        _toggleFullscreenMode(aspectRatio);
      },
      mobileSidebarOpen: _mobileSidebarOpen,
      onMobileSidebarOpenChanged: (val) => setState(() => _mobileSidebarOpen = val),
      desktopSidebarOpen: _desktopSidebarOpen,
      onDesktopSidebarOpenChanged: (val) => setState(() => _desktopSidebarOpen = val),
      onExport: _showExportDialog,
      child: GestureDetector(
        onTap: () => _keyboardFocusNode.requestFocus(),
        child: Scaffold(
          resizeToAvoidBottomInset: false,
          body: Stack(
            children: [
              // Glowing Ambient background gradients
              Positioned.fill(
                child: RepaintBoundary(
                  child: CustomPaint(
                    painter: GlowingBackgroundPainter(
                      primaryGlow: theme.accentOrange,
                      secondaryGlow: theme.accentCyan,
                      devicePixelRatio: MediaQuery.of(context).devicePixelRatio,
                    ),
                  ),
                ),
              ),
              // Main layout (Full Window Stretch)
              Positioned.fill(
                child: LayoutBuilder(
                  builder: (context, constraints) {
                    final availableH = constraints.maxHeight;
                    final showHeader = availableH >= 60;
                    final showHintBar = platform_utils.isDesktop && availableH >= 360;

                    return SizedBox.expand(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: [
                          // Top Header Bar
                          if (showHeader)
                            _buildHeaderBar(project, isCompactWidth),

                          // Middle Viewport / Timeline / Sidebar layout
                          Expanded(
                            child: isLandscape
                                ? _buildLandscapeLayout(project, chunks, aspectRatio, verification)
                                : _buildPortraitLayout(project, chunks, aspectRatio, verification),
                          ),

                          // Keyboard hint bar — desktop only on spacious viewports
                          if (showHintBar) _buildKeyboardHintBar(),
                        ],
                      ),
                    );
                  },
                ),
              ),

              // Re-transcribe overlay
              if (_isRetranscribing) _buildRetranscribeOverlay(),

              // Shortcuts overlay
              if (activeTab == EditorTab.shortcuts) const ShortcutsPanel(),

              // Closing session overlay
              if (_isCleaningUp)
                Positioned.fill(
                  child: Container(
                    color: AppTheme.surfaceDim.withValues(alpha: 0.75),
                    child: Center(
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          CircularProgressIndicator(color: theme.accentOrange),
                          const SizedBox(height: 16),
                          Text(
                            'Closing editor session...',
                            style: TextStyle(color: AppTheme.primaryText, fontSize: 13, fontWeight: FontWeight.bold),
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
            ],
          ),

          // Mobile bottom navigation dock (on mobile platforms or compact portrait viewports)
          bottomNavigationBar: (!isLandscape && (isCompactWidth || !platform_utils.isDesktop) && MediaQuery.sizeOf(context).height >= 240)
              ? EditorMobileBottomDock(
                  mobileSidebarOpen: _mobileSidebarOpen,
                  onMobileSidebarOpenChanged: (val) => setState(() => _mobileSidebarOpen = val),
                )
              : null,
        ),
      ),
    ),
  );
  }

  Future<void> executeRetranscribe({
    required bool useMock,
    String? language,
    String? whisperCliPath,
    String? whisperModelPath,
    String? ffmpegCliPath,
    bool? useVad,
    double? vadThreshold,
    bool? translate,
  }) async {
    final l10n = AppLocalizations.of(context);
    setState(() {
      _isRetranscribing = true;
      _retranscribeProgressVal = 0.0;
      _retranscribeStatusText = 'Preparing transcription...';
    });

    final success = await ref.read(editorProvider.notifier).retranscribe(
      useMock: useMock,
      language: language,
      whisperCliPath: whisperCliPath,
      whisperModelPath: whisperModelPath,
      ffmpegCliPath: ffmpegCliPath,
      useVad: useVad,
      vadThreshold: vadThreshold,
      translate: translate,
      onProgress: (progress, status) {
        if (mounted) {
          setState(() {
            _retranscribeProgressVal = progress;
            _retranscribeStatusText = status;
          });
        }
      },
    );

    if (mounted) {
      setState(() {
        _isRetranscribing = false;
      });
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(success
              ? (l10n?.retranscriptionSuccess ?? 'Re-transcription successful!')
              : (l10n?.retranscriptionFailed ?? 'Re-transcription failed.')),
          backgroundColor: success ? AppTheme.accentGreen : AppTheme.accentRed,
        ),
      );
      
      if (success && _player != null) {
        unawaited(_player!.seek(Duration.zero));
      }
    }
  }


}

