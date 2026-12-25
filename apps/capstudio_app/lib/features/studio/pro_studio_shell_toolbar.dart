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
  packs('Packs', 'Packs & Plugins', Icons.widgets_outlined);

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
  final ValueChanged<ProInspectorTab> onSelectTab;
  final VoidCallback onImportMedia;
  final VoidCallback onToggleShortcuts;
  final VoidCallback onTogglePlay;

  @override
  Widget build(BuildContext context) {
    return StudioGlassPanel(
      radius: 16,
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 7),
      color: StudioTokens.bgWindow,
      borderColor: StudioTokens.borderGlass,
      blurSigma: 14,
      child: Row(
        children: <Widget>[
          StudioBadgePill(label: activeTab.title, accent: StudioTokens.accentCyan, icon: activeTab.icon),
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
                items: const <StudioSegmentItem<ProInspectorTab>>[
                  StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.styles, label: 'Styles'),
                  StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.words, label: 'Words'),
                  StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.broll, label: 'B-Roll'),
                  StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.aiTools, label: 'AI Tools'),
                  StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.export, label: 'Export'),
                  StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.proNle, label: 'Pro NLE'),
                  StudioSegmentItem<ProInspectorTab>(value: ProInspectorTab.packs, label: 'Studio Packs'),
                ],
              ),
            ),
          ),
          const SizedBox(width: 8),
          Expanded(
            child: Align(
              alignment: Alignment.centerRight,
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
            active: isPlaying,
            onTap: onTogglePlay,
          ),
        ],
      ),
    );
  }
}
