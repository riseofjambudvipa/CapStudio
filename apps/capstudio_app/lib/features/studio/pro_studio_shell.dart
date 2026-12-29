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

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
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
import 'pro_stage_tool_popovers.dart';
import 'pro_studio_stage.dart';
import 'pro_studio_timeline.dart';
import 'safe_zone_overlay.dart';
import 'stage_brand_overlay.dart';
import 'studio_project_store.dart';
import 'studio_shortcuts.dart';
import 'studio_split_pane.dart';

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
  double _captionX = 0.5;
  double _captionY = 0.62;
  bool _isPlaying = false;
  double _shuttleRate = 1.0;
  double _timelineZoom = 1.0;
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

  void _toggleFullscreenPreview() => setState(() => _isFullscreenPreview = !_isFullscreenPreview);

  void _handleEscapeDismiss() {
    if (_showShortcutsOverlay) {
      setState(() => _showShortcutsOverlay = false);
    } else if (_isFullscreenPreview) {
      setState(() => _isFullscreenPreview = false);
    }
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
      onUndo: () {
        if (_controller.canUndo) _controller.undo();
      },
      onRedo: () {
        if (_controller.canRedo) _controller.redo();
      },
      onZoomTimelineToFit: () => setState(() => _timelineZoom = 1.0),
      onToggleFullscreen: _toggleFullscreenPreview,
      onToggleShortcutsOverlay: () => setState(() => _showShortcutsOverlay = !_showShortcutsOverlay),
      onDismissShortcutsOverlay: _handleEscapeDismiss,
      isShortcutsOverlayOpen: _showShortcutsOverlay || _isFullscreenPreview,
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
              StudioShortcutsOverlay(onClose: () => setState(() => _showShortcutsOverlay = false)),
          ],
        ),
      ),
    );
  }

  Widget _buildDesktopThreePaneStudio(double width, double height) {
    final double defaultW = width >= 1440 ? 456.0 : 416.0;
    final double maxInspectorW = math.max(260.0, math.min(560.0, width - 460.0));
    final double inspectorW = (_inspectorWidth ?? defaultW).clamp(240.0, maxInspectorW);
    final double maxTimelineTrackH = math.max(_minTimelineTrackH, math.min(280.0, height * 0.42));
    final double timelineTrackH = _timelineTrackHeight.clamp(_minTimelineTrackH, maxTimelineTrackH);

    return Padding(
      padding: const EdgeInsets.fromLTRB(12, 6, 12, 6),
      child: Column(
        children: <Widget>[
          Semantics(container: true, explicitChildNodes: true, label: 'Studio toolbar', child: _buildStudioToolbar(width)),
          const SizedBox(height: 8),
          Expanded(
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                Semantics(
                  container: true,
                  explicitChildNodes: true,
                  label: 'Studio inspector navigation',
                  child: StudioIconRail<ProInspectorTab>(
                    selected: _activeTab,
                    onSelect: _selectTab,
                    items: _visibleTabs
                        .map((ProInspectorTab t) => StudioRailItem<ProInspectorTab>(
                              value: t, icon: t.icon, label: t.label, tooltip: t.title,
                            ))
                        .toList(growable: false),
                  ),
                ),
                const SizedBox(width: 10),
                Semantics(
                  container: true,
                  explicitChildNodes: true,
                  label: 'Studio inspector panel',
                  child: SizedBox(
                    key: const ValueKey<String>('studio_inspector_pane'),
                    width: inspectorW,
                    child: StudioGlassPanel(
                      radius: 20,
                      padding: const EdgeInsets.all(14),
                      color: StudioTokens.bgWindow,
                      borderColor: StudioTokens.borderSpecular,
                      child: _buildInspectorBody(),
                    ),
                  ),
                ),
                StudioSplitDivider(
                  key: const ValueKey<String>('studio_vertical_splitter'),
                  axis: Axis.vertical,
                  onDragDelta: (double dx) =>
                      setState(() => _inspectorWidth = (inspectorW + dx).clamp(240.0, maxInspectorW)),
                  onDoubleTap: () => setState(() => _inspectorWidth = defaultW),
                ),
                Expanded(child: Semantics(container: true, explicitChildNodes: true, label: 'Studio preview stage', child: _buildPreviewStage())),
              ],
            ),
          ),
          if (_isTimelineVisible) ...<Widget>[
            StudioSplitDivider(
              key: const ValueKey<String>('studio_horizontal_splitter'),
              axis: Axis.horizontal,
              onDragDelta: (double dy) => setState(
                () => _timelineTrackHeight = (timelineTrackH - dy).clamp(_minTimelineTrackH, maxTimelineTrackH),
              ),
              onDoubleTap: () => setState(() => _timelineTrackHeight = 112.0),
            ),
            Semantics(
              container: true,
              explicitChildNodes: true,
              label: 'Studio timeline dock',
              child: ProStudioTimelineDock(
                key: const ValueKey<String>('studio_timeline_dock'),
                controller: _controller,
                engineService: _engineService,
                onScrub: _controller.setPlayheadMs,
                trackAreaHeight: timelineTrackH,
                zoom: _timelineZoom,
                onZoomChanged: (double z) => setState(() => _timelineZoom = z),
              ),
            ),
          ],
          const SizedBox(height: 6),
          _StudioShortcutHintFooter(onShowShortcuts: () => setState(() => _showShortcutsOverlay = !_showShortcutsOverlay)),
        ],
      ),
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
      onSelectSafeZonePlatform: (SafeZonePlatform p) => setState(() => _safeZonePlatform = p),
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
      final StageBrandOverlayConfig? next = await showStageBrandOverlayDialog(context, current: _brandOverlayConfig);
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

  Widget _buildInspectorBody() {
    switch (_activeTab) {
      case ProInspectorTab.styles:
        return ProCaptionStyleBrowser(
          selectedPreset: _selectedPreset,
          includeParityStyles: true,
          onSelectPreset: (ProCaptionStylePreset preset) => setState(() => _selectedPreset = preset),
        );
      case ProInspectorTab.words:
        return WordPanelScreen(controller: _controller, engineService: _engineService);
      case ProInspectorTab.broll:
        return EditorPanelsScreen(engineService: _engineService);
      case ProInspectorTab.aiTools:
        return ProAiWorkspaceHub(initialTab: widget.initialAiTab);
      case ProInspectorTab.export:
        return ExportStudioScreen(engineService: _engineService);
      case ProInspectorTab.proNle:
        return ProM7Inspector(engineService: _engineService);
      case ProInspectorTab.packs:
        return StudioManagerScreen(engineService: _engineService);
      case ProInspectorTab.logs:
        return const StudioLogsPanel();
    }
  }
}
