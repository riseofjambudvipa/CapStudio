import 'dart:io' show Platform;
import 'dart:math' as math;
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import '../../../../app/theme.dart';
import '../../../../core/database/schemas/project.dart';
import '../../../../core/utils/premium_blur_dialog.dart';
import '../../../../core/video/transcript_ai_enrichment_service.dart';
import '../../../../l10n/app_localizations.dart';
import '../controllers/editor_controller.dart';

class EditorHeaderBar extends ConsumerWidget {
  final Project project;
  final bool isCompactWidth;
  final bool desktopSidebarOpen;
  final VoidCallback onToggleSidebar;
  final VoidCallback onSave;
  final VoidCallback onExport;
  final VoidCallback onBack;

  const EditorHeaderBar({
    super.key,
    required this.project,
    required this.isCompactWidth,
    required this.desktopSidebarOpen,
    required this.onToggleSidebar,
    required this.onSave,
    required this.onExport,
    required this.onBack,
  });

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final hasUnsavedChanges = ref.watch(editorProvider.select((s) => s.hasUnsavedChanges));
    final canUndo = ref.watch(editorProvider.select((s) => s.canUndo));
    final canRedo = ref.watch(editorProvider.select((s) => s.canRedo));
    final isPhonePlatform = !kIsWeb && (Platform.isAndroid || Platform.isIOS);
    final isLandscape = MediaQuery.of(context).orientation == Orientation.landscape;
    final effectiveHeight = isLandscape && isPhonePlatform
        ? 36.0
        : (isPhonePlatform ? 44.0 : (isCompactWidth ? 48.0 : 56.0));
    final effectivePaddingLeft = isLandscape && isPhonePlatform
        ? 4.0
        : (isPhonePlatform ? 6.0 : (isCompactWidth ? 8.0 : 16.0));
    final effectivePaddingRight = isLandscape && isPhonePlatform
        ? 4.0
        : (isPhonePlatform ? 6.0 : (isCompactWidth ? 8.0 : 10.0));

    return Container(
      width: double.infinity,
      height: effectiveHeight,
      padding: EdgeInsets.only(left: effectivePaddingLeft, right: effectivePaddingRight),
      decoration: AppTheme.glassDecoration(
          color: AppTheme.cardBg.withValues(alpha: 0.65),
          borderRadius: 0,
          borderOpacity: 0.0,
        ).copyWith(
        border: Border(
          bottom: BorderSide(
            color: AppTheme.borderGlass,
            width: 1,
          ),
        ),
      ),
      child: isPhonePlatform || isCompactWidth
          ? _buildMobileHeader(context, ref, l10n, hasUnsavedChanges, canUndo, canRedo)
          : _buildDesktopHeader(context, ref, l10n, hasUnsavedChanges, canUndo, canRedo),
    );
  }

  Future<void> _confirmBackAndLeave(BuildContext context, bool hasUnsavedChanges, AppLocalizations? l10n) async {
    if (hasUnsavedChanges) {
      final confirm = await showDialog<bool>(
        context: context,
        builder: (context) => PremiumBlurDialog(
          maxWidth: 400,
          glowColor: const Color(0xFFFF5C00),
          glowOpacity: 0.1,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                'Unsaved Changes',
                style: TextStyle(
                  fontSize: 16,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.primaryText,
                ),
              ),
              const SizedBox(height: 12),
              Text(
                'You have unsaved changes. Are you sure you want to return to the dashboard? Unsaved changes will be lost.',
                style: TextStyle(color: AppTheme.secondaryText, fontSize: 13),
              ),
              const SizedBox(height: 20),
              Row(
                mainAxisAlignment: MainAxisAlignment.end,
                children: [
                  TextButton(
                    onPressed: () => Navigator.pop(context, false),
                    child: Text(l10n?.btnCancel ?? 'CANCEL', style: TextStyle(color: AppTheme.secondaryText, fontWeight: FontWeight.bold)),
                  ),
                  const SizedBox(width: 8),
                  ElevatedButton(
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppTheme.accentRed,
                      foregroundColor: AppTheme.onAccentText,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                    ),
                    onPressed: () => Navigator.pop(context, true),
                    child: Text(l10n?.btnConfirm ?? 'LEAVE', style: const TextStyle(fontWeight: FontWeight.bold)),
                  ),
                ],
              ),
            ],
          ),
        ),
      );
      if (confirm != true) return;
    }
    onBack();
  }

  Widget _buildMobileHeader(BuildContext context, WidgetRef ref, AppLocalizations? l10n, bool hasUnsavedChanges, bool canUndo, bool canRedo) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final contentWidth = math.max(constraints.maxWidth, 360.0);
        return FittedBox(
          fit: BoxFit.scaleDown,
          alignment: Alignment.centerLeft,
          child: SizedBox(
            width: contentWidth,
            child: Row(
              children: [
                IconButton(
                  icon: const Icon(Icons.close, size: 22),
                  tooltip: l10n?.returnToDashboard ?? 'Close',
                  padding: EdgeInsets.zero,
                  constraints: const BoxConstraints(minWidth: 36, minHeight: 36),
                  onPressed: () => _confirmBackAndLeave(context, hasUnsavedChanges, l10n),
                ),
                const SizedBox(width: 4),
                Expanded(
                  child: InkWell(
                    onTap: () => _showAiMetadataSheet(context, ref, project),
                    borderRadius: BorderRadius.circular(6),
                    child: Padding(
                      padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 4),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Flexible(
                            child: Text(
                              project.name,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: TextStyle(
                                fontSize: 14,
                                fontWeight: FontWeight.bold,
                                color: AppTheme.primaryText,
                              ),
                            ),
                          ),
                          const SizedBox(width: 2),
                          Icon(Icons.keyboard_arrow_down, size: 16, color: AppTheme.secondaryText),
                        ],
                      ),
                    ),
                  ),
                ),
                if (hasUnsavedChanges)
                  Container(
                    width: 6,
                    height: 6,
                    margin: const EdgeInsets.symmetric(horizontal: 4),
                    decoration: const BoxDecoration(
                      color: Color(0xFFFF5C00),
                      shape: BoxShape.circle,
                    ),
                  ),
                const SizedBox(width: 6),
                // All actions pinned firmly to the right across all devices & screens
                IconButton(
                  icon: const Icon(Icons.undo, size: 18),
                  padding: const EdgeInsets.all(4),
                  constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                  tooltip: 'Undo',
                  color: canUndo ? AppTheme.primaryText : AppTheme.mutedText.withValues(alpha: 0.35),
                  onPressed: canUndo ? () => ref.read(editorProvider.notifier).undo() : null,
                ),
                IconButton(
                  icon: const Icon(Icons.redo, size: 18),
                  padding: const EdgeInsets.all(4),
                  constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                  tooltip: 'Redo',
                  color: canRedo ? AppTheme.primaryText : AppTheme.mutedText.withValues(alpha: 0.35),
                  onPressed: canRedo ? () => ref.read(editorProvider.notifier).redo() : null,
                ),
                IconButton(
                  icon: const Icon(Icons.settings_outlined, size: 18),
                  padding: const EdgeInsets.all(4),
                  constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                  tooltip: 'Settings',
                  color: AppTheme.secondaryText,
                  onPressed: () => context.push('/settings'),
                ),
                if (hasUnsavedChanges)
                  IconButton(
                    icon: const Icon(Icons.save_rounded, size: 18, color: Color(0xFFFF5C00)),
                    padding: const EdgeInsets.all(4),
                    constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                    tooltip: 'Save',
                    onPressed: onSave,
                  ),
                const SizedBox(width: 4),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: const Color(0xFFFF5C00),
                    foregroundColor: Colors.white,
                    elevation: 0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                    padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 6),
                    minimumSize: const Size(60, 32),
                  ),
                  onPressed: onExport,
                  child: const Text(
                    'Export',
                    style: TextStyle(
                      fontSize: 13,
                      fontWeight: FontWeight.bold,
                      color: Colors.white,
                    ),
                  ),
                ),
              ],
            ),
          ),
        );
      },
    );
  }

  Widget _buildDesktopHeader(BuildContext context, WidgetRef ref, AppLocalizations? l10n, bool hasUnsavedChanges, bool canUndo, bool canRedo) {
    return Row(
      children: [
        // Left side group: Home button, project name, unsaved dot, AI title
        Expanded(
          child: Row(
            children: [
              Container(
                width: 36,
                height: 36,
                decoration: BoxDecoration(
                  color: AppTheme.cardBgElevated,
                  borderRadius: BorderRadius.circular(8),
                  border: Border.all(color: AppTheme.borderGlass),
                ),
                child: IconButton(
                  padding: EdgeInsets.zero,
                  icon: const Icon(Icons.home_outlined, size: 20),
                  tooltip: l10n?.returnToDashboard ?? 'Back to Dashboard',
                  onPressed: () => _confirmBackAndLeave(context, hasUnsavedChanges, l10n),
                ),
              ),
              const SizedBox(width: 12),
              Flexible(
                child: Text(
                  project.name,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    fontSize: 15,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.primaryText,
                  ),
                ),
              ),
              if (hasUnsavedChanges)
                Container(
                  width: 6,
                  height: 6,
                  margin: const EdgeInsets.symmetric(horizontal: 6),
                  decoration: const BoxDecoration(
                    color: Color(0xFFFF5C00),
                    shape: BoxShape.circle,
                  ),
                ),
              const SizedBox(width: 8),
              InkWell(
                onTap: () => _showAiMetadataSheet(context, ref, project),
                borderRadius: BorderRadius.circular(8),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 5),
                  decoration: BoxDecoration(
                    color: AppTheme.cardBgElevated,
                    borderRadius: BorderRadius.circular(8),
                    border: Border.all(
                      color: AppTheme.borderGlass,
                    ),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      const Icon(Icons.auto_awesome, size: 13, color: Color(0xFFFF5C00)),
                      const SizedBox(width: 5),
                      Text(
                        'AI title',
                        style: TextStyle(
                          fontSize: 12,
                          fontWeight: FontWeight.w600,
                          color: AppTheme.primaryText,
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ],
          ),
        ),

        // Right side action group (undo, redo, save, export) firmly pinned to right edge
        Row(
          mainAxisSize: MainAxisSize.min,
          children: [
            IconButton(
              icon: const Icon(Icons.undo, size: 20),
              tooltip: '${l10n?.btnUndo ?? "Undo"} (Ctrl+Z)',
              color: canUndo ? AppTheme.primaryText : AppTheme.mutedText.withValues(alpha: 0.35),
              onPressed: canUndo ? () => ref.read(editorProvider.notifier).undo() : null,
            ),
            const SizedBox(width: 4),
            IconButton(
              icon: const Icon(Icons.redo, size: 20),
              tooltip: '${l10n?.btnRedo ?? "Redo"} (Ctrl+Y)',
              color: canRedo ? AppTheme.primaryText : AppTheme.mutedText.withValues(alpha: 0.35),
              onPressed: canRedo ? () => ref.read(editorProvider.notifier).redo() : null,
            ),
            const SizedBox(width: 4),
            IconButton(
              icon: const Icon(Icons.settings_outlined, size: 20),
              tooltip: 'Settings',
              color: AppTheme.secondaryText,
              onPressed: () => context.push('/settings'),
            ),
            const SizedBox(width: 10),
            // Save Button CapStudio save pill button
            Container(
              height: 34,
              decoration: BoxDecoration(
                color: hasUnsavedChanges
                    ? const Color(0xFFFF5C00).withValues(alpha: 0.12)
                    : AppTheme.cardBgElevated,
                borderRadius: BorderRadius.circular(8),
                border: Border.all(
                  color: hasUnsavedChanges
                      ? const Color(0xFFFF5C00)
                      : AppTheme.borderGlass,
                ),
              ),
              child: TextButton.icon(
                icon: Icon(
                  hasUnsavedChanges ? Icons.save_rounded : Icons.check,
                  size: 14,
                  color: hasUnsavedChanges
                      ? const Color(0xFFFF5C00)
                      : AppTheme.secondaryText,
                ),
                label: Text(
                  'Save',
                  style: TextStyle(
                    fontSize: 13,
                    fontWeight: FontWeight.w600,
                    color: hasUnsavedChanges
                        ? const Color(0xFFFF5C00)
                        : AppTheme.secondaryText,
                  ),
                ),
                style: TextButton.styleFrom(
                  padding: const EdgeInsets.symmetric(horizontal: 14),
                  minimumSize: Size.zero,
                  tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                ),
                onPressed: hasUnsavedChanges ? onSave : null,
              ),
            ),
            const SizedBox(width: 10),
            // Export Button - Vivid Orange CapStudio primary export button
            ElevatedButton(
              style: ElevatedButton.styleFrom(
                backgroundColor: const Color(0xFFFF5C00),
                foregroundColor: Colors.white,
                elevation: 0,
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(8),
                ),
                padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 8),
                minimumSize: const Size(80, 34),
              ),
              onPressed: onExport,
              child: const Text(
                'Export',
                style: TextStyle(
                  fontSize: 13,
                  fontWeight: FontWeight.bold,
                  color: Colors.white,
                ),
              ),
            ),
          ],
        ),
      ],
    );
  }

  Future<void> _showAiMetadataSheet(
    BuildContext context,
    WidgetRef ref,
    Project project,
  ) async {
    final titleController = TextEditingController(text: project.name);
    final descController = TextEditingController();
    bool isGenerating = true;

    await showDialog<void>(
      context: context,
      builder: (dialogCtx) => StatefulBuilder(
        builder: (ctx, setState) {
          if (isGenerating && descController.text.isEmpty) {
            TranscriptAiEnrichmentService.instance
                .generateMetadata(words: project.words, currentTitle: project.name)
                .then((meta) {
              if (ctx.mounted) {
                setState(() {
                  titleController.text = meta.title;
                  descController.text = meta.description;
                  isGenerating = false;
                });
              }
            });
          }

          return AlertDialog(
            backgroundColor: AppTheme.cardBgElevated,
            shape: RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(AppTheme.radiusMd),
              side: BorderSide(color: AppTheme.borderGlass),
            ),
            title: Row(
              children: [
                Icon(Icons.auto_awesome, color: AppTheme.accentOrange, size: 20),
                const SizedBox(width: 8),
                Text(
                  'AI Video Metadata',
                  style: TextStyle(
                    color: AppTheme.primaryText,
                    fontSize: 16,
                    fontWeight: FontWeight.bold,
                  ),
                ),
              ],
            ),
            content: SizedBox(
              width: 440,
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'AI Title',
                    style: TextStyle(
                      color: AppTheme.secondaryText,
                      fontSize: 12,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                  const SizedBox(height: 6),
                  TextField(
                    controller: titleController,
                    style: TextStyle(color: AppTheme.primaryText, fontSize: 13),
                    decoration: InputDecoration(
                      filled: true,
                      fillColor: AppTheme.surfaceDim,
                      contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
                      border: OutlineInputBorder(
                        borderRadius: BorderRadius.circular(8),
                        borderSide: BorderSide(color: AppTheme.borderGlass),
                      ),
                    ),
                  ),
                  const SizedBox(height: 14),
                  Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      Text(
                        'AI Description & Hashtags',
                        style: TextStyle(
                          color: AppTheme.secondaryText,
                          fontSize: 12,
                          fontWeight: FontWeight.w600,
                        ),
                      ),
                      Row(
                        children: [
                          IconButton(
                            icon: isGenerating
                                ? SizedBox(
                                    width: 14,
                                    height: 14,
                                    child: CircularProgressIndicator(
                                      strokeWidth: 2,
                                      color: AppTheme.accentOrange,
                                    ),
                                  )
                                : Icon(Icons.refresh, size: 16, color: AppTheme.accentOrange),
                            tooltip: 'Regenerate description with AI',
                            onPressed: isGenerating
                                ? null
                                : () async {
                                    setState(() => isGenerating = true);
                                    final meta = await TranscriptAiEnrichmentService.instance
                                        .generateMetadata(words: project.words, currentTitle: titleController.text);
                                    if (ctx.mounted) {
                                      setState(() {
                                        descController.text = meta.description;
                                        isGenerating = false;
                                      });
                                    }
                                  },
                          ),
                          IconButton(
                            icon: Icon(Icons.copy, size: 16, color: AppTheme.secondaryText),
                            tooltip: 'Copy description & hashtags',
                            onPressed: () {
                              Clipboard.setData(ClipboardData(text: descController.text));
                              ScaffoldMessenger.of(context).showSnackBar(
                                SnackBar(
                                  content: const Text('Description copied to clipboard!'),
                                  backgroundColor: AppTheme.accentGreen,
                                  duration: const Duration(seconds: 2),
                                ),
                              );
                            },
                          ),
                        ],
                      ),
                    ],
                  ),
                  const SizedBox(height: 6),
                  TextField(
                    controller: descController,
                    maxLines: 5,
                    style: TextStyle(color: AppTheme.primaryText, fontSize: 12, height: 1.4),
                    decoration: InputDecoration(
                      filled: true,
                      fillColor: AppTheme.surfaceDim,
                      contentPadding: const EdgeInsets.all(12),
                      border: OutlineInputBorder(
                        borderRadius: BorderRadius.circular(8),
                        borderSide: BorderSide(color: AppTheme.borderGlass),
                      ),
                    ),
                  ),
                ],
              ),
            ),
            actions: [
              TextButton(
                onPressed: () => Navigator.pop(dialogCtx),
                child: Text('Close', style: TextStyle(color: AppTheme.secondaryText)),
              ),
              ElevatedButton(
                onPressed: () {
                  final newName = titleController.text.trim();
                  if (newName.isNotEmpty && newName != project.name) {
                    ref.read(editorProvider.notifier).renameProject(newName);
                  }
                  Navigator.pop(dialogCtx);
                },
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppTheme.accentOrange,
                  foregroundColor: Colors.white,
                ),
                child: const Text('Save Title'),
              ),
            ],
          );
        },
      ),
    );
    titleController.dispose();
    descController.dispose();
  }
}
