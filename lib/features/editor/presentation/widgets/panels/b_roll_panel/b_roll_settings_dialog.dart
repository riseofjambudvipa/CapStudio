// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/video/b_roll_models.dart';

/// Modal dialog for inspecting and adjusting B-roll clip settings:
/// Layout framing (Fullscreen, Split 35-65, Split 50-50, Picture-in-Picture),
/// entrance transitions, timing, asset replacement, and deletion.
class BRollSettingsDialog extends StatefulWidget {
  final BRollClip clip;
  final ValueChanged<BRollClip> onUpdateClip;
  final VoidCallback onReplaceMedia;
  final VoidCallback onRemove;

  const BRollSettingsDialog({
    super.key,
    required this.clip,
    required this.onUpdateClip,
    required this.onReplaceMedia,
    required this.onRemove,
  });

  static void show(
    BuildContext context, {
    required BRollClip clip,
    required ValueChanged<BRollClip> onUpdateClip,
    required VoidCallback onReplaceMedia,
    required VoidCallback onRemove,
  }) {
    showDialog<void>(
      context: context,
      barrierColor: Colors.black.withValues(alpha: 0.55),
      builder: (ctx) => BRollSettingsDialog(
        clip: clip,
        onUpdateClip: onUpdateClip,
        onReplaceMedia: onReplaceMedia,
        onRemove: onRemove,
      ),
    );
  }

  @override
  State<BRollSettingsDialog> createState() => _BRollSettingsDialogState();
}

class _BRollSettingsDialogState extends State<BRollSettingsDialog> {
  late String _layout;
  late String _pipPosition;
  late String _transitionIn;
  late bool _hasAudio;
  late double _volume;

  @override
  void initState() {
    super.initState();
    _layout = widget.clip.layout.isNotEmpty
        ? widget.clip.layout
        : (widget.clip.isPictureInPicture ? 'pip' : 'fullscreen');
    _pipPosition = widget.clip.pipPosition.isNotEmpty ? widget.clip.pipPosition : 'top_right';
    _transitionIn = widget.clip.transitionIn;
    _hasAudio = widget.clip.hasAudio;
    _volume = widget.clip.volume;
  }

  void _applyChanges() {
    final updated = widget.clip.copyWith(
      layout: _layout,
      isPictureInPicture: _layout == 'pip',
      pipPosition: _pipPosition,
      transitionIn: _transitionIn,
      hasAudio: _hasAudio,
      volume: _volume,
    );
    widget.onUpdateClip(updated);
  }

  @override
  Widget build(BuildContext context) {
    return Dialog(
      backgroundColor: Colors.transparent,
      insetPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 24),
      child: Container(
        constraints: const BoxConstraints(maxWidth: 360),
        padding: const EdgeInsets.all(16),
        decoration: BoxDecoration(
          color: AppTheme.cardBg,
          borderRadius: BorderRadius.circular(16),
          border: Border.all(color: AppTheme.borderGlass),
          boxShadow: [
            BoxShadow(
              color: Colors.black.withValues(alpha: 0.4),
              blurRadius: 24,
              offset: const Offset(0, 8),
            ),
          ],
        ),
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
            // ── Header Row ───────────────────────────────────────────────────
            Row(
              children: [
                Container(
                  padding: const EdgeInsets.all(6),
                  decoration: BoxDecoration(
                    color: AppTheme.accentOrange.withValues(alpha: 0.15),
                    borderRadius: BorderRadius.circular(8),
                  ),
                  child: Icon(Icons.movie_filter_outlined, size: 18, color: AppTheme.accentOrange),
                ),
                const SizedBox(width: 10),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        'B-roll Settings',
                        style: TextStyle(
                          fontSize: 14,
                          fontWeight: FontWeight.w800,
                          color: AppTheme.primaryText,
                        ),
                      ),
                      Text(
                        '${widget.clip.duration.toStringAsFixed(1)}s • ${widget.clip.startTime.toStringAsFixed(2)} - ${widget.clip.endTime.toStringAsFixed(2)}',
                        style: TextStyle(fontSize: 10, color: AppTheme.mutedText),
                      ),
                    ],
                  ),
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

            // ── Layout Selector ──────────────────────────────────────────────
            Text(
              'Layout',
              style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText),
            ),
            const SizedBox(height: 8),
            Container(
              decoration: BoxDecoration(
                color: AppTheme.cardBgElevated,
                borderRadius: BorderRadius.circular(10),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: Column(
                children: [
                  _buildLayoutOption(
                    id: 'fullscreen',
                    title: 'Fullscreen (Cutaway)',
                    subtitle: 'Full video cutaway covering the primary speaker',
                    icon: Icons.fullscreen,
                  ),
                  const Divider(height: 1, indent: 12, endIndent: 12),
                  _buildLayoutOption(
                    id: 'split_35_65',
                    title: 'Split 35-65 (Top / Bottom)',
                    subtitle: 'Top 35% B-roll, Bottom 65% talking head',
                    icon: Icons.view_agenda_outlined,
                  ),
                  const Divider(height: 1, indent: 12, endIndent: 12),
                  _buildLayoutOption(
                    id: 'split_50_50',
                    title: 'Split 50-50 (Half & Half)',
                    subtitle: 'Equal split between B-roll and speaker',
                    icon: Icons.splitscreen,
                  ),
                  const Divider(height: 1, indent: 12, endIndent: 12),
                  _buildLayoutOption(
                    id: 'pip',
                    title: 'Picture-in-Picture (PiP)',
                    subtitle: 'Floating corner overlay window',
                    icon: Icons.picture_in_picture_alt_outlined,
                  ),
                ],
              ),
            ),
            if (_layout == 'pip') ...[
              const SizedBox(height: 12),
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text(
                    'PiP Corner Position',
                    style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText),
                  ),
                  PopupMenuButton<String>(
                    tooltip: 'PiP Corner Position',
                    color: AppTheme.cardBgElevated,
                    onSelected: (val) {
                      setState(() => _pipPosition = val);
                      _applyChanges();
                    },
                    itemBuilder: (_) => const [
                      PopupMenuItem(value: 'top_right', child: Text('Top Right', style: TextStyle(fontSize: 11))),
                      PopupMenuItem(value: 'top_left', child: Text('Top Left', style: TextStyle(fontSize: 11))),
                      PopupMenuItem(value: 'bottom_right', child: Text('Bottom Right', style: TextStyle(fontSize: 11))),
                      PopupMenuItem(value: 'bottom_left', child: Text('Bottom Left', style: TextStyle(fontSize: 11))),
                    ],
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                      decoration: BoxDecoration(
                        color: AppTheme.surfaceDim,
                        borderRadius: BorderRadius.circular(6),
                        border: Border.all(color: AppTheme.borderGlass),
                      ),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Text(
                            _pipPosition.replaceAll('_', ' ').toUpperCase(),
                            style: TextStyle(fontSize: 10.5, color: AppTheme.primaryText, fontWeight: FontWeight.bold),
                          ),
                          const SizedBox(width: 4),
                          Icon(Icons.keyboard_arrow_down, size: 14, color: AppTheme.secondaryText),
                        ],
                      ),
                    ),
                  ),
                ],
              ),
            ],
            if (widget.clip.isVideo) ...[
              const SizedBox(height: 12),
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text(
                    'B-roll Clip Audio',
                    style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText),
                  ),
                  Transform.scale(
                    scale: 0.78,
                    child: Switch(
                      value: _hasAudio,
                      activeThumbColor: AppTheme.accentOrange,
                      onChanged: (val) {
                        setState(() => _hasAudio = val);
                        _applyChanges();
                      },
                    ),
                  ),
                ],
              ),
              if (_hasAudio)
                SliderTheme(
                  data: AppTheme.premiumSliderTheme(context),
                  child: Slider(
                    value: _volume.clamp(0.0, 1.0),
                    min: 0.0,
                    max: 1.0,
                    onChanged: (v) {
                      setState(() => _volume = v);
                      _applyChanges();
                    },
                  ),
                ),
            ],
            const SizedBox(height: 14),

            // ── Entrance Transition ──────────────────────────────────────────
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Expanded(
                  child: Text(
                    'Split / In Entrance',
                    style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText),
                  ),
                ),
                const SizedBox(width: 8),
                PopupMenuButton<String>(
                  tooltip: 'Transition Entrance',
                  color: AppTheme.cardBgElevated,
                  child: Container(
                    padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                    decoration: BoxDecoration(
                      color: AppTheme.surfaceDim,
                      borderRadius: BorderRadius.circular(6),
                      border: Border.all(color: AppTheme.borderGlass),
                    ),
                    child: Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        Text(
                          _formatTransitionLabel(_transitionIn),
                          style: TextStyle(fontSize: 11, color: AppTheme.primaryText, fontWeight: FontWeight.bold),
                        ),
                        const SizedBox(width: 4),
                        Icon(Icons.keyboard_arrow_down, size: 14, color: AppTheme.secondaryText),
                      ],
                    ),
                  ),
                  onSelected: (val) {
                    setState(() => _transitionIn = val);
                    _applyChanges();
                  },
                  itemBuilder: (_) => const [
                    PopupMenuItem(value: 'slide_top', child: Text('Slide in top', style: TextStyle(fontSize: 11))),
                    PopupMenuItem(value: 'fade', child: Text('Fade in', style: TextStyle(fontSize: 11))),
                    PopupMenuItem(value: 'zoom_in', child: Text('Zoom in', style: TextStyle(fontSize: 11))),
                    PopupMenuItem(value: 'slide_left', child: Text('Slide in left', style: TextStyle(fontSize: 11))),
                    PopupMenuItem(value: 'none', child: Text('None (Instant)', style: TextStyle(fontSize: 11))),
                  ],
                ),
              ],
            ),
            const SizedBox(height: 18),

            // ── Change Asset Button ──────────────────────────────────────────
            SizedBox(
              width: double.infinity,
              child: ElevatedButton.icon(
                icon: const Icon(Icons.swap_horiz, size: 16),
                label: const Text(
                  'Change Asset',
                  style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold),
                ),
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppTheme.accentOrange,
                  foregroundColor: Colors.white,
                  padding: const EdgeInsets.symmetric(vertical: 11),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                ),
                onPressed: () {
                  Navigator.pop(context);
                  widget.onReplaceMedia();
                },
              ),
            ),
            const SizedBox(height: 8),

            // ── Remove Button ────────────────────────────────────────────────
            SizedBox(
              width: double.infinity,
              child: OutlinedButton.icon(
                icon: Icon(Icons.delete_outline, size: 15, color: AppTheme.accentRed),
                label: Text(
                  'Remove B-roll',
                  style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.accentRed),
                ),
                style: OutlinedButton.styleFrom(
                  side: BorderSide(color: AppTheme.accentRed.withValues(alpha: 0.4)),
                  padding: const EdgeInsets.symmetric(vertical: 9),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                ),
                onPressed: () {
                  Navigator.pop(context);
                  widget.onRemove();
                },
              ),
            ),
          ],
        ),
      ),
    ),
  );
}

  Widget _buildLayoutOption({
    required String id,
    required String title,
    required String subtitle,
    required IconData icon,
  }) {
    final isSelected = _layout == id;
    return InkWell(
      onTap: () {
        setState(() => _layout = id);
        _applyChanges();
      },
      borderRadius: BorderRadius.circular(8),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
        color: isSelected ? AppTheme.accentOrange.withValues(alpha: 0.12) : Colors.transparent,
        child: Row(
          children: [
            Icon(
              icon,
              size: 18,
              color: isSelected ? AppTheme.accentOrange : AppTheme.secondaryText,
            ),
            const SizedBox(width: 10),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    title,
                    style: TextStyle(
                      fontSize: 11.5,
                      fontWeight: isSelected ? FontWeight.bold : FontWeight.w600,
                      color: isSelected ? AppTheme.accentOrange : AppTheme.primaryText,
                    ),
                  ),
                  Text(
                    subtitle,
                    style: TextStyle(fontSize: 9.5, color: AppTheme.secondaryText),
                  ),
                ],
              ),
            ),
            if (isSelected)
              Icon(Icons.check_circle, size: 16, color: AppTheme.accentOrange),
          ],
        ),
      ),
    );
  }

  String _formatTransitionLabel(String trans) {
    switch (trans) {
      case 'slide_top':
        return 'Slide in top';
      case 'fade':
        return 'Fade in';
      case 'zoom_in':
        return 'Zoom in';
      case 'slide_left':
        return 'Slide in left';
      case 'none':
        return 'None';
      default:
        return trans;
    }
  }
}
