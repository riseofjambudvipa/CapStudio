// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

part of 'studio_onboarding_wizard.dart';

extension _StudioOnboardingStepsX on _StudioOnboardingWizardState {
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
                            Flexible(
                              child: Text(
                                p.name,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: TextStyle(
                                  color: StudioTokens.textPrimary,
                                  fontSize: 11,
                                  fontWeight: sel ? FontWeight.w700 : FontWeight.w500,
                                ),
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

}
