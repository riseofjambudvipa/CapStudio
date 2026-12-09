// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/audio/audio_service.dart';
import '../../../../../../core/database/schemas/project.dart';
import '../../../../domain/caption_engine.dart';
import '../../../../domain/style_templates.dart';
import '../../../controllers/editor_controller.dart';

/// Floating popover dialog for configuring caption line attributes.
///
/// 1:1 Implementation matching live studio architecture (Screenshot 1):
/// - Size selector: `Small`, `Medium`, `Large`, `Extra Large`
/// - Vertical Position Y slider with live percentage readout
/// - Style preset selector (`Default`, `Viral Pop`, `Bold Impact`, `Neon`, etc.)
/// - Emphasize text switch toggle
/// - Bulk operations: `Apply to All Lines`, `Reset All Lines`, `Reset`, `Delete Line`
class CaptionLineSettingsDialog extends ConsumerStatefulWidget {
  final Project project;
  final Chunk chunk;
  final int chunkIndex;

  const CaptionLineSettingsDialog({
    super.key,
    required this.project,
    required this.chunk,
    required this.chunkIndex,
  });

  static Future<void> show(
    BuildContext context, {
    required Project project,
    required Chunk chunk,
    required int chunkIndex,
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
          child: CaptionLineSettingsDialog(
            project: project,
            chunk: chunk,
            chunkIndex: chunkIndex,
          ),
        ),
      ),
    );
  }

  @override
  ConsumerState<CaptionLineSettingsDialog> createState() => _CaptionLineSettingsDialogState();
}

class _CaptionLineSettingsDialogState extends ConsumerState<CaptionLineSettingsDialog> {
  late String _size; // 'Small', 'Medium', 'Large', 'Extra Large'
  late double _positionY; // 0% - 100%
  late String _style; // 'Default', 'Viral Pop', 'Bold Impact', 'Neon Glow'
  late bool _emphasizeText;

  @override
  void initState() {
    super.initState();
    final top = widget.project.config.style.top;
    final fs = widget.project.config.style.fontSize;
    _positionY = top.clamp(10.0, 95.0);
    _size = fs <= 26.0
        ? 'Small'
        : (fs <= 35.0 ? 'Medium' : (fs <= 44.0 ? 'Large' : 'Extra Large'));
    _style = 'Default';
    _emphasizeText = widget.chunk.words.any((w) => w.className != null && w.className != 'none');
  }

  void _applyEmphasize(bool val) {
    setState(() => _emphasizeText = val);
    final ids = widget.chunk.words.map((w) => w.wordId).whereType<String>().toList();
    if (val) {
      // Emphasize longest or middle word in chunk with main highlight
      if (widget.chunk.words.isNotEmpty) {
        final targetWord = widget.chunk.words.reduce((a, b) => (a.text?.length ?? 0) >= (b.text?.length ?? 0) ? a : b);
        final targetId = targetWord.wordId;
        if (targetId != null) {
          ref.read(editorProvider.notifier).updateWord(targetId, className: 'mainColor');
        }
      }
    } else {
      ref.read(editorProvider.notifier).batchUpdateWords(ids, className: 'none');
    }
  }

  void _applyToAllLines() {
    AudioService.instance.playSfx('ding', 0.4);
    ref.read(editorProvider.notifier).updateCaptionTop(_positionY);
    Navigator.pop(context);
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text('Applied Size $_size & Position Y ${_positionY.toInt()}% to all lines!'),
        backgroundColor: AppTheme.accentGreen,
      ),
    );
  }

  void _resetAllLines() {
    AudioService.instance.playSfx('click', 0.4);
    ref.read(editorProvider.notifier).updateCaptionTop(75.0);
    Navigator.pop(context);
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: const Text('Reset all lines to studio defaults.'),
        backgroundColor: AppTheme.accentOrange,
      ),
    );
  }

  void _resetLine() {
    setState(() {
      _size = 'Medium';
      _positionY = 75.0;
      _style = 'Default';
      _emphasizeText = false;
    });
    ref.read(editorProvider.notifier).updateStyleProp('fontSize', 32.0);
    ref.read(editorProvider.notifier).updateCaptionTop(75.0);
    _applyEmphasize(false);
  }

  void _deleteLine() {
    AudioService.instance.playSfx('click', 0.4);
    final ids = widget.chunk.words.map((w) => w.wordId).whereType<String>().toList();
    if (ids.isNotEmpty) {
      ref.read(editorProvider.notifier).deleteWords(ids);
    }
    Navigator.pop(context);
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text('Deleted line ${widget.chunkIndex + 1}'),
        backgroundColor: AppTheme.accentRed,
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Header
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'Caption Line',
                style: TextStyle(
                  fontSize: 13,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.primaryText,
                ),
              ),
              GestureDetector(
                onTap: () => Navigator.pop(context),
                child: Icon(Icons.close, size: 16, color: AppTheme.mutedText),
              ),
            ],
          ),
          const SizedBox(height: 12),

          // Size Row
          _buildRowSelector(
            label: 'Size',
            value: _size,
            options: ['Small', 'Medium', 'Large', 'Extra Large'],
            onSelected: (val) {
              setState(() => _size = val);
              final targetSize = switch (val) {
                'Small' => 24.0,
                'Medium' => 32.0,
                'Large' => 40.0,
                'Extra Large' => 48.0,
                _ => 32.0,
              };
              ref.read(editorProvider.notifier).updateStyleProp('fontSize', targetSize);
            },
          ),
          const SizedBox(height: 12),

          // Position Y Row with Slider
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'Position Y',
                style: TextStyle(fontSize: 12, fontWeight: FontWeight.w500, color: AppTheme.secondaryText),
              ),
              Text(
                '${_positionY.toInt()} %',
                style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
              ),
            ],
          ),
          SliderTheme(
            data: AppTheme.premiumSliderTheme(context).copyWith(
              activeTrackColor: AppTheme.accentOrange,
              thumbColor: AppTheme.accentOrange,
            ),
            child: Slider(
              value: _positionY,
              min: 10,
              max: 95,
              onChangeStart: (_) => ref.read(editorProvider.notifier).beginHistoryBatch(),
              onChangeEnd: (_) => ref.read(editorProvider.notifier).endHistoryBatch(),
              onChanged: (val) {
                setState(() => _positionY = val);
                ref.read(editorProvider.notifier).updateStyleProp('top', val);
              },
            ),
          ),
          const SizedBox(height: 6),

          // Style Selector
          _buildRowSelector(
            label: 'Style',
            value: _style,
            options: ['Popular 1', 'Standard'],
            onSelected: (val) {
              setState(() => _style = val);
              final targetTemplateId = (val == 'Popular 1') ? 'cap_popular_1' : 'cap_standard';
              StyleTemplate? matched;
              for (final t in allTemplates) {
                if (t.id == targetTemplateId) {
                  matched = t;
                  break;
                }
              }
              if (matched != null) {
                ref.read(editorProvider.notifier).setFullConfig(templateToConfig(matched));
              }
            },
          ),
          const SizedBox(height: 12),

          // Emphasize Text Switch
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'Emphasize text',
                style: TextStyle(fontSize: 12, fontWeight: FontWeight.w500, color: AppTheme.secondaryText),
              ),
              Switch(
                value: _emphasizeText,
                activeTrackColor: AppTheme.accentOrange,
                activeThumbColor: AppTheme.onAccentText,
                onChanged: _applyEmphasize,
              ),
            ],
          ),
          const SizedBox(height: 12),
          Divider(color: AppTheme.dividerColor, height: 1),
          const SizedBox(height: 8),

          // Bulk Operations
          _buildMenuAction(
            icon: Icons.subdirectory_arrow_right,
            label: 'Apply to All Lines',
            onTap: _applyToAllLines,
          ),
          _buildMenuAction(
            icon: Icons.refresh,
            label: 'Reset All Lines',
            onTap: _resetAllLines,
          ),
          _buildMenuAction(
            icon: Icons.undo,
            label: 'Reset',
            onTap: _resetLine,
          ),
          Divider(color: AppTheme.dividerColor, height: 1),
          const SizedBox(height: 4),
          _buildMenuAction(
            icon: Icons.delete_outline,
            label: 'Delete Line',
            isDestructive: true,
            onTap: _deleteLine,
          ),
        ],
      ),
    );
  }

  Widget _buildRowSelector({
    required String label,
    required String value,
    required List<String> options,
    required ValueChanged<String> onSelected,
  }) {
    return Row(
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      children: [
        Text(
          label,
          style: TextStyle(fontSize: 12, fontWeight: FontWeight.w500, color: AppTheme.secondaryText),
        ),
        PopupMenuButton<String>(
          initialValue: value,
          color: AppTheme.cardBgElevated,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(8),
            side: BorderSide(color: AppTheme.borderGlass),
          ),
          onSelected: onSelected,
          itemBuilder: (ctx) => options.map((opt) {
            return PopupMenuItem(
              value: opt,
              child: Text(
                opt,
                style: TextStyle(
                  fontSize: 12,
                  fontWeight: opt == value ? FontWeight.bold : FontWeight.normal,
                  color: opt == value ? AppTheme.accentOrange : AppTheme.primaryText,
                ),
              ),
            );
          }).toList(),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(
                value,
                style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.accentOrange),
              ),
              const SizedBox(width: 4),
              Icon(Icons.chevron_right, size: 14, color: AppTheme.mutedText),
            ],
          ),
        ),
      ],
    );
  }

  Widget _buildMenuAction({
    required IconData icon,
    required String label,
    bool isDestructive = false,
    required VoidCallback onTap,
  }) {
    final color = isDestructive ? AppTheme.accentRed : AppTheme.primaryText;
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(6),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 7),
        child: Row(
          children: [
            Icon(icon, size: 15, color: isDestructive ? AppTheme.accentRed : AppTheme.secondaryText),
            const SizedBox(width: 10),
            Text(
              label,
              style: TextStyle(
                fontSize: 12,
                fontWeight: FontWeight.w500,
                color: color,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
