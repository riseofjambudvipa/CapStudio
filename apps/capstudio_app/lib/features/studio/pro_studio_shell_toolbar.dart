// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

part of 'pro_studio_shell.dart';

/// Docked inspector panels accessible from the left vertical rail & toolbar.
enum ProInspectorTab {
  styles('Styles', 'Caption Styles', Icons.auto_awesome_mosaic_outlined),
  words('Words', 'Word Panel', Icons.notes_rounded),
  broll('B-Roll', 'B-Roll & Color FX', Icons.layers_outlined),
  aiTools('AI', 'Content AI Tools', Icons.auto_awesome_outlined),
  export('Export', 'Export Studio', Icons.ios_share_rounded),
  proNle('Pro FX', 'Pro NLE & AI', Icons.auto_fix_high_rounded),
  packs('Packs', 'Packs & Plugins', Icons.widgets_outlined),
  logs('Logs', 'Debug Logs', Icons.terminal_outlined);

  const ProInspectorTab(this.label, this.title, this.icon);

  final String label;
  final String title;
  final IconData icon;
}


class _ProStudioToolbar extends StatelessWidget {
  const _ProStudioToolbar({
    required this.width,
    required this.activeTab,
    required this.statusBadge,
    required this.hasImportedMedia,
    required this.showShortcutsOverlay,
    required this.isPlaying,
    this.showLogsTab = false,
    required this.onSelectTab,
    required this.onImportMedia,
    required this.onToggleShortcuts,
    required this.onTogglePlay,
  });

  final double width;
  final ProInspectorTab activeTab;
  final Widget statusBadge;
  final bool hasImportedMedia;
  final bool showShortcutsOverlay;
  final bool isPlaying;
  final bool showLogsTab;
  final ValueChanged<ProInspectorTab> onSelectTab;
  final VoidCallback onImportMedia;
  final VoidCallback onToggleShortcuts;
  final VoidCallback onTogglePlay;

  @override
  Widget build(BuildContext context) {
    return StudioGlassPanel(
      radius: 16,
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
      color: StudioTokens.bgWindow,
      borderColor: StudioTokens.borderGlass,
      blurSigma: 14,
      child: Row(
        children: <Widget>[
          StudioBadgePill(label: activeTab.title, accent: StudioTokens.accentAmber, icon: activeTab.icon),
          const SizedBox(width: 8),
          Flexible(
            flex: 3,
            child: SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              child: StudioSegmentedControl<ProInspectorTab>(
                key: const ValueKey<String>('studio_toolbar_tabs'),
                compact: true,
                selected: activeTab,
                onChanged: onSelectTab,
                items: <StudioSegmentItem<ProInspectorTab>>[
                  const StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.styles, label: 'Styles'),
                  const StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.words, label: 'Words'),
                  const StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.broll, label: 'B-Roll'),
                  const StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.aiTools, label: 'AI Tools'),
                  const StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.export, label: 'Export'),
                  const StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.proNle, label: 'Pro NLE'),
                  const StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.packs, label: 'Studio Packs'),
                  if (showLogsTab)
                    const StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.logs, label: 'Logs'),
                ],
              ),
            ),
          ),
          const SizedBox(width: 8),
          Expanded(
            child: Align(
              alignment: AlignmentDirectional.centerEnd,
              child: statusBadge,
            ),
          ),
          const SizedBox(width: 8),
          StudioGlassActionChip(
            key: const ValueKey<String>('studio_import_media_btn'),
            icon: Icons.video_file_outlined,
            label: width >= 1120 ? 'Import Media' : null,
            tooltip: 'Import Media (.mp4 / .wav)',
            accent: StudioTokens.accentCyan,
            active: hasImportedMedia,
            onTap: onImportMedia,
          ),
          const SizedBox(width: 8),
          StudioGlassActionChip(
            key: const ValueKey<String>('studio_shortcuts_btn'),
            icon: Icons.help_outline_rounded,
            tooltip: 'Keyboard Shortcuts (?)',
            active: showShortcutsOverlay,
            onTap: onToggleShortcuts,
          ),
          const SizedBox(width: 8),
          StudioGlassActionChip(
            icon: isPlaying ? Icons.pause_rounded : Icons.play_arrow_rounded,
            label: isPlaying ? 'Pause' : 'Play',
            tooltip: isPlaying ? 'Pause (Space)' : 'Play (Space)',
            active: isPlaying,
            onTap: onTogglePlay,
          ),
        ],
      ),
    );
  }
}

/// Compact v1.0-inspired desktop keyboard shortcut hint footer bar.
class _StudioShortcutHintFooter extends StatelessWidget {
  const _StudioShortcutHintFooter({required this.onShowShortcuts});

  final VoidCallback onShowShortcuts;

  Widget _hint(StudioGlassTheme g, String keyLabel, String desc) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 1.5),
          decoration: BoxDecoration(
            color: g.elevatedSurface,
            borderRadius: BorderRadius.circular(4),
            border: Border.all(color: g.borderGlass, width: 0.7),
          ),
          child: Text(keyLabel, style: TextStyle(color: g.textPrimary, fontSize: 9.5, fontWeight: FontWeight.w600)),
        ),
        const SizedBox(width: 4),
        Text(desc, style: TextStyle(color: g.textMuted, fontSize: 9.5)),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final String mod = studioPrimaryModLabel(context);
    return SizedBox(
      height: 22,
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Row(
          children: <Widget>[
            _hint(g, 'Space', 'Play/Pause'),
            const SizedBox(width: 12),
            _hint(g, 'K', 'Pause'),
            const SizedBox(width: 12),
            _hint(g, 'J/L', 'Shuttle'),
            const SizedBox(width: 12),
            _hint(g, 'F', 'Fullscreen'),
            const SizedBox(width: 12),
            _hint(g, '${mod}Z', 'Undo'),
            const SizedBox(width: 12),
            _hint(g, '${mod}Shift+Z / ${mod}Y', 'Redo'),
            const SizedBox(width: 12),
            Tooltip(
              message: 'All Keyboard Shortcuts (?)',
              child: Semantics(
                button: true,
                label: 'All Keyboard Shortcuts',
                child: InkWell(
                  onTap: onShowShortcuts,
                  borderRadius: BorderRadius.circular(4),
                  child: _hint(g, '?', 'All Shortcuts'),
                ),
              ),
            ),
            const SizedBox(width: 14),
            Container(width: 6, height: 6, decoration: BoxDecoration(color: adaptiveAccentInk(context, StudioTokens.accentMint), shape: BoxShape.circle)),
            const SizedBox(width: 5),
            Text('Saved · Local Offline', style: TextStyle(color: g.textSecondary, fontSize: 9.5, fontWeight: FontWeight.w500)),
          ],
        ),
      ),
    );
  }
}

extension _ProStudioShellEditing on _ProStudioWorkspaceState {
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

  void _handleRippleTrim({required bool trimStart}) {
    final CaptionWord? active = _controller.activeWord;
    if (active == null) return;
    final int head = _controller.playheadMs;
    if (trimStart) {
      final int nextStart = head.clamp(active.startMs, active.endMs - 50);
      if (nextStart > active.startMs) {
        _controller.updateWord(active.id, startMs: nextStart);
      }
    } else {
      final int nextEnd = head.clamp(active.startMs + 50, active.endMs);
      if (nextEnd < active.endMs) {
        _controller.updateWord(active.id, endMs: nextEnd);
      }
    }
  }

  void _setRangeMarker({required bool isInPoint}) {
    final int ms = _controller.playheadMs.clamp(0, _controller.totalDurationMs);
    if (isInPoint) {
      _inPointMs = ms;
      if (_outPointMs != null && _outPointMs! < ms) _outPointMs = null;
    } else {
      _outPointMs = ms;
      if (_inPointMs != null && _inPointMs! > ms) _inPointMs = null;
    }
    // ignore: invalid_use_of_protected_member
    setState(() {});
    final String label = isInPoint ? 'In point' : 'Out point';
    final String sec = (ms / 1000.0).toStringAsFixed(2);
    ScaffoldMessenger.maybeOf(context)?.showSnackBar(
      SnackBar(content: Text('$label set at ${sec}s'), duration: const Duration(seconds: 1)),
    );
  }
}
