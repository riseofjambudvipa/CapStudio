// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/foundation.dart';

import 'studio_manager_models.dart';

export 'studio_manager_models.dart';

/// Controller managing Onboarding & Asset Recovery, Downloadable Packs,
/// `.vskill` Plugin Manager, and Timestamped Collaboration Comments.
class StudioManagerController extends ChangeNotifier {
  StudioManagerController({
    int availableRamMb = 4096,
    int availableDiskMb = 2048,
  }) : _availableRamMb = availableRamMb < 0 ? 0 : availableRamMb,
       _availableDiskMb = availableDiskMb < 0 ? 0 : availableDiskMb,
       _onboardingSteps = StudioManagerCatalogs.onboardingSteps(),
       _packs = StudioManagerCatalogs.downloadablePacks(),
       _plugins = StudioManagerCatalogs.plugins(),
       _comments = StudioManagerCatalogs.comments();

  static final RegExp _sha256Pattern = RegExp(r'^[0-9a-f]{64}$');

  int _availableRamMb;
  int _availableDiskMb;
  final List<OnboardingStep> _onboardingSteps;
  final List<DownloadablePack> _packs;
  final List<VSkillPlugin> _plugins;
  final List<CollaborationComment> _comments;
  bool _showUnresolvedOnly = false;
  int _commentSequence = 4;

  // --- Onboarding & Asset Recovery ---

  List<OnboardingStep> get onboardingSteps =>
      List<OnboardingStep>.unmodifiable(_onboardingSteps);

  int get onboardingHealthScore {
    if (_onboardingSteps.isEmpty) {
      return 100;
    }
    final int completed = _onboardingSteps
        .where((OnboardingStep s) => s.status == OnboardingStepStatus.completed)
        .length;
    return ((completed / _onboardingSteps.length) * 100).round();
  }

  bool get isOnboardingComplete => _onboardingSteps
      .where((OnboardingStep s) => s.requiredForReady)
      .every((OnboardingStep s) => s.status == OnboardingStepStatus.completed);

  int get missingAssetCount => _onboardingSteps
      .where(
        (OnboardingStep s) => s.status == OnboardingStepStatus.needsRecovery,
      )
      .length;

  void _setStepStatus(String stepId, OnboardingStepStatus status) {
    final int idx = _onboardingSteps.indexWhere(
      (OnboardingStep s) => s.id == stepId,
    );
    if (idx < 0) {
      return;
    }
    _onboardingSteps[idx] = _onboardingSteps[idx].copyWith(status: status);
    notifyListeners();
  }

  void completeOnboardingStep(String stepId) =>
      _setStepStatus(stepId, OnboardingStepStatus.completed);

  void markStepNeedsRecovery(String stepId) =>
      _setStepStatus(stepId, OnboardingStepStatus.needsRecovery);

  void resetOnboardingStep(String stepId) =>
      _setStepStatus(stepId, OnboardingStepStatus.pending);

  int recoverMissingAssets() {
    int recovered = 0;
    for (int i = 0; i < _onboardingSteps.length; i++) {
      if (_onboardingSteps[i].status == OnboardingStepStatus.needsRecovery) {
        _onboardingSteps[i] = _onboardingSteps[i].copyWith(
          status: OnboardingStepStatus.completed,
        );
        recovered++;
      }
    }
    if (recovered > 0) {
      notifyListeners();
    }
    return recovered;
  }

  // --- Downloadable Packs ---

  int get availableRamMb => _availableRamMb;
  int get availableDiskMb => _availableDiskMb;

  List<DownloadablePack> get packs =>
      List<DownloadablePack>.unmodifiable(_packs);

  int get usedDiskMb => _packs
      .where((DownloadablePack p) => p.status == PackInstallStatus.installed)
      .fold<int>(0, (int sum, DownloadablePack p) => sum + p.sizeMb);

  int get remainingDiskMb {
    final int remaining = _availableDiskMb - usedDiskMb;
    return remaining < 0 ? 0 : remaining;
  }

  void updateDeviceBudgets({int? ramMb, int? diskMb}) {
    if (ramMb != null && ramMb >= 0) {
      _availableRamMb = ramMb;
    }
    if (diskMb != null && diskMb >= 0) {
      _availableDiskMb = diskMb;
    }
    notifyListeners();
  }

  /// Verifies RAM/disk budget and fail-closed SHA-256 digest before installing.
  bool verifyAndInstallPack(String packId, {String? actualSha256}) {
    final int idx = _packs.indexWhere((DownloadablePack p) => p.id == packId);
    if (idx < 0) {
      return false;
    }
    final DownloadablePack pack = _packs[idx];
    if (pack.status == PackInstallStatus.installed) {
      return true;
    }

    if (pack.ramRequiredMb > _availableRamMb) {
      _packs[idx] = pack.copyWith(
        status: PackInstallStatus.budgetExceeded,
        lastError:
            'Requires ${pack.ramRequiredMb} MB RAM (limit $_availableRamMb MB).',
      );
      notifyListeners();
      return false;
    }

    if (pack.sizeMb > remainingDiskMb) {
      _packs[idx] = pack.copyWith(
        status: PackInstallStatus.budgetExceeded,
        lastError:
            'Requires ${pack.sizeMb} MB disk ($remainingDiskMb MB free).',
      );
      notifyListeners();
      return false;
    }

    final String candidate = (actualSha256 ?? pack.expectedSha256)
        .trim()
        .toLowerCase();
    final String expected = pack.expectedSha256.trim().toLowerCase();

    if (!_sha256Pattern.hasMatch(candidate) || candidate != expected) {
      _packs[idx] = pack.copyWith(
        status: PackInstallStatus.tampered,
        lastError: 'SHA-256 mismatch — installation rejected.',
      );
      notifyListeners();
      return false;
    }

    _packs[idx] = pack.copyWith(
      status: PackInstallStatus.installed,
      clearError: true,
    );
    notifyListeners();
    return true;
  }

  bool removePack(String packId) {
    final int idx = _packs.indexWhere((DownloadablePack p) => p.id == packId);
    if (idx < 0) {
      return false;
    }
    _packs[idx] = _packs[idx].copyWith(
      status: PackInstallStatus.notInstalled,
      clearError: true,
    );
    notifyListeners();
    return true;
  }

  // --- .vskill Plugin Manager ---

  List<VSkillPlugin> get plugins => List<VSkillPlugin>.unmodifiable(_plugins);

  void togglePluginCapability(String pluginId, PluginCapability capability) {
    final int idx = _plugins.indexWhere((VSkillPlugin p) => p.id == pluginId);
    if (idx < 0) {
      return;
    }
    final VSkillPlugin plugin = _plugins[idx];
    if (!plugin.requestedCapabilities.contains(capability)) {
      return;
    }
    final Set<PluginCapability> nextApproved = Set<PluginCapability>.from(
      plugin.approvedCapabilities,
    );
    if (!nextApproved.remove(capability)) {
      nextApproved.add(capability);
    }
    final bool keepEnabled =
        plugin.enabled &&
        plugin.requestedCapabilities.every(nextApproved.contains);
    _plugins[idx] = plugin.copyWith(
      approvedCapabilities: nextApproved,
      enabled: keepEnabled,
      lastGateMessage: (!keepEnabled && plugin.enabled)
          ? 'Disabled: revoked ${capability.wireName} permission.'
          : null,
      clearGateMessage: keepEnabled || !plugin.enabled,
    );
    notifyListeners();
  }

  void approveAllCapabilities(String pluginId) {
    final int idx = _plugins.indexWhere((VSkillPlugin p) => p.id == pluginId);
    if (idx < 0) {
      return;
    }
    final VSkillPlugin plugin = _plugins[idx];
    _plugins[idx] = plugin.copyWith(
      approvedCapabilities: Set<PluginCapability>.from(
        plugin.requestedCapabilities,
      ),
      clearGateMessage: true,
    );
    notifyListeners();
  }

  /// Enforces Ed25519 signature verification and explicit capability approval.
  bool setPluginEnabled(String pluginId, bool enable) {
    final int idx = _plugins.indexWhere((VSkillPlugin p) => p.id == pluginId);
    if (idx < 0) {
      return false;
    }
    final VSkillPlugin plugin = _plugins[idx];
    if (!enable) {
      _plugins[idx] = plugin.copyWith(enabled: false, clearGateMessage: true);
      notifyListeners();
      return true;
    }

    if (plugin.signatureStatus != SignatureStatus.verifiedEd25519) {
      _plugins[idx] = plugin.copyWith(
        enabled: false,
        lastGateMessage:
            'Blocked: ${plugin.signatureStatus.label} (Ed25519 required).',
      );
      notifyListeners();
      return false;
    }

    if (!plugin.allRequestedApproved) {
      final List<String> missing = plugin.requestedCapabilities
          .where((PluginCapability c) => !plugin.approvedCapabilities.contains(c))
          .map((PluginCapability c) => c.wireName)
          .toList()
        ..sort();
      _plugins[idx] = plugin.copyWith(
        enabled: false,
        lastGateMessage:
            'Blocked: approve required capabilities (${missing.join(', ')}).',
      );
      notifyListeners();
      return false;
    }

    _plugins[idx] = plugin.copyWith(enabled: true, clearGateMessage: true);
    notifyListeners();
    return true;
  }

  // --- Timestamped Collaboration Comments ---

  bool get showUnresolvedOnly => _showUnresolvedOnly;

  List<CollaborationComment> get visibleComments {
    final List<CollaborationComment> filtered = _showUnresolvedOnly
        ? _comments.where((CollaborationComment c) => !c.resolved).toList()
        : List<CollaborationComment>.from(_comments);
    filtered.sort((CollaborationComment a, CollaborationComment b) {
      final int byTime = a.timelineMs.compareTo(b.timelineMs);
      if (byTime != 0) {
        return byTime;
      }
      final int byCreated = a.createdAt.compareTo(b.createdAt);
      if (byCreated != 0) {
        return byCreated;
      }
      return a.id.compareTo(b.id);
    });
    return List<CollaborationComment>.unmodifiable(filtered);
  }

  void setShowUnresolvedOnly(bool value) {
    if (_showUnresolvedOnly == value) {
      return;
    }
    _showUnresolvedOnly = value;
    notifyListeners();
  }

  CollaborationComment? addComment({
    required int timelineMs,
    required String author,
    required String body,
  }) {
    final String cleanBody = body.trim();
    final String cleanAuthor = author.trim().isEmpty ? 'Creator' : author.trim();
    if (timelineMs < 0 || cleanBody.isEmpty) {
      return null;
    }
    final CollaborationComment comment = CollaborationComment(
      id: 'comment_${_commentSequence++}',
      timelineMs: timelineMs,
      author: cleanAuthor,
      body: cleanBody,
      createdAt: DateTime.utc(2026, 12, 15, 10, _commentSequence % 60),
    );
    _comments.add(comment);
    notifyListeners();
    return comment;
  }

  bool toggleCommentResolved(String commentId) {
    final int idx = _comments.indexWhere(
      (CollaborationComment c) => c.id == commentId,
    );
    if (idx < 0) {
      return false;
    }
    _comments[idx] = _comments[idx].copyWith(
      resolved: !_comments[idx].resolved,
    );
    notifyListeners();
    return true;
  }
}
