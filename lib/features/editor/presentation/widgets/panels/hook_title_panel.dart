// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:file_picker/file_picker.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../app/theme.dart';
import '../../../../../app/theme_provider.dart';
import '../../../../../core/audio/audio_service.dart';
import '../../../../../core/fonts/font_service.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/utils/color_utils.dart';
import '../../../../../core/video/hook_title_models.dart';
import '../../../../../core/video/transcript_ai_enrichment_service.dart';
import '../../controllers/editor_controller.dart';
import '../../controllers/editor_state.dart';

/// Studio Sidebar Panel for customizing video opening Hook Titles.
///
/// 1:1 match to professional short-form viral editor architectures:
/// - Navigation header with `← Hook Title` back button
/// - Header status badge `[ ✨ Hook Title ]` with `[ ⏱ Time ]`, `[ ⟳ Refresh ]`, `[ 🗑 Delete ]`
/// - Editable hook statement textarea with smart keyword highlighting
/// - 3-column Theme Preset Grid featuring 17 viral creator styles (`Tiktok`, `Pierre`, `NEO`, `Sam`, etc.)
/// - Typography controls: font family with custom upload, font weight
/// - Color pickers for text and container background
/// - Responsive sliders for Size (%), Position Y (%), Duration (s), Full-video toggle, Animation toggle
class HookTitlePanel extends ConsumerStatefulWidget {
  const HookTitlePanel({super.key});

  @override
  ConsumerState<HookTitlePanel> createState() => _HookTitlePanelState();
}

class _HookTitlePanelState extends ConsumerState<HookTitlePanel> {
  late TextEditingController _textController;
  String _activeFilter = 'All'; // 'All' | 'Archived'

  static const List<String> _kCuratedFonts = [
    'Outfit',
    'Montserrat',
    'Bebas Neue',
    'Inter',
    'Poppins',
    'Roboto',
    'Open Sans',
    'Metropolis',
  ];

  static const List<String> _kFontWeights = [
    'Normal',
    'Medium',
    'SemiBold',
    'Bold',
    'ExtraBold',
    'Black',
  ];

  @override
  void initState() {
    super.initState();
    final config = ref.read(editorProvider).hookTitleConfig;
    _textController = TextEditingController(text: config.text);
  }

  @override
  void dispose() {
    _textController.dispose();
    super.dispose();
  }

  void _updateConfig(HookTitleConfig newConfig) {
    ref.read(editorProvider.notifier).updateHookTitleConfig(newConfig);
  }

  Future<void> _refreshHookFromAI() async {
    final project = ref.read(editorProvider).project;
    if (project == null || project.words.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: const Text('Please transcribe audio to generate an AI hook title.'),
          backgroundColor: AppTheme.accentOrange,
        ),
      );
      return;
    }

    try {
      final enrichment = await TranscriptAiEnrichmentService.instance.enrichTranscript(
        words: project.words,
        videoDuration: project.duration,
      );

      if (enrichment.hookTitle.isNotEmpty) {
        _textController.text = enrichment.hookTitle;
        final current = ref.read(editorProvider).hookTitleConfig;
        _updateConfig(current.copyWith(text: enrichment.hookTitle, isVisible: true));
        await AudioService.instance.playSfx('ding', 0.5);
        if (mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text('AI Hook refreshed: "${enrichment.hookTitle}"'),
              backgroundColor: AppTheme.accentGreen,
              duration: const Duration(seconds: 2),
            ),
          );
        }
      }
    } catch (e) {
      LoggerService.instance.error('HookTitlePanel', 'Failed to refresh AI hook: $e');
    }
  }

  Future<void> _uploadCustomFont() async {
    try {
      final result = await FilePicker.pickFiles(
        type: FileType.custom,
        allowedExtensions: ['ttf', 'otf', 'woff', 'woff2'],
      );
      if (result != null && result.files.isNotEmpty) {
        final f = result.files.first;
        final path = kIsWeb ? null : f.path;
        if (path != null) {
          final fontName = await FontService.instance.importFont(path);
          if (fontName != null) {
            final current = ref.read(editorProvider).hookTitleConfig;
            _updateConfig(current.copyWith(fontFamily: fontName));
            if (mounted) {
              ScaffoldMessenger.of(context).showSnackBar(
                SnackBar(
                  content: Text('Custom font loaded: $fontName'),
                  backgroundColor: AppTheme.accentGreen,
                ),
              );
            }
          }
        }
      }
    } catch (e) {
      LoggerService.instance.error('HookTitlePanel', 'Font upload failed: $e');
    }
  }

  void _showColorPicker({
    required BuildContext context,
    required String title,
    required Color currentColor,
    required ValueChanged<Color> onColorChanged,
  }) {
    final swatches = [
      Colors.white,
      Colors.black,
      const Color(0xFF1E293B),
      const Color(0xFF0F172A),
      const Color(0xFF22C55E),
      const Color(0xFF4ADE80),
      const Color(0xFFFACC15),
      const Color(0xFFF97316),
      const Color(0xFFEF4444),
      const Color(0xFF06B6D4),
      const Color(0xFF8B5CF6),
      const Color(0xFFEC4899),
    ];

    showModalBottomSheet<void>(
      context: context,
      backgroundColor: AppTheme.cardBgElevated,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(16)),
      ),
      builder: (ctx) => Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              title,
              style: TextStyle(
                color: AppTheme.primaryText,
                fontSize: 15,
                fontWeight: FontWeight.bold,
              ),
            ),
            const SizedBox(height: 16),
            Wrap(
              spacing: 12,
              runSpacing: 12,
              children: swatches.map((color) {
                final isSelected = currentColor.toARGB32() == color.toARGB32();
                return GestureDetector(
                  onTap: () {
                    onColorChanged(color);
                    Navigator.pop(ctx);
                  },
                  child: Container(
                    width: 38,
                    height: 38,
                    decoration: BoxDecoration(
                      color: color,
                      shape: BoxShape.circle,
                      border: Border.all(
                        color: isSelected ? AppTheme.accentOrange : AppTheme.borderGlass,
                        width: isSelected ? 3 : 1.5,
                      ),
                      boxShadow: [
                        BoxShadow(
                          color: Colors.black.withValues(alpha: 0.2),
                          blurRadius: 4,
                        ),
                      ],
                    ),
                  ),
                );
              }).toList(),
            ),
            const SizedBox(height: 12),
          ],
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    ref.watch(themeProvider);
    final config = ref.watch(editorProvider.select((s) => s.hookTitleConfig));
    if (_textController.text != config.text && !FocusScope.of(context).hasFocus) {
      _textController.text = config.text;
    }
    final availableFonts = <String>{
      ..._kCuratedFonts,
      if (config.fontFamily.isNotEmpty) config.fontFamily,
    }.toList();

    return Scaffold(
      backgroundColor: AppTheme.transparent,
      body: SingleChildScrollView(
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            // Top Navigation Bar (← Hook Title)
            Row(
              children: [
                IconButton(
                  icon: const Icon(Icons.arrow_back, size: 20),
                  color: AppTheme.primaryText,
                  tooltip: 'Back',
                  padding: EdgeInsets.zero,
                  constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
                  onPressed: () {
                    final prevTab = ref.read(editorProvider).previousTab;
                    ref.read(editorProvider.notifier).setActiveTab(
                      prevTab != EditorTab.hookTitle ? prevTab : EditorTab.caption,
                    );
                  },
                ),
                const SizedBox(width: 8),
                Text(
                  'Hook Title',
                  style: TextStyle(
                    fontSize: 16,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.primaryText,
                  ),
                ),
              ],
            ),
            const SizedBox(height: 12),

            // Badge Capsule Card [ ✨ Hook Title ] with Time, Refresh, Delete
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
              decoration: BoxDecoration(
                color: AppTheme.cardBgElevated,
                borderRadius: BorderRadius.circular(10),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: Row(
                children: [
                  Icon(Icons.auto_awesome, size: 15, color: AppTheme.accentOrange),
                  const SizedBox(width: 6),
                  Text(
                    'Hook Title',
                    style: TextStyle(
                      fontSize: 12,
                      fontWeight: FontWeight.bold,
                      color: AppTheme.accentOrange,
                    ),
                  ),
                  const Spacer(),
                  IconButton(
                    icon: Icon(Icons.access_time, size: 16, color: AppTheme.mutedText),
                    tooltip: 'Duration: ${config.durationSeconds.toStringAsFixed(1)}s (Click to cycle)',
                    padding: const EdgeInsets.all(4),
                    constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                    onPressed: () {
                      final nextDur = config.durationSeconds < 3.0
                          ? 5.0
                          : (config.durationSeconds < 6.0 ? 8.0 : (config.durationSeconds < 9.0 ? 10.0 : 2.5));
                      _updateConfig(config.copyWith(durationSeconds: nextDur));
                    },
                  ),
                  IconButton(
                    icon: Icon(Icons.refresh, size: 16, color: AppTheme.secondaryText),
                    tooltip: 'Regenerate AI Hook',
                    padding: const EdgeInsets.all(4),
                    constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                    onPressed: _refreshHookFromAI,
                  ),
                  IconButton(
                    icon: Icon(Icons.delete_outline, size: 16, color: AppTheme.accentRed),
                    tooltip: 'Delete Hook Title',
                    padding: const EdgeInsets.all(4),
                    constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                    onPressed: () {
                      _textController.clear();
                      _updateConfig(config.copyWith(isVisible: false, text: ''));
                    },
                  ),
                ],
              ),
            ),
            const SizedBox(height: 14),

            // Editable Text Area
            Container(
              decoration: BoxDecoration(
                color: AppTheme.cardBg,
                borderRadius: BorderRadius.circular(12),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              padding: const EdgeInsets.all(12),
              child: TextField(
                controller: _textController,
                maxLines: 3,
                style: TextStyle(
                  fontSize: 14,
                  fontWeight: FontWeight.w600,
                  color: AppTheme.primaryText,
                  height: 1.3,
                ),
                decoration: const InputDecoration(
                  border: InputBorder.none,
                  hintText: 'Enter attention-grabbing hook title...',
                  isDense: true,
                  contentPadding: EdgeInsets.zero,
                ),
                onChanged: (val) {
                  _updateConfig(config.copyWith(text: val, isVisible: true));
                },
              ),
            ),
            const SizedBox(height: 18),

            // Theme Preset Section
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Text(
                  'Theme',
                  style: TextStyle(
                    fontSize: 13,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.primaryText,
                  ),
                ),
                Row(
                  children: [
                    _buildFilterPill('All', _activeFilter == 'All', () {
                      setState(() => _activeFilter = 'All');
                    }),
                    const SizedBox(width: 6),
                    _buildFilterPill('Archived', _activeFilter == 'Archived', () {
                      setState(() => _activeFilter = 'Archived');
                    }),
                  ],
                ),
              ],
            ),
            const SizedBox(height: 12),

            // 3-Column Theme Grid
            _buildThemeGrid(config),
            const SizedBox(height: 20),

            // Font Family Dropdown
            Text(
              'Font Family',
              style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
            ),
            const SizedBox(height: 6),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 12),
              decoration: BoxDecoration(
                color: AppTheme.cardBgElevated,
                borderRadius: BorderRadius.circular(8),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: DropdownButtonHideUnderline(
                child: DropdownButton<String>(
                  value: availableFonts.contains(config.fontFamily) ? config.fontFamily : availableFonts.first,
                  isExpanded: true,
                  dropdownColor: AppTheme.cardBgElevated,
                  icon: Icon(Icons.keyboard_arrow_down, size: 18, color: AppTheme.secondaryText),
                  items: availableFonts.map((font) {
                    return DropdownMenuItem(
                      value: font,
                      child: Text(font, style: TextStyle(fontSize: 13, color: AppTheme.primaryText)),
                    );
                  }).toList(),
                  onChanged: (font) {
                    if (font != null) {
                      _updateConfig(config.copyWith(fontFamily: font));
                    }
                  },
                ),
              ),
            ),
            const SizedBox(height: 4),
            InkWell(
              onTap: _uploadCustomFont,
              child: Padding(
                padding: const EdgeInsets.symmetric(vertical: 4),
                child: Text(
                  'Upload your own font',
                  style: TextStyle(
                    fontSize: 11,
                    color: AppTheme.accentOrange,
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ),
            ),
            const SizedBox(height: 14),

            // Font Weight Dropdown
            Text(
              'Font Weight',
              style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
            ),
            const SizedBox(height: 6),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 12),
              decoration: BoxDecoration(
                color: AppTheme.cardBgElevated,
                borderRadius: BorderRadius.circular(8),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: DropdownButtonHideUnderline(
                child: DropdownButton<String>(
                  value: _kFontWeights.firstWhere(
                    (w) => w.toLowerCase() == config.fontWeight.toLowerCase(),
                    orElse: () => 'Bold',
                  ),
                  isExpanded: true,
                  dropdownColor: AppTheme.cardBgElevated,
                  icon: Icon(Icons.keyboard_arrow_down, size: 18, color: AppTheme.secondaryText),
                  items: _kFontWeights.map((w) {
                    return DropdownMenuItem(
                      value: w,
                      child: Text(w, style: TextStyle(fontSize: 13, color: AppTheme.primaryText)),
                    );
                  }).toList(),
                  onChanged: (w) {
                    if (w != null) {
                      _updateConfig(config.copyWith(fontWeight: w.toLowerCase()));
                    }
                  },
                ),
              ),
            ),
            const SizedBox(height: 16),

            // Font & Background Color Swatches
            Row(
              children: [
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        'Font color',
                        style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
                      ),
                      const SizedBox(height: 6),
                      GestureDetector(
                        onTap: () => _showColorPicker(
                          context: context,
                          title: 'Select Font Color',
                          currentColor: ColorUtils.fromHex(config.fontColorHex, fallback: Colors.black),
                          onColorChanged: (c) => _updateConfig(config.copyWith(fontColorHex: ColorUtils.toHex6(c))),
                        ),
                        child: Container(
                          height: 38,
                          decoration: BoxDecoration(
                            color: ColorUtils.fromHex(config.fontColorHex, fallback: Colors.black),
                            borderRadius: BorderRadius.circular(8),
                            border: Border.all(color: AppTheme.borderGlass),
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        'Background color',
                        style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
                      ),
                      const SizedBox(height: 6),
                      GestureDetector(
                        onTap: () => _showColorPicker(
                          context: context,
                          title: 'Select Background Color',
                          currentColor: ColorUtils.fromHex(config.backgroundColorHex, fallback: Colors.white),
                          onColorChanged: (c) => _updateConfig(config.copyWith(backgroundColorHex: ColorUtils.toHex6(c))),
                        ),
                        child: Container(
                          height: 38,
                          decoration: BoxDecoration(
                            color: ColorUtils.fromHex(config.backgroundColorHex, fallback: Colors.white),
                            borderRadius: BorderRadius.circular(8),
                            border: Border.all(color: AppTheme.borderGlass),
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
            const SizedBox(height: 20),

            // Size Slider (30%)
            _buildSliderControl(
              label: 'Size',
              valueString: '${config.sizePct.toInt()} %',
              value: config.sizePct,
              min: 10,
              max: 100,
              onChanged: (val) => _updateConfig(config.copyWith(sizePct: val)),
            ),
            const SizedBox(height: 14),

            // Position Y Slider (13%)
            _buildSliderControl(
              label: 'Position Y',
              valueString: '${config.positionYPct.toInt()} %',
              value: config.positionYPct,
              min: 0,
              max: 90,
              onChanged: (val) => _updateConfig(config.copyWith(positionYPct: val)),
            ),
            const SizedBox(height: 14),

            // Duration Slider (2s)
            _buildSliderControl(
              label: 'Duration',
              valueString: '${config.durationSeconds.toStringAsFixed(1)} s',
              value: config.durationSeconds,
              min: 1.0,
              max: 10.0,
              onChanged: (val) => _updateConfig(config.copyWith(durationSeconds: val)),
            ),
            const SizedBox(height: 14),

            // Show for full video Switch
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Text(
                  'Show for full video',
                  style: TextStyle(fontSize: 13, fontWeight: FontWeight.w600, color: AppTheme.primaryText),
                ),
                Switch(
                  value: config.showForFullVideo,
                  activeTrackColor: AppTheme.accentOrange,
                  activeThumbColor: AppTheme.onAccentText,
                  onChanged: (val) => _updateConfig(config.copyWith(showForFullVideo: val)),
                ),
              ],
            ),
            const SizedBox(height: 8),

            // Animation Switch
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Text(
                  'Animation',
                  style: TextStyle(fontSize: 13, fontWeight: FontWeight.w600, color: AppTheme.primaryText),
                ),
                Switch(
                  value: config.enableAnimation,
                  activeTrackColor: AppTheme.accentOrange,
                  activeThumbColor: AppTheme.onAccentText,
                  onChanged: (val) => _updateConfig(config.copyWith(enableAnimation: val)),
                ),
              ],
            ),
            const SizedBox(height: 24),
          ],
        ),
      ),
    );
  }

  Widget _buildFilterPill(String title, bool isSelected, VoidCallback onTap) {
    return GestureDetector(
      onTap: onTap,
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
        decoration: BoxDecoration(
          color: isSelected ? AppTheme.accentOrange : AppTheme.cardBgElevated,
          borderRadius: BorderRadius.circular(14),
          border: Border.all(
            color: isSelected ? AppTheme.accentOrange : AppTheme.borderGlass,
          ),
        ),
        child: Text(
          title,
          style: TextStyle(
            fontSize: 11,
            fontWeight: isSelected ? FontWeight.bold : FontWeight.normal,
            color: isSelected ? AppTheme.onAccentText : AppTheme.secondaryText,
          ),
        ),
      ),
    );
  }

  Widget _buildThemeGrid(HookTitleConfig config) {
    final themes = _activeFilter == 'Archived'
        ? kHookTitleThemes.reversed.take(6).toList()
        : kHookTitleThemes;

    return GridView.builder(
      shrinkWrap: true,
      physics: const NeverScrollableScrollPhysics(),
      itemCount: themes.length,
      gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
        crossAxisCount: 3,
        crossAxisSpacing: 8,
        mainAxisSpacing: 8,
        childAspectRatio: 2.1,
      ),
      itemBuilder: (context, index) {
        final t = themes[index];
        final isSelected = config.themeId == t.id;

        return GestureDetector(
          onTap: () {
            AudioService.instance.playSfx('click', 0.4);
            _updateConfig(config.copyWith(
              themeId: t.id,
              fontColorHex: ColorUtils.toHex6(t.textColor),
              backgroundColorHex: ColorUtils.toHex6(t.backgroundColor),
              fontFamily: t.fontFamily,
              isVisible: true,
            ));
          },
          child: Container(
            decoration: BoxDecoration(
              color: t.backgroundColor,
              borderRadius: BorderRadius.circular(8),
              border: Border.all(
                color: isSelected
                    ? AppTheme.accentOrange
                    : (t.hasBorder ? (t.accentColor ?? Colors.white.withValues(alpha: 0.3)) : AppTheme.borderGlass),
                width: isSelected ? 2.5 : 1.0,
              ),
              boxShadow: t.hasGlow
                  ? [
                      BoxShadow(
                        color: (t.accentColor ?? t.textColor).withValues(alpha: 0.35),
                        blurRadius: 8,
                      ),
                    ]
                  : null,
            ),
            child: Center(
              child: Text(
                t.name,
                style: TextStyle(
                  fontFamily: t.fontFamily,
                  fontSize: 12,
                  fontWeight: FontWeight.bold,
                  color: t.textColor,
                ),
              ),
            ),
          ),
        );
      },
    );
  }

  Widget _buildSliderControl({
    required String label,
    required String valueString,
    required double value,
    required double min,
    required double max,
    required ValueChanged<double> onChanged,
  }) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Text(
              label,
              style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
            ),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
              decoration: BoxDecoration(
                color: AppTheme.cardBgElevated,
                borderRadius: BorderRadius.circular(6),
                border: Border.all(color: AppTheme.borderGlass),
              ),
              child: Text(
                valueString,
                style: TextStyle(fontSize: 11, fontWeight: FontWeight.w600, color: AppTheme.primaryText),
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
            value: value.clamp(min, max),
            min: min,
            max: max,
            onChanged: onChanged,
          ),
        ),
      ],
    );
  }
}
