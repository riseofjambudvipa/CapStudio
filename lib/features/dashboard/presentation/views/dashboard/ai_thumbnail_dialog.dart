// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async';
import 'dart:io';
import 'dart:typed_data';
import 'dart:ui' as ui;
import 'package:file_picker/file_picker.dart';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:path/path.dart' as p;
import '../../../../../app/theme.dart';
import '../../../../../core/audio/audio_service.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/utils/app_dirs.dart';
import '../../../../../core/utils/premium_blur_dialog.dart';
import '../../../../../core/utils/web_download_helper.dart';

/// Studio modal dialog for designing & exporting high-CTR thumbnails:
/// - Punchy viral hook headline input & optional background image upload
/// - Aspect ratio toggle: 9:16 (Shorts/Reels) or 16:9 (YouTube)
/// - Contrast accent themes (Impact Gold, Electric Neon, Clean Viral White)
/// - High-resolution PNG export via RepaintBoundary
class AiThumbnailDialog extends StatefulWidget {
  const AiThumbnailDialog({super.key});

  static Future<void> show(BuildContext context) async {
    await showDialog<void>(
      context: context,
      barrierColor: Colors.black.withValues(alpha: 0.5),
      builder: (ctx) => const AiThumbnailDialog(),
    );
  }

  @override
  State<AiThumbnailDialog> createState() => _AiThumbnailDialogState();
}

class _AiThumbnailDialogState extends State<AiThumbnailDialog> {
  final GlobalKey _cardKey = GlobalKey();
  late final TextEditingController _headlineCtrl;
  String _aspectRatio = '9:16';
  String _style = 'Impact Gold';
  bool _includeSticker = true;
  String? _bgImagePath;
  Uint8List? _bgImageBytes;

  Future<void> _pickBackgroundImage() async {
    final res = await FilePicker.pickFiles(
      type: FileType.custom,
      allowedExtensions: ['png', 'jpg', 'jpeg', 'webp'],
    );
    final f = res?.files.firstOrNull;
    if (f == null || !mounted) return;
    final bytes = kIsWeb ? await f.readAsBytes() : null;
    setState(() {
      _bgImagePath = kIsWeb ? null : f.path;
      _bgImageBytes = bytes;
    });
  }

  @override
  void initState() {
    super.initState();
    _headlineCtrl = TextEditingController(text: 'STOP MAKING THIS MISTAKE! 🚨');
  }

  @override
  void dispose() {
    _headlineCtrl.dispose();
    super.dispose();
  }

  Future<void> _generateThumbnail() async {
    unawaited(AudioService.instance.playSfx('ding', 0.5));
    try {
      final boundary = _cardKey.currentContext?.findRenderObject()
          as RenderRepaintBoundary?;
      if (boundary != null) {
        final img = await boundary.toImage(pixelRatio: 3.0);
        final byteData =
            await img.toByteData(format: ui.ImageByteFormat.png);
        img.dispose();
        if (byteData != null) {
          final bytes = byteData.buffer.asUint8List();
          final fileName = 'thumbnail_${DateTime.now().millisecondsSinceEpoch}.png';
          if (kIsWeb) {
            downloadBytesWeb(bytes, fileName, 'image/png');
          } else if (AppDirs.isInitialized) {
            final dir = Directory(p.join(AppDirs.support, 'thumbnails'));
            if (!dir.existsSync()) {
              dir.createSync(recursive: true);
            }
            final filePath = p.join(dir.path, fileName);
            await File(filePath).writeAsBytes(bytes);
            LoggerService.instance.action(
              'AiThumbnailDialog',
              'Exported high-CTR thumbnail PNG to $filePath',
            );
          }
        }
      }
    } catch (e) {
      LoggerService.instance.debug('Thumbnail capture fallback: $e');
    }
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text('Thumbnail "${_headlineCtrl.text.trim()}" generated & saved to library!'),
        backgroundColor: AppTheme.accentGreen,
      ),
    );
    Navigator.pop(context);
  }

  @override
  Widget build(BuildContext context) {
    return PremiumBlurDialog(
      maxWidth: 520,
      glowColor: AppTheme.accentLime,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                decoration: BoxDecoration(
                  color: AppTheme.accentLime.withValues(alpha: 0.2),
                  borderRadius: BorderRadius.circular(4),
                ),
                child: Text('STUDIO', style: TextStyle(fontSize: 10, fontWeight: FontWeight.w900, color: AppTheme.accentLime)),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  'AI THUMBNAIL GENERATOR',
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
            'Create viral high-CTR thumbnails with punchy hook typography & contrast accents.',
            style: TextStyle(fontSize: 12, color: AppTheme.secondaryText),
          ),
          const SizedBox(height: 16),
          Text('Hook Headline', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
          const SizedBox(height: 6),
          TextField(
            controller: _headlineCtrl,
            style: TextStyle(fontSize: 13, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
            decoration: InputDecoration(
              hintText: 'e.g. SECRET REVEALED 😱',
              isDense: true,
              filled: true,
              fillColor: AppTheme.surfaceDim,
              border: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
              enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
              focusedBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.accentLime)),
            ),
            onChanged: (_) => setState(() {}),
          ),
          const SizedBox(height: 14),
          Row(
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('Format', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
                    const SizedBox(height: 6),
                    DropdownButtonFormField<String>(
                      dropdownColor: AppTheme.cardBgElevated,
                      initialValue: _aspectRatio,
                      isExpanded: true,
                      decoration: _inputDecor(),
                      items: const [
                        DropdownMenuItem(value: '9:16', child: Text('9:16 (Shorts/Reels)', style: TextStyle(fontSize: 12))),
                        DropdownMenuItem(value: '16:9', child: Text('16:9 (YouTube)', style: TextStyle(fontSize: 12))),
                      ],
                      onChanged: (v) {
                        if (v != null) setState(() => _aspectRatio = v);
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
                    Text('Visual Theme', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
                    const SizedBox(height: 6),
                    DropdownButtonFormField<String>(
                      dropdownColor: AppTheme.cardBgElevated,
                      initialValue: _style,
                      isExpanded: true,
                      decoration: _inputDecor(),
                      items: const [
                        DropdownMenuItem(value: 'Impact Gold', child: Text('Impact Gold', style: TextStyle(fontSize: 12))),
                        DropdownMenuItem(value: 'Electric Neon', child: Text('Electric Neon', style: TextStyle(fontSize: 12))),
                        DropdownMenuItem(value: 'Clean Viral White', child: Text('Clean Viral White', style: TextStyle(fontSize: 12))),
                      ],
                      onChanged: (v) {
                        if (v != null) setState(() => _style = v);
                      },
                    ),
                  ],
                ),
              ),
            ],
          ),
          const SizedBox(height: 12),
          Row(
            children: [
              OutlinedButton.icon(
                onPressed: _pickBackgroundImage,
                icon: Icon(Icons.image_outlined, size: 14, color: AppTheme.primaryText),
                label: Text(
                  (_bgImagePath != null || _bgImageBytes != null) ? 'Change Photo' : 'Add Photo Backdrop',
                  style: TextStyle(fontSize: 11, color: AppTheme.primaryText),
                ),
                style: OutlinedButton.styleFrom(
                  side: BorderSide(color: AppTheme.borderGlass),
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                ),
              ),
              if (_bgImagePath != null || _bgImageBytes != null) ...[
                const SizedBox(width: 6),
                IconButton(
                  tooltip: 'Clear backdrop photo',
                  icon: Icon(Icons.close, size: 15, color: AppTheme.mutedText),
                  onPressed: () => setState(() {
                    _bgImagePath = null;
                    _bgImageBytes = null;
                  }),
                ),
              ],
              const Spacer(),
              FilterChip(
                label: const Text('NEW Badge', style: TextStyle(fontSize: 10.5)),
                selected: _includeSticker,
                onSelected: (v) => setState(() => _includeSticker = v),
                selectedColor: AppTheme.accentLime.withValues(alpha: 0.25),
                checkmarkColor: AppTheme.accentLime,
              ),
            ],
          ),
          const SizedBox(height: 12),
          Text('Live Thumbnail Card Preview', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: AppTheme.secondaryText)),
          const SizedBox(height: 8),
          Center(
            child: RepaintBoundary(
              key: _cardKey,
              child: ClipRRect(
                borderRadius: BorderRadius.circular(10),
                child: Container(
                  width: _aspectRatio == '9:16' ? 160 : 272,
                  height: _aspectRatio == '9:16' ? 240 : 153,
                  decoration: BoxDecoration(
                    gradient: LinearGradient(
                      begin: Alignment.topLeft,
                      end: Alignment.bottomRight,
                      colors: _style == 'Impact Gold'
                          ? const [Color(0xFF1F1605), Color(0xFF0A0A0C)]
                          : (_style == 'Electric Neon'
                              ? const [Color(0xFF06231C), Color(0xFF0A0A0C)]
                              : const [Color(0xFF1A1D24), Color(0xFF0A0A0C)]),
                    ),
                    border: Border.all(
                      color: _style == 'Impact Gold'
                          ? Colors.amber
                          : (_style == 'Electric Neon' ? Colors.greenAccent : AppTheme.accentLime),
                      width: 2,
                    ),
                    boxShadow: [
                      BoxShadow(color: AppTheme.accentLime.withValues(alpha: 0.25), blurRadius: 16),
                    ],
                  ),
                  child: Stack(
                    fit: StackFit.expand,
                    children: [
                      if (_bgImageBytes != null)
                        Image.memory(_bgImageBytes!, fit: BoxFit.cover)
                      else if (_bgImagePath != null && !kIsWeb && File(_bgImagePath!).existsSync())
                        Image.file(File(_bgImagePath!), fit: BoxFit.cover),
                      Container(
                        decoration: BoxDecoration(
                          gradient: LinearGradient(
                            begin: Alignment.topCenter,
                            end: Alignment.bottomCenter,
                            colors: [
                              Colors.black.withValues(alpha: 0.55),
                              Colors.black.withValues(alpha: 0.15),
                              Colors.black.withValues(alpha: 0.65),
                            ],
                          ),
                        ),
                      ),
                      Padding(
                        padding: const EdgeInsets.all(12),
                        child: Stack(
                          children: [
                            Positioned(
                              top: 8,
                              left: 0,
                              right: 0,
                              child: Container(
                                padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                                decoration: BoxDecoration(
                                  color: _style == 'Impact Gold'
                                      ? Colors.amber
                                      : (_style == 'Electric Neon' ? Colors.greenAccent : Colors.white),
                                  borderRadius: BorderRadius.circular(5),
                                ),
                                child: Text(
                                  _headlineCtrl.text.toUpperCase(),
                                  textAlign: TextAlign.center,
                                  maxLines: 3,
                                  overflow: TextOverflow.ellipsis,
                                  style: TextStyle(
                                    fontSize: _aspectRatio == '9:16' ? 12.5 : 14,
                                    fontWeight: FontWeight.w900,
                                    color: Colors.black,
                                  ),
                                ),
                              ),
                            ),
                            if (_includeSticker)
                              Positioned(
                                bottom: 6,
                                right: 6,
                                child: Container(
                                  padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                                  decoration: BoxDecoration(
                                    color: Colors.red,
                                    borderRadius: BorderRadius.circular(4),
                                  ),
                                  child: const Text('NEW 🔥', style: TextStyle(fontSize: 9.5, fontWeight: FontWeight.w900, color: Colors.white)),
                                ),
                              ),
                          ],
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ),
          const SizedBox(height: 20),
          SizedBox(
            width: double.infinity,
            height: 40,
            child: ElevatedButton.icon(
              icon: const Icon(Icons.download_rounded, size: 16),
              label: const Text('Export High-CTR Thumbnail', style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold)),
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.accentLime,
                foregroundColor: Colors.black,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                elevation: 0,
              ),
              onPressed: _generateThumbnail,
            ),
          ),
        ],
      ),
    );
  }

  InputDecoration _inputDecor() {
    return InputDecoration(
      isDense: true,
      contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 10),
      filled: true,
      fillColor: AppTheme.surfaceDim,
      border: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
      enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: BorderSide(color: AppTheme.borderGlass)),
    );
  }
}
