import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../l10n/app_localizations.dart';
import '../../../../../app/theme_provider.dart';
import '../../../../../core/database/schemas/project.dart';
import '../../../../../core/utils/premium_blur_dialog.dart';

class DeleteConfirmDialog extends ConsumerWidget {
  final Project project;
  final VoidCallback onDelete;

  const DeleteConfirmDialog({
    super.key,
    required this.project,
    required this.onDelete,
  });

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = ref.watch(themeProvider);
    final mediaData = MediaQuery.of(context).copyWith(
      textScaler: MediaQuery.of(context).textScaler.clamp(
        minScaleFactor: 1.0,
        maxScaleFactor: 1.15,
      ),
    );
    final l10n = AppLocalizations.of(context);
    return MediaQuery(
      data: mediaData,
      child: PremiumBlurDialog(
        maxWidth: 400,
        glassColor: theme.cardBg.withValues(alpha: theme.isDark ? 0.90 : 0.96),
        borderOpacity: theme.isDark ? 0.2 : 0.1,
        glowColor: theme.accentRed,
        glowOpacity: theme.isDark ? 0.15 : 0.05,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Icon(Icons.warning_amber_rounded, color: theme.accentRed, size: 24),
                const SizedBox(width: 8),
                Flexible(
                  child: Text(
                    l10n?.deleteProjectTitle ?? 'Delete Project',
                    style: TextStyle(
                      fontWeight: FontWeight.w900,
                      fontSize: 16,
                      color: theme.primaryText,
                      letterSpacing: 0.5,
                    ),
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
            const SizedBox(height: 12),
            Text(
              l10n?.deleteProjectConfirm(project.name) ??
                  'Are you sure you want to permanently delete "${project.name}"? This action cannot be undone.',
              style: TextStyle(color: theme.secondaryText, height: 1.4, fontSize: 13),
            ),
            const SizedBox(height: 24),
            Wrap(
              alignment: WrapAlignment.end,
              spacing: 12,
              runSpacing: 8,
              children: [
                OutlinedButton(
                  style: OutlinedButton.styleFrom(
                    foregroundColor: theme.primaryText,
                    side: BorderSide(color: theme.borderGlass, width: 1.2),
                    padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                  ),
                  onPressed: () => Navigator.pop(context),
                  child: Text(
                    l10n?.btnCancel ?? 'CANCEL',
                    style: TextStyle(
                      color: theme.primaryText,
                      fontSize: 12,
                      fontWeight: FontWeight.bold,
                      letterSpacing: 0.5,
                    ),
                  ),
                ),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: theme.accentRed,
                    foregroundColor: theme.onAccentText,
                    padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                    elevation: 0,
                  ),
                  onPressed: () {
                    Navigator.pop(context);
                    onDelete();
                  },
                  child: Text(
                    l10n?.btnDelete ?? 'DELETE',
                    style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 12, letterSpacing: 0.5),
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
