// SPDX-License-Identifier: Apache-2.0

import 'dart:io';
import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../exporter/subtitle_ffi_bridge.dart';
import 'editor_studio_controller.dart';

enum DualCaptionDisplayMode {
  stacked('Stacked'), primaryOnly('Primary Only'), secondaryOnly('Secondary Only');
  const DualCaptionDisplayMode(this.label);
  final String label;
}

enum DualLangTeleprompterTab {
  dualCaptions('Dual Captions'), importSubtitles('Import SRT/VTT/ASS'), teleprompter('Teleprompter');
  const DualLangTeleprompterTab(this.label);
  final String label;
}

/// Immutable paired primary + secondary caption cue reusing [CaptionWord].
class DualCaptionLine {
  const DualCaptionLine({
    required this.id, required this.startMs, required this.endMs,
    required this.primaryText, required this.secondaryText,
    this.words = const <CaptionWord>[],
  });
  final String id, primaryText, secondaryText;
  final int startMs, endMs;
  final List<CaptionWord> words;

  DualCaptionLine copyWith({String? primaryText, String? secondaryText, List<CaptionWord>? words}) =>
      DualCaptionLine(id: id, startMs: startMs, endMs: endMs, primaryText: primaryText ?? this.primaryText, secondaryText: secondaryText ?? this.secondaryText, words: words ?? this.words);
}

const List<DualCaptionLine> kDefaultDualCaptionLines = <DualCaptionLine>[
  DualCaptionLine(id: 'dl1', startMs: 0, endMs: 1800, primaryText: 'Build viral captions in CapStudio', secondaryText: 'CapStudio mein viral captions banao'),
  DualCaptionLine(id: 'dl2', startMs: 1800, endMs: 3600, primaryText: 'Fast offline video editor for creators', secondaryText: 'Creators ke liye tez offline video editor'),
];

/// Deterministic offline English <-> Hindi/Hinglish glossary.
const Map<String, String> kOfflineEnToHinglishGlossary = <String, String>{
  'build': 'banao', 'create': 'banao', 'viral': 'viral', 'kinetic': 'kinetic', 'caption': 'caption', 'captions': 'captions',
  'subtitle': 'subtitle', 'subtitles': 'subtitles', 'video': 'video', 'audio': 'audio', 'voice': 'awaaz', 'script': 'script',
  'fast': 'tez', 'offline': 'offline', 'export': 'export', 'import': 'import', 'edit': 'edit', 'editor': 'editor',
  'for': 'ke liye', 'in': 'mein', 'with': 'ke saath', 'and': 'aur', 'today': 'aaj', 'now': 'abhi', 'start': 'shuru',
  'watch': 'dekho', 'subscribe': 'subscribe karo', 'hello': 'namaste', 'welcome': 'swagat hai', 'friends': 'doston',
  'creator': 'creator', 'creators': 'creators', 'ready': 'taiyaar', 'new': 'naya', 'best': 'sabse badhiya',
};

/// Controller for dual-language captions, offline translation, and SRT/VTT/ASS import.
class DualLanguageCaptionController extends ChangeNotifier {
  DualLanguageCaptionController({
    List<DualCaptionLine>? initialLines, this.primaryLanguage = 'English', this.secondaryLanguage = 'Hindi/Hinglish',
    this._displayMode = DualCaptionDisplayMode.stacked, double fontSizeRatio = 0.78, this._bridge, this.enableNativeFfi = true,
  })  : _lines = List<DualCaptionLine>.of(initialLines ?? kDefaultDualCaptionLines),
        _fontSizeRatio = _clampDouble(fontSizeRatio, minFontSizeRatio, maxFontSizeRatio, 0.78);

  static const double minFontSizeRatio = 0.6, maxFontSizeRatio = 1.0;
  static const int maxSubtitleBytes = 4 * 1024 * 1024;
  static const Set<String> supportedFormats = <String>{'srt', 'vtt', 'ass'};

  final String primaryLanguage, secondaryLanguage;
  final bool enableNativeFfi;
  SubtitleFfiBridge? _bridge;
  List<DualCaptionLine> _lines;
  DualCaptionDisplayMode _displayMode;
  double _fontSizeRatio;
  String _lastImportSummary = '';
  String? _lastError;
  final Map<String, String> _customGlossary = <String, String>{};

  List<DualCaptionLine> get lines => List<DualCaptionLine>.unmodifiable(_lines);
  DualCaptionDisplayMode get displayMode => _displayMode;
  double get fontSizeRatio => _fontSizeRatio;
  String get lastImportSummary => _lastImportSummary;
  String? get lastError => _lastError;

  /// Fail-closed path traversal guard for `.srt`, `.vtt`, and `.ass` files.
  static bool isSafeSubtitlePath(String rawPath) {
    final String path = rawPath.trim();
    if (path.isEmpty || path.contains('\x00') || path.contains('://') || RegExp(r'[\x00-\x1F\x7F]').hasMatch(path)) return false;
    if (path.split(RegExp(r'[/\\]')).any((String s) => s == '..')) return false;
    final String lower = path.toLowerCase();
    return lower.endsWith('.srt') || lower.endsWith('.vtt') || lower.endsWith('.ass');
  }

  void setDisplayMode(DualCaptionDisplayMode mode) {
    if (_displayMode == mode) return;
    _displayMode = mode;
    notifyListeners();
  }

  void setFontSizeRatio(double ratio) {
    final double clamped = _clampDouble(ratio, minFontSizeRatio, maxFontSizeRatio, 0.78);
    if ((clamped - _fontSizeRatio).abs() < 1e-6) return;
    _fontSizeRatio = clamped;
    notifyListeners();
  }

  void addGlossaryEntry(String source, String target) {
    final String k = source.trim().toLowerCase(), v = target.trim();
    if (k.isNotEmpty && v.isNotEmpty) _customGlossary[k] = v;
  }

  /// Deterministic offline glossary translator (preserves punctuation & case).
  String translateOffline(String text, {String? targetLanguage}) {
    final String trimmed = text.trim();
    if (trimmed.isEmpty) return '';
    final String target = (targetLanguage ?? secondaryLanguage).toLowerCase();
    final bool toEnglish = target.contains('english') && !target.contains('hinglish');
    final Map<String, String> dict = <String, String>{...kOfflineEnToHinglishGlossary, ..._customGlossary};
    final Map<String, String> lookup = toEnglish ? <String, String>{for (final MapEntry<String, String> e in dict.entries) e.value: e.key} : dict;
    return trimmed.split(RegExp(r'\s+')).map((String token) {
      final RegExpMatch? m = RegExp(r'^([^A-Za-z0-9]*)([A-Za-z0-9]+)([^A-Za-z0-9]*)$').firstMatch(token);
      if (m == null) return token;
      final String core = m.group(2) ?? '';
      final String? mapped = lookup[core.toLowerCase()];
      if (mapped == null) return token;
      final bool cap = core.isNotEmpty && core[0] == core[0].toUpperCase() && core[0] != core[0].toLowerCase();
      final String cased = cap && mapped.isNotEmpty ? '${mapped[0].toUpperCase()}${mapped.substring(1)}' : mapped;
      return '${m.group(1) ?? ''}$cased${m.group(3) ?? ''}';
    }).join(' ');
  }

  void autoTranslateAll() {
    _lines = _lines.map((DualCaptionLine l) => l.copyWith(secondaryText: translateOffline(l.primaryText))).toList(growable: false);
    notifyListeners();
  }

  /// Exports primary caption tokens as [CaptionWord] list for editor reuse.
  List<CaptionWord> exportPrimaryWords() => List<CaptionWord>.unmodifiable(
        _lines.expand((DualCaptionLine l) => l.words.isNotEmpty ? l.words : _tokenizeToCaptionWords(l.id, l.primaryText, l.startMs, l.endMs)),
      );

  /// Imports `.srt`, `.vtt`, or `.ass` text via [SubtitleFfiBridge] with clean pure-Dart fallback.
  SubtitleImportResult importSubtitleText({required String content, required String format, SubtitleFfiBridge? bridge}) {
    final String fmt = format.trim().toLowerCase().replaceFirst('.', '');
    if (!supportedFormats.contains(fmt)) return _failImport('Unsupported subtitle format: $format');
    if (content.trim().isEmpty) return _failImport('Subtitle content is empty.');
    if (content.length > maxSubtitleBytes) return _failImport('Subtitle payload exceeds 4 MiB limit.');

    SubtitleImportResult? parsed;
    final SubtitleFfiBridge? activeBridge = bridge ?? _resolveBridge();
    if (activeBridge != null) {
      try {
        final SubtitleImportResult ffiRes = activeBridge.importSubtitles(subtitleText: content, format: fmt);
        if (ffiRes.ok && ffiRes.cues.isNotEmpty) parsed = ffiRes;
      } catch (_) {
        parsed = null;
      }
    }
    parsed ??= _parseSubtitlesFallback(content, fmt);
    if (!parsed.ok || parsed.cues.isEmpty) return _failImport(parsed.error ?? 'No valid $fmt cues found.');

    final List<DualCaptionLine> imported = <DualCaptionLine>[];
    for (int i = 0; i < parsed.cues.length; i++) {
      final Map<String, Object?> cue = parsed.cues[i];
      final int startMs = cue['start_ms'] is num ? (cue['start_ms'] as num).toInt() : 0;
      final int endMs = math.max(startMs + 100, cue['end_ms'] is num ? (cue['end_ms'] as num).toInt() : 0);
      final String text = ((cue['text'] as String?) ?? '').trim();
      if (text.isEmpty) continue;
      final String id = 'imp_${fmt}_${i + 1}';
      imported.add(DualCaptionLine(id: id, startMs: startMs, endMs: endMs, primaryText: text, secondaryText: translateOffline(text), words: _tokenizeToCaptionWords(id, text, startMs, endMs)));
    }
    if (imported.isEmpty) return _failImport('Parsed $fmt file contained no displayable text.');
    _lines = imported;
    _lastError = null;
    _lastImportSummary = 'Imported ${imported.length} ${fmt.toUpperCase()} cue(s)';
    notifyListeners();
    return SubtitleImportResult(ok: true, format: fmt, cueCount: imported.length, cues: parsed.cues);
  }

  /// Imports a subtitle file from disk with fail-closed path traversal protection.
  SubtitleImportResult importSubtitleFile({required String filePath, SubtitleFfiBridge? bridge}) {
    if (!isSafeSubtitlePath(filePath)) return _failImport('Blocked unsafe subtitle path.');
    final File file = File(filePath.trim());
    if (!file.existsSync()) return _failImport('Subtitle file not found.');
    if (file.lengthSync() > maxSubtitleBytes) return _failImport('Subtitle file exceeds 4 MiB limit.');
    return importSubtitleText(content: file.readAsStringSync(), format: filePath.trim().split('.').last.toLowerCase(), bridge: bridge);
  }

  SubtitleFfiBridge? _resolveBridge() {
    if (!enableNativeFfi) return null;
    if (_bridge != null) return _bridge;
    try {
      return _bridge = SubtitleFfiBridge.open();
    } catch (_) {
      return null;
    }
  }

  SubtitleImportResult _failImport(String message) {
    _lastError = message;
    _lastImportSummary = '';
    notifyListeners();
    return SubtitleImportResult(ok: false, error: message);
  }
}

class TeleprompterMatchUpdate {
  const TeleprompterMatchUpdate({required this.cursorWordIndex, required this.matched, required this.similarityScore, required this.progressRatio});
  final int cursorWordIndex;
  final bool matched;
  final double similarityScore, progressRatio;
}

/// Pure-Dart normalized Levenshtein similarity in `[0.0, 1.0]` matching `strsim` semantics.
double normalizedLevenshteinSimilarity(String a, String b) {
  if (a == b) return 1.0;
  if (a.isEmpty || b.isEmpty) return 0.0;
  final List<int> ra = a.runes.toList(growable: false), rb = b.runes.toList(growable: false);
  List<int> prev = List<int>.generate(rb.length + 1, (int i) => i), curr = List<int>.filled(rb.length + 1, 0);
  for (int i = 1; i <= ra.length; i++) {
    curr[0] = i;
    for (int j = 1; j <= rb.length; j++) {
      curr[j] = math.min(math.min(curr[j - 1] + 1, prev[j] + 1), prev[j - 1] + (ra[i - 1] == rb[j - 1] ? 0 : 1));
    }
    final List<int> tmp = prev;
    prev = curr;
    curr = tmp;
  }
  return (1.0 - (prev[rb.length] / math.max(ra.length, rb.length))).clamp(0.0, 1.0).toDouble();
}

/// Voice-synced teleprompter controller with monotonic fuzzy ASR word tracking.
class VoiceTeleprompterController extends ChangeNotifier {
  VoiceTeleprompterController({
    String initialScript = 'Welcome back creators today we build fast offline kinetic captions in CapStudio',
    this.lookaheadWords = 12, this.minSimilarity = 0.72,
    double scrollSpeed = 1.0, double fontSize = 26.0, this._mirrorHorizontal = false,
  })  : _scriptText = initialScript, _scriptWords = _tokenizeForMatch(initialScript),
        _scrollSpeed = _clampDouble(scrollSpeed, minScrollSpeed, maxScrollSpeed, 1.0),
        _fontSize = _clampDouble(fontSize, minFontSize, maxFontSize, 26.0);

  static const double minScrollSpeed = 0.5, maxScrollSpeed = 2.5, minFontSize = 14.0, maxFontSize = 64.0;
  final int lookaheadWords;
  final double minSimilarity;
  String _scriptText;
  List<String> _scriptWords;
  int _currentWordIndex = 0;
  double _scrollSpeed, _fontSize, _lastSimilarity = 0.0;
  bool _mirrorHorizontal;

  String get scriptText => _scriptText;
  List<String> get scriptWords => List<String>.unmodifiable(_scriptWords);
  int get currentWordIndex => _currentWordIndex;
  double get scrollSpeed => _scrollSpeed;
  double get fontSize => _fontSize;
  bool get mirrorHorizontal => _mirrorHorizontal;
  double get lastSimilarity => _lastSimilarity;
  double get progressRatio => _scriptWords.length <= 1 ? (_scriptWords.isEmpty ? 0.0 : 1.0) : (_currentWordIndex / (_scriptWords.length - 1)).clamp(0.0, 1.0).toDouble();

  void setScript(String script) { _scriptText = script; _scriptWords = _tokenizeForMatch(script); reset(); }
  void toggleMirrorHorizontal() => setMirrorHorizontal(!_mirrorHorizontal);
  void reset() { _currentWordIndex = 0; _lastSimilarity = 0.0; notifyListeners(); }

  void setScrollSpeed(double speed) {
    final double clamped = _clampDouble(speed, minScrollSpeed, maxScrollSpeed, 1.0);
    if ((clamped - _scrollSpeed).abs() < 1e-6) return;
    _scrollSpeed = clamped;
    notifyListeners();
  }

  void setFontSize(double size) {
    final double clamped = _clampDouble(size, minFontSize, maxFontSize, 26.0);
    if ((clamped - _fontSize).abs() < 1e-6) return;
    _fontSize = clamped;
    notifyListeners();
  }

  void setMirrorHorizontal(bool mirror) {
    if (_mirrorHorizontal == mirror) return;
    _mirrorHorizontal = mirror;
    notifyListeners();
  }

  /// Advances [currentWordIndex] monotonically using fuzzy sliding-window ASR matching.
  TeleprompterMatchUpdate advanceWithAsr(String spokenTranscript) {
    final List<String> spoken = _tokenizeForMatch(spokenTranscript);
    if (spoken.isEmpty || _scriptWords.isEmpty) {
      return TeleprompterMatchUpdate(cursorWordIndex: _currentWordIndex, matched: false, similarityScore: 0.0, progressRatio: progressRatio);
    }
    final int tailLen = math.min(spoken.length, 3);
    final String tailPhrase = spoken.sublist(spoken.length - tailLen).join(' ');
    final int winEnd = math.min(_currentWordIndex + math.max(1, lookaheadWords), _scriptWords.length - 1);
    int bestEndIdx = _currentWordIndex;
    double bestScore = 0.0;
    for (int startIdx = _currentWordIndex; startIdx <= winEnd; startIdx++) {
      final int span = math.min(tailLen, _scriptWords.length - startIdx);
      final double score = normalizedLevenshteinSimilarity(tailPhrase, _scriptWords.sublist(startIdx, startIdx + span).join(' '));
      if (score > bestScore) { bestScore = score; bestEndIdx = math.min(startIdx + span - 1, _scriptWords.length - 1); }
    }
    _lastSimilarity = bestScore;
    if (bestScore >= minSimilarity && bestEndIdx >= _currentWordIndex) {
      _currentWordIndex = bestEndIdx;
      notifyListeners();
      return TeleprompterMatchUpdate(cursorWordIndex: _currentWordIndex, matched: true, similarityScore: bestScore, progressRatio: progressRatio);
    }
    return TeleprompterMatchUpdate(cursorWordIndex: _currentWordIndex, matched: false, similarityScore: bestScore, progressRatio: progressRatio);
  }
}

/// Responsive tabbed UI for Dual Captions, SRT/VTT/ASS Import, and Voice Teleprompter.
class DualLangTeleprompterPanel extends StatefulWidget {
  const DualLangTeleprompterPanel({super.key, required this.captionController, required this.teleprompterController, this.initialTab = DualLangTeleprompterTab.dualCaptions});
  final DualLanguageCaptionController captionController;
  final VoiceTeleprompterController teleprompterController;
  final DualLangTeleprompterTab initialTab;

  @override
  State<DualLangTeleprompterPanel> createState() => _DualLangTeleprompterPanelState();
}

class _DualLangTeleprompterPanelState extends State<DualLangTeleprompterPanel> {
  late DualLangTeleprompterTab _activeTab = widget.initialTab;
  String _selectedFormat = 'srt';
  final TextEditingController _importTextCtrl = TextEditingController();
  final TextEditingController _asrInputCtrl = TextEditingController();

  @override
  void didUpdateWidget(covariant DualLangTeleprompterPanel oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.initialTab != widget.initialTab) _activeTab = widget.initialTab;
  }

  @override
  void dispose() { _importTextCtrl.dispose(); _asrInputCtrl.dispose(); super.dispose(); }

  Widget _pill(String label, bool active, VoidCallback onTap, bool compact, {Key? key}) => InkWell(
        key: key, borderRadius: BorderRadius.circular(8), onTap: onTap,
        child: Container(
          padding: EdgeInsets.symmetric(horizontal: compact ? 6 : 10, vertical: compact ? 3 : 6),
          decoration: BoxDecoration(color: active ? const Color(0xFF2563EB) : const Color(0xFF1E222B), borderRadius: BorderRadius.circular(8)),
          child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: Colors.white, fontSize: compact ? 10 : 12, fontWeight: active ? FontWeight.w700 : FontWeight.w500)),
        ),
      );

  @override
  Widget build(BuildContext context) => ListenableBuilder(
        listenable: Listenable.merge(<Listenable>[widget.captionController, widget.teleprompterController]),
        builder: (BuildContext context, _) => LayoutBuilder(builder: (BuildContext context, BoxConstraints c) {
          final bool compact = c.maxWidth < 260;
          return ColoredBox(
            color: const Color(0xFF111318),
            child: Padding(
              padding: EdgeInsets.all(compact ? 4.0 : 12.0),
              child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: <Widget>[
                SingleChildScrollView(
                  scrollDirection: Axis.horizontal,
                  child: Row(mainAxisSize: MainAxisSize.min, children: DualLangTeleprompterTab.values
                      .map((DualLangTeleprompterTab t) => Padding(padding: const EdgeInsets.only(right: 6), child: _pill(t.label, t == _activeTab, () => setState(() => _activeTab = t), compact, key: ValueKey<String>('dlt_tab_${t.name}'))))
                      .toList(growable: false)),
                ),
                SizedBox(height: compact ? 4 : 8),
                Expanded(child: switch (_activeTab) {
                  DualLangTeleprompterTab.dualCaptions => _buildDualCaptionsTab(compact),
                  DualLangTeleprompterTab.importSubtitles => _buildImportTab(compact),
                  DualLangTeleprompterTab.teleprompter => _buildTeleprompterTab(compact),
                }),
              ]),
            ),
          );
        }),
      );

  Widget _buildDualCaptionsTab(bool compact) {
    final DualLanguageCaptionController ctrl = widget.captionController;
    final double baseSize = compact ? 11.0 : 15.0;
    return ListView(padding: EdgeInsets.zero, children: <Widget>[
      Wrap(spacing: 4, runSpacing: 4, children: DualCaptionDisplayMode.values.map((DualCaptionDisplayMode m) => _pill(m.label, ctrl.displayMode == m, () => ctrl.setDisplayMode(m), compact)).toList(growable: false)),
      const SizedBox(height: 6),
      Text('Ratio ${ctrl.fontSizeRatio.toStringAsFixed(2)}x', maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: Color(0xFFCBD5E1), fontSize: 11)),
      Slider(value: ctrl.fontSizeRatio, min: DualLanguageCaptionController.minFontSizeRatio, max: DualLanguageCaptionController.maxFontSizeRatio, onChanged: ctrl.setFontSizeRatio),
      ...ctrl.lines.map((DualCaptionLine line) => Container(
        margin: const EdgeInsets.only(bottom: 6), padding: const EdgeInsets.all(6),
        decoration: BoxDecoration(color: const Color(0xFF1A1E27), borderRadius: BorderRadius.circular(8)),
        child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: <Widget>[
          if (ctrl.displayMode != DualCaptionDisplayMode.secondaryOnly) Text(line.primaryText, style: TextStyle(color: Colors.white, fontSize: baseSize, fontWeight: FontWeight.w600)),
          if (ctrl.displayMode != DualCaptionDisplayMode.primaryOnly) Padding(padding: const EdgeInsets.only(top: 2), child: Text(line.secondaryText, style: TextStyle(color: const Color(0xFFFACC15), fontSize: baseSize * ctrl.fontSizeRatio))),
        ]),
      )),
    ]);
  }

  Widget _buildImportTab(bool compact) {
    final DualLanguageCaptionController ctrl = widget.captionController;
    return ListView(padding: EdgeInsets.zero, children: <Widget>[
      Wrap(spacing: 4, runSpacing: 4, children: DualLanguageCaptionController.supportedFormats.map((String f) => _pill(f.toUpperCase(), _selectedFormat == f, () => setState(() => _selectedFormat = f), compact)).toList(growable: false)),
      const SizedBox(height: 6),
      TextField(key: const ValueKey<String>('dlt_import_input'), controller: _importTextCtrl, maxLines: compact ? 2 : 4, style: const TextStyle(color: Colors.white, fontSize: 11), decoration: const InputDecoration(isDense: true, hintText: 'Paste SRT/VTT/ASS...', border: OutlineInputBorder())),
      const SizedBox(height: 6),
      Wrap(spacing: 4, runSpacing: 4, children: <Widget>[
        _pill('Import', true, () => ctrl.importSubtitleText(content: _importTextCtrl.text, format: _selectedFormat), compact, key: const ValueKey<String>('dlt_import_btn')),
        _pill('Translate', false, ctrl.autoTranslateAll, compact),
      ]),
      if (ctrl.lastError != null) Padding(padding: const EdgeInsets.only(top: 4), child: Text(ctrl.lastError!, style: const TextStyle(color: Color(0xFFF87171), fontSize: 11))),
      if (ctrl.lastImportSummary.isNotEmpty) Padding(padding: const EdgeInsets.only(top: 4), child: Text(ctrl.lastImportSummary, style: const TextStyle(color: Color(0xFF4ADE80), fontSize: 11))),
    ]);
  }

  Widget _buildTeleprompterTab(bool compact) {
    final VoiceTeleprompterController tp = widget.teleprompterController;
    return ListView(padding: EdgeInsets.zero, children: <Widget>[
      Wrap(spacing: 4, runSpacing: 4, crossAxisAlignment: WrapCrossAlignment.center, children: <Widget>[
        Text('Speed ${tp.scrollSpeed.toStringAsFixed(1)}x', style: const TextStyle(color: Color(0xFFCBD5E1), fontSize: 11)),
        _pill(tp.mirrorHorizontal ? 'Mirror ON' : 'Mirror', tp.mirrorHorizontal, tp.toggleMirrorHorizontal, compact, key: const ValueKey<String>('dlt_mirror_chip')),
        _pill('Reset', false, tp.reset, compact),
      ]),
      Slider(value: tp.scrollSpeed, min: VoiceTeleprompterController.minScrollSpeed, max: VoiceTeleprompterController.maxScrollSpeed, onChanged: tp.setScrollSpeed),
      Transform(
        alignment: Alignment.center,
        transform: tp.mirrorHorizontal ? Matrix4.diagonal3Values(-1.0, 1.0, 1.0) : Matrix4.identity(),
        child: Container(
          key: const ValueKey<String>('dlt_teleprompter_glass'), padding: const EdgeInsets.all(6),
          decoration: BoxDecoration(color: const Color(0xFF0B0D12), borderRadius: BorderRadius.circular(8)),
          child: Wrap(spacing: 4, runSpacing: 3, children: List<Widget>.generate(tp.scriptWords.length, (int i) => Text(
            tp.scriptWords[i],
            style: TextStyle(fontSize: compact ? math.min(tp.fontSize, 13.0) : tp.fontSize * 0.65, fontWeight: i == tp.currentWordIndex ? FontWeight.w800 : FontWeight.w500, color: i == tp.currentWordIndex ? const Color(0xFF38BDF8) : i < tp.currentWordIndex ? const Color(0xFF64748B) : Colors.white),
          ))),
        ),
      ),
      const SizedBox(height: 6),
      TextField(key: const ValueKey<String>('dlt_asr_input'), controller: _asrInputCtrl, style: const TextStyle(color: Colors.white, fontSize: 11), decoration: const InputDecoration(isDense: true, hintText: 'ASR words...', border: OutlineInputBorder()), onSubmitted: tp.advanceWithAsr),
    ]);
  }
}

double _clampDouble(double v, double lo, double hi, double fallback) => (v.isNaN || !v.isFinite) ? fallback : v.clamp(lo, hi).toDouble();

List<String> _tokenizeForMatch(String input) => input
    .split(RegExp(r'\s+'))
    .map((String w) => w.replaceAll(RegExp(r'^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$', unicode: true), '').toLowerCase())
    .where((String w) => w.isNotEmpty)
    .toList(growable: false);

List<CaptionWord> _tokenizeToCaptionWords(String prefix, String text, int startMs, int endMs) {
  final List<String> tokens = text.split(RegExp(r'\s+')).where((String t) => t.isNotEmpty).toList(growable: false);
  if (tokens.isEmpty) return const <CaptionWord>[];
  final int step = math.max(1, math.max(100, endMs - startMs) ~/ tokens.length);
  return List<CaptionWord>.generate(tokens.length, (int i) {
    final int s = startMs + i * step;
    return CaptionWord(id: '${prefix}_w$i', text: tokens[i], startMs: s, endMs: i == tokens.length - 1 ? math.max(s + 1, endMs) : s + step);
  });
}

SubtitleImportResult _parseSubtitlesFallback(String raw, String fmt) {
  final String norm = raw.replaceAll('\r\n', '\n').replaceAll('\r', '\n');
  final List<Map<String, Object?>> cues = <Map<String, Object?>>[];
  if (fmt == 'ass') {
    for (final String line in norm.split('\n')) {
      if (!line.startsWith('Dialogue:')) continue;
      final List<String> parts = line.substring(9).split(',');
      if (parts.length < 10) continue;
      final int? s = _parseTimestampMs(parts[1].trim()), e = _parseTimestampMs(parts[2].trim());
      final String text = parts.sublist(9).join(',').replaceAll(RegExp(r'\{[^}]*\}'), '').replaceAll(r'\N', ' ').trim();
      if (s != null && e != null && text.isNotEmpty) cues.add(<String, Object?>{'start_ms': s, 'end_ms': e, 'text': text});
    }
  } else {
    for (final String block in norm.split(RegExp(r'\n{2,}'))) {
      final List<String> lines = block.split('\n').map((String l) => l.trim()).where((String l) => l.isNotEmpty).toList();
      final int idx = lines.indexWhere((String l) => l.contains('-->'));
      if (idx < 0 || idx + 1 >= lines.length) continue;
      final List<String> times = lines[idx].split('-->');
      if (times.length != 2) continue;
      final int? s = _parseTimestampMs(times[0].trim()), e = _parseTimestampMs(times[1].trim().split(' ').first);
      final String text = lines.sublist(idx + 1).join(' ').trim();
      if (s != null && e != null && text.isNotEmpty) cues.add(<String, Object?>{'start_ms': s, 'end_ms': e, 'text': text});
    }
  }
  return SubtitleImportResult(ok: cues.isNotEmpty, format: fmt, cueCount: cues.length, cues: cues, error: cues.isEmpty ? 'No valid $fmt cues found.' : null);
}

int? _parseTimestampMs(String raw) {
  final RegExpMatch? m = RegExp(r'^(?:(\d+):)?(\d{1,2}):(\d{2})[.,](\d{2,3})$').firstMatch(raw);
  if (m == null) return null;
  final int h = m.group(1) != null ? int.parse(m.group(1)!) : 0;
  final String frac = m.group(4)!;
  return (((h * 60) + int.parse(m.group(2)!)) * 60 + int.parse(m.group(3)!)) * 1000 + (frac.length == 2 ? int.parse(frac) * 10 : int.parse(frac));
}
