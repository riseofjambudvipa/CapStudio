// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import '../../core/theme/studio_palettes.dart';
import '../settings/settings_controller.dart';

/// Clean-room v1.0-parity 4-Step CapStudio Onboarding Wizard
/// (1 Welcome + Theme -> 2 Local Engines -> 3 Offline Packs -> 4 Ready).
class StudioOnboardingWizard extends StatefulWidget {
  const StudioOnboardingWizard({
    super.key,
    required this.onComplete,
    this.settingsController,
  });

  final VoidCallback onComplete;
  final StudioSettingsController? settingsController;

  @override
  State<StudioOnboardingWizard> createState() => _StudioOnboardingWizardState();
}

class _StudioOnboardingWizardState extends State<StudioOnboardingWizard> {
  int _step = 0;

  static const List<String> _stepTitles = <String>[
    'Welcome',
    'Engines',
    'Content',
    'Ready',
  ];

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color amber = StudioTokens.accentAmber;
    final Color amberInk = highContrastInkFor(amber);

    return LayoutBuilder(
      builder: (BuildContext _, BoxConstraints box) {
        final bool isMicro = box.maxWidth < 260;
        final double pad = isMicro ? 10 : 24;
        return Center(
          child: SingleChildScrollView(
            padding: EdgeInsets.all(isMicro ? 6 : 16),
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 620),
              child: StudioGlassPanel(
                key: const ValueKey<String>('studio_onboarding_wizard'),
                radius: isMicro ? 12 : 20,
                padding: EdgeInsets.all(pad),
                color: StudioTokens.bgWindow,
                borderColor: StudioTokens.borderSpecular,
                blurSigma: isMicro ? 0 : 18,
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  mainAxisSize: MainAxisSize.min,
                  children: <Widget>[
                    _buildHeader(isMicro, amber),
                    SizedBox(height: isMicro ? 10 : 16),
                    _buildStepIndicator(isMicro, amber, amberInk),
                    SizedBox(height: isMicro ? 10 : 18),
                    if (_step == 0) _buildWelcomeStep(glass, isMicro, amber),
                    if (_step == 1) _buildEnginesStep(isMicro, amber),
                    if (_step == 2) _buildPacksStep(isMicro, amber),
                    if (_step == 3) _buildReadyStep(isMicro, amber),
                    SizedBox(height: isMicro ? 12 : 20),
                    _buildFooterActions(isMicro, amber, amberInk),
                  ],
                ),
              ),
            ),
          ),
        );
      },
    );
  }

  Widget _buildHeader(bool isMicro, Color amber) {
    return Column(
      children: <Widget>[
        Wrap(
          spacing: 8,
          runSpacing: 6,
          alignment: WrapAlignment.center,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: <Widget>[
            Container(
              width: isMicro ? 28 : 40,
              height: isMicro ? 28 : 40,
              decoration: BoxDecoration(
                color: amber.withValues(alpha: 0.16),
                borderRadius: BorderRadius.circular(11),
                border: Border.all(color: amber.withValues(alpha: 0.45)),
              ),
              child: Icon(Icons.movie_creation_rounded, color: amber, size: isMicro ? 16 : 22),
            ),
            Text(
              'CapStudio',
              style: TextStyle(
                color: StudioTokens.textPrimary,
                fontSize: isMicro ? 16 : 22,
                fontWeight: FontWeight.w900,
              ),
            ),
            StudioBadgePill(label: 'Local Studio', accent: amber),
          ],
        ),
        const SizedBox(height: 6),
        Text(
          '100% Offline Local AI Caption Editor',
          textAlign: TextAlign.center,
          style: TextStyle(
            color: StudioTokens.textSecondary,
            fontSize: isMicro ? 10 : 12,
          ),
        ),
      ],
    );
  }

  Widget _buildStepIndicator(bool isMicro, Color amber, Color amberInk) {
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: Row(
        mainAxisAlignment: MainAxisAlignment.center,
        children: List<Widget>.generate(_stepTitles.length, (int i) {
          final bool active = i == _step;
          final bool done = i < _step;
          return Row(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              InkWell(
                key: ValueKey<String>('onboarding_step_dot_$i'),
                onTap: () => setState(() => _step = i),
                borderRadius: BorderRadius.circular(999),
                child: Container(
                  width: isMicro ? 20 : 24,
                  height: isMicro ? 20 : 24,
                  alignment: Alignment.center,
                  decoration: BoxDecoration(
                    shape: BoxShape.circle,
                    color: active
                        ? amber
                        : (done
                            ? StudioTokens.accentMint.withValues(alpha: 0.22)
                            : StudioTokens.bgWindow),
                    border: Border.all(
                      color: active
                          ? amber
                          : (done ? StudioTokens.accentMint : StudioTokens.borderGlass),
                    ),
                  ),
                  child: done
                      ? const Icon(Icons.check_rounded, size: 13, color: StudioTokens.accentMint)
                      : Text(
                          '${i + 1}',
                          style: TextStyle(
                            color: active ? amberInk : StudioTokens.textSecondary,
                            fontSize: 11,
                            fontWeight: FontWeight.w800,
                          ),
                        ),
                ),
              ),
              if (i < _stepTitles.length - 1)
                Container(
                  width: isMicro ? 14 : 26,
                  height: 2,
                  margin: const EdgeInsets.symmetric(horizontal: 4),
                  color: done ? StudioTokens.accentMint : StudioTokens.borderGlass,
                ),
            ],
          );
        }),
      ),
    );
  }

  Widget _featureTile(IconData icon, String title, String subtitle, bool isMicro, Color amber) {
    return Container(
      margin: const EdgeInsets.only(bottom: 8),
      padding: EdgeInsets.all(isMicro ? 8 : 12),
      decoration: BoxDecoration(
        color: StudioTokens.bgWindow,
        borderRadius: BorderRadius.circular(11),
        border: Border.all(color: StudioTokens.borderGlass),
      ),
      child: Row(
        children: <Widget>[
          Container(
            width: isMicro ? 26 : 34,
            height: isMicro ? 26 : 34,
            decoration: BoxDecoration(
              color: amber.withValues(alpha: 0.14),
              borderRadius: BorderRadius.circular(8),
            ),
            child: Icon(icon, color: amber, size: isMicro ? 14 : 18),
          ),
          const SizedBox(width: 10),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: <Widget>[
                Text(
                  title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: StudioTokens.textPrimary,
                    fontSize: isMicro ? 11 : 13,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                if (!isMicro)
                  Text(
                    subtitle,
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 11.5),
                  ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildWelcomeStep(StudioGlassTheme glass, bool isMicro, Color amber) {
    final StudioSettingsController? ctrl = widget.settingsController;
    final StudioPaletteId activePalette = ctrl?.paletteId ?? StudioPaletteId.obsidianPro;
    return Column(
      key: const ValueKey<String>('onboarding_step_welcome'),
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Text(
          'Welcome to CapStudio',
          textAlign: TextAlign.center,
          style: TextStyle(
            color: StudioTokens.textPrimary,
            fontSize: isMicro ? 14 : 18,
            fontWeight: FontWeight.w800,
          ),
        ),
        const SizedBox(height: 12),
        _featureTile(
          Icons.security_rounded,
          '100% Privacy',
          'Your files never leave your device. All AI models run locally.',
          isMicro,
          amber,
        ),
        _featureTile(
          Icons.speed_rounded,
          'GPU Accelerated Playback',
          'High performance video editing using Zero-GPL Rust & hardware decoding.',
          isMicro,
          amber,
        ),
        _featureTile(
          Icons.auto_awesome_rounded,
          'Offline Sidecar Assets',
          'Download rich emoji packs once and run completely offline.',
          isMicro,
          amber,
        ),
        if (!isMicro) ...<Widget>[
          const SizedBox(height: 6),
          Container(
            padding: const EdgeInsets.all(12),
            decoration: BoxDecoration(
              color: StudioTokens.bgWindow,
              borderRadius: BorderRadius.circular(12),
              border: Border.all(color: StudioTokens.borderGlass),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                Row(
                  children: <Widget>[
                    Icon(Icons.palette_outlined, size: 15, color: amber),
                    const SizedBox(width: 6),
                    const Expanded(
                      child: Text(
                        'Visual Theme & Color Palette',
                        style: TextStyle(
                          color: StudioTokens.textPrimary,
                          fontSize: 12.5,
                          fontWeight: FontWeight.w700,
                        ),
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 8),
                Wrap(
                  spacing: 6,
                  runSpacing: 6,
                  children: StudioPalettes.all.map((StudioPalette p) {
                    final bool sel = p.id == activePalette;
                    return InkWell(
                      key: ValueKey<String>('onboarding_palette_${p.id.name}'),
                      onTap: () => ctrl?.setPaletteId(p.id),
                      borderRadius: BorderRadius.circular(8),
                      child: Container(
                        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                        decoration: BoxDecoration(
                          color: sel ? amber.withValues(alpha: 0.16) : StudioTokens.bgWindow,
                          borderRadius: BorderRadius.circular(8),
                          border: Border.all(color: sel ? amber : StudioTokens.borderGlass),
                        ),
                        child: Row(
                          mainAxisSize: MainAxisSize.min,
                          children: <Widget>[
                            Container(
                              width: 10,
                              height: 10,
                              decoration: BoxDecoration(shape: BoxShape.circle, color: p.accent),
                            ),
                            const SizedBox(width: 6),
                            Text(
                              p.name,
                              style: TextStyle(
                                color: StudioTokens.textPrimary,
                                fontSize: 11,
                                fontWeight: sel ? FontWeight.w700 : FontWeight.w500,
                              ),
                            ),
                          ],
                        ),
                      ),
                    );
                  }).toList(growable: false),
                ),
              ],
            ),
          ),
        ],
      ],
    );
  }

  Widget _buildEnginesStep(bool isMicro, Color amber) {
    return Column(
      key: const ValueKey<String>('onboarding_step_engines'),
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Text(
          'Local Rust & AI Engines',
          textAlign: TextAlign.center,
          style: TextStyle(
            color: StudioTokens.textPrimary,
            fontSize: isMicro ? 13 : 17,
            fontWeight: FontWeight.w800,
          ),
        ),
        const SizedBox(height: 10),
        _featureTile(
          Icons.memory_rounded,
          'Zero-GPL Rust Core (34 Crates)',
          'Native Apache-2.0 GPU shader, audio DSP, and MP4/WebM muxer ready.',
          isMicro,
          StudioTokens.accentMint,
        ),
        _featureTile(
          Icons.mic_rounded,
          'Local Whisper ASR',
          'Word-level offline transcription with Hinglish & 12-language support.',
          isMicro,
          amber,
        ),
      ],
    );
  }

  Widget _buildPacksStep(bool isMicro, Color amber) {
    return Column(
      key: const ValueKey<String>('onboarding_step_packs'),
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Text(
          'Offline Emoji & Style Packs',
          textAlign: TextAlign.center,
          style: TextStyle(
            color: StudioTokens.textPrimary,
            fontSize: isMicro ? 13 : 17,
            fontWeight: FontWeight.w800,
          ),
        ),
        const SizedBox(height: 10),
        _featureTile(
          Icons.emoji_emotions_outlined,
          '5 Optional Emoji Packs',
          'Google Noto 3D/Flat, Microsoft Fluent 3D/Flat & OpenMoji Color.',
          isMicro,
          amber,
        ),
        _featureTile(
          Icons.font_download_outlined,
          '141 Kinetic Caption Styles',
          'Hormozi Gold, Beast Impact, Neon Cyber, Karaoke Pill & more pre-loaded.',
          isMicro,
          StudioTokens.accentCyan,
        ),
      ],
    );
  }

  Widget _buildReadyStep(bool isMicro, Color amber) {
    return Column(
      key: const ValueKey<String>('onboarding_step_ready'),
      children: <Widget>[
        Icon(Icons.check_circle_rounded, color: StudioTokens.accentMint, size: isMicro ? 32 : 48),
        const SizedBox(height: 10),
        Text(
          "You're Ready to Roll!",
          textAlign: TextAlign.center,
          style: TextStyle(
            color: StudioTokens.textPrimary,
            fontSize: isMicro ? 14 : 18,
            fontWeight: FontWeight.w800,
          ),
        ),
        const SizedBox(height: 6),
        Text(
          'Local SQLite WAL storage, 141 kinetic presets, and offline exports are ready.',
          textAlign: TextAlign.center,
          style: TextStyle(color: StudioTokens.textSecondary, fontSize: isMicro ? 10 : 12),
        ),
      ],
    );
  }

  Widget _buildFooterActions(bool isMicro, Color amber, Color amberInk) {
    final bool isLast = _step == _stepTitles.length - 1;
    return Row(
      children: <Widget>[
        if (_step > 0) ...<Widget>[
          OutlinedButton(
            key: const ValueKey<String>('onboarding_back_btn'),
            onPressed: () => setState(() => _step -= 1),
            child: const Text('Back'),
          ),
          const SizedBox(width: 8),
        ],
        Expanded(
          child: SizedBox(
            height: isMicro ? 34 : 42,
            child: ElevatedButton.icon(
              key: ValueKey<String>(isLast ? 'onboarding_launch_btn' : 'onboarding_next_btn'),
              style: ElevatedButton.styleFrom(
                backgroundColor: amber,
                foregroundColor: amberInk,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10)),
                elevation: 0,
              ),
              onPressed: () {
                if (isLast) {
                  widget.onComplete();
                } else {
                  setState(() => _step += 1);
                }
              },
              icon: Icon(
                isLast ? Icons.rocket_launch_rounded : Icons.arrow_forward_rounded,
                size: isMicro ? 14 : 16,
              ),
              label: Text(
                _step == 0 ? 'Get Started' : (isLast ? 'Launch CapStudio' : 'Continue'),
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(fontSize: isMicro ? 11 : 13, fontWeight: FontWeight.w800),
              ),
            ),
          ),
        ),
      ],
    );
  }
}
