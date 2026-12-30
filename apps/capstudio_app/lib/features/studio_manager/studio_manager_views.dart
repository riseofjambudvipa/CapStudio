// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'studio_manager_collab_views.dart';
import 'studio_manager_controller.dart';

export 'studio_manager_collab_views.dart';

/// View 1: Onboarding & Asset Recovery checklist with health score.
class OnboardingRecoveryView extends StatelessWidget {
  const OnboardingRecoveryView({
    super.key,
    required this.controller,
    required this.isMicro,
  });

  final StudioManagerController controller;
  final bool isMicro;

  Color _color(OnboardingStepStatus s) => switch (s) {
    OnboardingStepStatus.completed => const Color(0xFF1B8A5A),
    OnboardingStepStatus.needsRecovery => const Color(0xFFD93025),
    OnboardingStepStatus.pending => const Color(0xFFB06000),
  };

  String _label(OnboardingStepStatus s) => switch (s) {
    OnboardingStepStatus.completed => 'Done',
    OnboardingStepStatus.needsRecovery => 'Recover',
    OnboardingStepStatus.pending => 'Pending',
  };

  @override
  Widget build(BuildContext context) {
    final int score = controller.onboardingHealthScore;
    final int missing = controller.missingAssetCount;
    final double pad = isMicro ? 6 : 12;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Card(
          key: const Key('onboarding_health_card'),
          child: Padding(
            padding: EdgeInsets.all(pad),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                Wrap(
                  spacing: 6,
                  runSpacing: 4,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  children: <Widget>[
                    Text(
                      'Health: $score%',
                      key: const Key('onboarding_health_score'),
                      style: TextStyle(
                        fontSize: isMicro ? 12 : 16,
                        fontWeight: FontWeight.w700,
                      ),
                    ),
                    StudioStatusBadge(
                      label: controller.isOnboardingComplete
                          ? 'Ready'
                          : '$missing Missing',
                      color: controller.isOnboardingComplete
                          ? const Color(0xFF1B8A5A)
                          : const Color(0xFFB06000),
                      isMicro: isMicro,
                    ),
                  ],
                ),
                const SizedBox(height: 6),
                LinearProgressIndicator(value: score / 100.0),
                if (missing > 0) ...<Widget>[
                  const SizedBox(height: 8),
                  Align(
                    alignment: AlignmentDirectional.centerStart,
                    child: FilledButton(
                      key: const Key('onboarding_recover_btn'),
                      onPressed: controller.recoverMissingAssets,
                      child: Text(isMicro ? 'Recover' : 'Recover Assets'),
                    ),
                  ),
                ],
              ],
            ),
          ),
        ),
        const SizedBox(height: 8),
        for (final OnboardingStep step in controller.onboardingSteps)
          Card(
            key: Key('onboarding_step_${step.id}'),
            margin: const EdgeInsets.only(bottom: 8),
            child: Padding(
              padding: EdgeInsets.all(pad),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  Wrap(
                    spacing: 6,
                    runSpacing: 4,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: <Widget>[
                      Text(
                        step.title,
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          fontSize: isMicro ? 11 : 14,
                          fontWeight: FontWeight.w600,
                        ),
                      ),
                      StudioStatusBadge(
                        label: _label(step.status),
                        color: _color(step.status),
                        isMicro: isMicro,
                      ),
                    ],
                  ),
                  const SizedBox(height: 4),
                  Text(
                    step.description,
                    maxLines: isMicro ? 3 : 2,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(fontSize: isMicro ? 10 : 12),
                  ),
                  const SizedBox(height: 6),
                  Align(
                    alignment: AlignmentDirectional.centerStart,
                    child: OutlinedButton(
                      key: Key('onboarding_toggle_${step.id}'),
                      onPressed: () =>
                          step.status == OnboardingStepStatus.completed
                          ? controller.resetOnboardingStep(step.id)
                          : controller.completeOnboardingStep(step.id),
                      child: Text(
                        step.status == OnboardingStepStatus.completed
                            ? 'Reset'
                            : 'Complete',
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
      ],
    );
  }
}

/// View 2: Downloadable Emoji/Whisper/SFX Pack Manager with SHA-256 & budgets.
class DownloadablePacksView extends StatefulWidget {
  const DownloadablePacksView({
    super.key,
    required this.controller,
    required this.isMicro,
  });

  final StudioManagerController controller;
  final bool isMicro;

  @override
  State<DownloadablePacksView> createState() => _DownloadablePacksViewState();
}

class _DownloadablePacksViewState extends State<DownloadablePacksView> {
  PackCategory? _selectedCategory;

  Color _color(PackInstallStatus s) => switch (s) {
    PackInstallStatus.installed => const Color(0xFF1B8A5A),
    PackInstallStatus.tampered => const Color(0xFFD93025),
    PackInstallStatus.budgetExceeded => const Color(0xFFB06000),
    PackInstallStatus.notInstalled => const Color(0xFF5F6368),
  };

  @override
  Widget build(BuildContext context) {
    final StudioManagerController ctrl = widget.controller;
    final bool isMicro = widget.isMicro;
    final double pad = isMicro ? 6 : 12;
    final List<DownloadablePack> filtered = _selectedCategory == null
        ? ctrl.packs
        : ctrl.packs
              .where((DownloadablePack p) => p.category == _selectedCategory)
              .toList();

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Card(
          key: const Key('packs_budget_summary'),
          child: Padding(
            padding: EdgeInsets.all(pad),
            child: Wrap(
              spacing: 8,
              runSpacing: 4,
              children: <Widget>[
                Text(
                  'RAM Limit: ${ctrl.availableRamMb} MB',
                  style: TextStyle(
                    fontSize: isMicro ? 10 : 12,
                    fontWeight: FontWeight.w600,
                  ),
                ),
                Text(
                  'Disk: ${ctrl.usedDiskMb}/${ctrl.availableDiskMb} MB',
                  style: TextStyle(
                    fontSize: isMicro ? 10 : 12,
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 6),
        Wrap(
          spacing: 6,
          runSpacing: 4,
          children: <Widget>[
            FilterChip(
              key: const Key('pack_filter_all'),
              label: Text(isMicro ? 'All' : 'All Packs'),
              selected: _selectedCategory == null,
              onSelected: (_) => setState(() => _selectedCategory = null),
            ),
            for (final PackCategory cat in PackCategory.values)
              FilterChip(
                key: Key('pack_filter_${cat.name}'),
                label: Text(cat.label),
                selected: _selectedCategory == cat,
                onSelected: (_) => setState(() => _selectedCategory = cat),
              ),
          ],
        ),
        const SizedBox(height: 8),
        for (final DownloadablePack pack in filtered)
          Card(
            key: Key('pack_card_${pack.id}'),
            margin: const EdgeInsets.only(bottom: 8),
            child: Padding(
              padding: EdgeInsets.all(pad),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  Wrap(
                    spacing: 6,
                    runSpacing: 4,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: <Widget>[
                      Text(
                        pack.name,
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          fontSize: isMicro ? 11 : 14,
                          fontWeight: FontWeight.w600,
                        ),
                      ),
                      StudioStatusBadge(
                        label: pack.status.label,
                        color: _color(pack.status),
                        isMicro: isMicro,
                      ),
                    ],
                  ),
                  const SizedBox(height: 4),
                  Text(
                    '${pack.archiveName} · ${pack.sizeMb} MB · RAM ${pack.ramRequiredMb} MB',
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(fontSize: isMicro ? 9 : 11),
                  ),
                  if (pack.lastError != null) ...<Widget>[
                    const SizedBox(height: 4),
                    Text(
                      pack.lastError!,
                      key: Key('pack_error_${pack.id}'),
                      style: TextStyle(
                        fontSize: isMicro ? 9 : 11,
                        color: const Color(0xFFD93025),
                      ),
                    ),
                  ],
                  const SizedBox(height: 6),
                  Align(
                    alignment: AlignmentDirectional.centerStart,
                    child: pack.status == PackInstallStatus.installed
                        ? OutlinedButton(
                            key: Key('pack_action_${pack.id}'),
                            onPressed: () => ctrl.removePack(pack.id),
                            child: const Text('Remove'),
                          )
                        : FilledButton(
                            key: Key('pack_action_${pack.id}'),
                            onPressed: () => ctrl.verifyAndInstallPack(pack.id),
                            child: const Text('Install'),
                          ),
                  ),
                ],
              ),
            ),
          ),
      ],
    );
  }
}
