// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

part of 'studio_home_dashboard.dart';

extension _StudioHomeCardsX on _StudioHomeDashboardState {
  Widget _buildEmojiPacksBanner({
    required VoidCallback onManage,
    required VoidCallback onDismiss,
  }) {
    final Color amber = StudioTokens.accentAmber;
    final Color amberInk = highContrastInkFor(amber);
    return LayoutBuilder(
      builder: (BuildContext _, BoxConstraints box) {
        final bool stackActions = box.maxWidth < 540;
        final Widget infoRow = Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Padding(
              padding: const EdgeInsets.only(top: 2),
              child: Icon(Icons.emoji_emotions_outlined, color: amber, size: 18),
            ),
            const SizedBox(width: 10),
            const Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Text(
                    'Emoji Packs Available',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(color: StudioTokens.textPrimary, fontSize: 12.5, fontWeight: FontWeight.w700),
                  ),
                  Text(
                    '5 optional emoji packs can be installed to unlock rich styled emojis in subtitles.',
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(color: StudioTokens.textSecondary, fontSize: 11),
                  ),
                ],
              ),
            ),
          ],
        );
        final Widget actions = Row(
          mainAxisSize: MainAxisSize.min,
          children: <Widget>[
            ElevatedButton(
              style: ElevatedButton.styleFrom(
                backgroundColor: amber,
                foregroundColor: amberInk,
                padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
                minimumSize: const Size(0, 30),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(7)),
                elevation: 0,
              ),
              onPressed: onManage,
              child: const Text('Manage Packs', style: TextStyle(fontSize: 11.5, fontWeight: FontWeight.w800)),
            ),
            const SizedBox(width: 6),
            InkWell(
              key: const ValueKey<String>('home_emoji_banner_dismiss'),
              onTap: onDismiss,
              borderRadius: BorderRadius.circular(6),
              child: const Padding(
                padding: EdgeInsets.all(4),
                child: Icon(Icons.close_rounded, size: 16, color: StudioTokens.textMuted),
              ),
            ),
          ],
        );
        return Container(
          key: const ValueKey<String>('home_emoji_packs_banner'),
          padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
          decoration: BoxDecoration(
            color: StudioTokens.bgWindow,
            borderRadius: BorderRadius.circular(12),
            border: Border.all(color: StudioTokens.borderGlass),
          ),
          child: stackActions
              ? Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                    infoRow,
                    const SizedBox(height: 8),
                    actions,
                  ],
                )
              : Row(
                  children: <Widget>[
                    Expanded(child: infoRow),
                    const SizedBox(width: 12),
                    actions,
                  ],
                ),
        );
      },
    );
  }

  Widget _buildCreateNewProjectHeader({
    required bool isMicro,
    required ValueChanged<StudioHomeAction> onAction,
    required VoidCallback onOpenOnboarding,
  }) {
    Widget pill(Key key, String label, IconData icon, Color accent, VoidCallback onTap) {
      return InkWell(
        key: key,
        onTap: onTap,
        borderRadius: BorderRadius.circular(7),
        child: Container(
          padding: EdgeInsets.symmetric(horizontal: isMicro ? 5 : 9, vertical: 4.5),
          decoration: BoxDecoration(
            color: accent.withValues(alpha: 0.12),
            borderRadius: BorderRadius.circular(7),
            border: Border.all(color: accent.withValues(alpha: 0.35), width: 0.8),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Icon(icon, size: isMicro ? 11 : 12.5, color: accent),
              SizedBox(width: isMicro ? 3 : 5),
              Flexible(
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: accent, fontSize: isMicro ? 9 : 10.5, fontWeight: FontWeight.w700),
                ),
              ),
            ],
          ),
        ),
      );
    }

    return Wrap(
      spacing: 6,
      runSpacing: 6,
      alignment: WrapAlignment.spaceBetween,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: <Widget>[
        Text(
          isMicro ? 'CREATE' : 'CREATE NEW PROJECT',
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(
            color: StudioTokens.textPrimary,
            fontSize: isMicro ? 10.5 : 12.5,
            fontWeight: FontWeight.w900,
            letterSpacing: isMicro ? 0.4 : 1.0,
          ),
        ),
        Wrap(
          spacing: 5,
          runSpacing: 5,
          children: <Widget>[
            pill(const ValueKey<String>('home_action_openPacks'), isMicro ? 'Packs' : 'Packs & Kits', Icons.widgets_outlined, StudioTokens.accentAmber, () => onAction(StudioHomeAction.openPacks)),
            pill(const ValueKey<String>('home_action_openExport'), isMicro ? 'Export' : 'Export 4K', Icons.ios_share_rounded, StudioTokens.accentMint, () => onAction(StudioHomeAction.openExport)),
            if (!isMicro)
              pill(const ValueKey<String>('home_onboarding_tour_btn'), 'Setup Tour', Icons.rocket_launch_outlined, StudioTokens.accentCyan, onOpenOnboarding),
          ],
        ),
      ],
    );
  }

  Widget _buildFiveCreationCards({
    required bool isMicro,
    required double maxWidth,
    required ValueChanged<StudioHomeAction> onAction,
  }) {
    const List<_CreationCardSpec> specs = <_CreationCardSpec>[
      _CreationCardSpec(
        'Generate Captions',
        'Auto transcribe & animated captions',
        Icons.subtitles_rounded,
        StudioTokens.accentAmber,
        StudioHomeAction.openEditor,
      ),
      _CreationCardSpec(
        'Magic Clips',
        'Extract viral shorts from podcasts',
        Icons.auto_awesome_rounded,
        StudioTokens.accentMint,
        StudioHomeAction.openAiTools,
        badge: 'AI Clips',
      ),
      _CreationCardSpec(
        'Faceless Videos',
        'AI prompts to B-roll videos',
        Icons.videocam_rounded,
        StudioTokens.accentCyan,
        StudioHomeAction.openStoryStudio,
        badge: 'Beta',
      ),
      _CreationCardSpec(
        'Localise MAX',
        'Multilingual dubbing & subtitles',
        Icons.translate_rounded,
        StudioTokens.accentAmber,
        StudioHomeAction.openWords,
        badge: 'Beta',
      ),
      _CreationCardSpec(
        'Talking Avatar',
        'B-Roll, LUTs & portrait studio',
        Icons.record_voice_over_rounded,
        StudioTokens.accentRose,
        StudioHomeAction.openBRollFx,
        badge: 'Beta',
      ),
    ];

    final double cardWidth = isMicro
        ? (maxWidth - 4).clamp(72, 240)
        : (maxWidth >= 1060
            ? ((maxWidth - 48) / 5)
            : (maxWidth >= 680 ? ((maxWidth - 24) / 3) : (maxWidth - 4))).clamp(150, 360);

    return Wrap(
      spacing: 10,
      runSpacing: 10,
      children: specs.map((_CreationCardSpec s) {
        return SizedBox(
          width: cardWidth,
          child: Material(
            color: Colors.transparent,
            child: InkWell(
              key: ValueKey<String>('home_action_${s.action.name}'),
              onTap: () => onAction(s.action),
              borderRadius: BorderRadius.circular(12),
              child: Container(
                padding: EdgeInsets.all(isMicro ? 7 : 13),
                decoration: BoxDecoration(
                  color: StudioTokens.bgWindow,
                  borderRadius: BorderRadius.circular(12),
                  border: Border.all(color: StudioTokens.borderGlass, width: 0.9),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                    Row(
                      children: <Widget>[
                        Container(
                          width: isMicro ? 22 : 32,
                          height: isMicro ? 22 : 32,
                          decoration: BoxDecoration(
                            color: s.accent.withValues(alpha: 0.16),
                            borderRadius: BorderRadius.circular(8),
                          ),
                          child: Icon(s.icon, color: s.accent, size: isMicro ? 12 : 17),
                        ),
                        const Spacer(),
                        if (s.badge != null && !isMicro) ...<Widget>[
                          Container(
                            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                            decoration: BoxDecoration(
                              color: s.accent.withValues(alpha: 0.18),
                              borderRadius: BorderRadius.circular(5),
                            ),
                            child: Text(
                              s.badge!,
                              style: TextStyle(color: s.accent, fontSize: 9.5, fontWeight: FontWeight.w800),
                            ),
                          ),
                          const SizedBox(width: 4),
                        ],
                        const Icon(Icons.arrow_forward_rounded, size: 13, color: StudioTokens.textMuted),
                      ],
                    ),
                    SizedBox(height: isMicro ? 5 : 12),
                    Text(
                      s.title,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: StudioTokens.textPrimary,
                        fontSize: isMicro ? 10.5 : 13,
                        fontWeight: FontWeight.w700,
                      ),
                    ),
                    if (!isMicro) ...<Widget>[
                      const SizedBox(height: 3),
                      Text(
                        s.subtitle,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: const TextStyle(color: StudioTokens.textMuted, fontSize: 11),
                      ),
                    ],
                  ],
                ),
              ),
            ),
          ),
        );
      }).toList(growable: false),
    );
  }

  double _gridCardWidth({required bool isMicro, required double maxWidth}) {
    if (isMicro) return (maxWidth - 4).clamp(72, 240);
    if (maxWidth >= 860) return ((maxWidth - 36) / 3).clamp(180, 380);
    if (maxWidth >= 560) return ((maxWidth - 24) / 2).clamp(180, 380);
    return (maxWidth - 4).clamp(150, 520);
  }

  Widget _buildProjectCards({
    required bool isMicro,
    required double maxWidth,
    required StudioProjectStore? store,
    required String searchQuery,
    required HomeProjectSort sortOption,
    required bool isArchive,
    required ValueChanged<StudioHomeAction> onAction,
    required ValueChanged<StudioProjectSummary>? onOpenProject,
  }) {
    final double cardWidth = _gridCardWidth(isMicro: isMicro, maxWidth: maxWidth);
    if (store != null) {
      return _buildPersistedProjectCards(
        isMicro: isMicro,
        cardWidth: cardWidth,
        store: store,
        searchQuery: searchQuery,
        sortOption: sortOption,
        isArchive: isArchive,
        onAction: onAction,
        onOpenProject: onOpenProject,
      );
    }

    const List<_ProjectCardSpec> projects = <_ProjectCardSpec>[
      _ProjectCardSpec('Creator Launch Reel', '9:16', '00:45', 'Popular 1', StudioTokens.accentAmber, StudioHomeAction.openEditor),
      _ProjectCardSpec('Tech Breakdown Ep.12', '16:9', '08:20', 'Festival Gold', StudioTokens.accentCyan, StudioHomeAction.openWords),
      _ProjectCardSpec('Podcast Hook Clip #4', '4:5', '00:58', 'Colored Move', StudioTokens.accentMint, StudioHomeAction.openExport),
    ];
    final String q = searchQuery.trim().toLowerCase();
    final List<_ProjectCardSpec> filtered = projects
        .where((_ProjectCardSpec p) => !isArchive && (q.isEmpty || p.title.toLowerCase().contains(q)))
        .toList(growable: false);

    return Wrap(
      spacing: 12,
      runSpacing: 12,
      children: filtered.map((_ProjectCardSpec p) {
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

  Widget _buildPersistedProjectCards({
    required bool isMicro,
    required double cardWidth,
    required StudioProjectStore store,
    required String searchQuery,
    required HomeProjectSort sortOption,
    required bool isArchive,
    required ValueChanged<StudioHomeAction> onAction,
    required ValueChanged<StudioProjectSummary>? onOpenProject,
  }) {
    final String q = searchQuery.trim().toLowerCase();
    final List<StudioProjectSummary> saved = store.projects
        .where((StudioProjectSummary p) => !isArchive && (q.isEmpty || p.name.toLowerCase().contains(q)))
        .toList();
    if (sortOption == HomeProjectSort.nameAz) {
      saved.sort((StudioProjectSummary a, StudioProjectSummary b) => a.name.toLowerCase().compareTo(b.name.toLowerCase()));
    }
    if (saved.isEmpty) {
      return StudioGlassPanel(
        key: const ValueKey<String>('home_empty_projects_panel'),
        radius: 16,
        padding: EdgeInsets.all(isMicro ? 8 : 22),
        blurSigma: isMicro ? 0 : 14,
        child: Column(
          children: <Widget>[
            Icon(Icons.video_library_outlined, size: isMicro ? 20 : 36, color: StudioTokens.textMuted),
            const SizedBox(height: 8),
            Text(
              isMicro ? 'No projects' : 'No projects found. Tap "Quick Create" to start a new project.',
              textAlign: TextAlign.center,
              style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 12),
            ),
          ],
        ),
      );
    }

    const List<Color> accents = <Color>[StudioTokens.accentAmber, StudioTokens.accentCyan, StudioTokens.accentMint, StudioTokens.accentViolet];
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
          borderRadius: BorderRadius.circular(14),
          child: StudioGlassPanel(
            radius: 14,
            padding: EdgeInsets.all(isMicro ? 7 : 13),
            blurSigma: isMicro ? 0 : 12,
            child: Row(
              children: <Widget>[
                Container(
                  width: isMicro ? 22 : 46,
                  height: isMicro ? 30 : 58,
                  decoration: BoxDecoration(
                    gradient: LinearGradient(
                      colors: <Color>[accent.withValues(alpha: 0.25), const Color(0xFF141417)],
                      begin: Alignment.topLeft,
                      end: Alignment.bottomRight,
                    ),
                    borderRadius: BorderRadius.circular(10),
                    border: Border.all(color: StudioTokens.borderSpecular, width: 0.85),
                  ),
                  child: Icon(Icons.play_arrow_rounded, color: StudioTokens.textPrimary, size: isMicro ? 13 : 22),
                ),
                SizedBox(width: isMicro ? 5 : 12),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Text(title, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: StudioTokens.textPrimary, fontWeight: FontWeight.w700, fontSize: isMicro ? 10.5 : 12.5)),
                      const SizedBox(height: 3),
                      Text(subtitle, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: StudioTokens.textMuted, fontSize: 10.5)),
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

class _CreationCardSpec {
  const _CreationCardSpec(this.title, this.subtitle, this.icon, this.accent, this.action, {this.badge});
  final String title;
  final String subtitle;
  final IconData icon;
  final Color accent;
  final StudioHomeAction action;
  final String? badge;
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
