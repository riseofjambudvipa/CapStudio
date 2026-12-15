// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Pro 3-Pane Submagic / ZapCap / CapCut Video Editor Workspace
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_shell.dart
// Purpose:     True 3-pane NLE studio layout: Left 68px vertical icon rail +
//              docked glass inspector drawer, Center 9:16/16:9 cinematic preview
//              stage with safe-zone & live CaptionOverlay + floating transport
//              controls, and Bottom multi-track visual NLE timeline.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../content_tools/content_tools_screen.dart';
import '../editor/caption_overlay.dart';
import '../editor/editor_studio_controller.dart';
import '../editor/editor_studio_screen.dart';
import '../editor/word_panel/word_panel_screen.dart';
import '../editor_panels/editor_panels_screen.dart';
import '../exporter/export_studio_screen.dart';
import '../studio_manager/studio_manager_screen.dart';
import 'pro_studio_timeline.dart';

/// Left vertical rail tools inside the Pro 3-Pane NLE Studio.
enum ProStudioRailTool {
  styles,
  captions,
  brollFx,
  aiTools,
  exportStudio,
  packsHub,
}

/// True Submagic / ZapCap / CapCut 3-pane desktop & adaptive mobile NLE studio.
class ProStudioWorkspace extends StatefulWidget {
  /// Creates the Pro 3-Pane NLE Studio workspace.
  const ProStudioWorkspace({
    super.key,
    required this.activeTool,
    required this.onToolSelected,
  });

  final ProStudioRailTool activeTool;
  final ValueChanged<ProStudioRailTool> onToolSelected;

  @override
  State<ProStudioWorkspace> createState() => _ProStudioWorkspaceState();
}

class _ProStudioWorkspaceState extends State<ProStudioWorkspace> {
  final EditorStudioController _editorController = EditorStudioController();
  bool _isPortrait916 = true;
  bool _showSafeZone = true;
  bool _isPlaying = false;

  @override
  void dispose() {
    _editorController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return AnimatedBuilder(
      animation: _editorController,
      builder: (BuildContext context, _) {
        return LayoutBuilder(
          builder: (BuildContext context, BoxConstraints constraints) {
            final bool isDesktop = constraints.maxWidth >= 900;
            if (!isDesktop) {
              return _buildCompactBody();
            }
            return Column(
              children: <Widget>[
                Expanded(
                  child: Row(
                    children: <Widget>[
                      _buildVerticalIconRail(),
                      const SizedBox(width: 8),
                      SizedBox(
                        width: (constraints.maxWidth * 0.34).clamp(320, 440),
                        child: StudioGlassPanel(
                          padding: EdgeInsets.zero,
                          radius: 14,
                          child: ClipRRect(
                            borderRadius: BorderRadius.circular(14),
                            child: _buildInspectorPanel(),
                          ),
                        ),
                      ),
                      const SizedBox(width: 10),
                      Expanded(child: _buildCinematicStage()),
                    ],
                  ),
                ),
                const SizedBox(height: 8),
                ProStudioTimelineDock(controller: _editorController),
              ],
            );
          },
        );
      },
    );
  }

  Widget _buildVerticalIconRail() {
    return Container(
      width: 68,
      decoration: StudioTokens.glassBox(
        radius: 14,
        color: StudioTokens.cardBg,
      ),
      child: SingleChildScrollView(
        padding: const EdgeInsets.symmetric(vertical: 10),
        child: Column(
          children: <Widget>[
            _railButton(
              tool: ProStudioRailTool.styles,
              icon: Icons.auto_awesome_mosaic_rounded,
              label: 'Styles',
            ),
            _railButton(
              tool: ProStudioRailTool.captions,
              icon: Icons.subtitles_rounded,
              label: 'Words',
            ),
            _railButton(
              tool: ProStudioRailTool.brollFx,
              icon: Icons.movie_filter_rounded,
              label: 'B-Roll',
            ),
            _railButton(
              tool: ProStudioRailTool.aiTools,
              icon: Icons.auto_fix_high_rounded,
              label: 'AI Tools',
            ),
            _railButton(
              tool: ProStudioRailTool.exportStudio,
              icon: Icons.rocket_launch_rounded,
              label: 'Export',
            ),
            _railButton(
              tool: ProStudioRailTool.packsHub,
              icon: Icons.extension_rounded,
              label: 'Packs',
            ),
          ],
        ),
      ),
    );
  }

  Widget _railButton({
    required ProStudioRailTool tool,
    required IconData icon,
    required String label,
  }) {
    final bool selected = widget.activeTool == tool;
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4, horizontal: 6),
      child: InkWell(
        onTap: () => widget.onToolSelected(tool),
        borderRadius: BorderRadius.circular(10),
        child: Container(
          width: 56,
          padding: const EdgeInsets.symmetric(vertical: 8),
          decoration: BoxDecoration(
            color: selected
                ? StudioTokens.accentOrange.withValues(alpha: 0.18)
                : Colors.transparent,
            borderRadius: BorderRadius.circular(10),
            border: Border.all(
              color: selected
                  ? StudioTokens.accentOrange.withValues(alpha: 0.7)
                  : Colors.transparent,
            ),
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Icon(
                icon,
                size: 20,
                color: selected
                    ? StudioTokens.accentOrange
                    : StudioTokens.textMuted,
              ),
              const SizedBox(height: 3),
              Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  fontSize: 10,
                  fontWeight: selected ? FontWeight.w700 : FontWeight.w500,
                  color: selected
                      ? StudioTokens.textPrimary
                      : StudioTokens.textMuted,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildInspectorPanel() {
    switch (widget.activeTool) {
      case ProStudioRailTool.styles:
        return EditorStudioScreen(controller: _editorController);
      case ProStudioRailTool.captions:
        return WordPanelScreen(controller: _editorController);
      case ProStudioRailTool.brollFx:
        return const EditorPanelsScreen();
      case ProStudioRailTool.aiTools:
        return const ContentToolsScreen();
      case ProStudioRailTool.exportStudio:
        return const ExportStudioScreen();
      case ProStudioRailTool.packsHub:
        return const StudioManagerScreen();
    }
  }

  Widget _buildCompactBody() => _buildInspectorPanel();

  Widget _buildCinematicStage() {
    final double ratio = _isPortrait916 ? (9 / 16) : (16 / 9);
    final double progress = (_editorController.playheadMs /
            _editorController.totalDurationMs.clamp(1, 600000))
        .clamp(0.0, 1.0);

    return StudioGlassPanel(
      padding: const EdgeInsets.all(12),
      color: StudioTokens.bgStage,
      child: Column(
        children: <Widget>[
          Row(
            children: <Widget>[
              const StudioBadgePill(
                label: 'LIVE PREVIEW',
                accent: StudioTokens.accentOrange,
                icon: Icons.fiber_manual_record,
              ),
              const SizedBox(width: 8),
              StudioBadgePill(
                label: _editorController.selectedStyle.name,
                accent: StudioTokens.accentCyan,
              ),
              const Spacer(),
              _stageToggleChip(
                label: _isPortrait916 ? '9:16 Shorts' : '16:9 Wide',
                selected: _isPortrait916,
                onTap: () => setState(() => _isPortrait916 = !_isPortrait916),
              ),
              const SizedBox(width: 6),
              _stageToggleChip(
                label: 'Safe Zone',
                selected: _showSafeZone,
                onTap: () => setState(() => _showSafeZone = !_showSafeZone),
              ),
            ],
          ),
          const SizedBox(height: 10),
          Expanded(
            child: Center(
              child: AspectRatio(
                aspectRatio: ratio,
                child: Container(
                  decoration: BoxDecoration(
                    gradient: const LinearGradient(
                      colors: <Color>[
                        Color(0xFF1A1E2E),
                        Color(0xFF0E111B),
                        Color(0xFF1A1018),
                      ],
                      begin: Alignment.topLeft,
                      end: Alignment.bottomRight,
                    ),
                    borderRadius: BorderRadius.circular(18),
                    border: Border.all(
                      color: StudioTokens.borderGlass,
                      width: 1.5,
                    ),
                    boxShadow: const <BoxShadow>[
                      BoxShadow(
                        color: Color(0x66000000),
                        blurRadius: 24,
                        offset: Offset(0, 10),
                      ),
                    ],
                  ),
                  child: ClipRRect(
                    borderRadius: BorderRadius.circular(16),
                    child: Stack(
                      fit: StackFit.expand,
                      children: <Widget>[
                        // Retention progress bar at top of frame
                        Align(
                          alignment: Alignment.topLeft,
                          child: FractionallySizedBox(
                            widthFactor: progress.clamp(0.05, 1.0),
                            child: Container(
                              height: 4,
                              decoration: const BoxDecoration(
                                gradient: StudioTokens.primaryGradient,
                              ),
                            ),
                          ),
                        ),
                        // Hook Title badge near top
                        Align(
                          alignment: const Alignment(0, -0.78),
                          child: Container(
                            padding: const EdgeInsets.symmetric(
                              horizontal: 10,
                              vertical: 4,
                            ),
                            decoration: BoxDecoration(
                              color: Colors.black.withValues(alpha: 0.55),
                              borderRadius: BorderRadius.circular(20),
                              border: Border.all(
                                color: StudioTokens.accentOrange
                                    .withValues(alpha: 0.65),
                              ),
                            ),
                            child: const Text(
                              'WAIT FOR THE END',
                              style: TextStyle(
                                color: Colors.white,
                                fontSize: 10,
                                fontWeight: FontWeight.w800,
                                letterSpacing: 1.1,
                              ),
                            ),
                          ),
                        ),
                        // TikTok/Reels Safe-Zone overlay guide
                        if (_showSafeZone)
                          Positioned.fill(
                            child: Padding(
                              padding: const EdgeInsets.fromLTRB(12, 28, 36, 48),
                              child: DecoratedBox(
                                decoration: BoxDecoration(
                                  border: Border.all(
                                    color: StudioTokens.accentCyan
                                        .withValues(alpha: 0.25),
                                  ),
                                  borderRadius: BorderRadius.circular(8),
                                ),
                              ),
                            ),
                          ),
                        // Live Kinetic Caption Overlay
                        Center(
                          child: Padding(
                            padding: const EdgeInsets.symmetric(horizontal: 14),
                            child: CaptionOverlay(
                              words: _editorController.words,
                              activeWordId: _editorController.activeWord?.id,
                              style: _editorController.selectedStyle,
                              fontScale: _editorController.fontScale,
                              strokeWidth: _editorController.strokeWidth,
                              uppercase: _editorController.uppercase,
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
          const SizedBox(height: 10),
          _buildFloatingTransportBar(),
        ],
      ),
    );
  }

  Widget _stageToggleChip({
    required String label,
    required bool selected,
    required VoidCallback onTap,
  }) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(8),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
        decoration: BoxDecoration(
          color: selected
              ? StudioTokens.cardElevated
              : Colors.transparent,
          borderRadius: BorderRadius.circular(8),
          border: Border.all(
            color: selected
                ? StudioTokens.accentOrange.withValues(alpha: 0.6)
                : StudioTokens.borderGlass,
          ),
        ),
        child: Text(
          label,
          style: TextStyle(
            color: selected
                ? StudioTokens.textPrimary
                : StudioTokens.textMuted,
            fontSize: 11,
            fontWeight: FontWeight.w600,
          ),
        ),
      ),
    );
  }

  Widget _buildFloatingTransportBar() {
    final int cur = _editorController.playheadMs;
    final int dur = _editorController.totalDurationMs;
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
      decoration: StudioTokens.glassBox(
        radius: 12,
        color: StudioTokens.cardBg,
      ),
      child: Row(
        children: <Widget>[
          IconButton(
            onPressed: () {
              setState(() => _isPlaying = !_isPlaying);
              _editorController.setPlayheadMs((cur + 450) % dur.clamp(1, 600000));
            },
            icon: Icon(
              _isPlaying ? Icons.pause_circle_filled : Icons.play_circle_filled,
              color: StudioTokens.accentOrange,
              size: 28,
            ),
            padding: EdgeInsets.zero,
            constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
          ),
          const SizedBox(width: 8),
          Text(
            '${(cur / 1000).toStringAsFixed(2)}s / ${(dur / 1000).toStringAsFixed(2)}s',
            style: const TextStyle(
              color: StudioTokens.textSecondary,
              fontSize: 12,
              fontWeight: FontWeight.w600,
            ),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Slider(
              value: cur.toDouble().clamp(0, dur.toDouble()),
              min: 0,
              max: dur.toDouble().clamp(1, 600000),
              onChanged: (double v) =>
                  _editorController.setPlayheadMs(v.round()),
            ),
          ),
          IconButton(
            onPressed: _editorController.canUndo ? _editorController.undo : null,
            icon: const Icon(Icons.undo_rounded, size: 18),
            tooltip: 'Undo',
          ),
          IconButton(
            onPressed: _editorController.canRedo ? _editorController.redo : null,
            icon: const Icon(Icons.redo_rounded, size: 18),
            tooltip: 'Redo',
          ),
        ],
      ),
    );
  }

}
