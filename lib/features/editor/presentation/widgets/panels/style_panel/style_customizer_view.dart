// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:file_picker/file_picker.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/utils/color_utils.dart';
import '../../../../../../core/database/schemas/project.dart';
import '../../../../../../core/fonts/font_service.dart';
import '../../../../../../core/logger/logger_service.dart';
import '../../../../../../l10n/app_localizations.dart';
import '../../../controllers/editor_controller.dart';
import 'retention_bar_section.dart';

/// Dedicated Customization View (Basic & Advanced) for CapStudio style customization.
class StyleCustomizerView extends ConsumerStatefulWidget {
  final ProjectConfigSchema config;
  final String templateName;
  final VoidCallback onBack;
  final VoidCallback onSaveAsNew;

  const StyleCustomizerView({
    super.key,
    required this.config,
    required this.templateName,
    required this.onBack,
    required this.onSaveAsNew,
  });

  @override
  ConsumerState<StyleCustomizerView> createState() => _StyleCustomizerViewState();
}

class _StyleCustomizerViewState extends ConsumerState<StyleCustomizerView> {
  int _activeTabIndex = 0; // 0 = Basic, 1 = Advanced
  late TextEditingController _titleController;
  final bool _isEditingTitle = false;

  @override
  void initState() {
    super.initState();
    _titleController = TextEditingController(text: widget.templateName);
  }

  @override
  void didUpdateWidget(covariant StyleCustomizerView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.templateName != widget.templateName && !_isEditingTitle) {
      _titleController.text = widget.templateName;
    }
  }

  @override
  void dispose() {
    _titleController.dispose();
    super.dispose();
  }

  Future<void> _importCustomFont() async {
    final l10n = AppLocalizations.of(context);
    try {
      final result = await FilePicker.pickFiles(
        type: FileType.custom,
        allowedExtensions: ['ttf', 'otf'],
        dialogTitle: l10n?.selectFontFileDialogTitle ?? 'Select TTF or OTF Font File',
      );
      final pickedFile = result?.files.firstOrNull;
      if (pickedFile != null) {
        final bytes = await pickedFile.readAsBytes();
        final rawName = pickedFile.name;
        final fontName = rawName.contains('.')
            ? rawName.substring(0, rawName.lastIndexOf('.'))
            : rawName;
        final ext = pickedFile.extension;
        final registeredName = await FontService.instance.importFontBytes(
          bytes,
          fontName,
          fileExtension: ext,
        );
        if (registeredName != null) {
          if (!mounted) return;
          ref.read(editorProvider.notifier).updateStyleProp('fontFamily', registeredName);
          if (mounted) {
            ScaffoldMessenger.of(context).showSnackBar(
              SnackBar(
                content: Text(
                  l10n?.fontImportedSuccess(registeredName) ??
                      'Successfully imported and applied custom font: "$registeredName"',
                ),
                backgroundColor: AppTheme.accentGreen,
              ),
            );
          }
        }
      }
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'StyleCustomizerView', 'Error picking font: $e');
    }
  }

  void _showColorPickerModal({
    required String title,
    required String currentColorHex,
    required ValueChanged<String> onColorSelected,
    bool allowTransparent = false,
  }) {
    showDialog<void>(
      context: context,
      builder: (ctx) {
        final textCtrl = TextEditingController(text: currentColorHex.replaceAll('#', '').toUpperCase());
        final palette = [
          '#ffffff',
          '#000000',
          '#22c55e',
          '#facc15',
          '#f97316',
          '#ef4444',
          '#a855f7',
          '#06b6d4',
          '#ec4899',
          '#3b82f6',
        ];

        return AlertDialog(
          backgroundColor: AppTheme.cardBgElevated,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(16),
            side: BorderSide(color: AppTheme.borderGlass),
          ),
          title: Text(
            title,
            style: TextStyle(fontSize: 15, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
          ),
          content: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              // Hex input row
              Row(
                children: [
                  Container(
                    width: 32,
                    height: 32,
                    decoration: BoxDecoration(
                      color: currentColorHex == 'transparent'
                          ? Colors.transparent
                          : ColorUtils.fromHex(currentColorHex),
                      shape: BoxShape.circle,
                      border: Border.all(color: Colors.white24),
                    ),
                    child: currentColorHex == 'transparent'
                        ? const Icon(Icons.block, size: 16, color: Colors.white54)
                        : null,
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: TextField(
                      controller: textCtrl,
                      style: TextStyle(
                        fontFamily: 'monospace',
                        fontWeight: FontWeight.bold,
                        color: AppTheme.primaryText,
                      ),
                      decoration: InputDecoration(
                        prefixText: '#',
                        prefixStyle: TextStyle(
                          fontFamily: 'monospace',
                          color: AppTheme.secondaryText,
                        ),
                        isDense: true,
                        contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
                        border: AppTheme.defaultBorder(radius: 8),
                        focusedBorder: AppTheme.focusedBorder(radius: 8),
                      ),
                      onSubmitted: (val) {
                        final hex = val.trim().replaceAll('#', '');
                        if (hex.length == 6 || hex.length == 8) {
                          onColorSelected('#$hex');
                          Navigator.pop(ctx);
                        }
                      },
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 16),
              Text(
                'PRESETS',
                style: TextStyle(fontSize: 10, fontWeight: FontWeight.bold, color: AppTheme.mutedText, letterSpacing: 1),
              ),
              const SizedBox(height: 8),
              Wrap(
                spacing: 8,
                runSpacing: 8,
                children: [
                  if (allowTransparent)
                    InkWell(
                      onTap: () {
                        onColorSelected('transparent');
                        Navigator.pop(ctx);
                      },
                      borderRadius: BorderRadius.circular(16),
                      child: Container(
                        width: 30,
                        height: 30,
                        decoration: BoxDecoration(
                          shape: BoxShape.circle,
                          border: Border.all(color: AppTheme.borderGlass),
                        ),
                        child: const Icon(Icons.block, size: 14, color: Colors.white70),
                      ),
                    ),
                  ...palette.map((colorHex) {
                    final color = ColorUtils.fromHex(colorHex);
                    return InkWell(
                      onTap: () {
                        onColorSelected(colorHex);
                        Navigator.pop(ctx);
                      },
                      borderRadius: BorderRadius.circular(16),
                      child: Container(
                        width: 30,
                        height: 30,
                        decoration: BoxDecoration(
                          color: color,
                          shape: BoxShape.circle,
                          border: Border.all(
                            color: currentColorHex.toLowerCase() == colorHex.toLowerCase()
                                ? AppTheme.accentOrange
                                : Colors.white24,
                            width: currentColorHex.toLowerCase() == colorHex.toLowerCase() ? 2.5 : 1,
                          ),
                        ),
                      ),
                    );
                  }),
                ],
              ),
            ],
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(ctx),
              child: Text('Cancel', style: TextStyle(color: AppTheme.secondaryText)),
            ),
            ElevatedButton(
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.accentOrange,
                foregroundColor: AppTheme.onAccentText,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
              ),
              onPressed: () {
                final hex = textCtrl.text.trim().replaceAll('#', '');
                if (hex.length == 6 || hex.length == 8) {
                  onColorSelected('#$hex');
                }
                Navigator.pop(ctx);
              },
              child: const Text('Apply'),
            ),
          ],
        );
      },
    );
  }

  // --- CapStudio Style Customizer Widgets ---

  Widget _buildSectionHeader(String label, {IconData? infoIcon, VoidCallback? onInfo}) {
    return Padding(
      padding: const EdgeInsets.only(top: 14.0, bottom: 8.0),
      child: Row(
        children: [
          Text(
            label,
            style: TextStyle(
              fontSize: 13,
              fontWeight: FontWeight.w700,
              color: AppTheme.primaryText,
            ),
          ),
          if (infoIcon != null) ...[
            const SizedBox(width: 4),
            GestureDetector(
              onTap: onInfo,
              child: Icon(infoIcon, size: 14, color: AppTheme.mutedText),
            ),
          ],
        ],
      ),
    );
  }

  Widget _buildNumberSliderRow({
    required String label,
    required double value,
    required double min,
    required double max,
    required ValueChanged<double> onChanged,
    String? unit,
    int fractionDigits = 0,
  }) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4.0),
      child: Row(
        children: [
          Expanded(
            flex: 4,
            child: Text(
              label,
              style: TextStyle(fontSize: 13, color: AppTheme.secondaryText),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
          ),
          const SizedBox(width: 8),
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
            decoration: BoxDecoration(
              border: Border.all(color: AppTheme.borderGlass),
              borderRadius: BorderRadius.circular(6),
              color: AppTheme.cardBgElevated,
            ),
            child: Text(
              '${value.toStringAsFixed(fractionDigits)}${unit != null ? '  $unit' : ''}',
              style: TextStyle(
                fontFamily: 'monospace',
                fontWeight: FontWeight.bold,
                fontSize: 12,
                color: AppTheme.primaryText,
              ),
            ),
          ),
          const SizedBox(width: 8),
          Expanded(
            flex: 6,
            child: SliderTheme(
              data: AppTheme.premiumSliderTheme(context),
              child: Slider(
                value: value.clamp(min, max),
                min: min,
                max: max,
                onChanged: onChanged,
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildColorPillRow({
    required String label,
    required String hexColor,
    required ValueChanged<String> onChanged,
    bool allowTransparent = false,
  }) {
    final isTransparent = hexColor == 'transparent';
    final parsedColor = isTransparent ? Colors.transparent : ColorUtils.fromHex(hexColor);
    final displayHex = isTransparent ? 'transparent' : hexColor.replaceAll('#', '').toUpperCase();

    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4.0),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Expanded(
            child: Text(
              label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(fontSize: 13, color: AppTheme.secondaryText),
            ),
          ),
          const SizedBox(width: 8),
          InkWell(
            onTap: () => _showColorPickerModal(
              title: 'Select $label Color',
              currentColorHex: hexColor,
              onColorSelected: onChanged,
              allowTransparent: allowTransparent,
            ),
            borderRadius: BorderRadius.circular(8),
            child: Container(
              constraints: const BoxConstraints(maxWidth: 165),
              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
              decoration: BoxDecoration(
                border: Border.all(color: AppTheme.borderGlass),
                borderRadius: BorderRadius.circular(8),
                color: AppTheme.cardBgElevated,
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Container(
                    width: 14,
                    height: 14,
                    decoration: BoxDecoration(
                      color: parsedColor,
                      shape: BoxShape.circle,
                      border: Border.all(color: Colors.white24),
                    ),
                    child: isTransparent
                        ? const Icon(Icons.block, size: 10, color: Colors.white54)
                        : null,
                  ),
                  const SizedBox(width: 8),
                  Flexible(
                    child: Text(
                      displayHex,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        fontFamily: 'monospace',
                        fontSize: 12,
                        fontWeight: FontWeight.bold,
                        color: AppTheme.primaryText,
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildSwitchRow({
    required String label,
    required bool value,
    required ValueChanged<bool> onChanged,
    IconData? infoIcon,
  }) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4.0),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Row(
            children: [
              Text(
                label,
                style: TextStyle(fontSize: 13, color: AppTheme.secondaryText),
              ),
              if (infoIcon != null) ...[
                const SizedBox(width: 4),
                Icon(infoIcon, size: 14, color: AppTheme.mutedText),
              ],
            ],
          ),
          Switch.adaptive(
            value: value,
            activeTrackColor: AppTheme.accentOrange,
            activeThumbColor: AppTheme.onAccentText,
            onChanged: onChanged,
          ),
        ],
      ),
    );
  }

  Widget _buildSegmentedChips<T>({
    required String label,
    required T selectedValue,
    required List<({T value, String title})> options,
    required ValueChanged<T> onSelected,
  }) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4.0),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Text(
            label,
            style: TextStyle(fontSize: 13, color: AppTheme.secondaryText),
          ),
          Container(
            padding: const EdgeInsets.all(2),
            decoration: BoxDecoration(
              color: AppTheme.cardBgElevated,
              borderRadius: BorderRadius.circular(8),
              border: Border.all(color: AppTheme.borderGlass),
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: options.map((opt) {
                final isSelected = opt.value == selectedValue;
                return InkWell(
                  onTap: () => onSelected(opt.value),
                  borderRadius: BorderRadius.circular(6),
                  child: Container(
                    padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                    decoration: BoxDecoration(
                      color: isSelected ? AppTheme.accentOrange : Colors.transparent,
                      borderRadius: BorderRadius.circular(6),
                    ),
                    child: Text(
                      opt.title,
                      style: TextStyle(
                        fontSize: 12,
                        fontWeight: isSelected ? FontWeight.bold : FontWeight.w500,
                        color: isSelected ? Colors.white : AppTheme.secondaryText,
                      ),
                    ),
                  ),
                );
              }).toList(),
            ),
          ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final style = widget.config.style;
    final hs = widget.config.highlightStyle;
    final subs = widget.config.subs;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        // Top Customizer Header: [<- Back] Customize <Name> ✎ ... [Save as new]
        Padding(
          padding: const EdgeInsets.fromLTRB(8, 8, 8, 4),
          child: Row(
            children: [
              IconButton(
                icon: const Icon(Icons.arrow_back, size: 20),
                tooltip: 'Back to Presets',
                padding: EdgeInsets.zero,
                constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
                onPressed: widget.onBack,
              ),
              const SizedBox(width: 4),
              Flexible(
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Flexible(
                      child: Text(
                        'Customize ${widget.templateName}',
                        style: TextStyle(
                          fontSize: 14,
                          fontWeight: FontWeight.bold,
                          color: AppTheme.primaryText,
                        ),
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                    const SizedBox(width: 4),
                    Icon(Icons.edit_outlined, size: 14, color: AppTheme.mutedText),
                  ],
                ),
              ),
              const Spacer(),
              ElevatedButton(
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppTheme.accentOrange,
                  foregroundColor: AppTheme.onAccentText,
                  elevation: 0,
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                  padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
                  minimumSize: const Size(80, 32),
                ),
                onPressed: widget.onSaveAsNew,
                child: const Text(
                  'Save as new',
                  style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: Colors.white),
                ),
              ),
            ],
          ),
        ),

        // CapStudio Segmented Tabs: [ Basic ] | [ Advanced ]
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          child: Container(
            height: 36,
            padding: const EdgeInsets.all(3),
            decoration: BoxDecoration(
              color: AppTheme.cardBgElevated,
              borderRadius: BorderRadius.circular(10),
              border: Border.all(color: AppTheme.borderGlass),
            ),
            child: Row(
              children: [
                Expanded(
                  child: InkWell(
                    onTap: () => setState(() => _activeTabIndex = 0),
                    borderRadius: BorderRadius.circular(8),
                    child: Container(
                      alignment: Alignment.center,
                      decoration: BoxDecoration(
                        color: _activeTabIndex == 0 ? AppTheme.accentOrange : Colors.transparent,
                        borderRadius: BorderRadius.circular(8),
                      ),
                      child: Text(
                        'Basic',
                        style: TextStyle(
                          fontSize: 13,
                          fontWeight: FontWeight.bold,
                          color: _activeTabIndex == 0 ? Colors.white : AppTheme.secondaryText,
                        ),
                      ),
                    ),
                  ),
                ),
                Expanded(
                  child: InkWell(
                    onTap: () => setState(() => _activeTabIndex = 1),
                    borderRadius: BorderRadius.circular(8),
                    child: Container(
                      alignment: Alignment.center,
                      decoration: BoxDecoration(
                        color: _activeTabIndex == 1 ? AppTheme.accentOrange : Colors.transparent,
                        borderRadius: BorderRadius.circular(8),
                      ),
                      child: Text(
                        'Advanced',
                        style: TextStyle(
                          fontSize: 13,
                          fontWeight: FontWeight.bold,
                          color: _activeTabIndex == 1 ? Colors.white : AppTheme.secondaryText,
                        ),
                      ),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ),

        Divider(color: AppTheme.dividerColor, height: 1),

        // Tab Content
        Expanded(
          child: SingleChildScrollView(
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
            child: _activeTabIndex == 0
                ? _buildBasicTab(context, style, hs, subs)
                : _buildAdvancedTab(context, style, hs, subs),
          ),
        ),
      ],
    );
  }

  // --- BASIC TAB ---
  Widget _buildBasicTab(BuildContext context, StyleConfigSchema style, HighlightStyleSchema hs, SubtitleConfigSchema subs) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        // Nb words displayed
        _buildNumberSliderRow(
          label: 'Nb words displayed',
          value: subs.chunkSize.toDouble(),
          min: 1,
          max: 10,
          fractionDigits: 0,
          onChanged: (val) {
            ref.read(editorProvider.notifier).updateStyleProp('chunkSize', val.toInt());
          },
        ),

        Divider(color: AppTheme.dividerColor, height: 20),

        // Section: Font
        _buildSectionHeader('Font'),
        Padding(
          padding: const EdgeInsets.symmetric(vertical: 4.0),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text('Family', style: TextStyle(fontSize: 13, color: AppTheme.secondaryText)),
              const SizedBox(width: 8),
              Expanded(
                child: Row(
                  mainAxisAlignment: MainAxisAlignment.end,
                  children: [
                    Flexible(
                      child: Container(
                        height: 32,
                        constraints: const BoxConstraints(maxWidth: 190),
                        padding: const EdgeInsets.symmetric(horizontal: 8),
                        decoration: BoxDecoration(
                          border: Border.all(color: AppTheme.borderGlass),
                          borderRadius: BorderRadius.circular(8),
                          color: AppTheme.cardBgElevated,
                        ),
                        child: Builder(
                          builder: (context) {
                            final fontSet = FontService.instance.availableFonts.toSet();
                            if (style.fontFamily.isNotEmpty) fontSet.add(style.fontFamily);
                            final fontList = fontSet.isNotEmpty ? fontSet.toList() : ['Montserrat'];
                            final effectiveVal = fontSet.contains(style.fontFamily)
                                ? style.fontFamily
                                : (fontList.isNotEmpty ? fontList.first : 'Montserrat');
                            return DropdownButtonHideUnderline(
                              child: DropdownButton<String>(
                                isExpanded: true,
                                value: effectiveVal,
                                dropdownColor: AppTheme.cardBgElevated,
                                style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
                                items: fontList
                                    .map((f) => DropdownMenuItem(
                                          value: f,
                                          child: Text(
                                            f,
                                            overflow: TextOverflow.ellipsis,
                                            style: TextStyle(fontFamily: f),
                                          ),
                                        ))
                                    .toList(),
                                onChanged: (val) {
                                  if (val != null) {
                                    ref.read(editorProvider.notifier).updateStyleProp('fontFamily', val);
                                  }
                                },
                              ),
                            );
                          },
                        ),
                      ),
                    ),
                    const SizedBox(width: 6),
                    ElevatedButton.icon(
                      onPressed: _importCustomFont,
                      icon: const Icon(Icons.upload, size: 13),
                      label: const Text('Upload', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
                      style: ElevatedButton.styleFrom(
                        backgroundColor: AppTheme.cardBgElevated,
                        foregroundColor: AppTheme.primaryText,
                        elevation: 0,
                        side: BorderSide(color: AppTheme.borderGlass),
                        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
                        minimumSize: const Size(60, 32),
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),

        // Weight
        Padding(
          padding: const EdgeInsets.symmetric(vertical: 4.0),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text('Weight', style: TextStyle(fontSize: 13, color: AppTheme.secondaryText)),
              Container(
                height: 32,
                padding: const EdgeInsets.symmetric(horizontal: 8),
                decoration: BoxDecoration(
                  border: Border.all(color: AppTheme.borderGlass),
                  borderRadius: BorderRadius.circular(8),
                  color: AppTheme.cardBgElevated,
                ),
                child: DropdownButtonHideUnderline(
                  child: DropdownButton<String>(
                    value: ['400', '500', '600', '700', '800', '900'].contains(style.fontWeight)
                        ? style.fontWeight
                        : '700',
                    dropdownColor: AppTheme.cardBgElevated,
                    style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
                    items: const [
                      DropdownMenuItem(value: '400', child: Text('Regular (400)')),
                      DropdownMenuItem(value: '500', child: Text('Medium (500)')),
                      DropdownMenuItem(value: '600', child: Text('SemiBold (600)')),
                      DropdownMenuItem(value: '700', child: Text('Bold (700)')),
                      DropdownMenuItem(value: '800', child: Text('ExtraBold (800)')),
                      DropdownMenuItem(value: '900', child: Text('Heavy / Black (900)')),
                    ],
                    onChanged: (val) {
                      if (val != null) {
                        ref.read(editorProvider.notifier).updateStyleProp('fontWeight', val);
                      }
                    },
                  ),
                ),
              ),
            ],
          ),
        ),

        // Size
        _buildNumberSliderRow(
          label: 'Size',
          value: style.fontSize,
          min: 16,
          max: 72,
          unit: 'px',
          fractionDigits: 0,
          onChanged: (val) {
            ref.read(editorProvider.notifier).updateStyleProp('fontSize', val);
          },
        ),

        // Case
        _buildSegmentedChips<String>(
          label: 'Case',
          selectedValue: style.textTransform,
          options: const [
            (value: 'none', title: 'Aa'),
            (value: 'uppercase', title: 'AA'),
            (value: 'lowercase', title: 'aa'),
          ],
          onSelected: (val) {
            ref.read(editorProvider.notifier).updateStyleProp('textTransform', val);
          },
        ),

        Divider(color: AppTheme.dividerColor, height: 20),

        // Section: Position
        _buildSectionHeader('Position'),
        _buildNumberSliderRow(
          label: 'Vertical',
          value: style.top,
          min: 10,
          max: 95,
          unit: '%',
          fractionDigits: 0,
          onChanged: (val) {
            ref.read(editorProvider.notifier).updateStyleProp('top', val);
          },
        ),
        _buildNumberSliderRow(
          label: 'Horizontal',
          value: style.left.toDouble(),
          min: 10,
          max: 90,
          unit: '%',
          fractionDigits: 0,
          onChanged: (val) {
            ref.read(editorProvider.notifier).updateStyleProp('left', val);
          },
        ),

        Divider(color: AppTheme.dividerColor, height: 20),

        // Section: Colors
        _buildSectionHeader('Colors'),
        _buildColorPillRow(
          label: 'Font',
          hexColor: style.color,
          onChanged: (val) {
            ref.read(editorProvider.notifier).updateStyleProp('color', val);
          },
        ),

        _buildSwitchRow(
          label: 'Keyword highlights',
          value: true,
          onChanged: (val) {},
        ),

        _buildColorPillRow(
          label: 'Main',
          hexColor: hs.mainColor,
          onChanged: (val) {
            ref.read(editorProvider.notifier).updateHighlightStyle(mainColor: val);
          },
        ),
        _buildColorPillRow(
          label: 'Second',
          hexColor: hs.secondColor,
          onChanged: (val) {
            ref.read(editorProvider.notifier).updateHighlightStyle(secondColor: val);
          },
        ),
        _buildColorPillRow(
          label: 'Third',
          hexColor: hs.thirdColor,
          onChanged: (val) {
            ref.read(editorProvider.notifier).updateHighlightStyle(thirdColor: val);
          },
        ),
        _buildColorPillRow(
          label: 'Emphasized font',
          hexColor: '#FFFFFF',
          onChanged: (_) {},
        ),
        _buildColorPillRow(
          label: 'Emphasized background',
          hexColor: (style.highlightBackground ?? false) ? '#22c55e' : 'transparent',
          allowTransparent: true,
          onChanged: (val) {
            final isTransparent = val == 'transparent';
            ref.read(editorProvider.notifier).updateStyleProp('highlightBackground', !isTransparent);
          },
        ),
      ],
    );
  }

  // --- ADVANCED TAB ---
  Widget _buildAdvancedTab(BuildContext context, StyleConfigSchema style, HighlightStyleSchema hs, SubtitleConfigSchema subs) {
    final config = widget.config;
    final strokeEnabled = config.stroke != 'none';
    final shadowEnabled = config.shadow != 'none';

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        // Section: Stroke
        _buildSwitchRow(
          label: 'Stroke',
          value: strokeEnabled,
          onChanged: (val) {
            ref.read(editorProvider.notifier).updateStyleProp('stroke', val ? 'thick' : 'none');
          },
        ),

        // Section: Shadow
        _buildSwitchRow(
          label: 'Shadow',
          value: shadowEnabled,
          onChanged: (val) {
            ref.read(editorProvider.notifier).updateStyleProp('shadow', val ? 'hard' : 'none');
          },
        ),
        if (shadowEnabled) ...[
          _buildSegmentedChips<String>(
            label: 'Size',
            selectedValue: config.shadow == 'soft'
                ? 'Small'
                : (config.shadow == '3d' ? 'Large' : 'Medium'),
            options: const [
              (value: 'Small', title: 'Small'),
              (value: 'Medium', title: 'Medium'),
              (value: 'Large', title: 'Large'),
            ],
            onSelected: (val) {
              final mapped = val == 'Small' ? 'soft' : (val == 'Large' ? '3d' : 'hard');
              ref.read(editorProvider.notifier).updateStyleProp('shadow', mapped);
            },
          ),
          _buildColorPillRow(
            label: 'Color',
            hexColor: '#000000',
            onChanged: (_) {},
          ),
        ],

        Divider(color: AppTheme.dividerColor, height: 20),

        // Section: Emojis
        _buildSwitchRow(
          label: 'Emojis',
          value: config.emojiPack != null && config.emojiPack != 'none',
          onChanged: (val) {
            ref.read(editorProvider.notifier).updateStyleProp('emojiPack', val ? 'notoColorEmoji' : 'none');
          },
        ),
        _buildSegmentedChips<String>(
          label: 'Position',
          selectedValue: 'Auto',
          options: const [
            (value: 'Auto', title: 'Auto'),
            (value: 'Top', title: 'Top'),
          ],
          onSelected: (_) {},
        ),
        _buildSwitchRow(
          label: 'Animate',
          value: true,
          onChanged: (_) {},
        ),

        Divider(color: AppTheme.dividerColor, height: 20),

        // Section: Caption Lines
        _buildSectionHeader('Caption Lines'),
        _buildSwitchRow(label: 'Line Break', value: true, onChanged: (_) {}),
        _buildSwitchRow(label: 'Punctuation', value: false, onChanged: (_) {}),
        _buildSwitchRow(label: 'Display when silences', value: true, onChanged: (_) {}),
        const SizedBox(height: 10),
        Padding(
          padding: const EdgeInsets.symmetric(vertical: 4.0),
          child: Row(
            children: [
              Text(
                'Emphasized text',
                style: TextStyle(
                  fontSize: 13,
                  fontWeight: FontWeight.w600,
                  color: AppTheme.primaryText,
                ),
              ),
              const SizedBox(width: 6),
              Tooltip(
                message: 'Automatically emphasize and highlight viral keywords in subtitles.',
                child: Icon(Icons.info_outline_rounded, size: 15, color: AppTheme.secondaryText),
              ),
            ],
          ),
        ),

        Divider(color: AppTheme.dividerColor, height: 20),

        // Section: Animations
        _buildSectionHeader('Animations'),
        Padding(
          padding: const EdgeInsets.symmetric(vertical: 4.0),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text('Caption Animation', style: TextStyle(fontSize: 13, color: AppTheme.secondaryText)),
              Container(
                height: 32,
                padding: const EdgeInsets.symmetric(horizontal: 8),
                decoration: BoxDecoration(
                  border: Border.all(color: AppTheme.borderGlass),
                  borderRadius: BorderRadius.circular(8),
                  color: AppTheme.cardBgElevated,
                ),
                child: DropdownButtonHideUnderline(
                  child: DropdownButton<String>(
                    value: ['pop', 'bounce', 'kineticTilt', 'glowPulse', 'wordReveal', 'none'].contains(config.animation)
                        ? config.animation
                        : 'pop',
                    dropdownColor: AppTheme.cardBgElevated,
                    style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
                    items: const [
                      DropdownMenuItem(value: 'pop', child: Text('Pop')),
                      DropdownMenuItem(value: 'bounce', child: Text('Bounce')),
                      DropdownMenuItem(value: 'kineticTilt', child: Text('Kinetic Tilt')),
                      DropdownMenuItem(value: 'glowPulse', child: Text('Glow Pulse')),
                      DropdownMenuItem(value: 'wordReveal', child: Text('Word Reveal')),
                      DropdownMenuItem(value: 'none', child: Text('None')),
                    ],
                    onChanged: (val) {
                      if (val != null) {
                        ref.read(editorProvider.notifier).updateStyleProp('animation', val);
                      }
                    },
                  ),
                ),
              ),
            ],
          ),
        ),

        Divider(color: AppTheme.dividerColor, height: 20),

        // Section: Video Background
        _buildSectionHeader('Video Background'),
        _buildColorPillRow(
          label: 'Color',
          hexColor: '#000000',
          onChanged: (_) {},
        ),

        Divider(color: AppTheme.dividerColor, height: 20),

        // Section: Retention Progress Bar
        const RetentionBarSection(),
      ],
    );
  }
}
