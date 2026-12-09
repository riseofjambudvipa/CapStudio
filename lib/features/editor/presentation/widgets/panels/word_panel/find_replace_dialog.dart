// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/utils/premium_blur_dialog.dart';
import '../../../../../../l10n/app_localizations.dart';
import '../../../controllers/editor_controller.dart';

/// Clean find & replace dialog with live match counting and case sensitivity.
class FindReplaceDialog extends ConsumerStatefulWidget {
  const FindReplaceDialog({super.key});

  @override
  ConsumerState<FindReplaceDialog> createState() => _FindReplaceDialogState();
}

class _FindReplaceDialogState extends ConsumerState<FindReplaceDialog> {
  late TextEditingController findCtrl;
  late TextEditingController replaceCtrl;
  bool caseSensitive = false;
  int replaceCount = 0;

  @override
  void initState() {
    super.initState();
    findCtrl = TextEditingController();
    replaceCtrl = TextEditingController();
    findCtrl.addListener(_onTextChanged);
  }

  void _onTextChanged() {
    setState(() {
      replaceCount = 0;
    });
  }

  @override
  void dispose() {
    findCtrl.removeListener(_onTextChanged);
    findCtrl.dispose();
    replaceCtrl.dispose();
    super.dispose();
  }

  int _calculateMatchCount() {
    final term = findCtrl.text;
    if (term.isEmpty) return 0;
    final project = ref.read(editorProvider).project;
    if (project == null || project.words.isEmpty) return 0;

    int count = 0;
    final pattern = RegExp(RegExp.escape(term), caseSensitive: caseSensitive);
    for (final w in project.words) {
      final text = w.text;
      if (text != null && text.isNotEmpty) {
        count += pattern.allMatches(text).length;
      }
    }
    return count;
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final matchCount = _calculateMatchCount();

    return PremiumBlurDialog(
      maxWidth: 420,
      glowColor: AppTheme.accentOrange,
      glowOpacity: 0.1,
      useScrollView: true,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          // Header Row
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                l10n?.findAndReplace ?? 'Find & Replace',
                style: TextStyle(
                  fontSize: 15,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.primaryText,
                ),
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
              IconButton(
                icon: Icon(Icons.close, size: 18, color: AppTheme.secondaryText),
                padding: EdgeInsets.zero,
                constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                onPressed: () => Navigator.pop(context),
              ),
            ],
          ),
          const SizedBox(height: 16),

          // Find Label & Input
          Text(
            l10n?.findTextLabel ?? 'Find',
            style: TextStyle(fontSize: 12, fontWeight: FontWeight.w600, color: AppTheme.secondaryText),
          ),
          const SizedBox(height: 6),
          TextField(
            controller: findCtrl,
            style: TextStyle(fontSize: 13, color: AppTheme.primaryText),
            decoration: InputDecoration(
              hintText: 'Search text...',
              hintStyle: TextStyle(fontSize: 13, color: AppTheme.mutedText),
              prefixIcon: Icon(Icons.search_rounded, size: 16, color: AppTheme.mutedText),
              contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
              border: AppTheme.defaultBorder(),
              focusedBorder: AppTheme.focusedBorder(),
              filled: true,
              fillColor: AppTheme.cardBg,
              isDense: true,
            ),
          ),
          const SizedBox(height: 14),

          // Replace with Label & Input
          Text(
            l10n?.replaceWithLabel ?? 'Replace with',
            style: TextStyle(fontSize: 12, fontWeight: FontWeight.w600, color: AppTheme.secondaryText),
          ),
          const SizedBox(height: 6),
          TextField(
            controller: replaceCtrl,
            style: TextStyle(fontSize: 13, color: AppTheme.primaryText),
            decoration: InputDecoration(
              hintText: 'Replacement text...',
              hintStyle: TextStyle(fontSize: 13, color: AppTheme.mutedText),
              contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
              border: AppTheme.defaultBorder(),
              focusedBorder: AppTheme.focusedBorder(),
              filled: true,
              fillColor: AppTheme.cardBg,
              isDense: true,
            ),
          ),
          const SizedBox(height: 12),

          // Case sensitive Checkbox
          InkWell(
            onTap: () {
              setState(() {
                caseSensitive = !caseSensitive;
              });
            },
            borderRadius: BorderRadius.circular(4),
            child: Padding(
              padding: const EdgeInsets.symmetric(vertical: 4),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  SizedBox(
                    width: 20,
                    height: 20,
                    child: Checkbox(
                      value: caseSensitive,
                      activeColor: AppTheme.accentOrange,
                      checkColor: AppTheme.onAccentText,
                      materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(3)),
                      onChanged: (val) {
                        setState(() {
                          caseSensitive = val ?? false;
                        });
                      },
                    ),
                  ),
                  const SizedBox(width: 8),
                  Text(
                    'Case sensitive',
                    style: TextStyle(fontSize: 12, color: AppTheme.primaryText),
                  ),
                ],
              ),
            ),
          ),

          if (replaceCount > 0)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Text(
                l10n?.findReplaceSuccessCount(replaceCount) ?? 'Replaced $replaceCount occurrences!',
                style: TextStyle(color: AppTheme.accentGreen, fontSize: 12, fontWeight: FontWeight.bold),
              ),
            ),

          const SizedBox(height: 20),

          // Bottom Action Buttons
          Row(
            mainAxisAlignment: MainAxisAlignment.end,
            children: [
              TextButton(
                onPressed: () => Navigator.pop(context),
                child: Text(
                  l10n?.btnCancel ?? 'Cancel',
                  style: TextStyle(color: AppTheme.secondaryText, fontSize: 13, fontWeight: FontWeight.w600),
                ),
              ),
              const SizedBox(width: 8),
              ElevatedButton(
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppTheme.accentOrange,
                  foregroundColor: AppTheme.onAccentText,
                  disabledBackgroundColor: AppTheme.cardBgElevated,
                  disabledForegroundColor: AppTheme.mutedText,
                  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                  elevation: 0,
                ),
                onPressed: matchCount > 0
                    ? () {
                        final findText = findCtrl.text;
                        final replaceText = replaceCtrl.text;
                        if (findText.isEmpty) return;

                        final count = ref.read(editorProvider.notifier).findAndReplaceText(
                              findText,
                              replaceText,
                              caseSensitive: caseSensitive,
                            );
                        setState(() {
                          replaceCount = count;
                        });
                      }
                    : null,
                child: Text(
                  'Replace All ($matchCount)',
                  style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 13),
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }
}
