// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Cinematic 9:16 / 16:9 Liquid Glass Preview Stage
// Module:      apps/capstudio_app/lib/features/studio/pro_studio_stage.dart
// Purpose:     Renders the curved macOS glass video preview stage with ambient
//              studio lighting, retention bar, safe-zone overlay, live styled
//              captions, and floating glass playback transport controls.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../editor/editor_studio_controller.dart';
import 'caption_style_cards.dart';

/// Cinematic macOS liquid-glass preview stage for the 3-pane Pro Editor.
class ProStudioPreviewStage extends StatelessWidget {
  /// Creates the cinematic preview stage.
  const ProStudioPreviewStage({
    super.key,
    required this.controller,
    required this.selectedPreset,
    required this.isPortrait9x16,
    required this.showSafeZone,
    required this.isPlaying,
    required this.onToggleAspect,
    required this.onToggleSafeZone,
    required this.onTogglePlay,
  });

  final EditorStudioController controller;
  final ProCaptionStylePreset selectedPreset;
  final bool isPortrait9x16;
  final bool showSafeZone;
  final bool isPlaying;
  final VoidCallback onToggleAspect;
  final VoidCallback onToggleSafeZone;
  final VoidCallback onTogglePlay;

  @override
  Widget build(BuildContext context) {
    final double ratio = isPortrait9x16 ? 9 / 16 : 16 / 9;
    final int maxMs = controller.totalDurationMs.clamp(1, 600000);
    final int curMs = controller.playheadMs.clamp(0, maxMs);
    final double progress = curMs / maxMs;
    final List<String> stageWords =
        controller.words.map((w) => w.text).toList(growable: false);
    final int activeIdx = controller.words.indexWhere(
      (w) => curMs >= w.startMs && curMs < w.endMs,
    );

    return StudioGlassPanel(
      radius: 18,
      padding: const EdgeInsets.all(14),
      color: StudioTokens.bgStage,
      borderColor: StudioTokens.borderGlass,
      child: Column(
        children: <Widget>[
          Row(
            children: <Widget>[
              StudioBadgePill(
                label: selectedPreset.name,
                accent: StudioTokens.accentCyan,
                icon: Icons.subtitles_outlined,
              ),
              const SizedBox(width: 8),
              if (selectedPreset.hasSfx)
                const StudioBadgePill(
                  label: 'Auto-SFX',
                  accent: StudioTokens.accentViolet,
                  icon: Icons.graphic_eq_rounded,
                ),
              const Spacer(),
              _stagePillToggle(
                label: isPortrait9x16 ? '9:16' : '16:9',
                active: true,
                onTap: onToggleAspect,
              ),
              const SizedBox(width: 6),
              _stagePillToggle(
                label: 'Safe Zone',
                active: showSafeZone,
                onTap: onToggleSafeZone,
              ),
            ],
          ),
          const SizedBox(height: 12),
          Expanded(
            child: Center(
              child: AspectRatio(
                aspectRatio: ratio,
                child: Container(
                  decoration: BoxDecoration(
                    gradient: StudioTokens.stageBackdrop,
                    borderRadius: BorderRadius.circular(22),
                    border: Border.all(
                      color: StudioTokens.borderSpecular,
                      width: 1.1,
                    ),
                    boxShadow: const <BoxShadow>[
                      BoxShadow(
                        color: Color(0x40000000),
                        blurRadius: 32,
                        offset: Offset(0, 12),
                      ),
                    ],
                  ),
                  child: ClipRRect(
                    borderRadius: BorderRadius.circular(21),
                    child: Stack(
                      fit: StackFit.expand,
                      children: <Widget>[
                        Positioned(
                          top: -40,
                          right: -30,
                          child: Container(
                            width: 160,
                            height: 160,
                            decoration: BoxDecoration(
                              shape: BoxShape.circle,
                              gradient: RadialGradient(
                                colors: <Color>[
                                  StudioTokens.accentIndigo
                                      .withValues(alpha: 0.24),
                                  Colors.transparent,
                                ],
                              ),
                            ),
                          ),
                        ),
                        Positioned(
                          bottom: -50,
                          left: -30,
                          child: Container(
                            width: 180,
                            height: 180,
                            decoration: BoxDecoration(
                              shape: BoxShape.circle,
                              gradient: RadialGradient(
                                colors: <Color>[
                                  StudioTokens.accentCyan
                                      .withValues(alpha: 0.16),
                                  Colors.transparent,
                                ],
                              ),
                            ),
                          ),
                        ),
                        Positioned(
                          top: 0,
                          left: 0,
                          right: 0,
                          child: LinearProgressIndicator(
                            value: progress,
                            minHeight: 2.5,
                            backgroundColor: Colors.white12,
                            valueColor: const AlwaysStoppedAnimation<Color>(
                              StudioTokens.accentCyan,
                            ),
                          ),
                        ),
                        Center(
                          child: Icon(
                            Icons.videocam_outlined,
                            size: 36,
                            color: Colors.white.withValues(alpha: 0.08),
                          ),
                        ),
                        if (showSafeZone)
                          Positioned.fill(
                            child: Padding(
                              padding: const EdgeInsets.fromLTRB(12, 28, 28, 56),
                              child: Container(
                                decoration: BoxDecoration(
                                  borderRadius: BorderRadius.circular(12),
                                  border: Border.all(
                                    color: StudioTokens.accentCyan
                                        .withValues(alpha: 0.22),
                                    width: 0.8,
                                  ),
                                ),
                              ),
                            ),
                          ),
                        Positioned(
                          top: 18,
                          left: 14,
                          right: 14,
                          child: Center(
                            child: Container(
                              padding: const EdgeInsets.symmetric(
                                horizontal: 10,
                                vertical: 4,
                              ),
                              decoration: BoxDecoration(
                                color: Colors.black.withValues(alpha: 0.45),
                                borderRadius: BorderRadius.circular(999),
                                border: Border.all(
                                  color: StudioTokens.borderSpecular,
                                  width: 0.7,
                                ),
                              ),
                              child: const Text(
                                'STUDIO PREVIEW',
                                style: TextStyle(
                                  color: StudioTokens.textSecondary,
                                  fontSize: 9.5,
                                  fontWeight: FontWeight.w600,
                                  letterSpacing: 1.0,
                                ),
                              ),
                            ),
                          ),
                        ),
                        Positioned(
                          left: 14,
                          right: 14,
                          bottom: 34,
                          child: Column(
                            mainAxisSize: MainAxisSize.min,
                            children: <Widget>[
                              Container(
                                padding: const EdgeInsets.all(6),
                                decoration: BoxDecoration(
                                  color: Colors.white.withValues(alpha: 0.1),
                                  shape: BoxShape.circle,
                                ),
                                child: const Icon(
                                  Icons.auto_awesome_rounded,
                                  size: 14,
                                  color: StudioTokens.accentAmber,
                                ),
                              ),
                              const SizedBox(height: 8),
                              LiveStyledCaptionText(
                                preset: selectedPreset,
                                words: stageWords.isEmpty
                                    ? const <String>['Build', 'viral', 'captions']
                                    : stageWords.take(4).toList(),
                                activeIndex: activeIdx < 0 ? 1 : activeIdx % 4,
                                fontSize: 16,
                              ),
                            ],
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            ),
          ),
          const SizedBox(height: 12),
          StudioGlassPanel(
            radius: 999,
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 6),
            color: StudioTokens.bgWindow,
            borderColor: StudioTokens.borderSpecular,
            child: Row(
              children: <Widget>[
                InkWell(
                  onTap: onTogglePlay,
                  borderRadius: BorderRadius.circular(999),
                  child: Container(
                    width: 28,
                    height: 28,
                    decoration: const BoxDecoration(
                      gradient: StudioTokens.primaryGradient,
                      shape: BoxShape.circle,
                    ),
                    child: Icon(
                      isPlaying ? Icons.pause_rounded : Icons.play_arrow_rounded,
                      size: 16,
                      color: Colors.white,
                    ),
                  ),
                ),
                const SizedBox(width: 10),
                Text(
                  '${(curMs / 1000).toStringAsFixed(2)}s / '
                  '${(maxMs / 1000).toStringAsFixed(2)}s',
                  style: const TextStyle(
                    color: StudioTokens.textSecondary,
                    fontSize: 11,
                    fontWeight: FontWeight.w600,
                  ),
                ),
                const SizedBox(width: 10),
                Expanded(
                  child: SliderTheme(
                    data: SliderTheme.of(context).copyWith(
                      trackHeight: 2.5,
                      thumbShape: const RoundSliderThumbShape(
                        enabledThumbRadius: 5,
                      ),
                    ),
                    child: Slider(
                      value: curMs.toDouble(),
                      min: 0,
                      max: maxMs.toDouble(),
                      activeColor: StudioTokens.accentCyan,
                      inactiveColor: Colors.white12,
                      onChanged: (double v) => controller.setPlayheadMs(v.round()),
                    ),
                  ),
                ),
                IconButton(
                  tooltip: 'Undo',
                  visualDensity: VisualDensity.compact,
                  icon: const Icon(Icons.undo_rounded, size: 16),
                  color: controller.canUndo
                      ? StudioTokens.textPrimary
                      : StudioTokens.textMuted,
                  onPressed: controller.canUndo ? controller.undo : null,
                ),
                IconButton(
                  tooltip: 'Redo',
                  visualDensity: VisualDensity.compact,
                  icon: const Icon(Icons.redo_rounded, size: 16),
                  color: controller.canRedo
                      ? StudioTokens.textPrimary
                      : StudioTokens.textMuted,
                  onPressed: controller.canRedo ? controller.redo : null,
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _stagePillToggle({
    required String label,
    required bool active,
    required VoidCallback onTap,
  }) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(999),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
        decoration: BoxDecoration(
          color: active
              ? Colors.white.withValues(alpha: 0.1)
              : Colors.white.withValues(alpha: 0.03),
          borderRadius: BorderRadius.circular(999),
          border: Border.all(
            color:
                active ? StudioTokens.borderSpecular : StudioTokens.borderGlass,
            width: 0.8,
          ),
        ),
        child: Text(
          label,
          style: TextStyle(
            color: active ? StudioTokens.textPrimary : StudioTokens.textMuted,
            fontSize: 10.5,
            fontWeight: FontWeight.w600,
          ),
        ),
      ),
    );
  }
}
