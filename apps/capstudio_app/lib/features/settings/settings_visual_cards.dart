// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import '../../core/theme/studio_palettes.dart';
import 'settings_controller.dart';
import 'settings_screen.dart';

/// Builds the v1.0-parity Visual Theme & Appearance card:
/// Light Studio / Dark Studio toggle + responsive 2x3 palette swatch cards
/// with colored dots and active checkmark, plus transparency & autosave toggles.
Widget buildVisualThemeCard({
  required StudioSettingsController ctrl,
  required StudioGlassTheme glass,
  required bool isMicro,
  required Widget togglesColumn,
}) {
  final CapStudioL10n l10n = ctrl.l10n;
  final bool isLight = ctrl.palette.brightness == Brightness.light;
  final double gap = isMicro ? 5 : 8;

  Widget modeBtn({
    required Key key,
    required String label,
    required IconData icon,
    required bool active,
    required VoidCallback onTap,
  }) {
    final Color bg = active
        ? glass.accent.withValues(alpha: 0.16)
        : glass.elevatedSurface;
    final Color border = active
        ? glass.accent.withValues(alpha: 0.55)
        : glass.borderGlass;
    return InkWell(
      key: key,
      onTap: onTap,
      borderRadius: BorderRadius.circular(10),
      child: Container(
        height: isMicro ? 32 : 38,
        padding: EdgeInsets.symmetric(horizontal: isMicro ? 6 : 10),
        decoration: BoxDecoration(
          color: bg,
          borderRadius: BorderRadius.circular(10),
          border: Border.all(color: border, width: active ? 1.2 : 0.8),
        ),
        child: Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: <Widget>[
            Icon(
              icon,
              size: isMicro ? 12 : 14,
              color: active ? glass.accent : glass.textSecondary,
            ),
            const SizedBox(width: 6),
            Flexible(
              child: Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: glass.textPrimary,
                  fontSize: isMicro ? 10 : 12,
                  fontWeight: active ? FontWeight.w700 : FontWeight.w500,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  return SettingsGlassCard(
    title: l10n.t('palette_label'),
    glass: glass,
    isMicro: isMicro,
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Text(
          'APPEARANCE MODE',
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(
            color: glass.textMuted,
            fontSize: isMicro ? 9 : 10,
            fontWeight: FontWeight.w700,
            letterSpacing: 0.8,
          ),
        ),
        SizedBox(height: gap),
        LayoutBuilder(
          builder: (BuildContext _, BoxConstraints box) {
            final Widget lightBtn = modeBtn(
              key: const Key('settings_mode_light'),
              label: isMicro ? 'Light' : 'Light Studio',
              icon: Icons.wb_sunny_rounded,
              active: isLight,
              onTap: () => ctrl.setPaletteId(StudioPaletteId.paperLight),
            );
            final Widget darkBtn = modeBtn(
              key: const Key('settings_mode_dark'),
              label: isMicro ? 'Dark' : 'Dark Studio',
              icon: Icons.nightlight_round,
              active: !isLight,
              onTap: () {
                if (isLight) ctrl.setPaletteId(StudioPaletteId.obsidianPro);
              },
            );
            if (box.maxWidth < 220) {
              return Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[lightBtn, SizedBox(height: gap), darkBtn],
              );
            }
            return Row(
              children: <Widget>[
                Expanded(child: lightBtn),
                SizedBox(width: gap),
                Expanded(child: darkBtn),
              ],
            );
          },
        ),
        SizedBox(height: isMicro ? 8 : 12),
        Text(
          'STUDIO COLOR PALETTES',
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(
            color: glass.textMuted,
            fontSize: isMicro ? 9 : 10,
            fontWeight: FontWeight.w700,
            letterSpacing: 0.8,
          ),
        ),
        SizedBox(height: gap),
        LayoutBuilder(
          builder: (BuildContext _, BoxConstraints box) {
            final int cols = box.maxWidth < 220
                ? 1
                : (box.maxWidth >= 500 ? 3 : 2);
            return GridView.builder(
              shrinkWrap: true,
              physics: const NeverScrollableScrollPhysics(),
              itemCount: StudioPalettes.all.length,
              gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(
                crossAxisCount: cols,
                crossAxisSpacing: gap,
                mainAxisSpacing: gap,
                mainAxisExtent: isMicro ? 36 : 42,
              ),
              itemBuilder: (BuildContext _, int idx) {
                final StudioPalette p = StudioPalettes.all[idx];
                final bool selected = ctrl.paletteId == p.id;
                return InkWell(
                  key: Key('settings_palette_${p.id.name}'),
                  onTap: () => ctrl.setPaletteId(p.id),
                  borderRadius: BorderRadius.circular(10),
                  child: Container(
                    padding: EdgeInsets.symmetric(horizontal: isMicro ? 7 : 10),
                    decoration: BoxDecoration(
                      color: selected
                          ? glass.accent.withValues(alpha: 0.16)
                          : glass.elevatedSurface,
                      borderRadius: BorderRadius.circular(10),
                      border: Border.all(
                        color: selected
                            ? glass.accent.withValues(alpha: 0.65)
                            : glass.borderGlass,
                        width: selected ? 1.25 : 0.8,
                      ),
                    ),
                    child: Row(
                      children: <Widget>[
                        Container(
                          width: 12,
                          height: 12,
                          decoration: BoxDecoration(
                            shape: BoxShape.circle,
                            color: p.accent,
                            border: Border.all(
                              color: selected
                                  ? glass.textPrimary
                                  : glass.borderGlass,
                              width: selected ? 1.4 : 0.8,
                            ),
                          ),
                        ),
                        const SizedBox(width: 7),
                        Expanded(
                          child: Text(
                            p.name,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(
                              color: glass.textPrimary,
                              fontSize: isMicro ? 9.5 : 11.5,
                              fontWeight: selected
                                  ? FontWeight.w700
                                  : FontWeight.w500,
                            ),
                          ),
                        ),
                        if (selected) ...<Widget>[
                          const SizedBox(width: 4),
                          Icon(
                            Icons.check_circle_rounded,
                            size: 14,
                            color: glass.accent,
                          ),
                        ],
                      ],
                    ),
                  ),
                );
              },
            );
          },
        ),
        SizedBox(height: isMicro ? 6 : 10),
        togglesColumn,
      ],
    ),
  );
}

/// Builds the v1.0-parity Emoji & Style Packs card:
/// Emoji Search Language dropdown + full-width orange MANAGE EMOJI PACKS CTA.
Widget buildEmojiPacksCard({
  required StudioSettingsController ctrl,
  required StudioGlassTheme glass,
  required bool isMicro,
  VoidCallback? onManageEmojiPacks,
}) {
  final List<DropdownMenuItem<String>> langItems = <DropdownMenuItem<String>>[
    const DropdownMenuItem<String>(value: 'auto', child: Text('Auto (System)')),
    ...CapStudioL10n.localeInfos.map(
      (CapStudioLocaleInfo info) => DropdownMenuItem<String>(
        value: info.code,
        child: Text(
          '${info.code.toUpperCase()} · ${info.nativeName}',
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
        ),
      ),
    ),
  ];
  final Set<String> validCodes = <String>{
    'auto',
    ...CapStudioL10n.localeInfos.map((CapStudioLocaleInfo i) => i.code),
  };
  final String currentVal = validCodes.contains(ctrl.emojiSearchLanguage)
      ? ctrl.emojiSearchLanguage
      : 'auto';
  final Color ctaBg = StudioTokens.accentAmber;
  final Color ctaInk = highContrastInkFor(ctaBg);

  return SettingsGlassCard(
    title: 'Emoji & Style Packs',
    glass: glass,
    isMicro: isMicro,
    trailing: StudioBadgePill(
      label: '5 Packs',
      accent: StudioTokens.accentAmber,
      icon: Icons.emoji_emotions_outlined,
    ),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Text(
          'EMOJI SEARCH LANGUAGE',
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(
            color: glass.textMuted,
            fontSize: isMicro ? 9 : 10,
            fontWeight: FontWeight.w700,
            letterSpacing: 0.8,
          ),
        ),
        SizedBox(height: isMicro ? 5 : 8),
        DropdownButtonFormField<String>(
          key: const Key('settings_emoji_lang_dropdown'),
          initialValue: currentVal,
          isExpanded: true,
          isDense: true,
          menuMaxHeight: 320,
          dropdownColor: glass.asOpaque().elevatedSurface,
          style: TextStyle(
            color: glass.textPrimary,
            fontSize: isMicro ? 10.5 : 12.5,
          ),
          decoration: InputDecoration(
            isDense: true,
            filled: true,
            fillColor: glass.elevatedSurface,
            border: OutlineInputBorder(
              borderRadius: BorderRadius.circular(10),
              borderSide: BorderSide(color: glass.borderGlass),
            ),
          ),
          items: langItems,
          onChanged: (String? v) {
            if (v != null) ctrl.setEmojiSearchLanguage(v);
          },
        ),
        SizedBox(height: isMicro ? 8 : 10),
        SizedBox(
          width: double.infinity,
          height: isMicro ? 36 : 42,
          child: ElevatedButton.icon(
            key: const Key('settings_manage_emoji_packs_btn'),
            style: ElevatedButton.styleFrom(
              backgroundColor: ctaBg,
              foregroundColor: ctaInk,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(10),
              ),
              elevation: 0,
            ),
            onPressed: onManageEmojiPacks ?? () {},
            icon: Icon(Icons.download_for_offline_outlined, size: isMicro ? 14 : 16),
            label: Text(
              isMicro ? 'EMOJI PACKS' : 'MANAGE EMOJI PACKS',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                fontSize: isMicro ? 10 : 12,
                fontWeight: FontWeight.w800,
                letterSpacing: 0.6,
              ),
            ),
          ),
        ),
      ],
    ),
  );
}
