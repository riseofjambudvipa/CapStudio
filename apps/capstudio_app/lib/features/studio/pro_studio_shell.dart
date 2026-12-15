// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Apple / macOS Liquid Glass 3-Pane Pro Video Editor
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_shell.dart
// Purpose:     Cohesive Liquid Glass 3-pane NLE workspace with frosted studio
//              toolbar, 58px icon rail, docked inspector, interactive live
//              preview stage, and 4-track timeline dock.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../content_tools/content_tools_screen.dart';
import '../editor/editor_studio_controller.dart';
import '../editor/word_panel/word_panel_screen.dart';
import '../editor_panels/editor_panels_screen.dart';
import '../exporter/export_studio_screen.dart';
import '../studio_manager/studio_manager_screen.dart';
import 'caption_style_cards.dart';
import 'pro_studio_stage.dart';
import 'pro_studio_timeline.dart';

/// Docked inspector panels accessible from the left vertical rail & toolbar.
enum ProInspectorTab {
  styles,
  words,
  broll,
  aiTools,
  export,
  packs,
}

/// Minimalist macOS Liquid Glass 3-pane desktop & adaptive mobile NLE studio.
class ProStudioWorkspace extends StatefulWidget {
  const ProStudioWorkspace({
    super.key,
    required this.initialTab,
    required this.onTabChanged,
  });

  final ProInspectorTab initialTab;
  final ValueChanged<ProInspectorTab> onTabChanged;

  @override
  State<ProStudioWorkspace> createState() => _ProStudioWorkspaceState();
}

class _ProStudioWorkspaceState extends State<ProStudioWorkspace> {
  late final EditorStudioController _controller;
  late ProInspectorTab _activeTab;
  ProCaptionStylePreset _selectedPreset = kProCaptionPresets.first;
  StudioAspectRatio _aspectRatio = StudioAspectRatio.ratio9x16;
  double _captionY = 0.78;
  bool _showSafeZone = true;
  bool _isPlaying = false;
  bool _mobileShowStage = false;

  @override
  void initState() {
    super.initState();
    _controller = EditorStudioController();
    _activeTab = widget.initialTab;
  }

  @override
  void didUpdateWidget(covariant ProStudioWorkspace oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.initialTab != widget.initialTab) {
      _activeTab = widget.initialTab;
    }
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  void _selectTab(ProInspectorTab tab) {
    setState(() {
      _activeTab = tab;
      _mobileShowStage = false;
    });
    widget.onTabChanged(tab);
  }

  @override
  Widget build(BuildContext context) {
    return AnimatedBuilder(
      animation: _controller,
      builder: (BuildContext context, Widget? _) {
        return LayoutBuilder(
          builder: (BuildContext context, BoxConstraints constraints) {
            final bool isDesktop =
                constraints.maxWidth >= 860 && constraints.maxHeight >= 460;
            if (!isDesktop) {
              return _buildCompactMobileStudio(isMicro: constraints.maxWidth < 260);
            }
            return _buildDesktopThreePaneStudio(constraints.maxWidth);
          },
        );
      },
    );
  }

  Widget _buildDesktopThreePaneStudio(double width) {
    final double inspectorW = width >= 1440 ? 372 : 344;
    return Padding(
      padding: const EdgeInsets.fromLTRB(12, 8, 12, 12),
      child: Column(
        children: <Widget>[
          _buildStudioToolbar(),
          const SizedBox(height: 10),
          Expanded(
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                _buildLeftIconRail(),
                const SizedBox(width: 10),
                SizedBox(
                  width: inspectorW,
                  child: StudioGlassPanel(
                    radius: 20,
                    padding: const EdgeInsets.all(14),
                    color: StudioTokens.bgWindow,
                    borderColor: StudioTokens.borderSpecular,
                    child: _buildInspectorBody(),
                  ),
                ),
                const SizedBox(width: 10),
                Expanded(
                  child: ProStudioPreviewStage(
                    controller: _controller,
                    selectedPreset: _selectedPreset,
                    aspectRatio: _aspectRatio,
                    showSafeZone: _showSafeZone,
                    isPlaying: _isPlaying,
                    captionVerticalPosition: _captionY,
                    onCaptionPositionChanged: (double y) => setState(() => _captionY = y),
                    onSelectAspectRatio: (StudioAspectRatio r) => setState(() => _aspectRatio = r),
                    onToggleSafeZone: () => setState(() => _showSafeZone = !_showSafeZone),
                    onTogglePlay: () => setState(() => _isPlaying = !_isPlaying),
                  ),
                ),
              ],
            ),
          ),
          const SizedBox(height: 10),
          ProStudioTimelineDock(
            controller: _controller,
            onScrub: _controller.setPlayheadMs,
          ),
        ],
      ),
    );
  }

  Widget _buildStudioToolbar() {
    return StudioGlassPanel(
      radius: 16,
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 7),
      color: StudioTokens.bgWindow,
      borderColor: StudioTokens.borderGlass,
      blurSigma: 14,
      child: Row(
        children: <Widget>[
          StudioBadgePill(
            label: _tabTitle(_activeTab),
            accent: StudioTokens.accentCyan,
            icon: _tabIcon(_activeTab),
          ),
          const SizedBox(width: 10),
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
          const Spacer(),
          StudioBadgePill(
            label: '${_aspectRatio.label} · ${_controller.words.length} words',
            accent: StudioTokens.textSecondary,
          ),
          const SizedBox(width: 8),
          StudioGlassActionChip(
            icon: _isPlaying ? Icons.pause_rounded : Icons.play_arrow_rounded,
            label: _isPlaying ? 'Pause' : 'Play',
            active: _isPlaying,
            onTap: () => setState(() => _isPlaying = !_isPlaying),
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
                Text(
                  _tabTitle(_activeTab),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 11, fontWeight: FontWeight.w600),
                ),
                const SizedBox(height: 6),
                Text(
                  '${_selectedPreset.name} · ${_aspectRatio.label}',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(color: StudioTokens.textMuted, fontSize: 9.5),
                ),
                const SizedBox(height: 8),
                StudioGradientButton(
                  label: _isPlaying ? 'Pause' : 'Play',
                  compact: true,
                  onPressed: () => setState(() => _isPlaying = !_isPlaying),
                ),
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
              const Spacer(),
              StudioBadgePill(label: _aspectRatio.label, accent: StudioTokens.accentCyan),
            ],
          ),
        ),
        Expanded(
          child: Padding(
            padding: const EdgeInsets.all(10),
            child: _mobileShowStage
                ? ProStudioPreviewStage(
                    controller: _controller,
                    selectedPreset: _selectedPreset,
                    aspectRatio: _aspectRatio,
                    showSafeZone: _showSafeZone,
                    isPlaying: _isPlaying,
                    captionVerticalPosition: _captionY,
                    onCaptionPositionChanged: (double y) => setState(() => _captionY = y),
                    onSelectAspectRatio: (StudioAspectRatio r) => setState(() => _aspectRatio = r),
                    onToggleSafeZone: () => setState(() => _showSafeZone = !_showSafeZone),
                    onTogglePlay: () => setState(() => _isPlaying = !_isPlaying),
                  )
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
                    child: Icon(
                      _tabIcon(tab),
                      size: 19,
                      color: active ? StudioTokens.accentCyan : StudioTokens.textMuted,
                    ),
                  ),
                );
              }).toList(growable: false),
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildLeftIconRail() {
    return StudioGlassPanel(
      radius: 20,
      padding: const EdgeInsets.symmetric(vertical: 10, horizontal: 6),
      color: StudioTokens.bgWindow,
      borderColor: StudioTokens.borderGlass,
      child: SizedBox(
        width: 48,
        child: SingleChildScrollView(
          child: Column(
            children: ProInspectorTab.values.map((ProInspectorTab tab) {
              final bool active = tab == _activeTab;
              return Padding(
                padding: const EdgeInsets.only(bottom: 8),
                child: Tooltip(
                  message: _tabTitle(tab),
                  child: InkWell(
                    onTap: () => _selectTab(tab),
                    borderRadius: BorderRadius.circular(12),
                    child: AnimatedContainer(
                      duration: const Duration(milliseconds: 160),
                      width: 46,
                      padding: const EdgeInsets.symmetric(vertical: 8),
                      decoration: BoxDecoration(
                        color: active ? StudioTokens.accentIndigo.withValues(alpha: 0.24) : Colors.transparent,
                        borderRadius: BorderRadius.circular(12),
                        border: Border.all(
                          color: active ? StudioTokens.accentCyan.withValues(alpha: 0.65) : Colors.transparent,
                          width: 0.9,
                        ),
                      ),
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: <Widget>[
                          Icon(_tabIcon(tab), size: 18, color: active ? StudioTokens.accentCyan : StudioTokens.textMuted),
                          const SizedBox(height: 3),
                          Text(
                            _tabLabel(tab),
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(
                              fontSize: 9.5,
                              fontWeight: active ? FontWeight.w600 : FontWeight.w500,
                              color: active ? StudioTokens.textPrimary : StudioTokens.textMuted,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              );
            }).toList(growable: false),
          ),
        ),
      ),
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
      case ProInspectorTab.packs:
        return const StudioManagerScreen();
    }
  }

  static IconData _tabIcon(ProInspectorTab tab) {
    switch (tab) {
      case ProInspectorTab.styles:
        return Icons.auto_awesome_mosaic_outlined;
      case ProInspectorTab.words:
        return Icons.notes_rounded;
      case ProInspectorTab.broll:
        return Icons.layers_outlined;
      case ProInspectorTab.aiTools:
        return Icons.auto_awesome_outlined;
      case ProInspectorTab.export:
        return Icons.ios_share_rounded;
      case ProInspectorTab.packs:
        return Icons.widgets_outlined;
    }
  }

  static String _tabLabel(ProInspectorTab tab) {
    switch (tab) {
      case ProInspectorTab.styles:
        return 'Styles';
      case ProInspectorTab.words:
        return 'Words';
      case ProInspectorTab.broll:
        return 'B-Roll';
      case ProInspectorTab.aiTools:
        return 'AI';
      case ProInspectorTab.export:
        return 'Export';
      case ProInspectorTab.packs:
        return 'Packs';
    }
  }

  static String _tabTitle(ProInspectorTab tab) {
    switch (tab) {
      case ProInspectorTab.styles:
        return 'Caption Styles';
      case ProInspectorTab.words:
        return 'Word Panel';
      case ProInspectorTab.broll:
        return 'B-Roll & Color FX';
      case ProInspectorTab.aiTools:
        return 'Content AI Tools';
      case ProInspectorTab.export:
        return 'Export Studio';
      case ProInspectorTab.packs:
        return 'Packs & Plugins';
    }
  }
}
