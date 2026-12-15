// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Apple / macOS Liquid Glass 3-Pane Pro Video Editor
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_shell.dart
// Purpose:     Minimalist curved liquid-glass 3-pane NLE workspace:
//              60px frosted icon rail, docked live caption style gallery
//              inspector, cinematic preview stage, and curved 4-track timeline.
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

/// Docked inspector panels accessible from the left vertical rail.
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
  /// Creates the 3-pane Pro Studio Workspace.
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
  bool _isPortrait9x16 = true;
  bool _showSafeZone = true;
  bool _isPlaying = false;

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
    setState(() => _activeTab = tab);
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
              return _buildCompactMobileStudio(constraints.maxWidth < 260);
            }
            return _buildDesktopThreePaneStudio();
          },
        );
      },
    );
  }

  Widget _buildDesktopThreePaneStudio() {
    return Padding(
      padding: const EdgeInsets.fromLTRB(12, 8, 12, 12),
      child: Column(
        children: <Widget>[
          Expanded(
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                _buildLeftIconRail(),
                const SizedBox(width: 10),
                SizedBox(
                  width: 344,
                  child: StudioGlassPanel(
                    radius: 18,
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
                    isPortrait9x16: _isPortrait9x16,
                    showSafeZone: _showSafeZone,
                    isPlaying: _isPlaying,
                    onToggleAspect: () =>
                        setState(() => _isPortrait9x16 = !_isPortrait9x16),
                    onToggleSafeZone: () =>
                        setState(() => _showSafeZone = !_showSafeZone),
                    onTogglePlay: () =>
                        setState(() => _isPlaying = !_isPlaying),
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

  Widget _buildCompactMobileStudio(bool isMicro) {
    return Column(
      children: <Widget>[
        Expanded(
          child: Padding(
            padding: EdgeInsets.all(isMicro ? 4 : 10),
            child: StudioGlassPanel(
              radius: isMicro ? 10 : 16,
              padding: EdgeInsets.all(isMicro ? 6 : 12),
              color: StudioTokens.bgWindow,
              child: _buildInspectorBody(),
            ),
          ),
        ),
        if (!isMicro)
          Container(
            height: 54,
            margin: const EdgeInsets.fromLTRB(10, 0, 10, 10),
            decoration: StudioTokens.glassBox(
              radius: 16,
              color: StudioTokens.bgWindow,
              borderColor: StudioTokens.borderSpecular,
            ),
            child: Row(
              mainAxisAlignment: MainAxisAlignment.spaceAround,
              children: ProInspectorTab.values.map((ProInspectorTab tab) {
                final bool active = tab == _activeTab;
                return InkWell(
                  onTap: () => _selectTab(tab),
                  borderRadius: BorderRadius.circular(10),
                  child: Padding(
                    padding: const EdgeInsets.symmetric(
                      horizontal: 8,
                      vertical: 6,
                    ),
                    child: Icon(
                      _tabIcon(tab),
                      size: 19,
                      color: active
                          ? StudioTokens.accentCyan
                          : StudioTokens.textMuted,
                    ),
                  ),
                );
              }).toList(growable: false),
            ),
          ),
      ],
    );
  }

  Widget _buildLeftIconRail() {
    return StudioGlassPanel(
      radius: 18,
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
                  message: _tabLabel(tab),
                  child: InkWell(
                    onTap: () => _selectTab(tab),
                    borderRadius: BorderRadius.circular(12),
                    child: Container(
                      width: 46,
                      padding: const EdgeInsets.symmetric(vertical: 8),
                      decoration: BoxDecoration(
                        color: active
                            ? StudioTokens.accentIndigo.withValues(alpha: 0.22)
                            : Colors.transparent,
                        borderRadius: BorderRadius.circular(12),
                        border: Border.all(
                          color: active
                              ? StudioTokens.accentCyan.withValues(alpha: 0.6)
                              : Colors.transparent,
                          width: 0.9,
                        ),
                      ),
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: <Widget>[
                          Icon(
                            _tabIcon(tab),
                            size: 18,
                            color: active
                                ? StudioTokens.accentCyan
                                : StudioTokens.textMuted,
                          ),
                          const SizedBox(height: 3),
                          Text(
                            _tabLabel(tab),
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(
                              fontSize: 9.5,
                              fontWeight:
                                  active ? FontWeight.w600 : FontWeight.w500,
                              color: active
                                  ? StudioTokens.textPrimary
                                  : StudioTokens.textMuted,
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
          onSelectPreset: (ProCaptionStylePreset preset) {
            setState(() => _selectedPreset = preset);
          },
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
}
