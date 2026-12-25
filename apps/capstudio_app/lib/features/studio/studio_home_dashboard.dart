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

part 'studio_home_cards.dart';

/// Quick-launch studio action destinations from the Creator Home.
enum StudioHomeAction { openEditor, openWords, openBRollFx, openAiTools, openStoryStudio, openExport, openPacks }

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
}

