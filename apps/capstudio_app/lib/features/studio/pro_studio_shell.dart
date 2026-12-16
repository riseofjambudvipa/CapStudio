// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Apple / macOS Liquid Glass 3-Pane Pro Video Editor
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_shell.dart
// Purpose:     Cohesive Liquid Glass 3-pane NLE workspace with resizable
//              vertical & horizontal splitters, 5-platform safe-zone selector,
//              real disk media import & probe badge, and '?' shortcuts modal.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <500 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../content_tools/content_tools_screen.dart';
import '../editor/editor_studio_controller.dart';
import '../editor/word_panel/word_panel_screen.dart';
import '../editor_panels/editor_panels_screen.dart';
import '../exporter/export_studio_screen.dart';
import '../studio_manager/studio_manager_screen.dart';
import 'caption_style_cards.dart';
import 'media_import_service.dart';
import 'pro_m7_inspector.dart';
import 'pro_studio_stage.dart';
import 'pro_studio_timeline.dart';
import 'safe_zone_overlay.dart';
import 'studio_shortcuts.dart';
import 'studio_split_pane.dart';

/// Docked inspector panels accessible from the left vertical rail & toolbar.
enum ProInspectorTab {
  styles('Styles', 'Caption Styles', Icons.auto_awesome_mosaic_outlined),
  words('Words', 'Word Panel', Icons.notes_rounded),
  broll('B-Roll', 'B-Roll & Color FX', Icons.layers_outlined),
  aiTools('AI', 'Content AI Tools', Icons.auto_awesome_outlined),
  export('Export', 'Export Studio', Icons.ios_share_rounded),
  proNle('Pro FX', 'Pro NLE & AI', Icons.auto_fix_high_rounded),
  packs('Packs', 'Packs & Plugins', Icons.widgets_outlined);

  const ProInspectorTab(this.label, this.title, this.icon);

  final String label;
  final String title;
  final IconData icon;
}

/// Minimalist macOS Liquid Glass 3-pane desktop & adaptive mobile NLE studio.
class ProStudioWorkspace extends StatefulWidget {
  const ProStudioWorkspace({
    super.key,
    required this.initialTab,
    required this.onTabChanged,
    this.controller,
    this.mediaImportService,
  });

  final ProInspectorTab initialTab;
  final ValueChanged<ProInspectorTab> onTabChanged;
  final EditorStudioController? controller;
  final MediaImportService? mediaImportService;

  @override
  State<ProStudioWorkspace> createState() => _ProStudioWorkspaceState();
}

class _ProStudioWorkspaceState extends State<ProStudioWorkspace> {
  late final EditorStudioController _controller;
  late final bool _ownsController;
  late final MediaImportService _mediaImportService;
  late final bool _ownsMediaImportService;
  late final FocusNode _shortcutFocusNode;
  late ProInspectorTab _activeTab;
  ProCaptionStylePreset _selectedPreset = kProCaptionPresets.first;
  StudioAspectRatio _aspectRatio = StudioAspectRatio.ratio9x16;
  SafeZonePlatform _safeZonePlatform = SafeZonePlatform.tiktok;
  double _captionX = 0.5;
  double _captionY = 0.78;
  bool _isPlaying = false;
  double _shuttleRate = 1.0;
  double _timelineZoom = 1.0;
  double? _inspectorWidth;
  double _timelineTrackHeight = 112.0;
  bool _showShortcutsOverlay = false;
  bool _mobileShowStage = false;
  Mp4ProbeResult? _importedMedia;

  static const double _minTimelineTrackH = 104.0;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? EditorStudioController();
    _ownsMediaImportService = widget.mediaImportService == null;
    _mediaImportService = widget.mediaImportService ?? MediaImportService();
    _shortcutFocusNode = FocusNode(debugLabel: 'ProStudioShortcutFocus');
    _activeTab = widget.initialTab;
  }

  @override
  void didUpdateWidget(covariant ProStudioWorkspace oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.initialTab != widget.initialTab) _activeTab = widget.initialTab;
  }

  @override
  void dispose() {
    _shortcutFocusNode.dispose();
    if (_ownsMediaImportService) _mediaImportService.dispose();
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
      onToggleShortcutsOverlay: () => setState(() => _showShortcutsOverlay = !_showShortcutsOverlay),
      onDismissShortcutsOverlay: () => setState(() => _showShortcutsOverlay = false),
      isShortcutsOverlayOpen: _showShortcutsOverlay,
      child: Stack(
        fit: StackFit.expand,
        children: <Widget>[
          AnimatedBuilder(
            animation: _controller,
            builder: (BuildContext _, Widget? _) {
              return LayoutBuilder(
                builder: (BuildContext _, BoxConstraints constraints) {
                  final bool isDesktop = constraints.maxWidth >= 860 && constraints.maxHeight >= 460;
                  if (!isDesktop) return _buildCompactMobileStudio(isMicro: constraints.maxWidth < 260);
                  return _buildDesktopThreePaneStudio(constraints.maxWidth, constraints.maxHeight);
                },
              );
            },
          ),
          if (_showShortcutsOverlay)
            StudioShortcutsOverlay(onClose: () => setState(() => _showShortcutsOverlay = false)),
        ],
      ),
    );
  }

  Widget _buildDesktopThreePaneStudio(double width, double height) {
    final double defaultW = width >= 1440 ? 372.0 : 344.0;
    final double maxInspectorW = math.max(260.0, math.min(560.0, width - 460.0));
    final double inspectorW = (_inspectorWidth ?? defaultW).clamp(240.0, maxInspectorW);
    final double maxTimelineTrackH = math.max(_minTimelineTrackH, math.min(280.0, height * 0.42));
    final double timelineTrackH = _timelineTrackHeight.clamp(_minTimelineTrackH, maxTimelineTrackH);

    return Padding(
      padding: const EdgeInsets.fromLTRB(12, 8, 12, 12),
      child: Column(
        children: <Widget>[
          _buildStudioToolbar(width),
          const SizedBox(height: 10),
          Expanded(
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                StudioIconRail<ProInspectorTab>(
                  selected: _activeTab,
                  onSelect: _selectTab,
                  items: ProInspectorTab.values
                      .map((ProInspectorTab t) => StudioRailItem<ProInspectorTab>(
                            value: t,
                            icon: t.icon,
                            label: t.label,
                            tooltip: t.title,
                          ))
                      .toList(growable: false),
                ),
                const SizedBox(width: 10),
                SizedBox(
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
                StudioSplitDivider(
                  key: const ValueKey<String>('studio_vertical_splitter'),
                  axis: Axis.vertical,
                  onDragDelta: (double dx) =>
                      setState(() => _inspectorWidth = (inspectorW + dx).clamp(240.0, maxInspectorW)),
                  onDoubleTap: () => setState(() => _inspectorWidth = defaultW),
                ),
                Expanded(child: _buildPreviewStage()),
              ],
            ),
          ),
          StudioSplitDivider(
            key: const ValueKey<String>('studio_horizontal_splitter'),
            axis: Axis.horizontal,
            onDragDelta: (double dy) => setState(
              () => _timelineTrackHeight = (timelineTrackH - dy).clamp(_minTimelineTrackH, maxTimelineTrackH),
            ),
            onDoubleTap: () => setState(() => _timelineTrackHeight = 112.0),
          ),
          ProStudioTimelineDock(
            key: const ValueKey<String>('studio_timeline_dock'),
            controller: _controller,
            onScrub: _controller.setPlayheadMs,
            trackAreaHeight: timelineTrackH,
            zoom: _timelineZoom,
            onZoomChanged: (double z) => setState(() => _timelineZoom = z),
          ),
        ],
      ),
    );
  }

  Widget _buildPreviewStage() {
    return ProStudioPreviewStage(
      controller: _controller,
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
    );
  }

  Widget _buildStudioToolbar(double width) {
    return StudioGlassPanel(
      radius: 16,
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 7),
      color: StudioTokens.bgWindow,
      borderColor: StudioTokens.borderGlass,
      blurSigma: 14,
      child: Row(
        children: <Widget>[
          StudioBadgePill(label: _activeTab.title, accent: StudioTokens.accentCyan, icon: _activeTab.icon),
          const SizedBox(width: 8),
          StudioSegmentedControl<ProInspectorTab>(
            compact: true,
            selected: _activeTab,
            onChanged: _selectTab,
            items: const <StudioSegmentItem<ProInspectorTab>>[
              StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.styles, label: 'Styles'),
              StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.words, label: 'Words'),
              StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.broll, label: 'B-Roll'),
              StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.aiTools, label: 'AI Tools'),
              StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.export, label: 'Export'),
            ],
          ),
          const SizedBox(width: 8),
          Expanded(
            child: Align(
              alignment: Alignment.centerRight,
              child: _buildMediaOrStatusBadge(
                fallbackLabel: '${_aspectRatio.label} · ${_controller.words.length} words',
                fallbackAccent: StudioTokens.textSecondary,
              ),
            ),
          ),
          const SizedBox(width: 8),
          StudioGlassActionChip(
            key: const ValueKey<String>('studio_import_media_btn'),
            icon: Icons.video_file_outlined,
            label: width >= 1020 ? 'Import Media' : null,
            tooltip: 'Import Media (.mp4 / .wav)',
            accent: StudioTokens.accentCyan,
            active: _importedMedia != null,
            onTap: _handleImportMedia,
          ),
          const SizedBox(width: 8),
          StudioGlassActionChip(
            key: const ValueKey<String>('studio_shortcuts_btn'),
            icon: Icons.help_outline_rounded,
            tooltip: 'Keyboard Shortcuts (?)',
            active: _showShortcutsOverlay,
            onTap: () => setState(() => _showShortcutsOverlay = !_showShortcutsOverlay),
          ),
          const SizedBox(width: 8),
          StudioGlassActionChip(
            icon: _isPlaying ? Icons.pause_rounded : Icons.play_arrow_rounded,
            label: _isPlaying ? 'Pause' : 'Play',
            active: _isPlaying,
            onTap: _togglePlayPause,
          ),
        ],
      ),
    );
  }

  Widget _buildCompactMobileStudio({required bool isMicro}) {
    if (isMicro) {
      return Padding(
        padding: const EdgeInsets.all(4),
        child: StudioGlassPanel(
          radius: 10,
          padding: const EdgeInsets.all(8),
          color: StudioTokens.bgWindow,
          blurSigma: 0,
          child: SingleChildScrollView(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                Text(_activeTab.title, maxLines: 1, overflow: TextOverflow.ellipsis,
                    style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 11, fontWeight: FontWeight.w600)),
                const SizedBox(height: 6),
                Text('${_selectedPreset.name} · ${_aspectRatio.label}', maxLines: 1, overflow: TextOverflow.ellipsis,
                    style: const TextStyle(color: StudioTokens.textMuted, fontSize: 9.5)),
                const SizedBox(height: 8),
                StudioGradientButton(label: _isPlaying ? 'Pause' : 'Play', compact: true, onPressed: _togglePlayPause),
              ],
            ),
          ),
        ),
      );
    }

    return Column(
      children: <Widget>[
        Padding(
          padding: const EdgeInsets.fromLTRB(10, 8, 10, 0),
          child: Row(
            children: <Widget>[
              StudioSegmentedControl<bool>(
                compact: true,
                selected: _mobileShowStage,
                onChanged: (bool stage) => setState(() => _mobileShowStage = stage),
                items: const <StudioSegmentItem<bool>>[
                  StudioSegmentItem<bool>(value: false, label: 'Inspector', icon: Icons.tune_rounded),
                  StudioSegmentItem<bool>(value: true, label: 'Stage', icon: Icons.play_circle_outline_rounded),
                ],
              ),
              const SizedBox(width: 6),
              Expanded(
                child: Align(
                  alignment: Alignment.centerRight,
                  child: _buildMediaOrStatusBadge(
                    fallbackLabel: _aspectRatio.label,
                    fallbackAccent: StudioTokens.accentCyan,
                  ),
                ),
              ),
              const SizedBox(width: 6),
              StudioGlassActionChip(
                key: const ValueKey<String>('studio_import_media_btn'),
                icon: Icons.video_file_outlined,
                tooltip: 'Import Media (.mp4 / .wav)',
                accent: StudioTokens.accentCyan,
                active: _importedMedia != null,
                onTap: _handleImportMedia,
              ),
            ],
          ),
        ),
        Expanded(
          child: Padding(
            padding: const EdgeInsets.all(10),
            child: _mobileShowStage
                ? _buildPreviewStage()
                : StudioGlassPanel(
                    radius: 18,
                    padding: const EdgeInsets.all(12),
                    color: StudioTokens.bgWindow,
                    blurSigma: 14,
                    child: _buildInspectorBody(),
                  ),
          ),
        ),
        Padding(
          padding: const EdgeInsets.fromLTRB(10, 0, 10, 10),
          child: StudioGlassPanel(
            radius: 18,
            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 6),
            color: StudioTokens.bgWindow,
            borderColor: StudioTokens.borderSpecular,
            blurSigma: 14,
            child: Row(
              mainAxisAlignment: MainAxisAlignment.spaceAround,
              children: ProInspectorTab.values.map((ProInspectorTab tab) {
                final bool active = tab == _activeTab && !_mobileShowStage;
                return InkWell(
                  onTap: () => _selectTab(tab),
                  borderRadius: BorderRadius.circular(10),
                  child: Padding(
                    padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 5),
                    child: Icon(tab.icon, size: 19, color: active ? StudioTokens.accentCyan : StudioTokens.textMuted),
                  ),
                );
              }).toList(growable: false),
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildInspectorBody() {
    switch (_activeTab) {
      case ProInspectorTab.styles:
        return ProCaptionStyleBrowser(
          selectedPreset: _selectedPreset,
          onSelectPreset: (ProCaptionStylePreset preset) => setState(() => _selectedPreset = preset),
        );
      case ProInspectorTab.words:
        return const WordPanelScreen();
      case ProInspectorTab.broll:
        return const EditorPanelsScreen();
      case ProInspectorTab.aiTools:
        return const ContentToolsScreen();
      case ProInspectorTab.export:
        return const ExportStudioScreen();
      case ProInspectorTab.proNle:
        return const ProM7Inspector();
      case ProInspectorTab.packs:
        return const StudioManagerScreen();
    }
  }
}
