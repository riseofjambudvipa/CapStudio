// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Compact & Micro Mobile Pro Studio View
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_compact_view.dart
// Purpose:     Zero-overflow compact (`260..859dp`) and micro (`120x240`)
//              adaptive layouts for ProStudioWorkspace with all 7 tabs.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <160 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import 'caption_style_cards.dart';
import 'media_import_service.dart';
import 'pro_studio_shell.dart';
import 'pro_studio_stage.dart';

/// Compact and micro-viewport layout for [ProStudioWorkspace].
class ProStudioCompactView extends StatelessWidget {
  const ProStudioCompactView({
    super.key,
    required this.isMicro,
    required this.activeTab,
    required this.selectedPreset,
    required this.aspectRatio,
    required this.projectTitle,
    required this.isPlaying,
    required this.mobileShowStage,
    required this.importedMedia,
    required this.onSelectTab,
    required this.onTogglePlay,
    required this.onMobileShowStageChanged,
    required this.onImportMedia,
    required this.previewStage,
    required this.inspectorBody,
    this.visibleTabs = ProInspectorTab.values,
  });

  final bool isMicro;
  final ProInspectorTab activeTab;
  final ProCaptionStylePreset selectedPreset;
  final StudioAspectRatio aspectRatio;
  final String projectTitle;
  final bool isPlaying;
  final bool mobileShowStage;
  final Mp4ProbeResult? importedMedia;
  final ValueChanged<ProInspectorTab> onSelectTab;
  final VoidCallback onTogglePlay;
  final ValueChanged<bool> onMobileShowStageChanged;
  final VoidCallback onImportMedia;
  final Widget previewStage;
  final Widget inspectorBody;
  final List<ProInspectorTab> visibleTabs;

  @override
  Widget build(BuildContext context) {
    if (isMicro) {
      return Padding(
        padding: const EdgeInsets.all(4),
        child: StudioGlassPanel(
          radius: 10,
          padding: const EdgeInsets.all(6),
          color: StudioTokens.bgWindow,
          blurSigma: 0,
          child: SingleChildScrollView(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                Text(
                  projectTitle.isNotEmpty ? projectTitle : activeTab.title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(
                    color: StudioTokens.textPrimary,
                    fontSize: 11,
                    fontWeight: FontWeight.w600,
                  ),
                ),
                const SizedBox(height: 4),
                Text(
                  '${selectedPreset.name} · ${aspectRatio.label}',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(color: StudioTokens.textMuted, fontSize: 9.5),
                ),
                const SizedBox(height: 6),
                SingleChildScrollView(
                  scrollDirection: Axis.horizontal,
                  child: Row(
                    children: visibleTabs.map((ProInspectorTab tab) {
                      final bool active = tab == activeTab;
                      return Semantics(
                        button: true,
                        selected: active,
                        label: tab.title,
                        child: Tooltip(
                          message: tab.title,
                          child: InkWell(
                            key: ValueKey<String>('micro_tab_${tab.name}'),
                            onTap: () => onSelectTab(tab),
                            borderRadius: BorderRadius.circular(8),
                            child: Padding(
                              padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 4),
                              child: Icon(
                                tab.icon,
                                size: 14,
                                color: active ? StudioTokens.accentCyan : StudioTokens.textMuted,
                              ),
                            ),
                          ),
                        ),
                      );
                    }).toList(growable: false),
                  ),
                ),
                const SizedBox(height: 6),
                StudioGradientButton(
                  label: isPlaying ? 'Pause' : 'Play',
                  compact: true,
                  onPressed: onTogglePlay,
                ),
              ],
            ),
          ),
        ),
      );
    }

    final Mp4ProbeResult? media = importedMedia;
    final Widget badge = media != null
        ? StudioBadgePill(
            key: const ValueKey<String>('studio_imported_media_badge'),
            label: media.compactBadgeLabel,
            accent: StudioTokens.accentMint,
            icon: Icons.verified_outlined,
          )
        : StudioBadgePill(
            label: projectTitle.isNotEmpty ? projectTitle : aspectRatio.label,
            accent: StudioTokens.accentCyan,
          );

    return Column(
      children: <Widget>[
        Padding(
          padding: const EdgeInsets.fromLTRB(10, 8, 10, 0),
          child: Row(
            children: <Widget>[
              StudioSegmentedControl<bool>(
                compact: true,
                selected: mobileShowStage,
                onChanged: onMobileShowStageChanged,
                items: const <StudioSegmentItem<bool>>[
                  StudioSegmentItem<bool>(value: false, label: 'Inspector', icon: Icons.tune_rounded),
                  StudioSegmentItem<bool>(value: true, label: 'Stage', icon: Icons.play_circle_outline_rounded),
                ],
              ),
              const SizedBox(width: 6),
              Expanded(child: Align(alignment: AlignmentDirectional.centerEnd, child: badge)),
              const SizedBox(width: 6),
              StudioGlassActionChip(
                key: const ValueKey<String>('studio_import_media_btn'),
                icon: Icons.video_file_outlined,
                tooltip: 'Import Media (.mp4 / .wav)',
                accent: StudioTokens.accentCyan,
                active: media != null,
                onTap: onImportMedia,
              ),
            ],
          ),
        ),
        Expanded(
          child: Padding(
            padding: const EdgeInsets.all(10),
            child: mobileShowStage
                ? previewStage
                : StudioGlassPanel(
                    radius: 18,
                    padding: const EdgeInsets.all(12),
                    color: StudioTokens.bgWindow,
                    blurSigma: 14,
                    child: inspectorBody,
                  ),
          ),
        ),
        Padding(
          padding: const EdgeInsets.fromLTRB(10, 0, 10, 10),
          child: StudioGlassPanel(
            radius: 18,
            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 6),
            color: StudioTokens.bgWindow,
            borderColor: StudioTokens.borderSpecular,
            blurSigma: 14,
            child: SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              child: Row(
                children: visibleTabs.map((ProInspectorTab tab) {
                  final bool active = tab == activeTab && !mobileShowStage;
                  return Semantics(
                    button: true,
                    selected: active,
                    label: tab.title,
                    child: Tooltip(
                      message: tab.title,
                      child: InkWell(
                        key: ValueKey<String>('mobile_tab_${tab.name}'),
                        onTap: () => onSelectTab(tab),
                        borderRadius: BorderRadius.circular(10),
                        child: Padding(
                          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                          child: Icon(
                            tab.icon,
                            size: 19,
                            color: active ? StudioTokens.accentCyan : StudioTokens.textMuted,
                          ),
                        ),
                      ),
                    ),
                  );
                }).toList(growable: false),
              ),
            ),
          ),
        ),
      ],
    );
  }
}
