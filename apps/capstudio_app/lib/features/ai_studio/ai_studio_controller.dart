// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/foundation.dart';

/// Supported AI execution backends matching `crates/capstudio-ai-provider`.
enum AiProviderMode {
  openRouterFree('OpenRouter :free'),
  openRouterByok('OpenRouter BYOK'),
  localOllama('Local Ollama');

  const AiProviderMode(this.label);

  final String label;
}

/// Atomic dry-run diff operation previewed before mutating the timeline.
@immutable
class AiDiffOperation {
  const AiDiffOperation({
    required this.op,
    required this.path,
    required this.summary,
    required this.beforeValue,
    required this.afterValue,
  });

  final String op;
  final String path;
  final String summary;
  final String beforeValue;
  final String afterValue;
}

/// Staged AI turn waiting for explicit user review and confirmation.
@immutable
class AiTurnProposal {
  const AiTurnProposal({
    required this.turnId,
    required this.prompt,
    required this.providerMode,
    required this.modelId,
    required this.operations,
  });

  final int turnId;
  final String prompt;
  final AiProviderMode providerMode;
  final String modelId;
  final List<AiDiffOperation> operations;
}

/// Committed AI turn snapshot supporting atomic 1-click Undo/Redo.
@immutable
class AiAppliedTurn {
  const AiAppliedTurn({
    required this.turnId,
    required this.prompt,
    required this.modelId,
    required this.operations,
    required this.previousRevision,
    required this.appliedRevision,
  });

  final int turnId;
  final String prompt;
  final String modelId;
  final List<AiDiffOperation> operations;
  final int previousRevision;
  final int appliedRevision;
}

/// State controller for CapStudio's AI Studio (OpenRouter :free/BYOK + Ollama,
/// dry-run diff preview, and 1-click Undo AI Turn).
class AiStudioController extends ChangeNotifier {
  AiProviderMode _providerMode = AiProviderMode.openRouterFree;
  String _openRouterFreeModel = 'meta-llama/llama-3.3-70b-instruct:free';
  String _openRouterByokModel = 'anthropic/claude-sonnet-4';
  String _byokApiKey = '';
  String _ollamaEndpoint = 'http://127.0.0.1:11434';
  String _ollamaModel = 'qwen2.5:7b';

  int _timelineRevision = 1;
  int _nextTurnId = 1;
  String? _statusMessage;
  String? _validationError;
  AiTurnProposal? _pendingProposal;
  final List<AiAppliedTurn> _undoStack = <AiAppliedTurn>[];
  final List<AiAppliedTurn> _redoStack = <AiAppliedTurn>[];

  AiProviderMode get providerMode => _providerMode;
  String get openRouterFreeModel => _openRouterFreeModel;
  String get openRouterByokModel => _openRouterByokModel;
  String get ollamaEndpoint => _ollamaEndpoint;
  String get ollamaModel => _ollamaModel;
  bool get hasByokApiKey => _byokApiKey.trim().isNotEmpty;
  int get timelineRevision => _timelineRevision;
  String? get statusMessage => _statusMessage;
  String? get validationError => _validationError;
  AiTurnProposal? get pendingProposal => _pendingProposal;
  List<AiAppliedTurn> get appliedTurns =>
      List<AiAppliedTurn>.unmodifiable(_undoStack);
  bool get canUndo => _undoStack.isNotEmpty;
  bool get canRedo => _redoStack.isNotEmpty;

  /// Returns a redacted representation of the BYOK key so secrets never leak.
  String get maskedApiKey {
    final trimmed = _byokApiKey.trim();
    if (trimmed.isEmpty) {
      return 'Not configured';
    }
    if (trimmed.length <= 6) {
      return '••••••';
    }
    return '${trimmed.substring(0, 3)}••••${trimmed.substring(trimmed.length - 3)}';
  }

  String get activeModelId {
    switch (_providerMode) {
      case AiProviderMode.openRouterFree:
        return _openRouterFreeModel;
      case AiProviderMode.openRouterByok:
        return _openRouterByokModel;
      case AiProviderMode.localOllama:
        return _ollamaModel;
    }
  }

  void selectProviderMode(AiProviderMode mode) {
    if (_providerMode == mode) {
      return;
    }
    _providerMode = mode;
    _validationError = null;
    _statusMessage = 'Switched AI backend to ${mode.label}';
    notifyListeners();
  }

  void setOpenRouterFreeModel(String model) {
    _openRouterFreeModel = model.trim();
    _validationError = null;
    notifyListeners();
  }

  void setOpenRouterByokModel(String model) {
    _openRouterByokModel = model.trim();
    _validationError = null;
    notifyListeners();
  }

  void setByokApiKey(String apiKey) {
    _byokApiKey = apiKey.trim();
    _validationError = null;
    notifyListeners();
  }

  void setOllamaEndpoint(String endpoint) {
    _ollamaEndpoint = endpoint.trim();
    _validationError = null;
    notifyListeners();
  }

  void setOllamaModel(String model) {
    _ollamaModel = model.trim();
    _validationError = null;
    notifyListeners();
  }

  /// Enforces provider configuration invariants (including loopback-only Ollama).
  String? validateConfiguration() {
    switch (_providerMode) {
      case AiProviderMode.openRouterFree:
        if (_openRouterFreeModel.isEmpty ||
            !_openRouterFreeModel.endsWith(':free')) {
          return 'OpenRouter :free mode requires a model ending in :free.';
        }
        return null;
      case AiProviderMode.openRouterByok:
        if (_byokApiKey.trim().isEmpty) {
          return 'OpenRouter BYOK requires an API key before running dry-run.';
        }
        if (_openRouterByokModel.isEmpty) {
          return 'OpenRouter BYOK requires a target model identifier.';
        }
        return null;
      case AiProviderMode.localOllama:
        final uri = Uri.tryParse(_ollamaEndpoint);
        final host = uri?.host.toLowerCase() ?? '';
        const allowedHosts = <String>{'127.0.0.1', 'localhost', '::1'};
        if (uri == null ||
            (uri.scheme != 'http' && uri.scheme != 'https') ||
            !allowedHosts.contains(host)) {
          return 'Local Ollama endpoint must target loopback (127.0.0.1, localhost, or ::1).';
        }
        if (_ollamaModel.isEmpty) {
          return 'Local Ollama requires a local model name (e.g., qwen2.5:7b).';
        }
        return null;
    }
  }

  /// Generates a dry-run diff proposal without mutating the timeline revision.
  bool stageDryRun(String rawPrompt) {
    final prompt = rawPrompt.trim();
    final configError = validateConfiguration();
    if (configError != null) {
      _validationError = configError;
      _statusMessage = null;
      notifyListeners();
      return false;
    }
    if (prompt.isEmpty) {
      _validationError = 'Enter an edit instruction to preview a dry-run diff.';
      _statusMessage = null;
      notifyListeners();
      return false;
    }

    _validationError = null;
    final turnId = _nextTurnId++;
    _pendingProposal = AiTurnProposal(
      turnId: turnId,
      prompt: prompt,
      providerMode: _providerMode,
      modelId: activeModelId,
      operations: <AiDiffOperation>[
        AiDiffOperation(
          op: 'replace',
          path: '/tracks/captions/style',
          summary: 'Apply sound-synced kinetic caption emphasis',
          beforeValue: 'classic_subtitle',
          afterValue: 'captiono_keystroke_pop',
        ),
        AiDiffOperation(
          op: 'add',
          path: '/tracks/video/clips/intro_cutaway',
          summary: 'Insert 3D cutaway transition for "$prompt"',
          beforeValue: 'none',
          afterValue: 'cutaway_flyto_450ms',
        ),
      ],
    );
    _statusMessage =
        'Dry-run diff ready for Turn #$turnId (timeline unchanged at rev $_timelineRevision).';
    notifyListeners();
    return true;
  }

  /// Discards the currently staged dry-run proposal without mutating state.
  void discardStagedProposal() {
    if (_pendingProposal == null) {
      return;
    }
    final discardedId = _pendingProposal!.turnId;
    _pendingProposal = null;
    _statusMessage = 'Discarded dry-run proposal #$discardedId.';
    notifyListeners();
  }

  /// Atomically applies the staged dry-run proposal as a single undoable turn.
  bool applyStagedProposal() {
    final proposal = _pendingProposal;
    if (proposal == null) {
      _validationError = 'No dry-run proposal staged to apply.';
      notifyListeners();
      return false;
    }

    final previousRevision = _timelineRevision;
    final nextRevision = _timelineRevision + 1;
    _timelineRevision = nextRevision;
    _undoStack.add(
      AiAppliedTurn(
        turnId: proposal.turnId,
        prompt: proposal.prompt,
        modelId: proposal.modelId,
        operations: proposal.operations,
        previousRevision: previousRevision,
        appliedRevision: nextRevision,
      ),
    );
    _redoStack.clear();
    _pendingProposal = null;
    _validationError = null;
    _statusMessage =
        'Applied AI Turn #${proposal.turnId} -> timeline rev $_timelineRevision.';
    notifyListeners();
    return true;
  }

  /// 1-click Undo AI Turn: atomically reverts the most recent AI edit group.
  bool undoLastAiTurn() {
    if (_undoStack.isEmpty) {
      return false;
    }
    final reverted = _undoStack.removeLast();
    _timelineRevision = reverted.previousRevision;
    _redoStack.add(reverted);
    _statusMessage =
        'Undid AI Turn #${reverted.turnId} -> restored timeline rev $_timelineRevision.';
    notifyListeners();
    return true;
  }

  /// Re-applies the last undone AI turn.
  bool redoAiTurn() {
    if (_redoStack.isEmpty) {
      return false;
    }
    final reapplied = _redoStack.removeLast();
    _timelineRevision = reapplied.appliedRevision;
    _undoStack.add(reapplied);
    _statusMessage =
        'Redid AI Turn #${reapplied.turnId} -> timeline rev $_timelineRevision.';
    notifyListeners();
    return true;
  }
}
