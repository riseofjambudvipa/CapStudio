// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import '../../core/theme/studio_palettes.dart';
import '../settings/settings_controller.dart';

part 'studio_onboarding_steps.dart';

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
  void initState() {
    super.initState();
    widget.settingsController?.addListener(_onSettingsChanged);
  }

  @override
  void didUpdateWidget(covariant StudioOnboardingWizard oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.settingsController != widget.settingsController) {
      oldWidget.settingsController?.removeListener(_onSettingsChanged);
      widget.settingsController?.addListener(_onSettingsChanged);
    }
  }

  @override
  void dispose() {
    widget.settingsController?.removeListener(_onSettingsChanged);
    super.dispose();
  }

  void _onSettingsChanged() {
    if (mounted) setState(() {});
  }

  void _completeOnboarding() {
    widget.settingsController?.setOnboardingCompleted(true);
    widget.onComplete();
  }

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color amber = widget.settingsController?.palette.accent ?? StudioTokens.accentAmber;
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
      key: const ValueKey<String>('onboarding_step_indicator'),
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
        ] else if (!isMicro) ...<Widget>[
          TextButton(
            key: const ValueKey<String>('onboarding_skip_btn'),
            onPressed: _completeOnboarding,
            child: const Text('Skip'),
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
                  _completeOnboarding();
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
