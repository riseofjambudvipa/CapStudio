// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

part of 'studio_home_dashboard.dart';

extension _StudioHomeCardsX on StudioHomeDashboard {
  double _gridCardWidth({required bool isMicro, required double maxWidth}) {
    if (isMicro) return maxWidth - 12;
    if (maxWidth >= 860) return (maxWidth - 80) / 3;
    if (maxWidth >= 560) return (maxWidth - 68) / 2;
    return maxWidth - 56;
  }

  Widget _buildWorkspaceDock({required bool isMicro, required double maxWidth}) {
    const List<_WorkspaceTileSpec> items = <_WorkspaceTileSpec>[
      _WorkspaceTileSpec('Caption Styles', '141 kinetic presets & live SFX', Icons.subtitles_outlined, StudioTokens.accentCyan, StudioHomeAction.openEditor),
      _WorkspaceTileSpec('Word Panel', 'Transcript sync, emoji & chapters', Icons.notes_rounded, StudioTokens.accentIndigo, StudioHomeAction.openWords),
      _WorkspaceTileSpec('B-Roll & Color', 'Multi-track overlays & LUTs', Icons.layers_outlined, StudioTokens.accentViolet, StudioHomeAction.openBRollFx),
      _WorkspaceTileSpec('Content Tools', 'Hooks, scripts & viral clipper', Icons.auto_awesome_outlined, StudioTokens.accentAmber, StudioHomeAction.openAiTools),
      _WorkspaceTileSpec('Story Skill Studio', 'Faceless horror & AI beat sheets', Icons.auto_stories_outlined, StudioTokens.accentRose, StudioHomeAction.openStoryStudio),
      _WorkspaceTileSpec('Export Studio', '4K60, Auto-Reframe & -14 LUFS', Icons.ios_share_rounded, StudioTokens.accentMint, StudioHomeAction.openExport),
      _WorkspaceTileSpec('Packs & Plugins', 'Emoji packs, Whisper & plugins', Icons.widgets_outlined, StudioTokens.accentRose, StudioHomeAction.openPacks),
    ];
    final double cardWidth = _gridCardWidth(isMicro: isMicro, maxWidth: maxWidth).clamp(100, 362);

    return Wrap(
      spacing: 12,
      runSpacing: 12,
      children: items.map((_WorkspaceTileSpec item) {
        return SizedBox(
          width: cardWidth,
          child: Material(
            color: Colors.transparent,
            child: InkWell(
              key: ValueKey<String>('home_action_${item.action.name}'),
              onTap: () => onAction(item.action),
              borderRadius: BorderRadius.circular(18),
              child: StudioGlassPanel(
                radius: 18,
                padding: EdgeInsets.all(isMicro ? 8 : 14),
                blurSigma: isMicro ? 0 : 14,
                child: Row(
                  children: <Widget>[
                    Container(
                      width: isMicro ? 26 : 36,
                      height: isMicro ? 26 : 36,
                      decoration: BoxDecoration(
                        color: item.accent.withValues(alpha: 0.14),
                        borderRadius: BorderRadius.circular(10),
                        border: Border.all(color: item.accent.withValues(alpha: 0.35), width: 0.85),
                      ),
                      child: Icon(item.icon, color: item.accent, size: isMicro ? 14 : 18),
                    ),
                    SizedBox(width: isMicro ? 6 : 12),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: <Widget>[
                          Text(item.title, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: StudioTokens.textPrimary, fontWeight: FontWeight.w600, fontSize: isMicro ? 11 : 13)),
                          if (!isMicro) ...<Widget>[
                            const SizedBox(height: 2),
                            Text(item.subtitle, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: StudioTokens.textMuted, fontSize: 11.5)),
                          ],
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        );
      }).toList(growable: false),
    );
  }

  Widget _buildProjectCards({required bool isMicro, required double maxWidth, required StudioProjectStore? store}) {
    final double cardWidth = _gridCardWidth(isMicro: isMicro, maxWidth: maxWidth).clamp(100, 362);
    if (store != null) return _buildPersistedProjectCards(isMicro: isMicro, cardWidth: cardWidth, store: store);

    const List<_ProjectCardSpec> projects = <_ProjectCardSpec>[
      _ProjectCardSpec('Creator Launch Reel', '9:16', '00:45', 'Popular 1', StudioTokens.accentCyan, StudioHomeAction.openEditor),
      _ProjectCardSpec('Tech Breakdown Ep.12', '16:9', '08:20', 'Frost Halo', StudioTokens.accentIndigo, StudioHomeAction.openWords),
      _ProjectCardSpec('Podcast Hook Clip #4', '4:5', '00:58', 'Colored Move', StudioTokens.accentViolet, StudioHomeAction.openExport),
    ];

    return Wrap(
      spacing: 12,
      runSpacing: 12,
      children: projects.map((_ProjectCardSpec p) {
        return _projectCardFrame(
          width: cardWidth,
          isMicro: isMicro,
          accent: p.accent,
          title: p.title,
          subtitle: '${p.ratio} · ${p.duration}',
          badgeLabel: p.styleTag,
          onTap: () => onAction(p.action),
        );
      }).toList(growable: false),
    );
  }

  Widget _buildPersistedProjectCards({required bool isMicro, required double cardWidth, required StudioProjectStore store}) {
    final List<StudioProjectSummary> saved = store.projects;
    if (saved.isEmpty) {
      return StudioGlassPanel(
        key: const ValueKey<String>('home_empty_projects_panel'),
        radius: 18,
        padding: EdgeInsets.all(isMicro ? 10 : 18),
        blurSigma: isMicro ? 0 : 14,
        child: Text(
          isMicro ? 'No saved projects' : 'No persisted projects yet. Tap "New Project" to create one in ${store.storageBackendLabel}.',
          style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 12),
        ),
      );
    }

    const List<Color> accents = <Color>[StudioTokens.accentCyan, StudioTokens.accentIndigo, StudioTokens.accentViolet, StudioTokens.accentMint];
    return Wrap(
      spacing: 12,
      runSpacing: 12,
      children: List<Widget>.generate(saved.length, (int i) {
        final StudioProjectSummary p = saved[i];
        return _projectCardFrame(
          cardKey: ValueKey<String>('home_project_card_${p.id}'),
          width: cardWidth,
          isMicro: isMicro,
          accent: accents[i % accents.length],
          title: p.name,
          subtitle: _formatUpdatedTimestamp(p.updatedAtEpochMs),
          badgeLabel: store.storageBackendLabel,
          onTap: () {
            onOpenProject?.call(p);
            onAction(StudioHomeAction.openEditor);
          },
          trailing: InkWell(
            key: ValueKey<String>('home_delete_project_${p.id}'),
            onTap: () => store.deleteProject(p.id),
            borderRadius: BorderRadius.circular(8),
            child: Padding(
              padding: const EdgeInsets.all(4),
              child: Icon(Icons.delete_outline_rounded, size: isMicro ? 14 : 18, color: StudioTokens.textMuted),
            ),
          ),
        );
      }),
    );
  }

  Widget _projectCardFrame({
    Key? cardKey,
    required double width,
    required bool isMicro,
    required Color accent,
    required String title,
    required String subtitle,
    required String badgeLabel,
    required VoidCallback onTap,
    Widget? trailing,
  }) {
    return SizedBox(
      width: width,
      child: Material(
        color: Colors.transparent,
        child: InkWell(
          key: cardKey,
          onTap: onTap,
          borderRadius: BorderRadius.circular(18),
          child: StudioGlassPanel(
            radius: 18,
            padding: EdgeInsets.all(isMicro ? 8 : 13),
            blurSigma: isMicro ? 0 : 14,
            child: Row(
              children: <Widget>[
                Container(
                  width: isMicro ? 24 : 48,
                  height: isMicro ? 34 : 60,
                  decoration: BoxDecoration(
                    gradient: LinearGradient(
                      colors: <Color>[accent.withValues(alpha: 0.28), const Color(0xFF101524)],
                      begin: Alignment.topLeft,
                      end: Alignment.bottomRight,
                    ),
                    borderRadius: BorderRadius.circular(12),
                    border: Border.all(color: StudioTokens.borderSpecular, width: 0.85),
                  ),
                  child: Icon(Icons.play_arrow_rounded, color: StudioTokens.textPrimary, size: isMicro ? 14 : 22),
                ),
                SizedBox(width: isMicro ? 6 : 12),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Text(title, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: StudioTokens.textPrimary, fontWeight: FontWeight.w600, fontSize: isMicro ? 11 : 12.5)),
                      const SizedBox(height: 3),
                      Text(subtitle, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: StudioTokens.textMuted, fontSize: 11)),
                      if (!isMicro) ...<Widget>[const SizedBox(height: 6), StudioBadgePill(label: badgeLabel, accent: accent)],
                    ],
                  ),
                ),
                if (trailing != null) ...<Widget>[SizedBox(width: isMicro ? 2 : 6), trailing],
              ],
            ),
          ),
        ),
      ),
    );
  }

  static String _formatUpdatedTimestamp(int epochMs) {
    if (epochMs <= 0) return 'Saved locally';
    final DateTime dt = DateTime.fromMillisecondsSinceEpoch(epochMs, isUtc: true);
    String two(int n) => n.toString().padLeft(2, '0');
    return '${dt.year}-${two(dt.month)}-${two(dt.day)} ${two(dt.hour)}:${two(dt.minute)} UTC';
  }
}

class _WorkspaceTileSpec {
  const _WorkspaceTileSpec(this.title, this.subtitle, this.icon, this.accent, this.action);
  final String title;
  final String subtitle;
  final IconData icon;
  final Color accent;
  final StudioHomeAction action;
}

class _ProjectCardSpec {
  const _ProjectCardSpec(this.title, this.ratio, this.duration, this.styleTag, this.accent, this.action);
  final String title;
  final String ratio;
  final String duration;
  final String styleTag;
  final Color accent;
  final StudioHomeAction action;
}
