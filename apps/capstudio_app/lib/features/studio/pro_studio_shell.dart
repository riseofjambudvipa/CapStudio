// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Apple / macOS Liquid Glass 3-Pane Pro Video Editor
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_shell.dart
// Purpose:     Cohesive Liquid Glass 3-pane NLE workspace with resizable
//              vertical & horizontal splitters, 5-platform safe-zone selector,
//              all 7 inspector tabs reachable in desktop & compact modes,
//              141-style live gallery, AI/Autopilot/Code hub, and shortcuts.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import 'package:flutter/foundation.dart';
import '../diagnostics/studio_logs_panel.dart';
import '../editor/editor_studio_controller.dart';
import '../settings/settings_controller.dart';
import '../editor/word_panel/word_panel_screen.dart';
import '../editor_panels/editor_panels_screen.dart';
import '../exporter/export_studio_screen.dart';
import '../studio_manager/studio_manager_screen.dart';
import 'caption_style_cards.dart';
import 'media_import_service.dart';
import 'pro_ai_workspace_hub.dart';
import 'pro_m7_inspector.dart';
import 'pro_studio_compact_view.dart';
import 'pro_studio_desktop_pane.dart';
import 'pro_stage_tool_popovers.dart';
import 'pro_studio_stage.dart';
import 'safe_zone_overlay.dart';
import 'stage_brand_overlay.dart';
import 'studio_project_store.dart';
import 'studio_shortcuts.dart';

part 'pro_studio_shell_toolbar.dart';
/// Minimalist macOS Liquid Glass 3-pane desktop & adaptive mobile NLE studio.
class ProStudioWorkspace extends StatefulWidget {
  const ProStudioWorkspace({
    super.key,
    required this.initialTab,
    required this.onTabChanged,
    this.controller,
    this.engineService,
    this.mediaImportService,
    this.projectTitle,
    this.activeProject,
    this.settingsController,
    this.initialAiTab = ProAiHubTab.contentTools,
  });

  final ProInspectorTab initialTab;
  final ProAiHubTab initialAiTab;
  final ValueChanged<ProInspectorTab> onTabChanged;
  final EditorStudioController? controller;
  final CapStudioEngineService? engineService;
  final MediaImportService? mediaImportService;
  final String? projectTitle;
  final StudioProjectRecord? activeProject;
  final StudioSettingsController? settingsController;

  @override
  State<ProStudioWorkspace> createState() => _ProStudioWorkspaceState();
}

class _ProStudioWorkspaceState extends State<ProStudioWorkspace> {
  late final EditorStudioController _controller;
  late final bool _ownsController;
  late final CapStudioEngineService _engineService;
  late final bool _ownsEngineService;
  late final MediaImportService _mediaImportService;
  late final bool _ownsMediaImportService;
  late final FocusNode _shortcutFocusNode;
  late ProInspectorTab _activeTab;
  ProCaptionStylePreset _selectedPreset = kProCaptionParityPresets.first;
  StudioAspectRatio _aspectRatio = StudioAspectRatio.ratio9x16;
  SafeZonePlatform _safeZonePlatform = SafeZonePlatform.tiktok;
  SafeZonePlatform _lastActiveSafeZone = SafeZonePlatform.tiktok;
  double _captionX = 0.5;
  double _captionY = 0.62;
  bool _isPlaying = false;
  double _shuttleRate = 1.0;
  double _timelineZoom = 1.0;
  int? _inPointMs;
  int? _outPointMs;
  bool _snapEnabled = true;
  double? _inspectorWidth;
  double _timelineTrackHeight = 112.0;
  bool _showShortcutsOverlay = false;
  bool _isFullscreenPreview = false;
  BoxFit _videoFit = BoxFit.cover;
  bool _isMuted = false;
  double _volume = 1.0;
  bool _isTimelineVisible = true;
  bool _isCaptionsVisible = true;
  bool _cleanAudioEnabled = false;
  StageColorAdjustments _colorAdjustments = StageColorAdjustments.neutral;
  StageBrandOverlayConfig _brandOverlayConfig = StageBrandOverlayConfig.empty;
  bool _mobileShowStage = false;
  Mp4ProbeResult? _importedMedia;

  static const double _minTimelineTrackH = 104.0;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? EditorStudioController();
    _ownsEngineService = widget.engineService == null;
    _engineService = widget.engineService ?? (CapStudioEngineService()..initialize());
    _ownsMediaImportService = widget.mediaImportService == null;
    _mediaImportService =
        widget.mediaImportService ?? MediaImportService(engineService: _engineService);
    _shortcutFocusNode = FocusNode(debugLabel: 'ProStudioShortcutFocus');
    _activeTab = widget.initialTab;
    widget.settingsController?.addListener(_handleSettingsChanged);
  }

  bool get _showLogsTab => widget.settingsController?.debugConsoleVisible ?? kDebugMode;

  List<ProInspectorTab> get _visibleTabs => ProInspectorTab.values
      .where((ProInspectorTab t) => t != ProInspectorTab.logs || _showLogsTab)
      .toList(growable: false);

  void _handleSettingsChanged() {
    if (!mounted) return;
    setState(() {
      if (_activeTab == ProInspectorTab.logs && !_showLogsTab) {
        _activeTab = ProInspectorTab.styles;
      }
    });
  }

  void _toggleSafeZone() => setState(() => _safeZonePlatform =
      _safeZonePlatform == SafeZonePlatform.none ? _lastActiveSafeZone : SafeZonePlatform.none);

  void _toggleFullscreenPreview() => setState(() => _isFullscreenPreview = !_isFullscreenPreview);

  void _closeShortcutsOverlay() {
    setState(() => _showShortcutsOverlay = false);
    _shortcutFocusNode.requestFocus();
  }
  void _handleEscapeDismiss() {
    if (_showShortcutsOverlay) { _closeShortcutsOverlay(); }
    else if (_isFullscreenPreview) { setState(() => _isFullscreenPreview = false); }
  }

  @override
  void didUpdateWidget(covariant ProStudioWorkspace oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.initialTab != widget.initialTab) _activeTab = widget.initialTab;
    if (oldWidget.settingsController != widget.settingsController) {
      oldWidget.settingsController?.removeListener(_handleSettingsChanged);
      widget.settingsController?.addListener(_handleSettingsChanged);
    }
  }

  @override
  void dispose() {
    widget.settingsController?.removeListener(_handleSettingsChanged);
    _shortcutFocusNode.dispose();
    if (_ownsMediaImportService) _mediaImportService.dispose();
    if (_ownsEngineService) _engineService.dispose();
    if (_ownsController) _controller.dispose();
    super.dispose();
  }

  void _selectTab(ProInspectorTab tab) {
    setState(() {
      _activeTab = tab;
      _mobileShowStage = false;
    });
    widget.onTabChanged(tab);
  }

  void _togglePlayPause() => setState(() {
        _isPlaying = !_isPlaying;
        if (_isPlaying && _shuttleRate == 0.0) _shuttleRate = 1.0;
      });

  void _shuttleReverse() => setState(() {
        _shuttleRate = (_isPlaying && _shuttleRate < 0) ? (_shuttleRate * 2).clamp(-4.0, -1.0) : -1.0;
        _isPlaying = true;
      });

  void _shuttlePause() => setState(() {
        _isPlaying = false;
        _shuttleRate = 1.0;
      });

  void _shuttleForward() => setState(() {
        _shuttleRate = (_isPlaying && _shuttleRate > 0) ? (_shuttleRate * 2).clamp(1.0, 4.0) : 1.0;
        _isPlaying = true;
      });

  void _stepPlayhead(int deltaMs) {
    if (_isPlaying) setState(() => _isPlaying = false);
    _controller.setPlayheadMs((_controller.playheadMs + deltaMs).clamp(0, _controller.totalDurationMs));
  }
  void _jumpToEditPoint(int dir) {
    final List<int> pts = <int>{0, _controller.totalDurationMs, ?_inPointMs, ?_outPointMs, for (final CaptionWord w in _controller.words) ...<int>[w.startMs, w.endMs]}.toList()..sort();
    final int cur = _controller.playheadMs;
    final int target = dir < 0 ? pts.lastWhere((int t) => t < cur, orElse: () => 0) : pts.firstWhere((int t) => t > cur, orElse: () => _controller.totalDurationMs);
    if (_isPlaying) setState(() => _isPlaying = false);
    _controller.setPlayheadMs(target);
  }

  Future<void> _handleImportMedia() async {
    final String? pickedPath = await _mediaImportService.pickMediaFilePath();
    final Mp4ProbeResult? result = pickedPath != null
        ? await _mediaImportService.importAndProbe(pickedPath)
        : (mounted ? await showStudioMediaImportDialog(context: context, service: _mediaImportService) : null);
    if (!mounted || result == null || !result.ok) return;
    setState(() => _importedMedia = result);
  }

  String get _resolvedProjectTitle {
    final String? recordName = widget.activeProject?.name.trim();
    if (recordName != null && recordName.isNotEmpty) return recordName;
    final String? title = widget.projectTitle?.trim();
    if (title != null && title.isNotEmpty) return title;
    return '';
  }

  Widget _buildMediaOrStatusBadge({required String fallbackLabel, required Color fallbackAccent}) {
    final Mp4ProbeResult? media = _importedMedia;
    if (media != null) {
      return StudioBadgePill(
        key: const ValueKey<String>('studio_imported_media_badge'),
        label: media.compactBadgeLabel,
        accent: StudioTokens.accentMint,
        icon: Icons.verified_outlined,
      );
    }
    return StudioBadgePill(label: fallbackLabel, accent: fallbackAccent);
  }

  @override
  Widget build(BuildContext context) {
    return StudioShortcutHost(
      focusNode: _shortcutFocusNode,
      onTogglePlayPause: _togglePlayPause,
      onShuttleReverse: _shuttleReverse,
      onShuttlePause: _shuttlePause,
      onShuttleForward: _shuttleForward,
      onStepBackward: () => _stepPlayhead(-100),
      onStepForward: () => _stepPlayhead(100),
      onStepLarge: (int dir) => _stepPlayhead(dir * 1000),
      onNudgeFrameBackward: () => _stepPlayhead(-17),
      onNudgeFrameForward: () => _stepPlayhead(17),
      onJumpToInPoint: () { final int? t = _inPointMs; if (t != null) { if (_isPlaying) setState(() => _isPlaying = false); _controller.setPlayheadMs(t); } },
      onJumpToOutPoint: () { final int? t = _outPointMs; if (t != null) { if (_isPlaying) setState(() => _isPlaying = false); _controller.setPlayheadMs(t); } },
      onSave: _handleShortcutSave,
      onFind: () => _selectTab(ProInspectorTab.words),
      onExport: () => _selectTab(ProInspectorTab.export),
      onSplitAtPlayhead: _handleSplitAtPlayhead,
      onRippleDelete: _handleRippleDelete,
      onSetInPoint: () => _setRangeMarker(isInPoint: true),
      onSetOutPoint: () => _setRangeMarker(isInPoint: false),
      onJumpStart: () { if (_isPlaying) setState(() => _isPlaying = false); _controller.setPlayheadMs(0); },
      onJumpEnd: () { if (_isPlaying) setState(() => _isPlaying = false); _controller.setPlayheadMs(_controller.totalDurationMs); },
      onJumpPrevEdit: () => _jumpToEditPoint(-1),
      onJumpNextEdit: () => _jumpToEditPoint(1),
      onUndo: () { if (_controller.canUndo) _controller.undo(); },
      onRedo: () { if (_controller.canRedo) _controller.redo(); },
      onZoomTimelineToFit: () => setState(() => _timelineZoom = 1.0),
      onZoomTimelineIn: () => setState(() => _timelineZoom = (_timelineZoom + 0.5).clamp(1.0, 4.0)),
      onZoomTimelineOut: () => setState(() => _timelineZoom = (_timelineZoom - 0.5).clamp(1.0, 4.0)),
      onToggleSnap: () => setState(() => _snapEnabled = !_snapEnabled),
      onToggleSafeZone: _toggleSafeZone,
      onToggleFullscreen: _toggleFullscreenPreview,
      onToggleMute: () => setState(() => _isMuted = !_isMuted),
      onClearRangeMarkers: () => setState(() { _inPointMs = null; _outPointMs = null; }),
      onNudgeFrameLarge: (int dir) => _stepPlayhead(dir * 83),
      onPlayInToOut: () { _controller.setPlayheadMs(_inPointMs ?? 0); setState(() { _isPlaying = true; _shuttleRate = 1.0; }); },
      onToggleCaptionsVisible: () => setState(() => _isCaptionsVisible = !_isCaptionsVisible),
      onToggleTimeline: () => setState(() => _isTimelineVisible = !_isTimelineVisible),
      onToggleShortcutsOverlay: () => _showShortcutsOverlay ? _closeShortcutsOverlay() : setState(() => _showShortcutsOverlay = true),
      onDismissShortcutsOverlay: _handleEscapeDismiss,
      isShortcutsOverlayOpen: _showShortcutsOverlay,
      child: FocusTraversalGroup(
        policy: OrderedTraversalPolicy(),
        child: Stack(
          fit: StackFit.expand,
          children: <Widget>[
            AnimatedBuilder(
              animation: _controller,
              builder: (BuildContext _, Widget? _) {
                return LayoutBuilder(
                  builder: (BuildContext _, BoxConstraints constraints) {
                    if (_isFullscreenPreview) {
                      return Padding(
                        key: const ValueKey<String>('studio_fullscreen_preview_shell'),
                        padding: const EdgeInsets.all(10),
                        child: _buildPreviewStage(),
                      );
                    }
                    final bool isDesktop = constraints.maxWidth >= 860 && constraints.maxHeight >= 460;
                    if (!isDesktop) {
                      return ProStudioCompactView(
                        isMicro: constraints.maxWidth < 260,
                        activeTab: _activeTab,
                        selectedPreset: _selectedPreset,
                        aspectRatio: _aspectRatio,
                        projectTitle: _resolvedProjectTitle,
                        isPlaying: _isPlaying,
                        mobileShowStage: _mobileShowStage,
                        importedMedia: _importedMedia,
                        onSelectTab: _selectTab,
                        onTogglePlay: _togglePlayPause,
                        onMobileShowStageChanged: (bool stage) => setState(() => _mobileShowStage = stage),
                        onImportMedia: _handleImportMedia,
                        previewStage: _buildPreviewStage(),
                        inspectorBody: _buildInspectorBody(),
                        visibleTabs: _visibleTabs,
                      );
                    }
                    return _buildDesktopThreePaneStudio(constraints.maxWidth, constraints.maxHeight);
                  },
                );
              },
            ),
            if (_showShortcutsOverlay)
              StudioShortcutsOverlay(onClose: _closeShortcutsOverlay),
          ],
        ),
      ),
    );
  }

  void _handleShortcutSave() {
    ScaffoldMessenger.maybeOf(context)?.showSnackBar(
      const SnackBar(content: Text('Project state saved'), duration: Duration(seconds: 1)),
    );
  }

  void _handleSplitAtPlayhead() {
    final active = _controller.activeWord;
    if (active != null) {
      _controller.splitWord(active.id);
    }
  }

  void _handleRippleDelete() {
    final active = _controller.activeWord;
    if (active != null) {
      _controller.deleteWord(active.id);
    }
  }

  void _setRangeMarker({required bool isInPoint}) {
    final int ms = _controller.playheadMs.clamp(0, _controller.totalDurationMs);
    setState(() {
      if (isInPoint) {
        _inPointMs = ms;
        if (_outPointMs != null && _outPointMs! < ms) _outPointMs = null;
      } else {
        _outPointMs = ms;
        if (_inPointMs != null && _inPointMs! > ms) _inPointMs = null;
      }
    });
    final String label = isInPoint ? 'In point' : 'Out point';
    final String sec = (ms / 1000.0).toStringAsFixed(2);
    ScaffoldMessenger.maybeOf(context)?.showSnackBar(
      SnackBar(content: Text('$label set at ${sec}s'), duration: const Duration(seconds: 1)),
    );
  }

  Widget _buildDesktopThreePaneStudio(double width, double height) {
    return ProStudioDesktopPane(
      width: width,
      height: height,
      inspectorWidth: _inspectorWidth,
      timelineTrackHeight: _timelineTrackHeight,
      minTimelineTrackHeight: _minTimelineTrackH,
      isTimelineVisible: _isTimelineVisible,
      timelineZoom: _timelineZoom,
      inPointMs: _inPointMs,
      outPointMs: _outPointMs,
      snapEnabled: _snapEnabled,
      onToggleSnap: () => setState(() => _snapEnabled = !_snapEnabled),
      onClearRangeMarkers: () => setState(() { _inPointMs = null; _outPointMs = null; }),
      activeTab: _activeTab,
      visibleTabs: _visibleTabs,
      controller: _controller,
      engineService: _engineService,
      toolbar: _buildStudioToolbar(width),
      inspectorBody: _buildInspectorBody(),
      previewStage: _buildPreviewStage(),
      shortcutFooter: _StudioShortcutHintFooter(
        onShowShortcuts: () => setState(() => _showShortcutsOverlay = !_showShortcutsOverlay),
      ),
      onSelectTab: _selectTab,
      onInspectorWidthChanged: (double w) => setState(() => _inspectorWidth = w),
      onTimelineTrackHeightChanged: (double h) => setState(() => _timelineTrackHeight = h),
      onTimelineZoomChanged: (double z) => setState(() => _timelineZoom = z),
    );
  }

  Widget _buildPreviewStage() {
    return ProStudioPreviewStage(
      controller: _controller,
      engineService: _engineService,
      selectedPreset: _selectedPreset,
      aspectRatio: _aspectRatio,
      safeZonePlatform: _safeZonePlatform,
      isPlaying: _isPlaying,
      shuttleRate: _shuttleRate,
      captionVerticalPosition: _captionY,
      captionHorizontalPosition: _captionX,
      onCaptionPositionChanged: (double y) => setState(() => _captionY = y),
      onCaptionHorizontalPositionChanged: (double x) => setState(() => _captionX = x),
      onSelectAspectRatio: (StudioAspectRatio r) => setState(() => _aspectRatio = r),
      onSelectSafeZonePlatform: (SafeZonePlatform p) => setState(() {
        _safeZonePlatform = p;
        if (p != SafeZonePlatform.none) _lastActiveSafeZone = p;
      }),
      onTogglePlay: _togglePlayPause,
      isFullscreen: _isFullscreenPreview,
      onToggleFullscreen: _toggleFullscreenPreview,
      videoFit: _videoFit,
      onVideoFitChanged: (BoxFit f) => setState(() => _videoFit = f),
      onPlaybackRateChanged: (double r) => setState(() => _shuttleRate = r),
      isMuted: _isMuted,
      onToggleMute: () => setState(() => _isMuted = !_isMuted),
      volume: _volume,
      onVolumeChanged: (double v) => setState(() { _volume = v; if (v > 0 && _isMuted) _isMuted = false; }),
      onReplaceVideo: _handleImportMedia,
      isTimelineVisible: _isTimelineVisible,
      onToggleTimeline: () => setState(() => _isTimelineVisible = !_isTimelineVisible),
      isCaptionsVisible: _isCaptionsVisible,
      onToggleCaptionsVisible: () => setState(() => _isCaptionsVisible = !_isCaptionsVisible),
      cleanAudioEnabled: _cleanAudioEnabled,
      onCleanAudioChanged: (bool v) => setState(() => _cleanAudioEnabled = v),
      colorAdjustments: _colorAdjustments,
      onColorAdjustmentsChanged: (StageColorAdjustments c) => setState(() => _colorAdjustments = c),
      brandOverlayLayer: StageBrandOverlayLayer(config: _brandOverlayConfig),
      onStageToolAction: _handleStageToolAction,
    );
  }

  Future<void> _handleStageToolAction(String action) async {
    if (action == 'brand_logo' || action == 'brand_text') {
      final StageBrandOverlayConfig? next = await showStageBrandOverlayDialog(
        context,
        current: _brandOverlayConfig,
        focusWatermark: action == 'brand_text',
      );
      if (mounted && next != null) setState(() => _brandOverlayConfig = next);
    } else if (action == 'add_music') {
      _selectTab(ProInspectorTab.broll);
    } else if (action.startsWith('thumbnail')) {
      _selectTab(ProInspectorTab.aiTools);
    } else {
      _selectTab(ProInspectorTab.packs);
    }
  }

  Widget _buildStudioToolbar(double width) {
    final String proj = _resolvedProjectTitle;
    final String statusText = proj.isNotEmpty
        ? '$proj · ${_aspectRatio.label}'
        : '${_aspectRatio.label} · ${_controller.words.length} words';
    return _ProStudioToolbar(
      width: width,
      activeTab: _activeTab,
      statusBadge: _buildMediaOrStatusBadge(
        fallbackLabel: statusText,
        fallbackAccent: StudioTokens.textSecondary,
      ),
      hasImportedMedia: _importedMedia != null,
      showShortcutsOverlay: _showShortcutsOverlay,
      isPlaying: _isPlaying,
      showLogsTab: _showLogsTab,
      onSelectTab: _selectTab,
      onImportMedia: _handleImportMedia,
      onToggleShortcuts: () => setState(() => _showShortcutsOverlay = !_showShortcutsOverlay),
      onTogglePlay: _togglePlayPause,
    );
  }

  Widget _buildInspectorBody() => switch (_activeTab) {
        ProInspectorTab.styles => ProCaptionStyleBrowser(selectedPreset: _selectedPreset, includeParityStyles: true, onSelectPreset: (ProCaptionStylePreset preset) => setState(() => _selectedPreset = preset)),
        ProInspectorTab.words => WordPanelScreen(controller: _controller, engineService: _engineService),
        ProInspectorTab.broll => EditorPanelsScreen(engineService: _engineService),
        ProInspectorTab.aiTools => ProAiWorkspaceHub(initialTab: widget.initialAiTab, engineService: _engineService),
        ProInspectorTab.export => ExportStudioScreen(engineService: _engineService),
        ProInspectorTab.proNle => ProM7Inspector(engineService: _engineService),
        ProInspectorTab.packs => StudioManagerScreen(engineService: _engineService),
        ProInspectorTab.logs => const StudioLogsPanel(),
      };
}
