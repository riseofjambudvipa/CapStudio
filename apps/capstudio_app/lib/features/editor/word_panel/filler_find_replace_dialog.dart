// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

part of 'filler_find_replace.dart';

/// Responsive Liquid Glass dialog (120x240–4K zero-overflow) with Filler Cut & Find/Replace tabs.
class FillerFindReplaceDialog extends StatefulWidget {
  const FillerFindReplaceDialog({super.key, required this.controller, this.fillerEngine, this.findReplaceEngine, this.initialTab = 0});
  final EditorStudioController controller;
  final FillerWordEngine? fillerEngine;
  final TranscriptFindReplaceEngine? findReplaceEngine;
  final int initialTab;
  @override
  State<FillerFindReplaceDialog> createState() => _FillerFindReplaceDialogState();
}

class _FillerFindReplaceDialogState extends State<FillerFindReplaceDialog> {
  late final FillerWordEngine _fillerEngine = widget.fillerEngine ?? FillerWordEngine();
  late final TranscriptFindReplaceEngine _findEngine = widget.findReplaceEngine ?? TranscriptFindReplaceEngine();
  late int _tabIndex = widget.initialTab.clamp(0, 1);
  final Set<String> _excludedIds = <String>{};
  final TextEditingController _queryController = TextEditingController();
  final TextEditingController _replaceController = TextEditingController();
  bool _useRegex = false;
  bool _caseSensitive = false;
  String? _statusMessage;
  @override
  void dispose() { _queryController.dispose(); _replaceController.dispose(); super.dispose(); }
  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: widget.controller,
      builder: (BuildContext context, Widget? _) => LayoutBuilder(
        builder: (BuildContext context, BoxConstraints c) {
          final bool isMicro = c.maxWidth < 240 || c.maxHeight < 300;
          final double maxW = c.maxWidth.isFinite ? (c.maxWidth - (isMicro ? 8 : 32)).clamp(100.0, 520.0) : 460.0;
          final double maxH = c.maxHeight.isFinite ? (c.maxHeight - (isMicro ? 8 : 32)).clamp(120.0, 560.0) : 480.0;
          return Dialog(
            backgroundColor: Colors.transparent,
            insetPadding: EdgeInsets.all(isMicro ? 4 : 16),
            child: ConstrainedBox(
              constraints: BoxConstraints(maxWidth: maxW, maxHeight: maxH),
              child: StudioGlassPanel(
                padding: EdgeInsets.all(isMicro ? 6 : 14),
                radius: isMicro ? 10 : 18,
                blurSigma: isMicro ? 0 : 18,
                glow: true,
                child: SingleChildScrollView(
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      _buildHeader(isMicro),
                      SizedBox(height: isMicro ? 6 : 10),
                      Wrap(spacing: 6, runSpacing: 4, children: <Widget>[
                        _SafeGlassChip(icon: Icons.content_cut_rounded, label: isMicro ? 'Fillers' : 'Filler Cut', active: _tabIndex == 0, onTap: () => setState(() => _tabIndex = 0)),
                        _SafeGlassChip(icon: Icons.find_replace_rounded, label: isMicro ? 'Find' : 'Find & Replace', active: _tabIndex == 1, onTap: () => setState(() => _tabIndex = 1)),
                      ]),
                      SizedBox(height: isMicro ? 6 : 10),
                      if (_tabIndex == 0) _buildFillerTab(isMicro) else _buildFindTab(isMicro),
                      if (_statusMessage != null) Padding(
                        padding: const EdgeInsets.only(top: 6),
                        child: Text(_statusMessage!, style: TextStyle(color: adaptiveAccentInk(context, StudioTokens.accentMint), fontSize: 11, fontWeight: FontWeight.w600)),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          );
        },
      ),
    );
  }
  Widget _buildHeader(bool isMicro) {
    final bool canUndo = _tabIndex == 0 ? _fillerEngine.canUndo : _findEngine.canUndo;
    final bool canRedo = _tabIndex == 0 ? _fillerEngine.canRedo : _findEngine.canRedo;
    return Wrap(
      spacing: 6, runSpacing: 4, alignment: WrapAlignment.spaceBetween, crossAxisAlignment: WrapCrossAlignment.center,
      children: <Widget>[
        Text(
          isMicro ? 'Tools' : 'Ripple Filler Cut & Find/Replace',
          style: TextStyle(color: StudioGlassTheme.of(context).textPrimary, fontSize: isMicro ? 11 : 14, fontWeight: FontWeight.w700),
        ),
        Wrap(spacing: 4, children: <Widget>[
          _SafeGlassChip(icon: Icons.undo_rounded, enabled: canUndo, onTap: () => setState(() {
            if (_tabIndex == 0 ? _fillerEngine.undoLastCut(widget.controller) : _findEngine.undo(widget.controller)) {
              _statusMessage = 'Undid last batch.';
            }
          })),
          _SafeGlassChip(icon: Icons.redo_rounded, enabled: canRedo, onTap: () => setState(() {
            if (_tabIndex == 0 ? _fillerEngine.redoLastCut(widget.controller) : _findEngine.redo(widget.controller)) {
              _statusMessage = 'Redid last batch.';
            }
          })),
        ]),
      ],
    );
  }
  Widget _buildFillerTab(bool isMicro) {
    final List<FillerMatch> matches = _fillerEngine.detect(widget.controller.words);
    final int savedMs = _fillerEngine.computeTimeSavedMs(widget.controller.words, excludedWordIds: _excludedIds);
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Wrap(spacing: 6, runSpacing: 4, children: <Widget>[
          StudioBadgePill(label: '${matches.length} fillers', accent: StudioTokens.accentAmber),
          StudioBadgePill(label: '$savedMs ms saved', accent: StudioTokens.accentCyan),
        ]),
        SizedBox(height: isMicro ? 6 : 10),
        if (matches.isEmpty)
          Text('No filler words detected.', style: TextStyle(color: StudioGlassTheme.of(context).textSecondary, fontSize: 12))
        else
          Wrap(
            spacing: 4, runSpacing: 4,
            children: matches.map((FillerMatch m) {
              final bool selected = !_excludedIds.contains(m.word.id);
              return _SafeGlassChip(
                icon: selected ? Icons.check_circle_outline_rounded : Icons.remove_circle_outline,
                label: '${m.word.text} (${m.durationMs}ms)',
                active: selected, accent: StudioTokens.accentAmber,
                onTap: () => setState(() => selected ? _excludedIds.add(m.word.id) : _excludedIds.remove(m.word.id)),
              );
            }).toList(growable: false),
          ),
        SizedBox(height: isMicro ? 8 : 12),
        StudioGradientButton(
          label: isMicro ? 'Cut All' : 'Ripple Cut All',
          icon: Icons.content_cut_rounded,
          compact: isMicro,
          onPressed: () {
            final RippleCutResult r = _fillerEngine.rippleCutAll(widget.controller, excludedWordIds: _excludedIds);
            setState(() {
              _excludedIds.clear();
              _statusMessage = r.removedCount > 0 ? 'Cut ${r.removedCount} filler(s), saved ${r.savedMs} ms.' : 'No selected fillers to cut.';
            });
          },
        ),
      ],
    );
  }
  Widget _buildFindTab(bool isMicro) {
    final TranscriptFindResult res = _findEngine.find(
      widget.controller.words, query: _queryController.text, useRegex: _useRegex, caseSensitive: _caseSensitive,
    );
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        TextField(
          controller: _queryController, onChanged: (_) => setState(() => _statusMessage = null),
          style: TextStyle(color: StudioGlassTheme.of(context).textPrimary, fontSize: 12),
          decoration: const InputDecoration(labelText: 'Find', isDense: true, border: OutlineInputBorder()),
        ),
        const SizedBox(height: 6),
        TextField(
          controller: _replaceController,
          style: TextStyle(color: StudioGlassTheme.of(context).textPrimary, fontSize: 12),
          decoration: const InputDecoration(labelText: 'Replace with', isDense: true, border: OutlineInputBorder()),
        ),
        const SizedBox(height: 6),
        Wrap(spacing: 6, runSpacing: 4, crossAxisAlignment: WrapCrossAlignment.center, children: <Widget>[
          _SafeGlassChip(icon: Icons.code_rounded, label: 'Regex', active: _useRegex, onTap: () => setState(() => _useRegex = !_useRegex)),
          _SafeGlassChip(icon: Icons.text_fields_rounded, label: 'Aa', active: _caseSensitive, onTap: () => setState(() => _caseSensitive = !_caseSensitive)),
          StudioBadgePill(label: res.isValid ? '${res.count} matches' : 'Invalid regex', accent: res.isValid ? StudioTokens.accentCyan : StudioTokens.accentRose),
        ]),
        if (!res.isValid) Padding(
          padding: const EdgeInsets.only(top: 4),
          child: Text(res.errorMessage!, style: TextStyle(color: adaptiveAccentInk(context, StudioTokens.accentRose), fontSize: 11, fontWeight: FontWeight.w600)),
        ),
        const SizedBox(height: 8),
        Wrap(spacing: 6, runSpacing: 6, children: <Widget>[
          _SafeGlassChip(
            icon: Icons.find_replace_rounded, label: 'Replace', enabled: res.isValid && res.count > 0,
            onTap: () {
              final bool ok = _findEngine.replaceOne(
                widget.controller, query: _queryController.text, replacement: _replaceController.text,
                useRegex: _useRegex, caseSensitive: _caseSensitive,
              );
              if (ok) setState(() => _statusMessage = 'Replaced 1 match.');
            },
          ),
          StudioGradientButton(
            label: 'Replace All', icon: Icons.done_all_rounded, compact: isMicro,
            onPressed: () {
              final ReplaceAllResult r = _findEngine.replaceAll(
                widget.controller, query: _queryController.text, replacement: _replaceController.text,
                useRegex: _useRegex, caseSensitive: _caseSensitive,
              );
              setState(() => _statusMessage = r.isValid ? 'Replaced ${r.replacedCount} match(es).' : r.errorMessage);
            },
          ),
        ]),
      ],
    );
  }
}

class _SafeGlassChip extends StatelessWidget {
  const _SafeGlassChip({required this.icon, this.label, required this.onTap, this.active = false, this.enabled = true, this.accent = StudioTokens.accentCyan});
  final IconData icon;
  final String? label;
  final VoidCallback onTap;
  final bool active;
  final bool enabled;
  final Color accent;
  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color inkAccent = adaptiveAccentInk(context, accent);
    final Color fg = !enabled ? glass.textMuted.withValues(alpha: 0.55) : (active ? inkAccent : glass.textPrimary);
    return Material(
      color: Colors.transparent,
      child: InkWell(
        onTap: enabled ? onTap : null,
        borderRadius: BorderRadius.circular(999),
        child: Container(
          padding: EdgeInsets.symmetric(horizontal: label == null ? 6 : 8, vertical: 4),
          decoration: BoxDecoration(
            color: active ? accent.withValues(alpha: 0.16) : glass.elevatedSurface.withValues(alpha: enabled ? 0.45 : 0.2),
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: active ? inkAccent.withValues(alpha: 0.6) : glass.borderGlass, width: 0.85),
          ),
          child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
            Icon(icon, size: 12.5, color: fg),
            if (label != null) ...<Widget>[
              const SizedBox(width: 4),
              Flexible(child: Text(label!, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: fg, fontSize: 10.5, fontWeight: FontWeight.w600))),
            ],
          ]),
        ),
      ),
    );
  }
}
