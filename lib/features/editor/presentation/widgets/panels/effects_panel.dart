// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../app/theme.dart';
import '../../../../../core/audio/audio_service.dart';
import '../../../../../core/utils/time_format_utils.dart';
import '../../controllers/editor_controller.dart';

/// Effects & Studio Enhancement Panel:
/// - Color Grade: Brightness, Contrast, Saturation, Warmth sliders (0–200, def 100)
/// - Caption Motion Moves: Kinetic emphasis animations (Punch in, Punch out, Shake, Blur pulse)
/// - Cover Frame: Freeze frame at playhead for export thumbnail
/// - Title Lines: Backdrop selection (Solid, Blur, None) & Darkness slider
/// - CTA Overlays: Persistent call-to-action banner rendered in Hook Title layer
class EffectsPanel extends ConsumerStatefulWidget {
  const EffectsPanel({super.key});

  @override
  ConsumerState<EffectsPanel> createState() => _EffectsPanelState();
}

class _EffectsPanelState extends ConsumerState<EffectsPanel> {

  void _showCtaPickerDialog() {
    AudioService.instance.playSfx('click', 0.4);
    showDialog<void>(
      context: context,
      builder: (ctx) => AlertDialog(
        backgroundColor: AppTheme.cardBgElevated,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(14),
          side: BorderSide(color: AppTheme.borderGlass),
        ),
        title: Row(
          children: [
            Icon(Icons.touch_app_outlined, size: 20, color: AppTheme.accentOrange),
            const SizedBox(width: 8),
            Text(
              'Add CTA Widget',
              style: TextStyle(fontSize: 15, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
            ),
          ],
        ),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            _buildCtaOption(ctx, '🔔 Subscribe & Bell', 'Animated YouTube/Creator notification bell'),
            _buildCtaOption(ctx, '➕ Follow For More', 'Pill badge for TikTok & Instagram reels'),
            _buildCtaOption(ctx, '👍 Like & Share', 'Social media engagement reminder banner'),
            _buildCtaOption(ctx, '💬 Comment Below', 'Question prompt for comment engagement'),
            _buildCtaOption(ctx, '🔗 Link in Bio', 'Bio link overlay badge'),
          ],
        ),
      ),
    );
  }

  Widget _buildCtaOption(BuildContext ctx, String title, String subtitle) {
    return ListTile(
      dense: true,
      contentPadding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
      title: Text(title, style: TextStyle(fontSize: 13, fontWeight: FontWeight.w600, color: AppTheme.primaryText)),
      subtitle: Text(subtitle, style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
      hoverColor: AppTheme.hoverBg,
      onTap: () {
        Navigator.pop(ctx);
        AudioService.instance.playSfx('pop', 0.4);
        final editorState = ref.read(editorProvider);
        final currentTime = editorState.currentTime;
        final notifier = ref.read(editorProvider.notifier);
        notifier.updateHookTitleConfig(
          editorState.hookTitleConfig.copyWith(
            text: title,
            isVisible: true,
            positionYPct: 14.0,
            durationSeconds: (currentTime + 4.0).clamp(3.0, 30.0),
          ),
        );
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text('Set CTA banner "$title" for 0:00–${TimeFormatUtils.formatSmartTime((currentTime + 4.0).clamp(3.0, 30.0))}'),
            backgroundColor: AppTheme.accentGreen,
            duration: const Duration(seconds: 2),
          ),
        );
      },
    );
  }

  void _applyCameraMove(String name) {
    final currentTime = ref.read(editorProvider).currentTime;
    final mappedAnim = switch (name.toLowerCase()) {
      'punch in' => 'pop_in_zoom',
      'punch out' => 'zoom_out',
      'camera shake' => 'kinetic_tilt',
      'blur pulse' => 'scale_bounce',
      _ => 'pop_in',
    };
    ref.read(editorProvider.notifier).updateCaptionAnimation(mappedAnim);
    AudioService.instance.playSfx('whoosh_fast', 0.5);
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text('$name applied at ${TimeFormatUtils.formatSmartTime(currentTime)}'),
        backgroundColor: AppTheme.accentOrange,
        duration: const Duration(seconds: 1),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final state = ref.watch(editorProvider);
    final notifier = ref.read(editorProvider.notifier);

    final brightnessVal = (state.videoBrightness * 100).round();
    final contrastVal = (state.videoContrast * 100).round();
    final saturationVal = (state.videoSaturation * 100).round();
    final warmthVal = (state.videoTemperature * 100).round();
    final darknessPct = (state.titleLineDarkness * 100).round();

    final isColorGraded = brightnessVal != 100 || contrastVal != 100 || saturationVal != 100 || warmthVal != 100;

    return SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Section: Color Grade
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'Color grade',
                style: TextStyle(
                  fontSize: 12,
                  fontWeight: FontWeight.bold,
                  color: AppTheme.secondaryText,
                  letterSpacing: 0.5,
                ),
              ),
              if (isColorGraded)
                InkWell(
                  onTap: () {
                    AudioService.instance.playSfx('click', 0.3);
                    notifier.resetVideoColorGrading();
                  },
                  borderRadius: BorderRadius.circular(4),
                  child: Padding(
                    padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                    child: Text(
                      'Reset',
                      style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.accentOrange),
                    ),
                  ),
                ),
            ],
          ),
          const SizedBox(height: 12),

          _buildGradeSlider(
            label: 'Brightness',
            val: brightnessVal,
            onChanged: (v) => notifier.updateVideoColorGrading(brightness: v / 100.0),
          ),
          const SizedBox(height: 10),

          _buildGradeSlider(
            label: 'Contrast',
            val: contrastVal,
            onChanged: (v) => notifier.updateVideoColorGrading(contrast: v / 100.0),
          ),
          const SizedBox(height: 10),

          _buildGradeSlider(
            label: 'Saturation',
            val: saturationVal,
            onChanged: (v) => notifier.updateVideoColorGrading(saturation: v / 100.0),
          ),
          const SizedBox(height: 10),

          _buildGradeSlider(
            label: 'Warmth',
            val: warmthVal,
            onChanged: (v) => notifier.updateVideoColorGrading(temperature: v / 100.0),
          ),

          const SizedBox(height: 24),
          Divider(color: AppTheme.dividerColor, height: 1),
          const SizedBox(height: 18),

          // Section: Kinetic caption & emphasis moves
          Text(
            'Caption motion moves',
            style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.secondaryText),
          ),
          const SizedBox(height: 4),
          Text(
            'Sets the active kinetic caption motion preset across preview and export.',
            style: TextStyle(fontSize: 11, color: AppTheme.mutedText),
          ),
          const SizedBox(height: 12),

          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              _buildCameraMoveButton(
                '+ Punch in',
                state.captionAnimation == 'pop_in_zoom',
                () => _applyCameraMove('Punch in'),
              ),
              _buildCameraMoveButton(
                '+ Punch out',
                state.captionAnimation == 'zoom_out',
                () => _applyCameraMove('Punch out'),
              ),
              _buildCameraMoveButton(
                '+ Shake',
                state.captionAnimation == 'kinetic_tilt',
                () => _applyCameraMove('Camera Shake'),
              ),
              _buildCameraMoveButton(
                '+ Blur pulse',
                state.captionAnimation == 'scale_bounce',
                () => _applyCameraMove('Blur pulse'),
              ),
            ],
          ),

          const SizedBox(height: 24),
          Divider(color: AppTheme.dividerColor, height: 1),
          const SizedBox(height: 18),

          // Section: Cover frame
          Text(
            'Cover frame',
            style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.secondaryText),
          ),
          const SizedBox(height: 4),
          Text(
            'Freezes a frame at the start of the export — platforms use it as the thumbnail.',
            style: TextStyle(fontSize: 11, color: AppTheme.mutedText),
          ),
          const SizedBox(height: 10),

          Row(
            children: [
              OutlinedButton(
                style: OutlinedButton.styleFrom(
                  foregroundColor: AppTheme.primaryText,
                  side: BorderSide(color: AppTheme.borderGlass),
                  padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
                ),
                onPressed: () {
                  final t = state.currentTime;
                  notifier.setCoverFrame(t);
                  AudioService.instance.playSfx('ding', 0.4);
                  ScaffoldMessenger.of(context).showSnackBar(
                    SnackBar(
                      content: Text('Cover frame frozen at ${TimeFormatUtils.formatSmartTime(t)}'),
                      backgroundColor: AppTheme.accentGreen,
                      duration: const Duration(seconds: 1),
                    ),
                  );
                },
                child: const Text('Use current frame', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
              ),
              if (state.coverFrameTime != null) ...[
                const SizedBox(width: 10),
                Chip(
                  labelPadding: const EdgeInsets.symmetric(horizontal: 4),
                  backgroundColor: AppTheme.surfaceDim,
                  label: Text(
                    TimeFormatUtils.formatSmartTime(state.coverFrameTime!),
                    style: TextStyle(fontSize: 11, color: AppTheme.accentOrange, fontWeight: FontWeight.bold),
                  ),
                  deleteIcon: Icon(Icons.close, size: 13, color: AppTheme.mutedText),
                  onDeleted: () {
                    notifier.setCoverFrame(null);
                  },
                ),
              ],
            ],
          ),

          const SizedBox(height: 24),
          Divider(color: AppTheme.dividerColor, height: 1),
          const SizedBox(height: 18),

          // Section: Title lines
          Text(
            'Title lines',
            style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.secondaryText),
          ),
          const SizedBox(height: 4),
          Text(
            'Mark a caption with the T button in the Caption tab and it plays over a backdrop. Choose how that backdrop looks:',
            style: TextStyle(fontSize: 11, color: AppTheme.mutedText),
          ),
          const SizedBox(height: 10),

          // Segmented choices: Solid, Blur, None
          Row(
            children: [
              Expanded(
                child: _buildBackdropCard(
                  title: 'Solid',
                  subtitle: 'Flat color',
                  selected: state.titleLineBackdrop == 'solid',
                  onTap: () => notifier.setTitleLineBackdrop(backdrop: 'solid'),
                ),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: _buildBackdropCard(
                  title: 'Blur',
                  subtitle: 'Frosted in-stream',
                  selected: state.titleLineBackdrop == 'blur',
                  onTap: () => notifier.setTitleLineBackdrop(backdrop: 'blur'),
                ),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: _buildBackdropCard(
                  title: 'None',
                  subtitle: 'No backdrop',
                  selected: state.titleLineBackdrop == 'none',
                  onTap: () => notifier.setTitleLineBackdrop(backdrop: 'none'),
                ),
              ),
            ],
          ),
          const SizedBox(height: 10),

          Text(
            state.titleChunkIndices.isNotEmpty
                ? '${state.titleChunkIndices.length} caption${state.titleChunkIndices.length == 1 ? "" : "s"} marked as title line — backdrop active!'
                : 'No caption is marked as a title yet, so this won\'t show. Mark one with the T button in the Caption tab',
            style: TextStyle(
              fontSize: 10.5,
              fontStyle: state.titleChunkIndices.isNotEmpty ? FontStyle.normal : FontStyle.italic,
              fontWeight: state.titleChunkIndices.isNotEmpty ? FontWeight.w600 : FontWeight.normal,
              color: state.titleChunkIndices.isNotEmpty ? AppTheme.accentGreen : AppTheme.mutedText,
            ),
          ),
          const SizedBox(height: 12),

          // Backdrop darkness slider
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'Backdrop darkness',
                style: TextStyle(fontSize: 11.5, color: AppTheme.secondaryText),
              ),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                decoration: BoxDecoration(
                  color: AppTheme.surfaceDim,
                  borderRadius: BorderRadius.circular(4),
                  border: Border.all(color: AppTheme.borderGlass),
                ),
                child: Text(
                  '$darknessPct%',
                  style: TextStyle(fontSize: 11, fontFamily: 'monospace', fontWeight: FontWeight.bold, color: AppTheme.primaryText),
                ),
              ),
            ],
          ),
          SliderTheme(
            data: AppTheme.premiumSliderTheme(context).copyWith(
              activeTrackColor: AppTheme.accentOrange,
              thumbColor: AppTheme.accentOrange,
            ),
            child: Slider(
              value: darknessPct.toDouble(),
              min: 0,
              max: 100,
              onChangeStart: (_) => notifier.beginHistoryBatch(),
              onChanged: (v) => notifier.setTitleLineBackdrop(darkness: v / 100.0),
              onChangeEnd: (_) => notifier.endHistoryBatch(),
            ),
          ),

          const SizedBox(height: 24),
          Divider(color: AppTheme.dividerColor, height: 1),
          const SizedBox(height: 18),

          // Section: CTA widgets
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'CTA widgets',
                    style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.secondaryText),
                  ),
                  const SizedBox(height: 2),
                  Text(
                    'Animated subscribe / comment / link overlays.',
                    style: TextStyle(fontSize: 11, color: AppTheme.mutedText),
                  ),
                ],
              ),
              ElevatedButton.icon(
                icon: const Icon(Icons.add, size: 14),
                label: const Text('+ Add', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppTheme.accentOrange,
                  foregroundColor: AppTheme.onAccentText,
                  padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
                  elevation: 0,
                ),
                onPressed: _showCtaPickerDialog,
              ),
            ],
          ),
          const SizedBox(height: 10),

          if (!state.hookTitleConfig.isVisible || !state.hookTitleConfig.hasText)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: 8),
              child: Text(
                'No active CTA or Hook banner — add one to display in the preview & export.',
                style: TextStyle(fontSize: 11, fontStyle: FontStyle.italic, color: AppTheme.mutedText),
              ),
            )
          else
            Container(
              margin: const EdgeInsets.only(bottom: 6),
              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
              decoration: BoxDecoration(
                color: AppTheme.surfaceDim,
                borderRadius: BorderRadius.circular(6),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: Row(
                children: [
                  Expanded(
                    child: Text(
                      state.hookTitleConfig.text,
                      style: TextStyle(fontSize: 12, fontWeight: FontWeight.w600, color: AppTheme.primaryText),
                    ),
                  ),
                  IconButton(
                    icon: Icon(Icons.close, size: 14, color: AppTheme.mutedText),
                    visualDensity: VisualDensity.compact,
                    padding: EdgeInsets.zero,
                    constraints: const BoxConstraints(minWidth: 24, minHeight: 24),
                    onPressed: () {
                      notifier.updateHookTitleConfig(
                        state.hookTitleConfig.copyWith(text: '', isVisible: false),
                      );
                    },
                  ),
                ],
              ),
            ),
        ],
      ),
    );
  }

  Widget _buildGradeSlider({
    required String label,
    required int val,
    required ValueChanged<double> onChanged,
  }) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Text(label, style: TextStyle(fontSize: 11.5, color: AppTheme.secondaryText)),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
              decoration: BoxDecoration(
                color: AppTheme.surfaceDim,
                borderRadius: BorderRadius.circular(4),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: Text(
                '$val',
                style: TextStyle(fontSize: 11, fontFamily: 'monospace', fontWeight: FontWeight.bold, color: AppTheme.primaryText),
              ),
            ),
          ],
        ),
        SliderTheme(
          data: AppTheme.premiumSliderTheme(context).copyWith(
            activeTrackColor: AppTheme.accentOrange,
            thumbColor: AppTheme.accentOrange,
          ),
          child: Slider(
            value: val.toDouble(),
            min: 0,
            max: 200,
            onChangeStart: (_) => ref.read(editorProvider.notifier).beginHistoryBatch(),
            onChanged: onChanged,
            onChangeEnd: (_) => ref.read(editorProvider.notifier).endHistoryBatch(),
          ),
        ),
      ],
    );
  }

  Widget _buildCameraMoveButton(String label, bool isSelected, VoidCallback onTap) {
    return OutlinedButton(
      style: OutlinedButton.styleFrom(
        foregroundColor: isSelected ? AppTheme.accentOrange : AppTheme.primaryText,
        backgroundColor: isSelected ? AppTheme.accentOrange.withValues(alpha: 0.14) : null,
        side: BorderSide(color: isSelected ? AppTheme.accentOrange : AppTheme.borderGlass),
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
      ),
      onPressed: onTap,
      child: Text(label, style: const TextStyle(fontSize: 11, fontWeight: FontWeight.w600)),
    );
  }

  Widget _buildBackdropCard({
    required String title,
    required String subtitle,
    required bool selected,
    required VoidCallback onTap,
  }) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(8),
      child: Container(
        padding: const EdgeInsets.symmetric(vertical: 8, horizontal: 6),
        decoration: BoxDecoration(
          color: selected ? AppTheme.accentOrange.withValues(alpha: 0.15) : AppTheme.surfaceDim,
          borderRadius: BorderRadius.circular(8),
          border: Border.all(
            color: selected ? AppTheme.accentOrange : AppTheme.borderGlass,
            width: selected ? 1.5 : 1.0,
          ),
        ),
        child: Column(
          children: [
            Text(
              title,
              style: TextStyle(
                fontSize: 12,
                fontWeight: FontWeight.bold,
                color: selected ? AppTheme.accentOrange : AppTheme.primaryText,
              ),
            ),
            const SizedBox(height: 2),
            Text(
              subtitle,
              textAlign: TextAlign.center,
              style: TextStyle(fontSize: 9.5, color: AppTheme.mutedText),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
          ],
        ),
      ),
    );
  }
}
