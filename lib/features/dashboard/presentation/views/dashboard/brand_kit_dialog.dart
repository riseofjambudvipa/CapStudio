// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:file_picker/file_picker.dart';
import '../../../../../app/theme.dart';
import '../../../../../core/audio/audio_service.dart';
import '../../../../../core/brand/brand_kit_service.dart';
import '../../../../../core/utils/color_utils.dart';
import '../../../../../core/utils/premium_blur_dialog.dart';

/// Modal dialog for managing Brand Kits & watermark presets.
/// CapStudio Brand Kit Manager:
/// - Creator handle and brand name
/// - Watermark logo picker with position, opacity, and scale
/// - Primary and secondary brand color swatches
class BrandKitDialog extends StatefulWidget {
  const BrandKitDialog({super.key});

  static Future<void> show(BuildContext context) async {
    await showDialog<void>(
      context: context,
      barrierColor: Colors.black.withValues(alpha: 0.5),
      builder: (ctx) => const BrandKitDialog(),
    );
  }

  @override
  State<BrandKitDialog> createState() => _BrandKitDialogState();
}

class _BrandKitDialogState extends State<BrandKitDialog> {
  late final TextEditingController _nameCtrl;
  late final TextEditingController _handleCtrl;
  String? _logoPath;
  String _position = 'topRight';
  double _opacity = 0.85;
  double _scale = 0.50;
  String _primaryHex = '#F97316';
  String _secondaryHex = '#06B6D4';
  bool _isLoading = true;

  @override
  void initState() {
    super.initState();
    _nameCtrl = TextEditingController();
    _handleCtrl = TextEditingController();
    _loadCurrentKit();
  }

  @override
  void dispose() {
    _nameCtrl.dispose();
    _handleCtrl.dispose();
    super.dispose();
  }

  Future<void> _loadCurrentKit() async {
    final kits = await BrandKitService.instance.getBrandKits();
    final kit = kits.firstOrNull;
    if (mounted) {
      setState(() {
        _isLoading = false;
        if (kit != null) {
          _nameCtrl.text = kit.name;
          _handleCtrl.text = kit.handle;
          _logoPath = kit.logoPath;
          _position = kit.logoPosition;
          _opacity = kit.logoOpacity;
          _scale = kit.logoScale;
          _primaryHex = kit.primaryColor;
          _secondaryHex = kit.secondaryColor;
        } else {
          _nameCtrl.text = 'My Brand';
          _handleCtrl.text = '@creator';
        }
      });
    }
  }

  Future<void> _pickLogoFile() async {
    final res = await FilePicker.pickFiles(
      type: FileType.custom,
      allowedExtensions: ['png', 'webp', 'jpg', 'jpeg'],
    );
    final picked = res?.files.firstOrNull;
    final pickedPath = picked == null ? null : (kIsWeb ? picked.name : picked.path);
    if (pickedPath != null && mounted) {
      setState(() => _logoPath = pickedPath);
    }
  }

  Future<void> _saveBrandKit() async {
    final kit = BrandKit(
      id: 'kit_active',
      name: _nameCtrl.text.trim().isEmpty ? 'My Brand' : _nameCtrl.text.trim(),
      handle: _handleCtrl.text.trim(),
      logoPath: _logoPath,
      logoPosition: _position,
      logoOpacity: _opacity,
      logoScale: _scale,
      primaryColor: _primaryHex,
      secondaryColor: _secondaryHex,
    );

    await BrandKitService.instance.saveBrandKit(kit);
    
    unawaited(AudioService.instance.playSfx('ding', 0.5));

    if (mounted) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: const Text('Brand Kit saved & activated!'), backgroundColor: AppTheme.accentGreen),
      );
      Navigator.pop(context);
    }
  }

  @override
  Widget build(BuildContext context) {
    return PremiumBlurDialog(
      maxWidth: 500,
      glowColor: AppTheme.accentOrange,
      child: _isLoading
          ? const SizedBox(height: 140, child: Center(child: CircularProgressIndicator()))
          : Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                      decoration: BoxDecoration(
                        color: AppTheme.accentOrange.withValues(alpha: 0.2),
                        borderRadius: BorderRadius.circular(4),
                      ),
                      child: Text('STUDIO', style: TextStyle(fontSize: 10, fontWeight: FontWeight.w900, color: AppTheme.accentOrange)),
                    ),
                    const SizedBox(width: 8),
                    Expanded(
                      child: Text(
                        'BRAND KITS',
                        style: TextStyle(fontSize: 14, fontWeight: FontWeight.w900, letterSpacing: 1.2, color: AppTheme.primaryText),
                      ),
                    ),
                    IconButton(
                      icon: const Icon(Icons.close, size: 18),
                      color: AppTheme.secondaryText,
                      padding: EdgeInsets.zero,
                      constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                      onPressed: () => Navigator.pop(context),
                    ),
                  ],
                ),
                const SizedBox(height: 6),
                Text(
                  'Manage default watermark logo, handle & accent colors applied to all videos.',
                  style: TextStyle(fontSize: 12, color: AppTheme.secondaryText),
                ),
                const SizedBox(height: 16),
                Row(
                  children: [
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text('Brand Name', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
                          const SizedBox(height: 6),
                          TextField(
                            controller: _nameCtrl,
                            style: TextStyle(fontSize: 12.5, color: AppTheme.primaryText),
                            decoration: _inputDecor('e.g. RiseOfJambudvipa'),
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text('Creator Handle', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
                          const SizedBox(height: 6),
                          TextField(
                            controller: _handleCtrl,
                            style: TextStyle(fontSize: 12.5, color: AppTheme.primaryText),
                            decoration: _inputDecor('@creator'),
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 14),
                Text('Watermark Logo', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
                const SizedBox(height: 6),
                InkWell(
                  onTap: _pickLogoFile,
                  borderRadius: BorderRadius.circular(8),
                  child: Container(
                    padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
                    decoration: BoxDecoration(
                      color: AppTheme.surfaceDim,
                      borderRadius: BorderRadius.circular(8),
                      border: Border.all(color: AppTheme.borderGlass),
                    ),
                    child: Row(
                      children: [
                        Icon(Icons.image_outlined, size: 18, color: AppTheme.accentOrange),
                        const SizedBox(width: 8),
                        Expanded(
                          child: Text(
                            _logoPath != null ? _logoPath!.split(RegExp(r'[\\/]')).last : 'Click to select logo (PNG / WebP transparent)...',
                            overflow: TextOverflow.ellipsis,
                            style: TextStyle(fontSize: 12, color: _logoPath != null ? AppTheme.primaryText : AppTheme.mutedText),
                          ),
                        ),
                        if (_logoPath != null)
                          InkWell(
                            onTap: () => setState(() => _logoPath = null),
                            child: Icon(Icons.close, size: 16, color: AppTheme.secondaryText),
                          ),
                      ],
                    ),
                  ),
                ),
                const SizedBox(height: 14),
                Row(
                  children: [
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text('Position', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
                          const SizedBox(height: 6),
                          DropdownButtonFormField<String>(
                            dropdownColor: AppTheme.cardBgElevated,
                            initialValue: _position,
                            isExpanded: true,
                            decoration: _inputDecor(''),
                            items: const [
                              DropdownMenuItem(value: 'topRight', child: Text('Top Right', style: TextStyle(fontSize: 12))),
                              DropdownMenuItem(value: 'topLeft', child: Text('Top Left', style: TextStyle(fontSize: 12))),
                              DropdownMenuItem(value: 'bottomRight', child: Text('Bottom Right', style: TextStyle(fontSize: 12))),
                              DropdownMenuItem(value: 'bottomLeft', child: Text('Bottom Left', style: TextStyle(fontSize: 12))),
                            ],
                            onChanged: (val) {
                              if (val != null) setState(() => _position = val);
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
                          Row(
                            mainAxisAlignment: MainAxisAlignment.spaceBetween,
                            children: [
                              Text('Opacity', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
                              Text('${(_opacity * 100).toInt()}%', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.primaryText)),
                            ],
                          ),
                          SliderTheme(
                            data: AppTheme.premiumSliderTheme(context).copyWith(trackHeight: 2),
                            child: Slider(
                              value: _opacity,
                              min: 0.1,
                              max: 1.0,
                              onChanged: (v) => setState(() => _opacity = v),
                            ),
                          ),
                        ],
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 14),
                Text('Brand Palette', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
                const SizedBox(height: 6),
                Row(
                  children: [
                    _buildColorBadge('Primary', _primaryHex, (c) => setState(() => _primaryHex = c)),
                    const SizedBox(width: 12),
                    _buildColorBadge('Secondary', _secondaryHex, (c) => setState(() => _secondaryHex = c)),
                  ],
                ),
                const SizedBox(height: 20),
                SizedBox(
                  width: double.infinity,
                  height: 40,
                  child: ElevatedButton.icon(
                    icon: const Icon(Icons.check, size: 16),
                    label: const Text('Save & Activate Brand Kit', style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold)),
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppTheme.accentOrange,
                      foregroundColor: AppTheme.onAccentText,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                      elevation: 0,
                    ),
                    onPressed: _saveBrandKit,
                  ),
                ),
              ],
            ),
    );
  }

  Widget _buildColorBadge(String label, String hex, ValueChanged<String> onChanged) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Container(
          width: 26,
          height: 26,
          decoration: BoxDecoration(
            color: ColorUtils.fromHex(hex),
            borderRadius: BorderRadius.circular(6),
            border: Border.all(color: AppTheme.borderGlass),
          ),
        ),
        const SizedBox(width: 6),
        Text(label, style: TextStyle(fontSize: 11, color: AppTheme.secondaryText)),
      ],
    );
  }

  InputDecoration _inputDecor(String hint) {
    return InputDecoration(
      hintText: hint,
      isDense: true,
      contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 10),
      filled: true,
      fillColor: AppTheme.surfaceDim,
      border: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
      enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
      focusedBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.accentOrange)),
    );
  }
}
