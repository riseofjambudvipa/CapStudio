// SPDX-License-Identifier: Apache-2.0

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

/// Immutable revision entry for 1-click AI Code-to-Video edit undo/redo.
class CodeEditRevision {
  /// Creates a revision snapshot.
  const CodeEditRevision({
    required this.label,
    required this.sourceCode,
    required this.isAiGenerated,
  });

  /// Human-readable edit summary (for example `"AI: Add spring pop"`).
  final String label;

  /// Full Code-to-Video scene source text at this revision.
  final String sourceCode;

  /// Whether this revision was produced by an AI edit turn.
  final bool isAiGenerated;
}

/// Default starter Code-to-Video scene script shown in the studio editor.
const String kDefaultCodeStudioSource = '''// CapStudio Code-to-Video Scene
scene("explainer_intro", fps: 60, duration_ms: 3000) {
  spring_kinetic_caption("Build faster in Rust", accent: "#FFE600");
  animated_bar_chart([42, 68, 95], label: "Frame Parity");
}''';

/// State controller for the Live Code-to-Video Editor & Instant Scrub Preview.
class CodeStudioController extends ChangeNotifier {
  /// Creates a controller initialized with [initialSource].
  CodeStudioController({
    String initialSource = kDefaultCodeStudioSource,
    this.totalFrames = 180,
  }) : _sourceCode = initialSource;

  /// Total frame count for the preview scrub range.
  final int totalFrames;

  String _sourceCode;
  int _currentFrame = 0;
  bool _isPlaying = false;
  String _selectedPreset = 'Kinetic Type';
  final List<CodeEditRevision> _undoStack = <CodeEditRevision>[];
  final List<CodeEditRevision> _redoStack = <CodeEditRevision>[];

  /// Current Code-to-Video source text.
  String get sourceCode => _sourceCode;

  /// Current scrub playhead frame (`0..=totalFrames`).
  int get currentFrame => _currentFrame;

  /// Normalized scrub progress (`0.0..=1.0`).
  double get progress =>
      totalFrames <= 0 ? 0.0 : (_currentFrame / totalFrames).clamp(0.0, 1.0);

  /// Whether preview playback is currently toggled on.
  bool get isPlaying => _isPlaying;

  /// Active visual preview preset label.
  String get selectedPreset => _selectedPreset;

  /// Number of revisions available to undo.
  int get undoDepth => _undoStack.length;

  /// Whether any edit can be undone.
  bool get canUndo => _undoStack.isNotEmpty;

  /// Whether a previously undone edit can be redone.
  bool get canRedo => _redoStack.isNotEmpty;

  /// Whether the most recent revision on the stack is an AI edit turn.
  bool get hasAiUndoAvailable =>
      _undoStack.any((CodeEditRevision rev) => rev.isAiGenerated);

  /// Records a manual source edit if it changed the buffer.
  void applyManualEdit(String nextSource) {
    if (nextSource == _sourceCode) {
      return;
    }
    _undoStack.add(
      CodeEditRevision(
        label: 'Manual edit',
        sourceCode: _sourceCode,
        isAiGenerated: false,
      ),
    );
    _redoStack.clear();
    _sourceCode = nextSource;
    notifyListeners();
  }

  /// Applies an atomic AI code-edit turn that can be reverted in 1 click.
  void applyAiCodeEdit({
    required String label,
    required String nextSource,
  }) {
    if (nextSource == _sourceCode) {
      return;
    }
    _undoStack.add(
      CodeEditRevision(
        label: label,
        sourceCode: _sourceCode,
        isAiGenerated: true,
      ),
    );
    _redoStack.clear();
    _sourceCode = nextSource;
    notifyListeners();
  }

  /// Reverts the most recent edit (manual or AI) in 1 click.
  bool undo() {
    if (_undoStack.isEmpty) {
      return false;
    }
    final CodeEditRevision prev = _undoStack.removeLast();
    _redoStack.add(
      CodeEditRevision(
        label: prev.label,
        sourceCode: _sourceCode,
        isAiGenerated: prev.isAiGenerated,
      ),
    );
    _sourceCode = prev.sourceCode;
    notifyListeners();
    return true;
  }

  /// Reverts directly to the state immediately before the last AI edit turn.
  bool undoLastAiEdit() {
    final int aiIdx = _undoStack.lastIndexWhere(
      (CodeEditRevision rev) => rev.isAiGenerated,
    );
    if (aiIdx < 0) {
      return false;
    }
    while (_undoStack.length > aiIdx) {
      final CodeEditRevision rev = _undoStack.removeLast();
      _redoStack.add(
        CodeEditRevision(
          label: rev.label,
          sourceCode: _sourceCode,
          isAiGenerated: rev.isAiGenerated,
        ),
      );
      _sourceCode = rev.sourceCode;
    }
    notifyListeners();
    return true;
  }

  /// Re-applies the last undone edit.
  bool redo() {
    if (_redoStack.isEmpty) {
      return false;
    }
    final CodeEditRevision next = _redoStack.removeLast();
    _undoStack.add(
      CodeEditRevision(
        label: next.label,
        sourceCode: _sourceCode,
        isAiGenerated: next.isAiGenerated,
      ),
    );
    _sourceCode = next.sourceCode;
    notifyListeners();
    return true;
  }

  /// Clamps and jumps the scrub playhead to [frame].
  void scrubToFrame(int frame) {
    final int clamped = frame.clamp(0, totalFrames);
    if (clamped == _currentFrame) {
      return;
    }
    _currentFrame = clamped;
    notifyListeners();
  }

  /// Toggles preview playback state.
  void togglePlayback() {
    _isPlaying = !_isPlaying;
    notifyListeners();
  }

  /// Switches the active Code-to-Video visual preset.
  void selectPreset(String preset) {
    if (_selectedPreset == preset) {
      return;
    }
    _selectedPreset = preset;
    notifyListeners();
  }

  /// Deterministic spring-eased amplitude (`0.0..=1.0`) for live scrub preview painting.
  double previewSpringValue() {
    final double t = progress;
    if (t <= 0.0) {
      return 0.0;
    }
    if (t >= 1.0) {
      return 1.0;
    }
    return (1.0 - math.exp(-6.0 * t) * math.cos(10.0 * t)).clamp(0.0, 1.0);
  }
}
