// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:async';

import 'package:flutter/foundation.dart';

import 'studio_manager_controller.dart';

/// Lifecycle phase for a single downloadable emoji pack transfer.
enum PackTransferPhase { idle, downloading, verifying, extracting, installed, failed, cancelled }

/// Filter options for the official UHD emoji packs.
enum EmojiPackFilter { all, staticOnly, animatedOnly }

/// Immutable snapshot of transfer progress for a single pack.
@immutable
class PackTransferProgress {
  const PackTransferProgress({
    required this.phase, this.progress01 = 0.0, this.bytesReceived = 0,
    this.totalBytes = 0, this.etaSeconds = 0, this.errorMessage,
  });

  static const PackTransferProgress idle = PackTransferProgress(phase: PackTransferPhase.idle);

  final PackTransferPhase phase;
  final double progress01;
  final int bytesReceived;
  final int totalBytes;
  final int etaSeconds;
  final String? errorMessage;

  bool get isActive => phase == PackTransferPhase.downloading || phase == PackTransferPhase.verifying || phase == PackTransferPhase.extracting;
}

/// Injectable transfer runner used for deterministic testing or real IO.
typedef PackTransferRunner = Future<void> Function(
  DownloadablePack pack,
  void Function(PackTransferProgress progress) onProgress,
  bool Function() isCancelled,
);

/// Coordinates download, verification, cancel, and removal state for the
/// official `PackCategory.emoji` packs on top of [StudioManagerController].
class EmojiPackDownloadCoordinator extends ChangeNotifier {
  EmojiPackDownloadCoordinator({
    required this.controller,
    this.transferRunner,
    this.stepDelay = const Duration(milliseconds: 120),
  }) {
    controller.addListener(_onControllerChanged);
  }

  final StudioManagerController controller;
  final PackTransferRunner? transferRunner;
  final Duration stepDelay;
  final Map<String, PackTransferProgress> _transfers = {};
  final Map<String, int> _activeTokens = {};
  int _nextToken = 0;
  bool _disposed = false;

  bool _isStale(String packId, int token) => _disposed || _activeTokens[packId] != token;

  /// All official emoji packs from the backing controller.
  List<DownloadablePack> get emojiPacks =>
      controller.packs.where((p) => p.category == PackCategory.emoji).toList(growable: false);

  static bool isAnimatedPack(DownloadablePack pack) => pack.id.contains('animated');

  int get staticCount => emojiPacks.where((p) => !isAnimatedPack(p)).length;
  int get animatedCount => emojiPacks.where(isAnimatedPack).length;

  List<DownloadablePack> filteredPacks(EmojiPackFilter filter) => switch (filter) {
    EmojiPackFilter.all => emojiPacks,
    EmojiPackFilter.staticOnly => emojiPacks.where((p) => !isAnimatedPack(p)).toList(growable: false),
    EmojiPackFilter.animatedOnly => emojiPacks.where(isAnimatedPack).toList(growable: false),
  };

  PackTransferProgress progressFor(String packId) {
    final tracked = _transfers[packId];
    if (tracked != null) return tracked;
    final pack = _findPack(packId);
    if (pack != null && pack.status == PackInstallStatus.installed) {
      final totalBytes = pack.sizeMb * 1024 * 1024;
      return PackTransferProgress(
        phase: PackTransferPhase.installed,
        progress01: 1.0,
        bytesReceived: totalBytes,
        totalBytes: totalBytes,
      );
    }
    return PackTransferProgress.idle;
  }

  /// Runs download -> verify -> extract and delegates commit to controller.
  Future<bool> installPack(String packId, {String? actualSha256}) async {
    final pack = _findPack(packId);
    if (pack == null || progressFor(packId).isActive) return false;
    final totalBytes = pack.sizeMb * 1024 * 1024;
    final int token = ++_nextToken;
    _activeTokens[packId] = token;

    try {
      final runner = transferRunner;
      if (runner != null) {
        await runner(
          pack,
          (p) { if (!_isStale(packId, token)) _setProgress(packId, p); },
          () => _isStale(packId, token),
        );
      } else {
        await _runSimulatedTransfer(pack, totalBytes, token);
      }
    } catch (error) {
      if (_isStale(packId, token)) return false;
      _activeTokens.remove(packId);
      _setProgress(packId, PackTransferProgress(phase: PackTransferPhase.failed, totalBytes: totalBytes, errorMessage: error.toString()));
      return false;
    }

    if (_isStale(packId, token)) return false;
    _activeTokens.remove(packId);

    if (controller.verifyAndInstallPack(packId, actualSha256: actualSha256)) {
      _setProgress(packId, PackTransferProgress(phase: PackTransferPhase.installed, progress01: 1.0, bytesReceived: totalBytes, totalBytes: totalBytes));
      return true;
    }
    final error = _findPack(packId)?.lastError ?? 'Installation rejected.';
    _setProgress(packId, PackTransferProgress(phase: PackTransferPhase.failed, totalBytes: totalBytes, errorMessage: error));
    return false;
  }

  void cancelPack(String packId) {
    _activeTokens.remove(packId);
    final totalBytes = (_findPack(packId)?.sizeMb ?? 0) * 1024 * 1024;
    _setProgress(packId, PackTransferProgress(phase: PackTransferPhase.cancelled, totalBytes: totalBytes));
  }

  bool removePack(String packId) {
    _activeTokens.remove(packId);
    if (!controller.removePack(packId)) return false;
    _transfers[packId] = PackTransferProgress.idle;
    _notifySafe();
    return true;
  }

  Future<void> _runSimulatedTransfer(DownloadablePack pack, int totalBytes, int token) async {
    const steps = <(PackTransferPhase, double, int)>[
      (PackTransferPhase.downloading, 0.35, 4),
      (PackTransferPhase.downloading, 0.75, 2),
      (PackTransferPhase.verifying, 0.90, 1),
      (PackTransferPhase.extracting, 0.97, 1),
    ];
    for (final (phase, pct, eta) in steps) {
      if (_isStale(pack.id, token)) return;
      _setProgress(pack.id, PackTransferProgress(phase: phase, progress01: pct, bytesReceived: (totalBytes * pct).round(), totalBytes: totalBytes, etaSeconds: eta));
      if (stepDelay > Duration.zero) await Future<void>.delayed(stepDelay);
    }
  }

  DownloadablePack? _findPack(String packId) {
    for (final pack in emojiPacks) {
      if (pack.id == packId) return pack;
    }
    return null;
  }

  void _setProgress(String packId, PackTransferProgress progress) {
    _transfers[packId] = progress;
    _notifySafe();
  }

  void _onControllerChanged() => _notifySafe();
  void _notifySafe() {
    if (!_disposed) notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    _activeTokens.clear();
    controller.removeListener(_onControllerChanged);
    super.dispose();
  }
}
