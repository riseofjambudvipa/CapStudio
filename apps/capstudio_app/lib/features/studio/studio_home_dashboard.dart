// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Apple / macOS Liquid Glass Creator Home Dashboard
// Module:      apps/capstudio_app/lib/features/studio/studio_home_dashboard.dart
// Purpose:     Polished macOS Liquid Glass studio landing with instant launch
//              into Editor, Word Panel, Export, and Content Tools, plus visual
//              SQLite WAL persisted project cards with create/delete support.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import 'studio_project_store.dart';

/// Quick-launch studio action destinations from the Creator Home.
enum StudioHomeAction { openEditor, openWords, openBRollFx, openAiTools, openExport, openPacks }

/// Minimalist macOS Liquid Glass Creator Home for CapStudio.
class StudioHomeDashboard extends StatelessWidget {
  const StudioHomeDashboard({super.key, required this.onAction, this.projectStore, this.onOpenProject});

  final ValueChanged<StudioHomeAction> onAction;
  final StudioProjectStore? projectStore;
  final ValueChanged<StudioProjectSummary>? onOpenProject;

  @override
  Widget build(BuildContext context) {
    final StudioProjectStore? store = projectStore;
    if (store == null) return _buildLayout(context, null);
    return AnimatedBuilder(animation: store, builder: (BuildContext ctx, Widget? _) => _buildLayout(ctx, store));
  }

  Widget _buildLayout(BuildContext context, StudioProjectStore? store) {
    return LayoutBuilder(
      builder: (BuildContext context, BoxConstraints constraints) {
        final bool isMicro = constraints.maxWidth < 260;
        final bool isWide = constraints.maxWidth >= 820;
        final double usableW = constraints.maxWidth.clamp(100, 1140);
        return SingleChildScrollView(
          padding: EdgeInsets.symmetric(horizontal: isMicro ? 6 : 28, vertical: isMicro ? 8 : 22),
          child: Center(
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 1140),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  _buildLiquidHero(isMicro: isMicro, isWide: isWide),
                  SizedBox(height: isMicro ? 10 : 24),
                  _sectionHeader(
                    title: isMicro ? 'Workspace' : 'Quick Launch',
                    subtitle: isMicro ? null : 'Jump straight into any studio panel',
                    isMicro: isMicro,
                  ),
                  SizedBox(height: isMicro ? 6 : 12),
                  _buildWorkspaceDock(isMicro: isMicro, maxWidth: usableW),
                  SizedBox(height: isMicro ? 10 : 24),
                  _buildProjectsHeader(isMicro: isMicro, store: store),
                  SizedBox(height: isMicro ? 6 : 12),
                  _buildProjectCards(isMicro: isMicro, maxWidth: usableW, store: store),
                ],
              ),
            ),
          ),
        );
      },
    );
  }

  Widget _sectionHeader({required String title, String? subtitle, required bool isMicro}) {
    return Row(
      children: <Widget>[
        Flexible(
          child: Text(
            title,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: StudioTokens.textPrimary, fontSize: isMicro ? 12 : 15, fontWeight: FontWeight.w600, letterSpacing: -0.2),
          ),
        ),
        if (subtitle != null) ...<Widget>[
          const SizedBox(width: 10),
          Expanded(
            child: Text(subtitle, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: StudioTokens.textMuted, fontSize: 12)),
          ),
        ],
      ],
    );
  }

  Widget _buildProjectsHeader({required bool isMicro, required StudioProjectStore? store}) {
    if (store == null) {
      return _sectionHeader(
        title: isMicro ? 'Projects' : 'Recent Projects',
        subtitle: isMicro ? null : 'Pick up right where you left off',
        isMicro: isMicro,
      );
    }
    return Wrap(
      spacing: 8,
      runSpacing: 6,
      alignment: WrapAlignment.spaceBetween,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: <Widget>[
        Wrap(
          spacing: 8,
          runSpacing: 6,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: <Widget>[
            Text(
              isMicro ? 'Projects' : 'Recent Projects',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(color: StudioTokens.textPrimary, fontSize: isMicro ? 12 : 15, fontWeight: FontWeight.w600, letterSpacing: -0.2),
            ),
            StudioBadgePill(
              key: ValueKey<String>(store.isNativeActive ? 'home_sqlite_wal_badge' : 'home_in_memory_badge'),
              label: store.storageBackendLabel,
              accent: store.isNativeActive ? StudioTokens.accentMint : StudioTokens.accentAmber,
              icon: store.isNativeActive ? Icons.storage_rounded : Icons.memory_rounded,
            ),
          ],
        ),
        StudioGlassActionChip(
          key: const ValueKey<String>('home_new_project_btn'),
          icon: Icons.add_rounded,
          label: isMicro ? 'New' : 'New Project',
          onTap: () => _createProject(store),
        ),
      ],
    );
  }

  void _createProject(StudioProjectStore store) {
    final int nextIndex = store.projects.length + 1;
    store.saveProject(
      name: 'Studio Project #$nextIndex',
      timelinePayload: <String, Object?>{
        'aspect_ratio': '9:16',
        'fps': <String, int>{'num': 30000, 'den': 1001},
        'tracks': 2,
      },
    );
  }

  Widget _buildLiquidHero({required bool isMicro, required bool isWide}) {
    return StudioGlassPanel(
      radius: isMicro ? 12 : 22,
      padding: EdgeInsets.all(isMicro ? 10 : 24),
      color: StudioTokens.bgWindow,
      borderColor: StudioTokens.borderSpecular,
      glow: true,
      blurSigma: isMicro ? 0 : 20,
      child: Wrap(
        spacing: 24,
        runSpacing: 16,
        alignment: WrapAlignment.spaceBetween,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: <Widget>[
          ConstrainedBox(
            constraints: BoxConstraints(maxWidth: isWide ? 560 : 460),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: <Widget>[
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: <Widget>[
                    CapStudioBrandMark(size: isMicro ? 22 : 34, radius: 10),
                    const SizedBox(width: 10),
                    Flexible(
                      child: StudioBadgePill(
                        label: isMicro ? 'Studio' : 'Pro NLE · Local Engine',
                        accent: StudioTokens.accentCyan,
                        icon: Icons.bolt_rounded,
                      ),
                    ),
                  ],
                ),
                SizedBox(height: isMicro ? 8 : 14),
                Text(
                  isMicro ? 'Pro Studio' : 'Cinema-grade captions,\ncrafted effortlessly.',
                  style: TextStyle(color: StudioTokens.textPrimary, fontSize: isMicro ? 14 : 26, fontWeight: FontWeight.w700, letterSpacing: -0.6, height: 1.14),
                ),
                if (!isMicro) ...<Widget>[
                  const SizedBox(height: 8),
                  const Text(
                    'Kinetic typography, word-locked timeline editing, multi-track B-Roll, and 4K60 mastering on your machine.',
                    style: TextStyle(color: StudioTokens.textSecondary, fontSize: 13, height: 1.45),
                  ),
                ],
                SizedBox(height: isMicro ? 10 : 18),
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  children: <Widget>[
                    StudioGradientButton(
                      key: const ValueKey<String>('home_open_editor_cta'),
                      label: isMicro ? 'Editor' : 'Open Pro Editor',
                      icon: Icons.play_arrow_rounded,
                      compact: isMicro,
                      onPressed: () => onAction(StudioHomeAction.openEditor),
                    ),
                    if (!isMicro) ...<Widget>[
                      StudioGlassActionChip(key: const ValueKey<String>('home_words_cta'), icon: Icons.notes_rounded, label: 'Word Panel', onTap: () => onAction(StudioHomeAction.openWords)),
                      StudioGlassActionChip(key: const ValueKey<String>('home_ai_cta'), icon: Icons.auto_awesome_outlined, label: 'Content Tools', onTap: () => onAction(StudioHomeAction.openAiTools)),
                      StudioGlassActionChip(key: const ValueKey<String>('home_export_cta'), icon: Icons.ios_share_rounded, label: 'Export', onTap: () => onAction(StudioHomeAction.openExport)),
                    ],
                  ],
                ),
              ],
            ),
          ),
          if (isWide)
            Material(
              color: Colors.transparent,
              child: InkWell(
                onTap: () => onAction(StudioHomeAction.openEditor),
                borderRadius: BorderRadius.circular(18),
                child: Container(
                  width: 256,
                  padding: const EdgeInsets.all(18),
                  decoration: BoxDecoration(
                    color: Colors.white.withValues(alpha: 0.04),
                    borderRadius: BorderRadius.circular(18),
                    border: Border.all(color: StudioTokens.borderSpecular, width: 0.9),
                  ),
                  child: const Column(
                    children: <Widget>[
                      Icon(Icons.add_circle_outline_rounded, color: StudioTokens.accentCyan, size: 30),
                      SizedBox(height: 10),
                      Text('Import Media', style: TextStyle(color: StudioTokens.textPrimary, fontWeight: FontWeight.w600, fontSize: 13)),
                      SizedBox(height: 4),
                      Text('MP4 · MOV · WAV · SRT · .capstudio', style: TextStyle(color: StudioTokens.textMuted, fontSize: 11)),
                    ],
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }

  double _gridCardWidth({required bool isMicro, required double maxWidth}) {
    if (isMicro) return maxWidth - 12;
    if (maxWidth >= 860) return (maxWidth - 80) / 3;
    if (maxWidth >= 560) return (maxWidth - 68) / 2;
    return maxWidth - 56;
  }

  Widget _buildWorkspaceDock({required bool isMicro, required double maxWidth}) {
    const List<_WorkspaceTileSpec> items = <_WorkspaceTileSpec>[
      _WorkspaceTileSpec('Caption Styles', '120 kinetic presets & live SFX', Icons.subtitles_outlined, StudioTokens.accentCyan, StudioHomeAction.openEditor),
      _WorkspaceTileSpec('Word Panel', 'Transcript sync, emoji & chapters', Icons.notes_rounded, StudioTokens.accentIndigo, StudioHomeAction.openWords),
      _WorkspaceTileSpec('B-Roll & Color', 'Multi-track overlays & LUTs', Icons.layers_outlined, StudioTokens.accentViolet, StudioHomeAction.openBRollFx),
      _WorkspaceTileSpec('Content Tools', 'Hooks, scripts & viral clipper', Icons.auto_awesome_outlined, StudioTokens.accentAmber, StudioHomeAction.openAiTools),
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
