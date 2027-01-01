// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Caption Style Quick Actions Bar & Dialogs
// Module:      apps/capstudio_app/lib/features/studio/caption_style_actions_bar.dart
// Purpose:     Provides the v1.0 top action bar (Customize, Save Current,
//              Brand Kits, Community) plus clean-room dialogs for saving custom
//              presets, applying brand kits, and browsing community packs.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly < 450 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import 'caption_style_preset_model.dart';

/// Quick brand kit color/typography preset applied to the active caption style.
class QuickBrandKit {
  const QuickBrandKit({
    required this.id,
    required this.name,
    required this.subtitle,
    required this.highlightColor,
    required this.baseColor,
    required this.highlightBg,
  });

  final String id;
  final String name;
  final String subtitle;
  final Color highlightColor;
  final Color baseColor;
  final Color? highlightBg;
}

/// Curated offline Brand Kits for instant 1-tap caption branding.
const List<QuickBrandKit> kQuickBrandKits = <QuickBrandKit>[
  QuickBrandKit(
    id: 'obsidian_amber',
    name: 'Obsidian Amber',
    subtitle: 'Signature #FF5C00 studio orange + crisp white',
    highlightColor: Color(0xFFFF7A1A),
    baseColor: Color(0xFFFFFFFF),
    highlightBg: Color(0xFF1A1410),
  ),
  QuickBrandKit(
    id: 'creator_gold',
    name: 'Creator Gold',
    subtitle: 'High-retention yellow highlight + bold black stroke',
    highlightColor: Color(0xFFFFE600),
    baseColor: Color(0xFFFFFFFF),
    highlightBg: null,
  ),
  QuickBrandKit(
    id: 'cyber_cyan',
    name: 'Cyber Cyan',
    subtitle: 'Electric #22D3EE accent for tech & AI shorts',
    highlightColor: Color(0xFF22D3EE),
    baseColor: Color(0xFFF8FAFC),
    highlightBg: Color(0xFF0F172A),
  ),
  QuickBrandKit(
    id: 'emerald_pro',
    name: 'Studio Emerald',
    subtitle: 'Clean finance & SaaS emerald pill highlight',
    highlightColor: Color(0xFF10B981),
    baseColor: Color(0xFFFFFFFF),
    highlightBg: Color(0xFF064E3B),
  ),
];

/// Curated offline community style pack descriptors.
class CommunityStylePack {
  const CommunityStylePack({
    required this.id,
    required this.name,
    required this.author,
    required this.styleCount,
    required this.searchQuery,
    required this.accent,
  });

  final String id;
  final String name;
  final String author;
  final int styleCount;
  final String searchQuery;
  final Color accent;
}

const List<CommunityStylePack> kCommunityStylePacks = <CommunityStylePack>[
  CommunityStylePack(id: 'viral_2026', name: 'Viral Shorts 2026', author: '@capstudio_core', styleCount: 24, searchQuery: 'Viral', accent: StudioTokens.accentAmber),
  CommunityStylePack(id: 'kinetic_pop', name: 'Kinetic Pop & Bounce', author: '@motion_lab', styleCount: 18, searchQuery: 'Kinetic', accent: Color(0xFFC8104B)),
  CommunityStylePack(id: 'neon_cyber', name: 'Neon Cyber Glow', author: '@synth_creators', styleCount: 16, searchQuery: 'Neon', accent: StudioTokens.accentCyan),
  CommunityStylePack(id: 'cinema_sub', name: 'Documentary Cinema', author: '@film_grade', styleCount: 14, searchQuery: 'Cinema', accent: Color(0xFF10B981)),
];

/// Horizontal v1.0 action bar: Customize, Save Current, Brand Kits, Community.
class CaptionStyleActionsBar extends StatelessWidget {
  const CaptionStyleActionsBar({
    super.key,
    required this.onCustomize,
    required this.onSaveCurrent,
    required this.onBrandKits,
    required this.onCommunity,
    this.isMicro = false,
  });

  final VoidCallback onCustomize;
  final VoidCallback onSaveCurrent;
  final VoidCallback onBrandKits;
  final VoidCallback onCommunity;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      height: 28,
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Row(
          children: <Widget>[
            _ActionPill(
              key: const ValueKey<String>('style_action_save_current'),
              icon: Icons.bookmark_add_outlined,
              label: isMicro ? '' : 'Save Current',
              accent: StudioTokens.accentAmber,
              highlighted: true,
              onTap: onSaveCurrent,
            ),
            const SizedBox(width: 6),
            _ActionPill(
              key: const ValueKey<String>('style_action_brand_kits'),
              icon: Icons.folder_shared_outlined,
              label: isMicro ? '' : 'Brand Kits',
              accent: const Color(0xFFEC4899),
              onTap: onBrandKits,
            ),
            const SizedBox(width: 6),
            _ActionPill(
              key: const ValueKey<String>('style_action_community'),
              icon: Icons.public_rounded,
              label: isMicro ? '' : 'Community',
              accent: StudioTokens.accentCyan,
              onTap: onCommunity,
            ),
          ],
        ),
      ),
    );
  }
}

class _ActionPill extends StatelessWidget {
  const _ActionPill({
    super.key,
    required this.icon,
    required this.label,
    required this.accent,
    required this.onTap,
    this.highlighted = false,
  });

  final IconData icon;
  final String label;
  final Color accent;
  final VoidCallback onTap;
  final bool highlighted;

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme g = StudioGlassTheme.of(context);
    final Color ink = adaptiveAccentInk(context, accent);
    return Semantics(
      button: true,
      selected: highlighted,
      label: label.isEmpty ? 'Caption style action' : label,
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(8),
        child: Container(
          padding: EdgeInsets.symmetric(horizontal: label.isEmpty ? 7 : 8, vertical: 4),
          decoration: BoxDecoration(
            color: highlighted ? ink.withValues(alpha: 0.14) : g.cardSurface,
            borderRadius: BorderRadius.circular(8),
            border: Border.all(color: highlighted ? ink.withValues(alpha: 0.72) : g.borderGlass, width: 0.85),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Icon(icon, size: 12.5, color: ink),
              if (label.isNotEmpty) ...<Widget>[
                const SizedBox(width: 4),
                Flexible(
                  child: Text(
                    label,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(color: highlighted ? ink : g.textPrimary, fontSize: 10.5, fontWeight: FontWeight.w600),
                  ),
                ),
              ],
            ],
          ),
        ),
      ),
    );
  }
}

/// Prompts the user to save a named snapshot of [currentPreset].
Future<ProCaptionStylePreset?> showSaveCaptionPresetDialog(
  BuildContext context, {
  required ProCaptionStylePreset currentPreset,
}) async {
  final TextEditingController ctrl = TextEditingController(text: '${currentPreset.name} Custom');
  final String? savedName = await showDialog<String>(
    context: context,
    builder: (BuildContext dialogCtx) {
      final StudioGlassTheme g = StudioGlassTheme.of(dialogCtx);
      return AlertDialog(
        backgroundColor: g.windowSurface,
        title: Text('Save Style Preset', style: TextStyle(color: g.textPrimary, fontSize: 15, fontWeight: FontWeight.w700)),
        content: TextField(
          key: const ValueKey<String>('save_preset_name_input'),
          controller: ctrl,
          autofocus: true,
          style: TextStyle(color: g.textPrimary, fontSize: 13),
        decoration: const InputDecoration(
          labelText: 'Preset Name',
          hintText: 'e.g. Podcast Gold',
        ),
      ),
      actions: <Widget>[
        TextButton(onPressed: () => Navigator.of(dialogCtx).pop(), child: const Text('Cancel')),
        FilledButton(
          key: const ValueKey<String>('save_preset_confirm_btn'),
          onPressed: () {
            final String v = ctrl.text.trim();
            Navigator.of(dialogCtx).pop(v.isEmpty ? null : v);
          },
          child: const Text('Save'),
        ),
      ],
    );
    },
  );
  ctrl.dispose();
  if (savedName == null) return null;
  final String slug = savedName.toLowerCase().replaceAll(RegExp(r'[^a-z0-9]+'), '_');
  return ProCaptionStylePreset(
    id: 'custom_${slug}_${DateTime.now().millisecondsSinceEpoch % 10000}',
    name: savedName,
    category: 'Custom',
    styleCategory: currentPreset.styleCategory,
    variant: currentPreset.variant,
    baseColor: currentPreset.baseColor,
    highlightColor: currentPreset.highlightColor,
    highlightBg: currentPreset.highlightBg,
    glowColor: currentPreset.glowColor,
    strokeColor: currentPreset.strokeColor,
    strokeWidth: currentPreset.strokeWidth,
    letterSpacing: currentPreset.letterSpacing,
    fontWeight: currentPreset.fontWeight,
    animationPreset: currentPreset.animationPreset,
    defaultSfx: currentPreset.defaultSfx,
    uppercase: currentPreset.uppercase,
    italic: currentPreset.italic,
    hasSfx: currentPreset.hasSfx,
  );
}

/// Modal picker to apply one of the curated Brand Kits to the active caption style.
Future<QuickBrandKit?> showBrandKitsQuickDialog(BuildContext context) {
  return showDialog<QuickBrandKit>(
    context: context,
    builder: (BuildContext dialogCtx) {
      final StudioGlassTheme g = StudioGlassTheme.of(dialogCtx);
      final bool tight = MediaQuery.sizeOf(dialogCtx).width < 260;
      return AlertDialog(
        backgroundColor: g.windowSurface,
        insetPadding: EdgeInsets.symmetric(horizontal: tight ? 6 : 12, vertical: tight ? 6 : 12),
        titlePadding: EdgeInsetsDirectional.fromSTEB(tight ? 10 : 20, tight ? 10 : 18, tight ? 10 : 20, 6),
        contentPadding: EdgeInsetsDirectional.fromSTEB(tight ? 8 : 16, 4, tight ? 8 : 16, 8),
        actionsPadding: EdgeInsetsDirectional.fromSTEB(8, 0, 8, tight ? 4 : 8),
        title: Text('Brand Kits', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: g.textPrimary, fontSize: tight ? 12 : 15, fontWeight: FontWeight.w700)),
        content: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 360),
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: kQuickBrandKits.map((QuickBrandKit kit) {
                return InkWell(
                  key: ValueKey<String>('brand_kit_item_${kit.id}'),
                  borderRadius: BorderRadius.circular(8),
                  onTap: () => Navigator.of(dialogCtx).pop(kit),
                  child: Padding(
                    padding: EdgeInsets.symmetric(horizontal: tight ? 4 : 8, vertical: tight ? 5 : 8),
                    child: Row(
                      children: <Widget>[
                        CircleAvatar(radius: tight ? 7 : 12, backgroundColor: kit.highlightColor),
                        SizedBox(width: tight ? 6 : 12),
                        Expanded(
                          child: Column(
                            mainAxisSize: MainAxisSize.min,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                              Text(kit.name, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: g.textPrimary, fontSize: tight ? 11 : 12.5, fontWeight: FontWeight.w700)),
                              Text(kit.subtitle, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: g.textMuted, fontSize: 10.5)),
                            ],
                          ),
                        ),
                        if (!tight) Icon(Icons.chevron_right_rounded, size: 18, color: g.textMuted),
                      ],
                    ),
                  ),
                );
              }).toList(growable: false),
            ),
          ),
        ),
        actions: <Widget>[
          TextButton(onPressed: () => Navigator.of(dialogCtx).pop(), child: const Text('Close')),
        ],
      );
    },
  );
}

/// Modal picker to browse offline community style packs and filter the gallery.
Future<CommunityStylePack?> showCommunityPacksDialog(BuildContext context) {
  return showDialog<CommunityStylePack>(
    context: context,
    builder: (BuildContext dialogCtx) {
      final StudioGlassTheme g = StudioGlassTheme.of(dialogCtx);
      final bool tight = MediaQuery.sizeOf(dialogCtx).width < 260;
      return AlertDialog(
        backgroundColor: g.windowSurface,
        insetPadding: EdgeInsets.symmetric(horizontal: tight ? 6 : 12, vertical: tight ? 6 : 12),
        titlePadding: EdgeInsetsDirectional.fromSTEB(tight ? 10 : 20, tight ? 10 : 18, tight ? 10 : 20, 6),
        contentPadding: EdgeInsetsDirectional.fromSTEB(tight ? 8 : 16, 4, tight ? 8 : 16, 8),
        actionsPadding: EdgeInsetsDirectional.fromSTEB(8, 0, 8, tight ? 4 : 8),
        title: Text('Community Style Packs', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: g.textPrimary, fontSize: tight ? 12 : 15, fontWeight: FontWeight.w700)),
        content: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 360),
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: kCommunityStylePacks.map((CommunityStylePack pack) {
                return InkWell(
                  key: ValueKey<String>('community_pack_${pack.id}'),
                  borderRadius: BorderRadius.circular(8),
                  onTap: () => Navigator.of(dialogCtx).pop(pack),
                  child: Padding(
                    padding: EdgeInsets.symmetric(horizontal: tight ? 4 : 8, vertical: tight ? 5 : 8),
                    child: Row(
                      children: <Widget>[
                        Icon(Icons.auto_awesome_rounded, size: tight ? 14 : 18, color: adaptiveAccentInk(dialogCtx, pack.accent)),
                        SizedBox(width: tight ? 6 : 12),
                        Expanded(
                          child: Column(
                            mainAxisSize: MainAxisSize.min,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: <Widget>[
                              Text(pack.name, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: g.textPrimary, fontSize: tight ? 11 : 12.5, fontWeight: FontWeight.w700)),
                              Text('${pack.author} • ${pack.styleCount} styles', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: g.textMuted, fontSize: 10.5)),
                            ],
                          ),
                        ),
                        if (!tight) Icon(Icons.arrow_forward_rounded, size: 16, color: g.textMuted),
                      ],
                    ),
                  ),
                );
              }).toList(growable: false),
            ),
          ),
        ),
        actions: <Widget>[
          TextButton(onPressed: () => Navigator.of(dialogCtx).pop(), child: const Text('Close')),
        ],
      );
    },
  );
}
