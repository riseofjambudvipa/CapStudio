import 'dart:async';
import 'dart:io';
import 'dart:math' as math;
import 'package:flutter/foundation.dart' show kIsWeb, kDebugMode;
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_animate/flutter_animate.dart';
import 'package:go_router/go_router.dart';

import '../../../../app/theme.dart';
import '../../../../app/theme_provider.dart';
import '../../../../core/settings/settings_service.dart';
import '../../../../core/assets/asset_path_service.dart';
import '../../../../core/assets/asset_verification_service.dart';
import '../../../../core/logger/logger_service.dart';
import '../../../../core/utils/platform_utils.dart';
import 'onboarding/tools_setup_step.dart';
import 'onboarding/assets_folder_step.dart';
import 'onboarding/packs_download_step.dart';
import '../../../../l10n/app_localizations.dart';

class OnboardingScreen extends ConsumerStatefulWidget {
  const OnboardingScreen({super.key});

  @override
  ConsumerState<OnboardingScreen> createState() => _OnboardingScreenState();
}

class _OnboardingScreenState extends ConsumerState<OnboardingScreen> {
  int _currentStep = 0;

  Future<void> _completeOnboarding() async {
    await SettingsService.instance.setOnboardingComplete();
    if (mounted) {
      context.go('/');
    }
  }

  String _getPlatformBadge() {
    if (kIsWeb) return 'Web Studio';
    if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) return 'Mobile Studio';
    if (!kIsWeb && Platform.isWindows) return 'Windows Desktop';
    if (!kIsWeb && Platform.isMacOS) return 'macOS Desktop';
    if (!kIsWeb && Platform.isLinux) return 'Linux Desktop';
    return 'Desktop Edition';
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final screenWidth = MediaQuery.of(context).size.width;
    final isMobile = screenWidth < 600;

    return Scaffold(
      backgroundColor: AppTheme.background,
      body: SafeArea(
        child: LayoutBuilder(
          builder: (context, constraints) {
              return SingleChildScrollView(
                padding: EdgeInsets.symmetric(
                  horizontal: isMobile ? 12.0 : 24.0,
                  vertical: isMobile ? 14.0 : 24.0,
                ),
                child: ConstrainedBox(
                  constraints: BoxConstraints(
                    minHeight: math.max(0.0, constraints.maxHeight - (isMobile ? 28.0 : 48.0)),
                  ),
                  child: Center(
                    child: Container(
                      constraints: const BoxConstraints(maxWidth: 640),
                      padding: EdgeInsets.all(isMobile ? 16.0 : 28.0),
                      decoration: AppTheme.glassDecoration(
                        color: AppTheme.cardBg.withValues(alpha: 0.88),
                        borderRadius: 20,
                        borderOpacity: 0.12,
                      ),
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                    // Logo Header
                    Row(
                      mainAxisAlignment: MainAxisAlignment.center,
                      children: [
                        Container(
                          padding: const EdgeInsets.all(8),
                          decoration: BoxDecoration(
                            color: AppTheme.accentOrange.withValues(alpha: 0.15),
                            borderRadius: BorderRadius.circular(12),
                            border: Border.all(
                              color: AppTheme.accentOrange.withValues(alpha: 0.3),
                              width: 1,
                            ),
                          ),
                          child: Icon(Icons.movie_creation_rounded, size: 28, color: AppTheme.accentOrange),
                        ),
                        const SizedBox(width: 12),
                        Flexible(
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              Row(
                                mainAxisSize: MainAxisSize.min,
                                children: [
                                  Flexible(
                                    child: Text(
                                      'CapStudio',
                                      maxLines: 1,
                                      overflow: TextOverflow.ellipsis,
                                      style: theme.textTheme.headlineSmall?.copyWith(
                                        fontWeight: FontWeight.w900,
                                        fontSize: isMobile ? 20 : 24,
                                        color: AppTheme.primaryText,
                                        letterSpacing: 1.2,
                                      ),
                                    ),
                                  ),
                                  const SizedBox(width: 8),
                                  Container(
                                    padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                                    decoration: BoxDecoration(
                                      color: AppTheme.accentOrange.withValues(alpha: 0.12),
                                      borderRadius: BorderRadius.circular(6),
                                      border: Border.all(
                                        color: AppTheme.accentOrange.withValues(alpha: 0.25),
                                        width: 1,
                                      ),
                                    ),
                                    child: Text(
                                      _getPlatformBadge(),
                                      style: TextStyle(
                                        fontSize: 9,
                                        fontWeight: FontWeight.bold,
                                        color: AppTheme.accentOrange,
                                        letterSpacing: 0.5,
                                      ),
                                    ),
                                  ),
                                ],
                              ),
                            const SizedBox(height: 2),
                            Text(
                              AppLocalizations.of(context)?.onboardingAppTagline ?? '100% Offline Local AI Caption Editor',
                              style: theme.textTheme.bodySmall?.copyWith(
                                color: AppTheme.secondaryText,
                                fontSize: isMobile ? 10 : 11,
                              ),
                              maxLines: 2,
                            ),
                          ],
                        ),
                      ),
                    ],
                  ).animate().fade(duration: 400.ms).slideY(begin: -0.15),
                  const SizedBox(height: 20),

                  // Step Breadcrumbs
                  _buildStepIndicator(),

                  // Onboarding Steps
                  if (_currentStep == 0)
                    _buildStepWelcome(theme)
                  else if (_currentStep == 1)
                    ToolsSetupStep(
                      onContinue: () => setState(() => _currentStep = kDebugMode ? 2 : 3),
                      onSkip: () => setState(() => _currentStep = kDebugMode ? 2 : 3),
                    )
                  else if (_currentStep == 2)
                    AssetsFolderStep(
                      onBack: () => setState(() => _currentStep = 1),
                      onContinue: () => setState(() => _currentStep = 3),
                    )
                  else if (_currentStep == 3)
                    PacksDownloadStep(
                      onBack: () => setState(() => _currentStep = (AssetPathService.instance.isMobile || isLinuxSandboxed || kIsWeb) ? 0 : (kDebugMode ? 2 : 1)),
                      onContinue: () async {
                        final messenger = ScaffoldMessenger.of(context);
                        final l10n = AppLocalizations.of(context);
                        try {
                          await ref.read(assetVerificationProvider.notifier).reVerify();
                        } catch (e) {
                          LoggerService.instance.log(LogLevel.error, 'OnboardingScreen', 'Asset verification failed: $e');
                          if (mounted) {
                            messenger.showSnackBar(
                              SnackBar(
                                content: Text(l10n?.assetVerificationFailed ??
                                    'Asset verification failed. Please ensure assets downloaded properly.'),
                                backgroundColor: AppTheme.accentRed,
                              ),
                            );
                          }
                          return;
                        }
                        if (mounted) {
                          setState(() => _currentStep = 4);
                        }
                      },
                    )
                  else if (_currentStep == 4)
                    _buildStepComplete(theme),
                ],
              ),
            ),
          ),
        ),
      );
            },
          ),
        ),
      );
  }

  Widget _buildStepIndicator() {
    final List<(String, int)> steps;
    if (kIsWeb) {
      steps = const [('Welcome', 0), ('Ready', 4)];
    } else if (AssetPathService.instance.isMobile || isLinuxSandboxed) {
      steps = const [('Welcome', 0), ('Content', 3), ('Ready', 4)];
    } else if (!kDebugMode) {
      // In release: assets folder defaults to AppDirs.assets without prompting user
      steps = const [
        ('Welcome', 0),
        ('Engines', 1),
        ('Content', 3),
        ('Ready', 4),
      ];
    } else {
      // In development profile: allow custom storage folder selection
      steps = const [
        ('Welcome', 0),
        ('Engines', 1),
        ('Storage', 2),
        ('Content', 3),
        ('Ready', 4),
      ];
    }

    final screenWidth = MediaQuery.of(context).size.width;
    final isCompact = screenWidth < 450;

    return Container(
      margin: const EdgeInsets.only(bottom: 24),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.center,
        children: List.generate(steps.length, (index) {
          final targetStep = steps[index].$2;
          final isCompleted = _currentStep > targetStep;
          final isCurrent = _currentStep == targetStep;
          return Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Container(
                width: isCurrent ? (isCompact ? 22 : 24) : (isCompact ? 16 : 18),
                height: isCompact ? 16 : 18,
                alignment: Alignment.center,
                decoration: BoxDecoration(
                  color: isCurrent
                      ? AppTheme.accentOrange
                      : (isCompleted ? AppTheme.accentGreen.withValues(alpha: 0.2) : AppTheme.cardBg),
                  borderRadius: BorderRadius.circular(9),
                  border: Border.all(
                    color: isCurrent
                        ? AppTheme.accentOrange
                        : (isCompleted ? AppTheme.accentGreen : AppTheme.borderGlass),
                    width: 1,
                  ),
                ),
                child: isCompleted
                    ? Icon(Icons.check, size: isCompact ? 9 : 11, color: AppTheme.accentGreen)
                    : Text(
                        '${index + 1}',
                        style: TextStyle(
                          fontSize: isCompact ? 8 : 9,
                          fontWeight: FontWeight.bold,
                          color: isCurrent ? AppTheme.onAccentText : AppTheme.secondaryText,
                        ),
                      ),
              ),
              if (index < steps.length - 1)
                Container(
                  width: isCompact ? 10 : 14,
                  height: 2,
                  margin: EdgeInsets.symmetric(horizontal: isCompact ? 2 : 3),
                  color: isCompleted ? AppTheme.accentGreen.withValues(alpha: 0.4) : AppTheme.borderGlass,
                ),
            ],
          );
        }),
      ),
    );
  }

  Widget _buildStepWelcome(ThemeData theme) {
    final l10n = AppLocalizations.of(context);
    final screenHeight = MediaQuery.of(context).size.height;
    final isCompact = screenHeight < 700;

    return Column(
      key: const ValueKey('step_welcome'),
      children: [
        Text(
          l10n?.welcomeTitle ?? 'Welcome to CapStudio',
          style: theme.textTheme.titleMedium?.copyWith(
            fontWeight: FontWeight.bold,
            color: AppTheme.primaryText,
            fontSize: isCompact ? 15 : 16,
          ),
        ),
        SizedBox(height: isCompact ? 10 : 16),
        _buildFeatureCard(
          Icons.security_rounded,
          l10n?.onboardingFeaturePrivacy ?? '100% Privacy & Local AI',
          l10n?.onboardingFeaturePrivacyDesc ?? 'Your files never leave your device. All AI models run locally.',
          isCompact: isCompact,
        ),
        _buildFeatureCard(
          Icons.speed_rounded,
          l10n?.onboardingFeatureGpu ?? 'GPU Accelerated Playback',
          l10n?.onboardingFeatureGpuDesc ?? 'High performance video editing using hardware decoding.',
          isCompact: isCompact,
        ),
        _buildFeatureCard(
          Icons.auto_awesome_rounded,
          l10n?.onboardingFeatureAssets ?? 'Offline Sidecar Assets',
          l10n?.onboardingFeatureAssetsDesc ?? 'Download rich emoji packs once and run completely offline.',
          isCompact: isCompact,
        ),
        SizedBox(height: isCompact ? 10 : 16),
        _buildThemeSelectionCard(isCompact: isCompact),
        SizedBox(height: isCompact ? 14 : 20),
        SizedBox(
          width: double.infinity,
          child: ElevatedButton.icon(
            onPressed: () {
              setState(() {
                if (kIsWeb) {
                  _currentStep = 4;
                } else if (AssetPathService.instance.isMobile) {
                  _currentStep = 3;
                } else if (isLinuxSandboxed) {
                  _currentStep = 3;
                } else {
                  _currentStep = 1;
                }
              });
            },
            icon: const Icon(Icons.arrow_forward_rounded, size: 18),
            label: Text(l10n?.btnGetStarted ?? 'Get Started', style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 14)),
            style: ElevatedButton.styleFrom(
              backgroundColor: AppTheme.accentOrange,
              foregroundColor: AppTheme.onAccentText,
              padding: EdgeInsets.symmetric(horizontal: 24, vertical: isCompact ? 11 : 14),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10)),
              elevation: 2,
            ),
          ),
        ),
      ],
    ).animate().fade(duration: 300.ms);
  }

  Widget _buildThemeSelectionCard({bool isCompact = false}) {
    final themeData = ref.watch(themeProvider);
    final isDark = themeData.isDark;
    final activePalette = themeData.activePalette;

    return Container(
      margin: EdgeInsets.only(bottom: isCompact ? 8 : 12),
      padding: EdgeInsets.all(isCompact ? 10 : 14),
      decoration: AppTheme.glassDecoration(
        color: AppTheme.cardBgElevated.withValues(alpha: 0.35),
        borderRadius: 12,
        borderOpacity: 0.08,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.palette_outlined, size: 16, color: AppTheme.accentOrange),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'Visual Theme & Color Palette',
                  style: TextStyle(
                    fontSize: isCompact ? 12 : 13,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.primaryText,
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 10),
          // Mode Switcher (Light / Dark)
          Row(
            children: [
              Expanded(
                child: InkWell(
                  onTap: () {
                    if (!isDark) return;
                    ref.read(themeProvider.notifier).setDarkMode(false);
                  },
                  borderRadius: BorderRadius.circular(8),
                  child: AnimatedContainer(
                    duration: const Duration(milliseconds: 200),
                    padding: const EdgeInsets.symmetric(vertical: 8),
                    decoration: AppTheme.glassDecoration(
                      color: !isDark
                          ? AppTheme.accentPrimary.withValues(alpha: 0.15)
                          : AppTheme.cardBg,
                      borderRadius: 8,
                      borderOpacity: !isDark ? 0.35 : 0.06,
                    ),
                    child: Row(
                      mainAxisAlignment: MainAxisAlignment.center,
                      children: [
                        Icon(
                          Icons.wb_sunny_rounded,
                          size: 14,
                          color: !isDark ? AppTheme.accentPrimary : AppTheme.mutedText,
                        ),
                        const SizedBox(width: 6),
                        Text(
                          'Light Studio',
                          style: TextStyle(
                            fontSize: 11,
                            fontWeight: FontWeight.bold,
                            color: !isDark ? AppTheme.primaryText : AppTheme.secondaryText,
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: InkWell(
                  onTap: () {
                    if (isDark) return;
                    ref.read(themeProvider.notifier).setDarkMode(true);
                  },
                  borderRadius: BorderRadius.circular(8),
                  child: AnimatedContainer(
                    duration: const Duration(milliseconds: 200),
                    padding: const EdgeInsets.symmetric(vertical: 8),
                    decoration: AppTheme.glassDecoration(
                      color: isDark
                          ? AppTheme.accentPrimary.withValues(alpha: 0.15)
                          : AppTheme.cardBg,
                      borderRadius: 8,
                      borderOpacity: isDark ? 0.35 : 0.06,
                    ),
                    child: Row(
                      mainAxisAlignment: MainAxisAlignment.center,
                      children: [
                        Icon(
                          Icons.nightlight_round,
                          size: 14,
                          color: isDark ? AppTheme.accentPrimary : AppTheme.mutedText,
                        ),
                        const SizedBox(width: 6),
                        Text(
                          'Dark Studio',
                          style: TextStyle(
                            fontSize: 11,
                            fontWeight: FontWeight.bold,
                            color: isDark ? AppTheme.primaryText : AppTheme.secondaryText,
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 10),
          // 6 Palettes Grid
          LayoutBuilder(
            builder: (context, constraints) {
              final crossAxisCount = constraints.maxWidth < 360 ? 2 : 3;
              return GridView.builder(
                shrinkWrap: true,
                physics: const NeverScrollableScrollPhysics(),
                itemCount: ThemePalette.values.length,
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(
                  crossAxisCount: crossAxisCount,
                  crossAxisSpacing: 6,
                  mainAxisSpacing: 6,
                  mainAxisExtent: 36,
                ),
                itemBuilder: (context, index) {
                  final p = ThemePalette.values[index];
                  final isSelected = activePalette == p;
                  final paletteData = AppThemeData.getThemeFor(palette: p, isDark: isDark);
                  final accent = paletteData.accentPrimary;
                  final secAccent = paletteData.accentSecondary;

                  return InkWell(
                    onTap: () => ref.read(themeProvider.notifier).setPalette(p),
                    borderRadius: BorderRadius.circular(8),
                    child: AnimatedContainer(
                      duration: const Duration(milliseconds: 200),
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 4),
                      decoration: AppTheme.glassDecoration(
                        color: isSelected
                            ? accent.withValues(alpha: 0.16)
                            : AppTheme.cardBg,
                        borderRadius: 8,
                        borderOpacity: isSelected ? 0.4 : 0.08,
                        glowColor: isSelected ? accent : null,
                        glowOpacity: isSelected ? 0.1 : 0.0,
                      ),
                      child: Row(
                        children: [
                          Container(
                            width: 10,
                            height: 10,
                            decoration: BoxDecoration(
                              gradient: LinearGradient(
                                colors: [accent, secAccent],
                                begin: Alignment.topLeft,
                                end: Alignment.bottomRight,
                              ),
                              shape: BoxShape.circle,
                              border: Border.all(
                                color: isSelected
                                    ? (isDark ? AppTheme.primaryText : accent)
                                    : AppTheme.transparent,
                                width: 1.2,
                              ),
                            ),
                          ),
                          const SizedBox(width: 6),
                          Expanded(
                            child: Text(
                              p.displayName,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: TextStyle(
                                fontSize: 10,
                                fontWeight: isSelected ? FontWeight.bold : FontWeight.w500,
                                color: isSelected ? AppTheme.primaryText : AppTheme.secondaryText,
                              ),
                            ),
                          ),
                        ],
                      ),
                    ),
                  );
                },
              );
            },
          ),
        ],
      ),
    );
  }

  Widget _buildStepComplete(ThemeData theme) {
    final l10n = AppLocalizations.of(context);
    final screenHeight = MediaQuery.of(context).size.height;
    final isCompact = screenHeight < 700;

    return Column(
      key: const ValueKey('step_complete'),
      children: [
        Container(
          padding: EdgeInsets.all(isCompact ? 12 : 16),
          decoration: BoxDecoration(
            color: AppTheme.accentGreen.withValues(alpha: 0.12),
            shape: BoxShape.circle,
            border: Border.all(
              color: AppTheme.accentGreen.withValues(alpha: 0.3),
              width: 1.5,
            ),
          ),
          child: Icon(Icons.check_circle_rounded, size: isCompact ? 42 : 52, color: AppTheme.accentGreen),
        ).animate().scale(delay: 100.ms, duration: 400.ms, curve: Curves.bounceOut),
        SizedBox(height: isCompact ? 10 : 16),
        Text(
          l10n?.onboardingReadyTitle ?? "You're Ready to Roll!",
          style: theme.textTheme.titleMedium?.copyWith(
            fontWeight: FontWeight.bold,
            color: AppTheme.primaryText,
            fontSize: isCompact ? 15 : 16,
          ),
        ),
        SizedBox(height: isCompact ? 8 : 12),
        Text(
          l10n?.onboardingConfigDetails ?? 'Configuration Details:',
          style: theme.textTheme.bodySmall?.copyWith(color: AppTheme.secondaryText, fontSize: 11),
        ),
        const SizedBox(height: 8),
        Container(
          width: double.infinity,
          padding: EdgeInsets.all(isCompact ? 10 : 14),
          decoration: AppTheme.glassDecoration(
            color: AppTheme.cardBg,
            borderRadius: 12,
            borderOpacity: 0.12,
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              if (kIsWeb) ...[
                _buildConfigBox(
                  icon: Icons.psychology_rounded,
                  label: 'Speech-to-Text Engine',
                  badge: 'TRANSFORMERS.JS',
                  badgeColor: AppTheme.accentCyan,
                  value: 'Transformers.js (ONNX Runtime Web / WebAssembly)',
                ),
                _buildConfigBox(
                  icon: Icons.movie_filter_rounded,
                  label: 'Video Subtitle Burning',
                  badge: 'FFMPEG.WASM',
                  badgeColor: AppTheme.accentOrange,
                  value: 'FFmpeg.wasm (SharedArrayBuffer Multi-Threaded)',
                ),
                _buildConfigBox(
                  icon: Icons.folder_special_rounded,
                  label: 'Virtual Storage Sandbox',
                  badge: 'INDEXEDDB',
                  badgeColor: AppTheme.accentGreen,
                  value: 'In-Browser Virtual Storage (/assets)',
                ),
              ] else if (AssetPathService.instance.isMobile) ...[
                _buildConfigBox(
                  icon: Icons.psychology_rounded,
                  label: 'Speech-to-Text Engine',
                  badge: 'EMBEDDED C++',
                  badgeColor: AppTheme.accentCyan,
                  value: 'whisper.cpp v1.7+ (Local On-Device FFI Engine)',
                ),
                _buildConfigBox(
                  icon: Icons.movie_filter_rounded,
                  label: 'Video Subtitle Burning',
                  badge: 'NATIVE 7.x',
                  badgeColor: AppTheme.accentOrange,
                  value: 'Static Multi-Threaded FFmpeg Video Pipeline',
                ),
                _buildConfigBox(
                  icon: Icons.folder_special_rounded,
                  label: l10n?.configLabelAssetsLocation ?? 'Assets Storage Location',
                  badge: 'SANDBOX STORAGE',
                  badgeColor: AppTheme.accentGreen,
                  value: AssetPathService.instance.assetsRoot,
                ),
              ] else ...[
                _buildConfigBox(
                  icon: Icons.psychology_rounded,
                  label: l10n?.configLabelWhisperCli ?? 'Whisper CLI Engine',
                  badge: (SettingsService.instance.whisperCliPath ?? '').isEmpty ? 'NATIVE FFI' : 'CUSTOM CLI',
                  badgeColor: AppTheme.accentCyan,
                  value: (SettingsService.instance.whisperCliPath ?? '').isEmpty
                      ? 'whisper.cpp Native Engine (Embedded Fallback)'
                      : SettingsService.instance.whisperCliPath!,
                ),
                _buildConfigBox(
                  icon: Icons.movie_filter_rounded,
                  label: l10n?.configLabelFfmpegCli ?? 'FFmpeg Video Pipeline',
                  badge: (SettingsService.instance.ffmpegCliPath ?? '').isEmpty ? 'SYSTEM / STATIC' : 'CUSTOM CLI',
                  badgeColor: AppTheme.accentOrange,
                  value: (SettingsService.instance.ffmpegCliPath ?? '').isEmpty
                      ? 'FFmpeg 7.x (Static Binary / System PATH Default)'
                      : SettingsService.instance.ffmpegCliPath!,
                ),
                _buildConfigBox(
                  icon: Icons.folder_special_rounded,
                  label: l10n?.configLabelAssetsLocation ?? 'Assets Storage Location',
                  badge: 'LOCAL DIRECTORY',
                  badgeColor: AppTheme.accentGreen,
                  value: AssetPathService.instance.assetsRoot,
                ),
              ],
              _buildConfigBox(
                icon: Icons.palette_outlined,
                label: 'Visual Theme & Appearance',
                badge: ref.watch(themeProvider).isDark ? 'DARK STUDIO' : 'LIGHT STUDIO',
                badgeColor: AppTheme.accentPrimary,
                value: '${ref.watch(themeProvider).activePalette.displayName} Palette',
              ),
            ],
          ),
        ),
        SizedBox(height: isCompact ? 16 : 24),
        SizedBox(
          width: double.infinity,
          child: ElevatedButton.icon(
            onPressed: _completeOnboarding,
            icon: const Icon(Icons.rocket_launch_rounded, size: 18),
            label: Text(l10n?.btnLaunchCapStudio ?? 'Launch CapStudio', style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 14)),
            style: ElevatedButton.styleFrom(
              backgroundColor: AppTheme.accentOrange,
              foregroundColor: AppTheme.onAccentText,
              padding: EdgeInsets.symmetric(horizontal: 24, vertical: isCompact ? 11 : 14),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10)),
              elevation: 2,
            ),
          ),
        ),
      ],
    ).animate().fade(duration: 300.ms);
  }

  Widget _buildFeatureCard(IconData icon, String title, String description, {bool isCompact = false}) {
    return Container(
      margin: EdgeInsets.only(bottom: isCompact ? 6 : 10),
      padding: EdgeInsets.symmetric(horizontal: 10, vertical: isCompact ? 8 : 12),
      decoration: AppTheme.glassDecoration(
        color: AppTheme.cardBgElevated.withValues(alpha: 0.35),
        borderRadius: 10,
        borderOpacity: 0.08,
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.center,
        children: [
          Container(
            padding: EdgeInsets.all(isCompact ? 6 : 8),
            decoration: BoxDecoration(
              color: AppTheme.accentOrange.withValues(alpha: 0.12),
              borderRadius: BorderRadius.circular(8),
            ),
            child: Icon(icon, size: isCompact ? 16 : 20, color: AppTheme.accentOrange),
          ),
          const SizedBox(width: 10),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  title,
                  style: TextStyle(
                    fontWeight: FontWeight.bold,
                    color: AppTheme.primaryText,
                    fontSize: isCompact ? 12 : 13,
                  ),
                ),
                SizedBox(height: isCompact ? 1 : 3),
                Text(
                  description,
                  style: TextStyle(
                    fontSize: isCompact ? 10 : 11,
                    color: AppTheme.secondaryText,
                    height: 1.25,
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildConfigBox({
    required IconData icon,
    required String label,
    required String badge,
    required Color badgeColor,
    required String value,
  }) {
    return Container(
      margin: const EdgeInsets.only(bottom: 10),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(icon, size: 14, color: badgeColor),
              const SizedBox(width: 6),
              Expanded(
                child: Text(
                  label,
                  style: TextStyle(
                    fontSize: 11,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.primaryText,
                  ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              const SizedBox(width: 6),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                decoration: BoxDecoration(
                  color: badgeColor.withValues(alpha: 0.12),
                  borderRadius: BorderRadius.circular(4),
                  border: Border.all(color: badgeColor.withValues(alpha: 0.35), width: 0.8),
                ),
                child: Text(
                  badge,
                  style: TextStyle(
                    fontSize: 8.5,
                    fontWeight: FontWeight.w900,
                    color: badgeColor,
                    letterSpacing: 0.5,
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Container(
            width: double.infinity,
            padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
            decoration: AppTheme.glassDecoration(
              color: AppTheme.cardBg.withValues(alpha: 0.25),
              borderRadius: 6,
              borderOpacity: 0.08,
            ).copyWith(
              border: Border.all(
                color: badgeColor.withValues(alpha: 0.4),
              ),
            ),
            child: Text(
              value,
              style: TextStyle(
                fontFamily: 'monospace',
                fontSize: 10.5,
                color: AppTheme.secondaryText,
                height: 1.35,
              ),
            ),
          ),
        ],
      ),
    );
  }
}
