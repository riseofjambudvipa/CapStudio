// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/audio/audio_service.dart';
import '../../../../../../core/database/schemas/project.dart';
import '../../../../../../core/utils/color_utils.dart';
import '../../../../../../core/database/schemas/word.dart';
import '../../../controllers/editor_controller.dart';
import 'sfx_picker_dialog.dart';
import 'speaker_diarization_dialog.dart';

/// Advanced Caption Word Context Menu.
///
/// 1:1 implementation matching viral creator studios (Screenshot 5):
/// - Highlight Color swatches: (X) Clear, (G) Green, (Y) Yellow, (R) Red with Ctrl+H/J/K/N shortcuts
/// - Micro Start & End timing inputs with step increments
/// - Context actions:
///   * Add line break (Ctrl+B)
///   * Move to next line (Ctrl+>)
///   * Split into new line (Ctrl+L)
///   * Speaker > (opens multi-speaker labeling)
///   * Add sound > (opens SFX library)
///   * Add word (Ctrl+I)
///   * Remove word (Ctrl+D)
class WordContextMenu extends ConsumerStatefulWidget {
  final Project project;
  final WordSchema word;
  final bool isFirstWord;
  final VoidCallback? onClose;

  const WordContextMenu({
    super.key,
    required this.project,
    required this.word,
    this.isFirstWord = false,
    this.onClose,
  });

  static Future<void> show(
    BuildContext context, {
    required Project project,
    required WordSchema word,
    bool isFirstWord = false,
  }) async {
    await showDialog<void>(
      context: context,
      barrierColor: Colors.black.withValues(alpha: 0.35),
      builder: (ctx) => Dialog(
        backgroundColor: AppTheme.cardBgElevated,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(14),
          side: BorderSide(color: AppTheme.borderGlass, width: 1.2),
        ),
        insetPadding: const EdgeInsets.symmetric(horizontal: 24, vertical: 24),
        child: SizedBox(
          width: 320,
          child: WordContextMenu(
            project: project,
            word: word,
            isFirstWord: isFirstWord,
            onClose: () => Navigator.pop(ctx),
          ),
        ),
      ),
    );
  }

  @override
  ConsumerState<WordContextMenu> createState() => _WordContextMenuState();
}

class _WordContextMenuState extends ConsumerState<WordContextMenu> {
  late TextEditingController _startController;
  late TextEditingController _endController;

  @override
  void initState() {
    super.initState();
    _startController = TextEditingController(
      text: widget.word.start?.toStringAsFixed(2) ?? '0.00',
    );
    _endController = TextEditingController(
      text: widget.word.end?.toStringAsFixed(2) ?? '0.00',
    );
  }

  @override
  void dispose() {
    _startController.dispose();
    _endController.dispose();
    super.dispose();
  }

  void _applyHighlight(String? className) {
    final wordId = widget.word.wordId;
    if (wordId == null) return;
    AudioService.instance.playSfx('click', 0.4);
    ref.read(editorProvider.notifier).updateWord(
      wordId,
      className: className,
    );
    widget.onClose?.call();
  }

  void _applyTimingChange() {
    final wordId = widget.word.wordId;
    if (wordId == null) return;
    final start = double.tryParse(_startController.text) ?? widget.word.start;
    final end = double.tryParse(_endController.text) ?? widget.word.end;
    if (start != null && end != null && start <= end) {
      ref.read(editorProvider.notifier).updateWord(
        wordId,
        start: start,
        end: end,
      );
    }
  }

  void _stepStart(double delta) {
    final val = (double.tryParse(_startController.text) ?? 0.0) + delta;
    _startController.text = val.clamp(0.0, 9999.0).toStringAsFixed(2);
    _applyTimingChange();
  }

  void _stepEnd(double delta) {
    final val = (double.tryParse(_endController.text) ?? 0.0) + delta;
    _endController.text = val.clamp(0.0, 9999.0).toStringAsFixed(2);
    _applyTimingChange();
  }

  void _handleLineBreak() {
    final wordId = widget.word.wordId;
    if (wordId != null) {
      AudioService.instance.playSfx('click', 0.4);
      ref.read(editorProvider.notifier).splitChunkAtWord(wordId);
    }
    widget.onClose?.call();
  }

  void _handleDeleteWord() {
    final wordId = widget.word.wordId;
    if (wordId != null) {
      AudioService.instance.playSfx('click', 0.4);
      ref.read(editorProvider.notifier).deleteWords([wordId]);
    }
    widget.onClose?.call();
  }

  void _openSpeakerDialog() {
    final rootCtx = Navigator.of(context, rootNavigator: true).context;
    widget.onClose?.call();
    showSpeakerDiarizationDialog(rootCtx, ref);
  }

  void _openSoundPicker() {
    final rootCtx = Navigator.of(context, rootNavigator: true).context;
    final wordId = widget.word.wordId;
    widget.onClose?.call();
    if (wordId == null) return;

    showDialog<void>(
      context: rootCtx,
      builder: (ctx) => SfxPickerDialog(
        initialSfx: widget.word.soundEffect ?? '',
        initialVolume: (widget.word.soundVolume ?? 100).toDouble(),
        onSelect: (sfx, vol) {
          ref.read(editorProvider.notifier).updateWord(
            wordId,
            soundEffect: sfx,
            soundVolume: vol.toInt(),
          );
        },
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final currentClass = widget.word.className;

    return Focus(
      autofocus: true,
      onKeyEvent: (node, event) {
        if (event is KeyDownEvent) {
          final isCtrl = HardwareKeyboard.instance.isControlPressed ||
              HardwareKeyboard.instance.isMetaPressed;
          if (isCtrl) {
            if (event.logicalKey == LogicalKeyboardKey.keyH) {
              _applyHighlight(null);
              return KeyEventResult.handled;
            } else if (event.logicalKey == LogicalKeyboardKey.keyJ) {
              _applyHighlight('mainColor'); // Yellow
              return KeyEventResult.handled;
            } else if (event.logicalKey == LogicalKeyboardKey.keyK) {
              _applyHighlight('secondColor'); // Red
              return KeyEventResult.handled;
            } else if (event.logicalKey == LogicalKeyboardKey.keyN) {
              _applyHighlight('thirdColor'); // Green
              return KeyEventResult.handled;
            } else if (event.logicalKey == LogicalKeyboardKey.keyB ||
                event.logicalKey == LogicalKeyboardKey.keyL) {
              _handleLineBreak();
              return KeyEventResult.handled;
            } else if (event.logicalKey == LogicalKeyboardKey.keyI) {
              final start = widget.word.end ?? 0.0;
              ref.read(editorProvider.notifier).addCaptionAtPlayhead(
                text: 'NewWord',
                atTime: start,
                duration: 0.5,
              );
              widget.onClose?.call();
              return KeyEventResult.handled;
            } else if (event.logicalKey == LogicalKeyboardKey.keyD) {
              _handleDeleteWord();
              return KeyEventResult.handled;
            }
          }
        }
        return KeyEventResult.ignored;
      },
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            // Top Row: Highlight Color title + Close button
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Text(
                  'Highlight Color',
                  style: TextStyle(
                    fontSize: 12,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.secondaryText,
                  ),
                ),
                GestureDetector(
                  onTap: () => widget.onClose?.call(),
                  child: Icon(Icons.close, size: 16, color: AppTheme.mutedText),
                ),
              ],
            ),
            const SizedBox(height: 10),

            // Color Swatches Row + Shortcut indicator
            Row(
              children: [
                // Clear / None
                _buildSwatch(
                  child: Icon(Icons.block, size: 14, color: AppTheme.mutedText),
                  isSelected: currentClass == null || currentClass == 'none',
                  onTap: () => _applyHighlight(null),
                ),
                const SizedBox(width: 8),
                // Main Highlight Color (Ctrl+J)
                _buildColorCircle(
                  color: ColorUtils.fromHex(
                    widget.project.config.highlightStyle.mainColor,
                    fallback: const Color(0xFF22C55E),
                  ),
                  isSelected: currentClass == 'mainColor',
                  onTap: () => _applyHighlight('mainColor'),
                ),
                const SizedBox(width: 8),
                // Second Highlight Color (Ctrl+K)
                _buildColorCircle(
                  color: ColorUtils.fromHex(
                    widget.project.config.highlightStyle.secondColor,
                    fallback: const Color(0xFFEAB308),
                  ),
                  isSelected: currentClass == 'secondColor',
                  onTap: () => _applyHighlight('secondColor'),
                ),
                const SizedBox(width: 8),
                // Third Highlight Color (Ctrl+N)
                _buildColorCircle(
                  color: ColorUtils.fromHex(
                    widget.project.config.highlightStyle.thirdColor,
                    fallback: const Color(0xFFEF4444),
                  ),
                  isSelected: currentClass == 'thirdColor',
                  onTap: () => _applyHighlight('thirdColor'),
                ),
                const Spacer(),
                Text(
                  'Ctrl+\nH/J/K/N',
                  textAlign: TextAlign.right,
                  style: TextStyle(
                    fontSize: 9,
                    color: AppTheme.mutedText,
                    height: 1.1,
                  ),
                ),
              ],
            ),
            const SizedBox(height: 14),

            // Exact Timing Range Row
            Text(
              '${widget.word.start?.toStringAsFixed(2) ?? '0.00'} - ${widget.word.end?.toStringAsFixed(2) ?? '0.00'}',
              style: TextStyle(fontSize: 10, color: AppTheme.mutedText),
            ),
            const SizedBox(height: 4),
            Row(
              children: [
                Expanded(
                  child: _buildTimeField(
                    controller: _startController,
                    onMinus: () => _stepStart(-0.05),
                    onPlus: () => _stepStart(0.05),
                  ),
                ),
                const SizedBox(width: 8),
                Expanded(
                  child: _buildTimeField(
                    controller: _endController,
                    onMinus: () => _stepEnd(-0.05),
                    onPlus: () => _stepEnd(0.05),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 12),
            Divider(color: AppTheme.dividerColor, height: 1),
            const SizedBox(height: 6),

            // Context Actions List
            _buildActionItem(
              icon: Icons.keyboard_return,
              label: 'Add line break',
              shortcut: 'Ctrl+B',
              onTap: _handleLineBreak,
            ),
            _buildActionItem(
              icon: Icons.south,
              label: 'Move to next line',
              shortcut: 'Ctrl+>',
              onTap: _handleLineBreak,
            ),
            _buildActionItem(
              icon: Icons.content_cut,
              label: 'Split into new line',
              shortcut: 'Ctrl+L',
              onTap: _handleLineBreak,
            ),
            _buildActionItem(
              icon: Icons.record_voice_over_outlined,
              label: 'Speaker',
              hasSubmenu: true,
              onTap: _openSpeakerDialog,
            ),
            _buildActionItem(
              icon: Icons.volume_up_outlined,
              label: 'Add sound',
              hasSubmenu: true,
              onTap: _openSoundPicker,
            ),
            _buildActionItem(
              icon: Icons.add,
              label: 'Add word',
              shortcut: 'Ctrl+I',
              onTap: () {
                final start = widget.word.end ?? 0.0;
                ref.read(editorProvider.notifier).addCaptionAtPlayhead(
                  text: 'NewWord',
                  atTime: start,
                  duration: 0.5,
                );
                widget.onClose?.call();
              },
            ),
            _buildActionItem(
              icon: Icons.delete_outline,
              label: 'Remove word',
              shortcut: 'Ctrl+D',
              isDestructive: true,
              onTap: _handleDeleteWord,
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildColorCircle({
    required Color color,
    required bool isSelected,
    required VoidCallback onTap,
  }) {
    return GestureDetector(
      onTap: onTap,
      child: Container(
        width: 24,
        height: 24,
        decoration: BoxDecoration(
          color: color,
          shape: BoxShape.circle,
          border: Border.all(
            color: isSelected ? Colors.white : AppTheme.borderGlass,
            width: isSelected ? 2.5 : 1.0,
          ),
          boxShadow: isSelected
              ? [
                  BoxShadow(
                    color: color.withValues(alpha: 0.5),
                    blurRadius: 6,
                  ),
                ]
              : null,
        ),
      ),
    );
  }

  Widget _buildSwatch({
    required Widget child,
    required bool isSelected,
    required VoidCallback onTap,
  }) {
    return GestureDetector(
      onTap: onTap,
      child: Container(
        width: 24,
        height: 24,
        decoration: BoxDecoration(
          color: AppTheme.cardBg,
          shape: BoxShape.circle,
          border: Border.all(
            color: isSelected ? AppTheme.accentOrange : AppTheme.borderGlass,
            width: isSelected ? 2.0 : 1.0,
          ),
        ),
        child: Center(child: child),
      ),
    );
  }

  Widget _buildTimeField({
    required TextEditingController controller,
    required VoidCallback onMinus,
    required VoidCallback onPlus,
  }) {
    return Container(
      height: 34,
      decoration: BoxDecoration(
        color: AppTheme.cardBg,
        borderRadius: BorderRadius.circular(8),
        border: Border.all(color: AppTheme.borderGlass),
      ),
      padding: const EdgeInsets.symmetric(horizontal: 6),
      child: Row(
        children: [
          GestureDetector(
            onTap: onMinus,
            child: Icon(Icons.remove, size: 14, color: AppTheme.secondaryText),
          ),
          Expanded(
            child: TextField(
              controller: controller,
              textAlign: TextAlign.center,
              style: TextStyle(
                fontSize: 12,
                fontWeight: FontWeight.w600,
                color: AppTheme.primaryText,
              ),
              decoration: const InputDecoration(
                border: InputBorder.none,
                isDense: true,
                contentPadding: EdgeInsets.zero,
              ),
              onSubmitted: (_) => _applyTimingChange(),
            ),
          ),
          GestureDetector(
            onTap: onPlus,
            child: Icon(Icons.add, size: 14, color: AppTheme.secondaryText),
          ),
        ],
      ),
    );
  }

  Widget _buildActionItem({
    required IconData icon,
    required String label,
    String? shortcut,
    bool hasSubmenu = false,
    bool isDestructive = false,
    required VoidCallback onTap,
  }) {
    final color = isDestructive ? AppTheme.accentRed : AppTheme.primaryText;

    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(6),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 7),
        child: Row(
          children: [
            Icon(icon, size: 15, color: isDestructive ? AppTheme.accentRed : AppTheme.secondaryText),
            const SizedBox(width: 10),
            Expanded(
              child: Text(
                label,
                style: TextStyle(
                  fontSize: 12,
                  fontWeight: FontWeight.w500,
                  color: color,
                ),
              ),
            ),
            if (shortcut != null)
              Text(
                shortcut,
                style: TextStyle(fontSize: 10, color: AppTheme.mutedText),
              ),
            if (hasSubmenu)
              Icon(Icons.chevron_right, size: 14, color: AppTheme.mutedText),
          ],
        ),
      ),
    );
  }
}
