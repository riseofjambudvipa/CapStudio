// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async' show unawaited;
import 'dart:convert';
import 'package:file_picker/file_picker.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:shared_preferences/shared_preferences.dart';
import '../../../../../../app/theme.dart';
import '../../../../../../core/audio/audio_service.dart';
import '../../../../../../core/fonts/font_service.dart';
import '../../../../../../core/logger/logger_service.dart';
import '../../../../../../core/utils/color_utils.dart';
import '../../../../domain/style_templates.dart';
import '../../../controllers/editor_controller.dart';
import 'color_picker_row.dart';
import 'custom_theme_options.dart';

/// 1:1 Custom Theme Studio View matching top viral caption studio architectures:
/// - Header with `← Custom Theme Name` + `[ Create theme ]` button
/// - Font Family dropdown with `+ Upload your own font`
/// - Font Weight: `Light`, `Medium`, `Bold`, `Heavy`
/// - Color swatch, Size (PX) numeric input & slider, Uppercase [ Yes | No ]
/// - Shadow segmented control: [ None | S | M | L ]
/// - Stroke segmented control: [ None | S | M | L ] + Stroke color swatch
/// - Display word (chunkSize) + Position Y slider & numeric display
/// - Animation [ Yes | No ], Punctuation [ Yes | No ]
/// - Caption animation dropdown: Auto, Pop in, Bounce in, Fade in, Zoom in, etc.
/// - Emoji position dropdown: Auto, Top, Behind text, Left, Right, Bottom, None
/// - Emoji motion dropdown: Auto, Bounce in, Bounce & wiggle, Pop in, Rotate, Slide, etc.
/// - Animated emojis: [ Yes | No ]
/// - Highlight colors: Main color, Second color, Third color swatches
/// - Bottom [ Create theme ] action button
class CustomThemeStudioView extends ConsumerStatefulWidget {
  final VoidCallback onBack;
  final VoidCallback onThemeCreated;

  const CustomThemeStudioView({
    super.key,
    required this.onBack,
    required this.onThemeCreated,
  });

  @override
  ConsumerState<CustomThemeStudioView> createState() => _CustomThemeStudioViewState();
}

class _CustomThemeStudioViewState extends ConsumerState<CustomThemeStudioView> {
  late TextEditingController _nameController;

  late String _fontFamily;
  late String _fontWeight;
  late String _colorHex;
  late double _fontSize;
  late bool _isUppercase;
  late String _shadow;
  late String _stroke;
  late String _strokeColorHex;
  late int _displayWord;
  late double _positionY;
  late bool _animationEnabled;
  late bool _punctuationEnabled;
  late String _captionAnimation;
  late String _emojiPosition;
  late String _emojiMotion;
  late bool _animatedEmojis;
  late String _mainColorHex;
  late String _secondColorHex;
  late String _thirdColorHex;

  @override
  void initState() {
    super.initState();
    final edState = ref.read(editorProvider);
    final project = edState.project;
    final config = project?.config;
    final style = config?.style;
    final hs = config?.highlightStyle;
    final subs = config?.subs;

    _nameController = TextEditingController(text: 'Custom Studio Style 1');
    _fontFamily = style?.fontFamily ?? 'Montserrat';
    _fontWeight = _mapWeightToLabel(style?.fontWeight ?? '900');
    _colorHex = style?.color ?? '#ffffff';
    _fontSize = (style?.fontSize ?? 30.0).clamp(16.0, 72.0);
    _isUppercase = (style?.textTransform ?? 'uppercase').toLowerCase() == 'uppercase';
    _shadow = _mapShadowToSize(config?.shadow ?? 'none');
    _stroke = _mapStrokeToSize(config?.stroke ?? 'medium');
    _strokeColorHex = edState.strokeColorHex.isNotEmpty ? edState.strokeColorHex : '#000000';
    _displayWord = subs?.chunkSize ?? 3;
    _positionY = (style?.top ?? 55.0).clamp(10.0, 95.0);
    _animationEnabled = (config?.animation ?? 'pop').toLowerCase() != 'none';
    _punctuationEnabled = edState.punctuationEnabled;
    _captionAnimation = CustomThemeOptions.captionAnimations.contains(edState.captionAnimation)
        ? edState.captionAnimation
        : 'Auto';
    _emojiPosition = CustomThemeOptions.emojiPositions.contains(edState.emojiPosition)
        ? edState.emojiPosition
        : 'Auto';
    _emojiMotion = CustomThemeOptions.emojiMotions.contains(edState.emojiMotion)
        ? edState.emojiMotion
        : 'Auto';
    _animatedEmojis = (config?.emojiPack ?? 'googleAnimated') == 'googleAnimated';
    _mainColorHex = hs?.mainColor ?? '#22C55E';
    _secondColorHex = hs?.secondColor ?? '#EAB308';
    _thirdColorHex = hs?.thirdColor ?? '#EF4444';
  }

  @override
  void dispose() {
    _nameController.dispose();
    super.dispose();
  }

  String _mapWeightToLabel(String weight) {
    if (weight == '300' || weight.toLowerCase() == 'light') return 'Light';
    if (weight == '500' || weight.toLowerCase() == 'medium') return 'Medium';
    if (weight == '700' || weight.toLowerCase() == 'bold') return 'Bold';
    return 'Heavy';
  }

  String _mapLabelToWeight(String label) {
    switch (label) {
      case 'Light': return '300';
      case 'Medium': return '500';
      case 'Bold': return '700';
      case 'Heavy': default: return '900';
    }
  }

  String _mapShadowToSize(String shadow) {
    final s = shadow.toLowerCase();
    if (s == 'none') return 'None';
    if (s == 'small' || s == 's') return 'S';
    if (s == 'medium' || s == 'm') return 'M';
    if (s == 'large' || s == 'l') return 'L';
    return 'M';
  }

  String _mapSizeToShadow(String size) {
    switch (size) {
      case 'None': return 'none';
      case 'S': return 'small';
      case 'M': return 'medium';
      case 'L': return 'large';
      default: return 'medium';
    }
  }

  String _mapStrokeToSize(String stroke) {
    final s = stroke.toLowerCase();
    if (s == 'none') return 'None';
    if (s == 'thin' || s == 's') return 'S';
    if (s == 'medium' || s == 'm') return 'M';
    if (s == 'thick' || s == 'l') return 'L';
    return 'M';
  }

  String _mapSizeToStroke(String size) {
    switch (size) {
      case 'None': return 'none';
      case 'S': return 'thin';
      case 'M': return 'medium';
      case 'L': return 'thick';
      default: return 'medium';
    }
  }

  Future<void> _uploadCustomFont() async {
    try {
      final result = await FilePicker.pickFiles(type: FileType.custom, allowedExtensions: ['ttf', 'otf']);
      final picked = result?.files.firstOrNull;
      if (picked != null) {
        final bytes = await picked.readAsBytes();
        final rawName = picked.name;
        final fontName = rawName.contains('.') ? rawName.substring(0, rawName.lastIndexOf('.')) : rawName;
        final registered = await FontService.instance.importFontBytes(bytes, fontName, fileExtension: picked.extension);
        if (registered != null && mounted) {
          setState(() => _fontFamily = registered);
          ref.read(editorProvider.notifier).updateStyleProp('fontFamily', registered);
          unawaited(AudioService.instance.playSfx('ding', 0.4));
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(content: Text('Imported font "$registered"'), backgroundColor: AppTheme.accentGreen),
          );
        }
      }
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'CustomThemeStudio', 'Error importing font: $e');
    }
  }

  void _pickColor(String currentColorHex, ValueChanged<String> onColorSelected) {
    showDialog<void>(
      context: context,
      builder: (ctx) => AlertDialog(
        backgroundColor: AppTheme.cardBgElevated,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12), side: BorderSide(color: AppTheme.borderGlass)),
        title: Text('Select Color', style: TextStyle(fontSize: 14, fontWeight: FontWeight.bold, color: AppTheme.primaryText)),
        content: SizedBox(
          width: 300,
          child: ColorPickerRow(
            label: 'Color',
            currentHex: currentColorHex,
            onColorSelected: (hex) {
              onColorSelected(hex);
              Navigator.pop(ctx);
            },
          ),
        ),
      ),
    );
  }

  Future<void> _saveAndApplyTheme() async {
    final themeName = _nameController.text.trim().isEmpty ? 'Custom Theme' : _nameController.text.trim();
    final notifier = ref.read(editorProvider.notifier);

    notifier.updateStyleProp('fontFamily', _fontFamily);
    notifier.updateStyleProp('fontWeight', _mapLabelToWeight(_fontWeight));
    notifier.updateStyleProp('color', _colorHex);
    notifier.updateStyleProp('fontSize', _fontSize);
    notifier.updateStyleProp('textTransform', _isUppercase ? 'uppercase' : 'none');
    notifier.updateCaptionTop(_positionY);
    notifier.updateStyleProp('shadow', _mapSizeToShadow(_shadow));
    notifier.updateStyleProp('stroke', _mapSizeToStroke(_stroke));
    notifier.updateHighlightStyle(mainColor: _mainColorHex, secondColor: _secondColorHex, thirdColor: _thirdColorHex);
    notifier.updateStyleProp('animation', _animationEnabled ? (_captionAnimation == 'Auto' ? 'pop' : _captionAnimation.toLowerCase().replaceAll(' ', '_')) : 'none');
    notifier.updateStyleProp('emojiPack', _animatedEmojis ? 'googleAnimated' : 'openmoji');
    notifier.updateStyleProp('chunkSize', _displayWord);
    notifier.updateStrokeColor(_strokeColorHex);
    notifier.updateEmojiPosition(_emojiPosition);
    notifier.updateEmojiMotion(_emojiMotion);
    notifier.updateCaptionAnimation(_captionAnimation);
    notifier.updatePunctuation(_punctuationEnabled);

    try {
      final newPreset = StyleTemplate(
        id: 'theme_${DateTime.now().millisecondsSinceEpoch}',
        name: themeName.toUpperCase(),
        category: StyleCategory.custom,
        fontFamily: _fontFamily,
        fontWeight: _mapLabelToWeight(_fontWeight),
        textTransform: _isUppercase ? 'uppercase' : 'none',
        color: _colorHex,
        fontSize: _fontSize,
        top: _positionY,
        mainColor: _mainColorHex,
        secondColor: _secondColorHex,
        thirdColor: _thirdColorHex,
        stroke: _mapSizeToStroke(_stroke),
        animation: _animationEnabled ? (_captionAnimation == 'Auto' ? 'pop' : _captionAnimation.toLowerCase().replaceAll(' ', '_')) : 'none',
        shadow: _mapSizeToShadow(_shadow),
      );

      final prefs = await SharedPreferences.getInstance();
      final existing = prefs.getStringList('custom_presets') ?? [];
      existing.add(jsonEncode(newPreset.toJson()));
      await prefs.setStringList('custom_presets', existing);

      unawaited(AudioService.instance.playSfx('ding', 0.5));
      if (mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(content: Text('Theme "$themeName" created & applied!'), backgroundColor: AppTheme.accentGreen),
        );
      }
      widget.onThemeCreated();
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'CustomThemeStudio', 'Error saving preset: $e');
    }
  }

  @override
  Widget build(BuildContext context) {
    final availableFonts = {
      ...CustomThemeOptions.curatedFonts,
      ...FontService.instance.availableFonts,
      if (_fontFamily.isNotEmpty) _fontFamily,
    }.toList();

    return SingleChildScrollView(
      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              IconButton(
                icon: const Icon(Icons.arrow_back, size: 18),
                padding: EdgeInsets.zero,
                constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                color: AppTheme.secondaryText,
                onPressed: widget.onBack,
              ),
              const SizedBox(width: 4),
              Expanded(
                child: TextField(
                  controller: _nameController,
                  style: TextStyle(fontSize: 13, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
                  decoration: const InputDecoration(isDense: true, contentPadding: EdgeInsets.symmetric(horizontal: 6, vertical: 6), border: InputBorder.none),
                ),
              ),
              ElevatedButton(
                style: ElevatedButton.styleFrom(
                  backgroundColor: AppTheme.accentOrange,
                  foregroundColor: AppTheme.onAccentText,
                  padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
                  elevation: 0,
                ),
                onPressed: _saveAndApplyTheme,
                child: const Text('Create theme', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
              ),
            ],
          ),
          const SizedBox(height: 12),
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('Font Family', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
                    const SizedBox(height: 4),
                    DropdownButtonFormField<String>(
                      dropdownColor: AppTheme.cardBgElevated,
                      isExpanded: true,
                      decoration: _inputDecoration(),
                      initialValue: availableFonts.contains(_fontFamily) ? _fontFamily : (availableFonts.isNotEmpty ? availableFonts.first : null),
                      items: availableFonts.map((f) => DropdownMenuItem(value: f, child: Text(f, style: TextStyle(fontSize: 11.5, fontFamily: f)))).toList(),
                      onChanged: (val) {
                        if (val != null) {
                          setState(() => _fontFamily = val);
                          ref.read(editorProvider.notifier).updateStyleProp('fontFamily', val);
                        }
                      },
                    ),
                    const SizedBox(height: 4),
                    InkWell(
                      onTap: _uploadCustomFont,
                      child: Text('+ Upload your own font', style: TextStyle(fontSize: 10, fontWeight: FontWeight.w600, color: AppTheme.accentOrange)),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 10),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('Font Weight', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
                    const SizedBox(height: 4),
                    DropdownButtonFormField<String>(
                      dropdownColor: AppTheme.cardBgElevated,
                      isExpanded: true,
                      decoration: _inputDecoration(),
                      initialValue: _fontWeight,
                      items: CustomThemeOptions.fontWeights.map((w) => DropdownMenuItem(value: w, child: Text(w, style: const TextStyle(fontSize: 11.5)))).toList(),
                      onChanged: (val) {
                        if (val != null) {
                          setState(() => _fontWeight = val);
                          ref.read(editorProvider.notifier).updateStyleProp('fontWeight', _mapLabelToWeight(val));
                        }
                      },
                    ),
                  ],
                ),
              ),
            ],
          ),
          const SizedBox(height: 12),
          Row(
            crossAxisAlignment: CrossAxisAlignment.end,
            children: [
              Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text('Color', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
                  const SizedBox(height: 4),
                  _buildColorBox(_colorHex, (hex) {
                    setState(() => _colorHex = hex);
                    ref.read(editorProvider.notifier).updateStyleProp('color', hex);
                  }),
                ],
              ),
              const SizedBox(width: 10),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Text('Size (PX)', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
                        Text('${_fontSize.toInt()}', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.primaryText)),
                      ],
                    ),
                    SliderTheme(
                      data: AppTheme.premiumSliderTheme(context).copyWith(activeTrackColor: AppTheme.accentOrange, thumbColor: AppTheme.accentOrange, trackHeight: 2),
                      child: Slider(
                        value: _fontSize,
                        min: 16,
                        max: 72,
                        onChanged: (v) {
                          setState(() => _fontSize = v);
                          ref.read(editorProvider.notifier).updateStyleProp('fontSize', v);
                        },
                      ),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 10),
              Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text('Uppercase', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
                  const SizedBox(height: 4),
                  _buildYesNoToggle(
                    value: _isUppercase,
                    onChanged: (val) {
                      setState(() => _isUppercase = val);
                      ref.read(editorProvider.notifier).updateStyleProp('textTransform', val ? 'uppercase' : 'none');
                    },
                  ),
                ],
              ),
            ],
          ),
          const SizedBox(height: 12),
          Text('Shadow', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
          const SizedBox(height: 4),
          _buildSegmentedFour(
            options: const ['None', 'S', 'M', 'L'],
            selected: _shadow,
            onChanged: (s) {
              setState(() => _shadow = s);
              ref.read(editorProvider.notifier).updateStyleProp('shadow', _mapSizeToShadow(s));
            },
          ),
          const SizedBox(height: 12),
          Row(
            crossAxisAlignment: CrossAxisAlignment.end,
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('Stroke', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
                    const SizedBox(height: 4),
                    _buildSegmentedFour(
                      options: const ['None', 'S', 'M', 'L'],
                      selected: _stroke,
                      onChanged: (s) {
                        setState(() => _stroke = s);
                        ref.read(editorProvider.notifier).updateStyleProp('stroke', _mapSizeToStroke(s));
                      },
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 12),
              Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text('Stroke color', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
                  const SizedBox(height: 4),
                  _buildColorBox(_strokeColorHex, (hex) {
                    setState(() => _strokeColorHex = hex);
                    ref.read(editorProvider.notifier).updateStrokeColor(hex);
                  }),
                ],
              ),
            ],
          ),
          const SizedBox(height: 12),
          Row(
            crossAxisAlignment: CrossAxisAlignment.end,
            children: [
              SizedBox(
                width: 92,
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('Display word', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
                    const SizedBox(height: 4),
                    Container(
                      height: 32,
                      decoration: BoxDecoration(color: AppTheme.surfaceDim, borderRadius: BorderRadius.circular(6), border: Border.all(color: AppTheme.borderGlass)),
                      child: Row(
                        children: [
                          InkWell(
                            onTap: _displayWord > 1 ? () {
                              setState(() => _displayWord--);
                              ref.read(editorProvider.notifier).updateStyleProp('chunkSize', _displayWord);
                            } : null,
                            borderRadius: const BorderRadius.horizontal(left: Radius.circular(5)),
                            child: SizedBox(
                              width: 26,
                              height: 32,
                              child: Center(
                                child: Icon(Icons.remove, size: 12, color: _displayWord > 1 ? AppTheme.primaryText : AppTheme.mutedText),
                              ),
                            ),
                          ),
                          Expanded(
                            child: Text('$_displayWord', textAlign: TextAlign.center, style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.primaryText)),
                          ),
                          InkWell(
                            onTap: _displayWord < 8 ? () {
                              setState(() => _displayWord++);
                              ref.read(editorProvider.notifier).updateStyleProp('chunkSize', _displayWord);
                            } : null,
                            borderRadius: const BorderRadius.horizontal(right: Radius.circular(5)),
                            child: SizedBox(
                              width: 26,
                              height: 32,
                              child: Center(
                                child: Icon(Icons.add, size: 12, color: _displayWord < 8 ? AppTheme.primaryText : AppTheme.mutedText),
                              ),
                            ),
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 14),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Text('Position Y', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
                        Text('${_positionY.toInt()}', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.primaryText)),
                      ],
                    ),
                    SliderTheme(
                      data: AppTheme.premiumSliderTheme(context).copyWith(activeTrackColor: AppTheme.accentOrange, thumbColor: AppTheme.accentOrange, trackHeight: 2),
                      child: Slider(
                        value: _positionY,
                        min: 10,
                        max: 95,
                        onChanged: (v) {
                          setState(() => _positionY = v);
                          ref.read(editorProvider.notifier).updateCaptionTop(v);
                        },
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
          const SizedBox(height: 12),
          Row(
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('Animation', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
                    const SizedBox(height: 4),
                    _buildYesNoToggle(
                      value: _animationEnabled,
                      onChanged: (val) {
                        setState(() => _animationEnabled = val);
                        ref.read(editorProvider.notifier).updateStyleProp('animation', val ? _captionAnimation.toLowerCase().replaceAll(' ', '_') : 'none');
                      },
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('Punctuation', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
                    const SizedBox(height: 4),
                    _buildYesNoToggle(
                      value: _punctuationEnabled,
                      onChanged: (val) {
                        setState(() => _punctuationEnabled = val);
                        ref.read(editorProvider.notifier).updatePunctuation(val);
                      },
                    ),
                  ],
                ),
              ),
            ],
          ),
          const SizedBox(height: 12),
          Text('Caption animation', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
          const SizedBox(height: 4),
          DropdownButtonFormField<String>(
            dropdownColor: AppTheme.cardBgElevated,
            isExpanded: true,
            decoration: _inputDecoration(),
            initialValue: _captionAnimation,
            items: CustomThemeOptions.captionAnimations.map((a) => DropdownMenuItem(value: a, child: Text(a, style: const TextStyle(fontSize: 11.5)))).toList(),
            onChanged: (val) {
              if (val != null) {
                setState(() => _captionAnimation = val);
                ref.read(editorProvider.notifier).updateCaptionAnimation(val);
                if (_animationEnabled) {
                  ref.read(editorProvider.notifier).updateStyleProp('animation', val.toLowerCase().replaceAll(' ', '_'));
                }
              }
            },
          ),
          const SizedBox(height: 12),
          Row(
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('Emoji position', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
                    const SizedBox(height: 4),
                    DropdownButtonFormField<String>(
                      dropdownColor: AppTheme.cardBgElevated,
                      isExpanded: true,
                      decoration: _inputDecoration(),
                      initialValue: _emojiPosition,
                      items: CustomThemeOptions.emojiPositions.map((p) => DropdownMenuItem(value: p, child: Text(p, style: const TextStyle(fontSize: 11.5)))).toList(),
                      onChanged: (val) {
                        if (val != null) {
                          setState(() => _emojiPosition = val);
                          ref.read(editorProvider.notifier).updateEmojiPosition(val);
                        }
                      },
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('Emoji motion', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
                    const SizedBox(height: 4),
                    DropdownButtonFormField<String>(
                      dropdownColor: AppTheme.cardBgElevated,
                      isExpanded: true,
                      decoration: _inputDecoration(),
                      initialValue: _emojiMotion,
                      items: CustomThemeOptions.emojiMotions.map((m) => DropdownMenuItem(value: m, child: Text(m, style: const TextStyle(fontSize: 11.5)))).toList(),
                      onChanged: (val) {
                        if (val != null) {
                          setState(() => _emojiMotion = val);
                          ref.read(editorProvider.notifier).updateEmojiMotion(val);
                        }
                      },
                    ),
                  ],
                ),
              ),
            ],
          ),
          const SizedBox(height: 12),
          Text('Animated emojis', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
          const SizedBox(height: 4),
          _buildYesNoToggle(
            value: _animatedEmojis,
            onChanged: (val) {
              setState(() => _animatedEmojis = val);
              ref.read(editorProvider.notifier).updateStyleProp('emojiPack', val ? 'googleAnimated' : 'openmoji');
            },
          ),
          const SizedBox(height: 12),
          Text('Highlight colors', style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
          const SizedBox(height: 6),
          Row(
            children: [
              _buildHighlightSwatch('Main color', _mainColorHex, (hex) {
                setState(() => _mainColorHex = hex);
                ref.read(editorProvider.notifier).updateHighlightStyle(mainColor: hex);
              }),
              const SizedBox(width: 12),
              _buildHighlightSwatch('Second color', _secondColorHex, (hex) {
                setState(() => _secondColorHex = hex);
                ref.read(editorProvider.notifier).updateHighlightStyle(secondColor: hex);
              }),
              const SizedBox(width: 12),
              _buildHighlightSwatch('Third color', _thirdColorHex, (hex) {
                setState(() => _thirdColorHex = hex);
                ref.read(editorProvider.notifier).updateHighlightStyle(thirdColor: hex);
              }),
            ],
          ),
          const SizedBox(height: 20),
          SizedBox(
            width: double.infinity,
            height: 38,
            child: ElevatedButton(
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.accentOrange,
                foregroundColor: AppTheme.onAccentText,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(6)),
                elevation: 0,
              ),
              onPressed: _saveAndApplyTheme,
              child: const Text('Create theme', style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold)),
            ),
          ),
          const SizedBox(height: 12),
        ],
      ),
    );
  }

  InputDecoration _inputDecoration() {
    return InputDecoration(
      isDense: true,
      contentPadding: const EdgeInsets.symmetric(horizontal: 8, vertical: 8),
      border: OutlineInputBorder(borderRadius: BorderRadius.circular(6), borderSide: BorderSide(color: AppTheme.borderGlass)),
      enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(6), borderSide: BorderSide(color: AppTheme.borderGlass)),
      focusedBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(6), borderSide: BorderSide(color: AppTheme.accentOrange)),
    );
  }

  Widget _buildColorBox(String hex, ValueChanged<String> onSelected) {
    return InkWell(
      onTap: () => _pickColor(hex, onSelected),
      borderRadius: BorderRadius.circular(6),
      child: Container(
        width: 32,
        height: 32,
        decoration: BoxDecoration(color: ColorUtils.fromHex(hex), borderRadius: BorderRadius.circular(6), border: Border.all(color: AppTheme.borderGlass, width: 1.5)),
      ),
    );
  }

  Widget _buildYesNoToggle({required bool value, required ValueChanged<bool> onChanged}) {
    return Container(
      height: 32,
      decoration: BoxDecoration(color: AppTheme.surfaceDim, borderRadius: BorderRadius.circular(6), border: Border.all(color: AppTheme.borderGlass)),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          InkWell(
            onTap: () => onChanged(true),
            borderRadius: const BorderRadius.horizontal(left: Radius.circular(5)),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
              decoration: BoxDecoration(color: value ? AppTheme.cardBgElevated : Colors.transparent, borderRadius: const BorderRadius.horizontal(left: Radius.circular(5))),
              child: Text('Yes', style: TextStyle(fontSize: 10.5, fontWeight: value ? FontWeight.bold : FontWeight.normal, color: value ? AppTheme.primaryText : AppTheme.secondaryText)),
            ),
          ),
          InkWell(
            onTap: () => onChanged(false),
            borderRadius: const BorderRadius.horizontal(right: Radius.circular(5)),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
              decoration: BoxDecoration(color: !value ? AppTheme.cardBgElevated : Colors.transparent, borderRadius: const BorderRadius.horizontal(right: Radius.circular(5))),
              child: Text('No', style: TextStyle(fontSize: 10.5, fontWeight: !value ? FontWeight.bold : FontWeight.normal, color: !value ? AppTheme.primaryText : AppTheme.secondaryText)),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildSegmentedFour({required List<String> options, required String selected, required ValueChanged<String> onChanged}) {
    return Container(
      height: 32,
      decoration: BoxDecoration(color: AppTheme.surfaceDim, borderRadius: BorderRadius.circular(6), border: Border.all(color: AppTheme.borderGlass)),
      child: Row(
        children: options.asMap().entries.map((entry) {
          final isSelected = entry.value == selected;
          final isFirst = entry.key == 0;
          final isLast = entry.key == options.length - 1;
          return Expanded(
            child: InkWell(
              onTap: () => onChanged(entry.value),
              borderRadius: BorderRadius.horizontal(left: isFirst ? const Radius.circular(5) : Radius.zero, right: isLast ? const Radius.circular(5) : Radius.zero),
              child: Container(
                alignment: Alignment.center,
                decoration: BoxDecoration(color: isSelected ? AppTheme.cardBgElevated : Colors.transparent, borderRadius: BorderRadius.horizontal(left: isFirst ? const Radius.circular(5) : Radius.zero, right: isLast ? const Radius.circular(5) : Radius.zero)),
                child: Text(entry.value, style: TextStyle(fontSize: 10.5, fontWeight: isSelected ? FontWeight.bold : FontWeight.normal, color: isSelected ? AppTheme.primaryText : AppTheme.secondaryText)),
              ),
            ),
          );
        }).toList(),
      ),
    );
  }

  Widget _buildHighlightSwatch(String label, String hex, ValueChanged<String> onSelected) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Text(label, style: TextStyle(fontSize: 10.5, color: AppTheme.secondaryText)),
        const SizedBox(width: 4),
        InkWell(
          onTap: () => _pickColor(hex, onSelected),
          borderRadius: BorderRadius.circular(4),
          child: Container(
            width: 18,
            height: 18,
            decoration: BoxDecoration(color: ColorUtils.fromHex(hex), borderRadius: BorderRadius.circular(4), border: Border.all(color: AppTheme.borderGlass)),
          ),
        ),
      ],
    );
  }
}
