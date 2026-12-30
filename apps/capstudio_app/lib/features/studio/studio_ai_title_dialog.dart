// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

/// Shows the Obsidian Amber offline AI Title & Metadata dialog.
/// Returns the trimmed title when saved, or `null` if cancelled.
Future<String?> showStudioAiTitleDialog(
  BuildContext context, {
  required String currentTitle,
  List<String> captionWords = const <String>[],
}) => showDialog<String>(
  context: context,
  builder: (BuildContext _) => _StudioAiTitleDialog(currentTitle: currentTitle, captionWords: captionWords),
);

class _AiMetaVariant {
  const _AiMetaVariant(this.title, this.description, this.hashtags);
  final String title;
  final String description;
  final String hashtags;
}

class _StudioAiTitleDialog extends StatefulWidget {
  const _StudioAiTitleDialog({required this.currentTitle, required this.captionWords});
  final String currentTitle;
  final List<String> captionWords;

  @override
  State<_StudioAiTitleDialog> createState() => _StudioAiTitleDialogState();
}

class _StudioAiTitleDialogState extends State<_StudioAiTitleDialog> {
  static const Color _bg = Color(0xFF141417);
  static const Color _surface = Color(0xFF1C1C22);
  static const Color _border = Color(0x28FFFFFF);
  static const Color _amber = Color(0xFFF97316);
  static const Color _amberSoft = Color(0xFFFB923C);
  static const Color _ink = Color(0xFFFAFAFC);
  static const Color _muted = Color(0xFFA1A1AA);
  static const Color _mint = Color(0xFF34D399);

  late final TextEditingController _titleController;
  late final List<_AiMetaVariant> _variants;
  int _index = 0;
  bool _copied = false;

  @override
  void initState() {
    super.initState();
    _variants = _buildVariants(widget.currentTitle, widget.captionWords);
    _titleController = TextEditingController(text: _variants.first.title);
  }

  @override
  void dispose() {
    _titleController.dispose();
    super.dispose();
  }

  static List<_AiMetaVariant> _buildVariants(String rawTitle, List<String> words) {
    final List<String> clean = words
        .map((String w) => w.replaceAll(RegExp(r'[^a-zA-Z0-9 ]'), '').trim())
        .where((String w) => w.length >= 3)
        .toList();
    final String topic = clean.isNotEmpty
        ? clean.take(4).join(' ')
        : (rawTitle.trim().isEmpty ? 'Untitled Cut' : rawTitle.trim());
    final String cap = '${topic[0].toUpperCase()}${topic.substring(1)}';
    final String tagLine = <String>{
      ...clean.take(4).map((String w) => '#${w.toLowerCase().replaceAll(' ', '')}'),
      '#capstudio',
      '#shorts',
      '#creator',
    }.join(' ');
    return <_AiMetaVariant>[
      _AiMetaVariant(cap, 'Quick breakdown on $topic — edited locally with kinetic captions and crisp audio.', tagLine),
      _AiMetaVariant('How to Master $cap in 60s', 'A fast, punchy guide covering $topic. Save this clip for your next edit workflow.', '$tagLine #editing #workflow'),
      _AiMetaVariant('$cap: What Actually Matters', 'Cut through the noise on $topic with high-retention pacing and clean visual hierarchy.', '$tagLine #videoediting #viral'),
      _AiMetaVariant('Stop Scrolling: $cap', 'Key takeaway from this reel on $topic. Drop your thoughts below and share with a creator.', '$tagLine #reels #tips'),
    ];
  }

  void _regenerate() => setState(() {
    _index = (_index + 1) % _variants.length;
    _titleController.text = _variants[_index].title;
    _copied = false;
  });

  Future<void> _copyMetadata() async {
    final _AiMetaVariant v = _variants[_index];
    await Clipboard.setData(ClipboardData(text: '${_titleController.text.trim()}\n\n${v.description}\n\n${v.hashtags}'));
    if (mounted) setState(() => _copied = true);
  }

  void _save() {
    final String next = _titleController.text.trim();
    Navigator.of(context).pop(next.isEmpty ? widget.currentTitle.trim() : next);
  }

  @override
  Widget build(BuildContext context) {
    final _AiMetaVariant v = _variants[_index];
    return Dialog(
      backgroundColor: _bg,
      insetPadding: const EdgeInsets.all(20),
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(20), side: const BorderSide(color: _border)),
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 460),
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(20),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Row(children: <Widget>[
                const Icon(Icons.auto_awesome_rounded, color: _amberSoft, size: 18),
                const SizedBox(width: 8),
                const Expanded(child: Text('AI Title & Metadata', style: TextStyle(color: _ink, fontSize: 15.5, fontWeight: FontWeight.w700))),
                IconButton(tooltip: 'Close', onPressed: () => Navigator.of(context).pop(), icon: const Icon(Icons.close_rounded, color: _muted, size: 18)),
              ]),
              const SizedBox(height: 10),
              const Text('TITLE', style: TextStyle(color: _muted, fontSize: 10.5, fontWeight: FontWeight.w700, letterSpacing: 0.7)),
              const SizedBox(height: 6),
              TextField(
                key: const Key('ai_title_input'),
                controller: _titleController,
                style: const TextStyle(color: _ink, fontSize: 13.5, fontWeight: FontWeight.w600),
                decoration: InputDecoration(
                  filled: true,
                  fillColor: _surface,
                  contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
                  border: OutlineInputBorder(borderRadius: BorderRadius.circular(12), borderSide: const BorderSide(color: _border)),
                  focusedBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(12), borderSide: const BorderSide(color: _amber)),
                ),
              ),
              const SizedBox(height: 14),
              const Text('DESCRIPTION & HASHTAGS', style: TextStyle(color: _muted, fontSize: 10.5, fontWeight: FontWeight.w700, letterSpacing: 0.7)),
              const SizedBox(height: 6),
              Container(
                padding: const EdgeInsets.all(12),
                decoration: BoxDecoration(color: _surface, borderRadius: BorderRadius.circular(12), border: Border.all(color: _border)),
                child: SelectableText('${v.description}\n\n${v.hashtags}', style: const TextStyle(color: _ink, fontSize: 12, height: 1.45)),
              ),
              const SizedBox(height: 16),
              Wrap(
                spacing: 8,
                runSpacing: 8,
                alignment: WrapAlignment.end,
                children: <Widget>[
                  TextButton.icon(
                    key: const Key('ai_title_regenerate_btn'),
                    onPressed: _regenerate,
                    icon: const Icon(Icons.refresh_rounded, size: 16, color: _amberSoft),
                    label: const Text('Regenerate', style: TextStyle(color: _amberSoft, fontWeight: FontWeight.w600)),
                  ),
                  TextButton.icon(
                    onPressed: _copyMetadata,
                    icon: Icon(_copied ? Icons.check_rounded : Icons.copy_rounded, size: 15, color: _copied ? _mint : _muted),
                    label: Text(_copied ? 'Copied' : 'Copy', style: TextStyle(color: _copied ? _mint : _ink)),
                  ),
                  FilledButton(
                    key: const Key('ai_title_save_btn'),
                    onPressed: _save,
                    style: FilledButton.styleFrom(backgroundColor: _amber, foregroundColor: const Color(0xFF141414)),
                    child: const Text('Save Title', style: TextStyle(fontWeight: FontWeight.w700)),
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }
}
