// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'studio_manager_controller.dart';
import 'studio_manager_pack_downloads.dart';

/// Opens the official UHD Emoji Pack Manager dialog.
Future<void> showEmojiPackManagerDialog(
  BuildContext context, {
  required StudioManagerController controller,
}) => showDialog<void>(
  context: context,
  builder: (_) => EmojiPackManagerDialog(controller: controller),
);

/// Clean-room dialog for browsing, filtering, installing, cancelling, and
/// removing the 5 official `emoji-pack-v1.0` packs.
class EmojiPackManagerDialog extends StatefulWidget {
  const EmojiPackManagerDialog({
    required this.controller,
    this.coordinator,
    super.key = const Key('emoji_pack_manager_dialog'),
  });

  final StudioManagerController controller;
  final EmojiPackDownloadCoordinator? coordinator;

  @override
  State<EmojiPackManagerDialog> createState() => _EmojiPackManagerDialogState();
}

class _EmojiPackManagerDialogState extends State<EmojiPackManagerDialog> {
  late final EmojiPackDownloadCoordinator _coordinator;
  late final bool _ownsCoordinator;
  EmojiPackFilter _filter = EmojiPackFilter.all;

  @override
  void initState() {
    super.initState();
    _ownsCoordinator = widget.coordinator == null;
    _coordinator = widget.coordinator ??
        EmojiPackDownloadCoordinator(controller: widget.controller);
  }

  @override
  void dispose() {
    if (_ownsCoordinator) _coordinator.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Dialog(
      insetPadding: const EdgeInsets.all(8),
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 620),
        child: ListenableBuilder(
          listenable: _coordinator,
          builder: (context, _) {
            final allCount = _coordinator.emojiPacks.length;
            final visible = _coordinator.filteredPacks(_filter);
            final usedDisk = widget.controller.usedDiskMb;
            final totalDisk = widget.controller.availableDiskMb;
            final diskRatio =
                totalDisk > 0 ? (usedDisk / totalDisk).clamp(0.0, 1.0) : 0.0;

            return SingleChildScrollView(
              padding: const EdgeInsets.all(12),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  _buildHeader(theme),
                  const SizedBox(height: 8),
                  _buildBudgetBar(theme, usedDisk, totalDisk, diskRatio),
                  const SizedBox(height: 8),
                  _buildFilterChips(allCount),
                  const SizedBox(height: 8),
                  for (final pack in visible) ...[
                    _EmojiPackCard(
                      pack: pack,
                      progress: _coordinator.progressFor(pack.id),
                      onInstall: () => _coordinator.installPack(pack.id),
                      onCancel: () => _coordinator.cancelPack(pack.id),
                      onRemove: () => _coordinator.removePack(pack.id),
                    ),
                    const SizedBox(height: 8),
                  ],
                ],
              ),
            );
          },
        ),
      ),
    );
  }

  Widget _buildHeader(ThemeData theme) => Wrap(
    alignment: WrapAlignment.spaceBetween,
    crossAxisAlignment: WrapCrossAlignment.center,
    spacing: 8,
    runSpacing: 4,
    children: [
      Text(
        'Emoji Pack Manager',
        style: theme.textTheme.titleMedium?.copyWith(fontWeight: FontWeight.w700),
      ),
      Tooltip(
        message: kEmojiPackReleaseBaseUrl,
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
          decoration: BoxDecoration(color: theme.colorScheme.secondaryContainer, borderRadius: BorderRadius.circular(6)),
          child: Text('emoji-pack-v1.0', style: theme.textTheme.labelSmall?.copyWith(color: theme.colorScheme.onSecondaryContainer, fontWeight: FontWeight.w600)),
        ),
      ),
      IconButton(
        tooltip: 'Close',
        onPressed: () => Navigator.of(context).maybePop(),
        icon: const Icon(Icons.close, size: 18),
        constraints: const BoxConstraints(),
        padding: const EdgeInsets.all(4),
      ),
    ],
  );

  Widget _buildBudgetBar(ThemeData theme, int usedDisk, int totalDisk, double ratio) => Container(
    padding: const EdgeInsets.all(8),
    decoration: BoxDecoration(color: theme.colorScheme.surfaceContainerHighest.withValues(alpha: 0.5), borderRadius: BorderRadius.circular(8)),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Wrap(
          alignment: WrapAlignment.spaceBetween,
          spacing: 8,
          runSpacing: 2,
          children: [
            Text('Disk: $usedDisk / $totalDisk MB', style: theme.textTheme.labelSmall),
            Text('RAM: ${widget.controller.availableRamMb} MB', style: theme.textTheme.labelSmall),
          ],
        ),
        const SizedBox(height: 6),
        LinearProgressIndicator(value: ratio, minHeight: 6),
      ],
    ),
  );

  Widget _buildFilterChips(int allCount) => Wrap(
    spacing: 6,
    runSpacing: 6,
    children: [
      ChoiceChip(
        label: Text('All ($allCount)'),
        selected: _filter == EmojiPackFilter.all,
        onSelected: (_) => setState(() => _filter = EmojiPackFilter.all),
      ),
      ChoiceChip(
        label: Text('Static (${_coordinator.staticCount})'),
        selected: _filter == EmojiPackFilter.staticOnly,
        onSelected: (_) => setState(() => _filter = EmojiPackFilter.staticOnly),
      ),
      ChoiceChip(
        label: Text('Animated (${_coordinator.animatedCount})'),
        selected: _filter == EmojiPackFilter.animatedOnly,
        onSelected: (_) => setState(() => _filter = EmojiPackFilter.animatedOnly),
      ),
    ],
  );
}

class _EmojiPackCard extends StatelessWidget {
  const _EmojiPackCard({
    required this.pack,
    required this.progress,
    required this.onInstall,
    required this.onCancel,
    required this.onRemove,
  });

  final DownloadablePack pack;
  final PackTransferProgress progress;
  final VoidCallback onInstall;
  final VoidCallback onCancel;
  final VoidCallback onRemove;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isAnimated = EmojiPackDownloadCoordinator.isAnimatedPack(pack);
    final isInstalled = pack.status == PackInstallStatus.installed;
    final errorText = progress.phase == PackTransferPhase.failed
        ? (progress.errorMessage ?? pack.lastError)
        : pack.lastError;

    return Card(
      margin: EdgeInsets.zero,
      child: Padding(
        padding: const EdgeInsets.all(10),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(pack.name, style: theme.textTheme.bodyMedium?.copyWith(fontWeight: FontWeight.w600)),
            const SizedBox(height: 4),
            Wrap(
              spacing: 6,
              runSpacing: 4,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                Text('${pack.sizeMb} MB', style: theme.textTheme.labelSmall),
                Chip(
                  label: Text(isAnimated ? 'Animated' : 'Static'),
                  visualDensity: VisualDensity.compact,
                  materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
                  padding: EdgeInsets.zero,
                  labelStyle: theme.textTheme.labelSmall,
                ),
              ],
            ),
            const SizedBox(height: 8),
            if (progress.isActive) ...[
              LinearProgressIndicator(value: progress.progress01),
              const SizedBox(height: 4),
              Wrap(
                alignment: WrapAlignment.spaceBetween,
                crossAxisAlignment: WrapCrossAlignment.center,
                spacing: 8,
                runSpacing: 4,
                children: [
                  Text(
                    '${progress.phase.name} ${(progress.progress01 * 100).round()}% (${progress.etaSeconds}s)',
                    style: theme.textTheme.labelSmall,
                  ),
                  TextButton(onPressed: onCancel, child: const Text('Cancel')),
                ],
              ),
            ] else if (isInstalled)
              Wrap(
                alignment: WrapAlignment.spaceBetween,
                crossAxisAlignment: WrapCrossAlignment.center,
                spacing: 8,
                runSpacing: 4,
                children: [
                  const Text('INSTALLED', style: TextStyle(color: Colors.green, fontWeight: FontWeight.w700, fontSize: 12)),
                  TextButton(key: Key('emoji_pack_remove_${pack.id}'), onPressed: onRemove, child: const Text('REMOVE')),
                ],
              )
            else
              Wrap(
                alignment: WrapAlignment.spaceBetween,
                crossAxisAlignment: WrapCrossAlignment.center,
                spacing: 8,
                runSpacing: 4,
                children: [
                  if (errorText != null)
                    Text(errorText, style: TextStyle(color: theme.colorScheme.error, fontSize: 11))
                  else if (progress.phase == PackTransferPhase.cancelled)
                    Text('Cancelled', style: theme.textTheme.labelSmall),
                  FilledButton(key: Key('emoji_pack_install_${pack.id}'), onPressed: onInstall, child: const Text('INSTALL')),
                ],
              ),
          ],
        ),
      ),
    );
  }
}
