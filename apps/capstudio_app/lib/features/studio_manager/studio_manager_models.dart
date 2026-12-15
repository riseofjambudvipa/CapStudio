// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/foundation.dart';

/// Base release URL for the 5 official UHD Emoji Packs (`emoji-pack-v1.0`).
const String kEmojiPackReleaseBaseUrl =
    'https://github.com/riseofjambudvipa/CapStudio/releases/download/emoji-pack-v1.0';

/// Lifecycle state of an onboarding or asset recovery checklist item.
enum OnboardingStepStatus { pending, completed, needsRecovery }

/// Single item in the Onboarding & Asset Recovery checklist.
@immutable
class OnboardingStep {
  const OnboardingStep({
    required this.id,
    required this.title,
    required this.description,
    required this.status,
    this.requiredForReady = true,
  });

  final String id;
  final String title;
  final String description;
  final OnboardingStepStatus status;
  final bool requiredForReady;

  OnboardingStep copyWith({OnboardingStepStatus? status}) => OnboardingStep(
    id: id,
    title: title,
    description: description,
    status: status ?? this.status,
    requiredForReady: requiredForReady,
  );
}

/// Downloadable pack category.
enum PackCategory {
  emoji('Emoji'),
  whisper('Whisper'),
  sfx('SFX');

  const PackCategory(this.label);
  final String label;
}

/// Verification and install state of a downloadable asset or model pack.
enum PackInstallStatus {
  notInstalled('Not Installed'),
  installed('SHA-256 Verified'),
  tampered('SHA-256 Tampered'),
  budgetExceeded('Budget Exceeded');

  const PackInstallStatus(this.label);
  final String label;
}

/// Downloadable pack entry with SHA-256 checksum and RAM/disk budgets.
@immutable
class DownloadablePack {
  const DownloadablePack({
    required this.id,
    required this.name,
    required this.category,
    required this.archiveName,
    required this.sourceUrl,
    required this.expectedSha256,
    required this.sizeMb,
    required this.ramRequiredMb,
    this.status = PackInstallStatus.notInstalled,
    this.lastError,
  });

  final String id;
  final String name;
  final PackCategory category;
  final String archiveName;
  final String sourceUrl;
  final String expectedSha256;
  final int sizeMb;
  final int ramRequiredMb;
  final PackInstallStatus status;
  final String? lastError;

  DownloadablePack copyWith({
    PackInstallStatus? status,
    String? lastError,
    bool clearError = false,
  }) => DownloadablePack(
    id: id,
    name: name,
    category: category,
    archiveName: archiveName,
    sourceUrl: sourceUrl,
    expectedSha256: expectedSha256,
    sizeMb: sizeMb,
    ramRequiredMb: ramRequiredMb,
    status: status ?? this.status,
    lastError: clearError ? null : (lastError ?? this.lastError),
  );
}

/// Explicit capability permissions requested by `.vskill` plugins.
enum PluginCapability {
  network('network', 'Outbound network access'),
  fsRead('fs_read', 'Read project workspace files'),
  timelineWrite('timeline_write', 'Mutate timeline clips and tracks');

  const PluginCapability(this.wireName, this.description);
  final String wireName;
  final String description;
}

/// Ed25519 signature verification state of a `.vskill` bundle.
enum SignatureStatus {
  verifiedEd25519('Ed25519 Verified'),
  untrusted('Untrusted Key'),
  invalidSignature('Invalid Signature');

  const SignatureStatus(this.label);
  final String label;
}

/// `.vskill` plugin metadata with Ed25519 signature and permission gate state.
@immutable
class VSkillPlugin {
  const VSkillPlugin({
    required this.id,
    required this.name,
    required this.version,
    required this.archiveFile,
    required this.publisher,
    required this.signatureStatus,
    required this.requestedCapabilities,
    this.approvedCapabilities = const <PluginCapability>{},
    this.enabled = false,
    this.lastGateMessage,
  });

  final String id;
  final String name;
  final String version;
  final String archiveFile;
  final String publisher;
  final SignatureStatus signatureStatus;
  final Set<PluginCapability> requestedCapabilities;
  final Set<PluginCapability> approvedCapabilities;
  final bool enabled;
  final String? lastGateMessage;

  bool get allRequestedApproved =>
      requestedCapabilities.every(approvedCapabilities.contains);

  VSkillPlugin copyWith({
    Set<PluginCapability>? approvedCapabilities,
    bool? enabled,
    String? lastGateMessage,
    bool clearGateMessage = false,
  }) => VSkillPlugin(
    id: id,
    name: name,
    version: version,
    archiveFile: archiveFile,
    publisher: publisher,
    signatureStatus: signatureStatus,
    requestedCapabilities: requestedCapabilities,
    approvedCapabilities: approvedCapabilities ?? this.approvedCapabilities,
    enabled: enabled ?? this.enabled,
    lastGateMessage: clearGateMessage
        ? null
        : (lastGateMessage ?? this.lastGateMessage),
  );
}

/// Timestamped project collaboration comment anchored to timeline milliseconds.
@immutable
class CollaborationComment {
  const CollaborationComment({
    required this.id,
    required this.timelineMs,
    required this.author,
    required this.body,
    required this.createdAt,
    this.resolved = false,
  });

  final String id;
  final int timelineMs;
  final String author;
  final String body;
  final DateTime createdAt;
  final bool resolved;

  String get formattedTimestamp {
    final int totalSeconds = timelineMs ~/ 1000;
    final String mm = (totalSeconds ~/ 60).toString().padLeft(2, '0');
    final String ss = (totalSeconds % 60).toString().padLeft(2, '0');
    final String ms = (timelineMs % 1000).toString().padLeft(3, '0');
    return '$mm:$ss.$ms';
  }

  CollaborationComment copyWith({bool? resolved}) => CollaborationComment(
    id: id,
    timelineMs: timelineMs,
    author: author,
    body: body,
    createdAt: createdAt,
    resolved: resolved ?? this.resolved,
  );
}

/// Default seed catalogs for `StudioManagerController`.
abstract final class StudioManagerCatalogs {
  static List<OnboardingStep> onboardingSteps() => <OnboardingStep>[
    const OnboardingStep(
      id: 'workspace_storage',
      title: 'Workspace Cache & Budget',
      description: 'Verify relative project workspace and RAM/disk quotas.',
      status: OnboardingStepStatus.completed,
    ),
    const OnboardingStep(
      id: 'cldr_emoji_index',
      title: 'CLDR Emoji Index',
      description: 'Confirm 153-language split emoji index integrity.',
      status: OnboardingStepStatus.pending,
    ),
    const OnboardingStep(
      id: 'sfx_asset_recovery',
      title: 'SFX Library Check',
      description: 'Recover missing 53-SFX creator audio cues.',
      status: OnboardingStepStatus.needsRecovery,
    ),
    const OnboardingStep(
      id: 'whisper_model_ready',
      title: 'Offline Whisper Model',
      description: 'Install at least one SHA-256 verified Whisper model.',
      status: OnboardingStepStatus.pending,
    ),
  ];

  static List<DownloadablePack> downloadablePacks() => <DownloadablePack>[
    const DownloadablePack(
      id: 'emoji_noto_static',
      name: 'Google Noto UHD Emojis (Static)',
      category: PackCategory.emoji,
      archiveName: 'google_noto_emojis_non_animated_pack.zip',
      sourceUrl: '$kEmojiPackReleaseBaseUrl/google_noto_emojis_non_animated_pack.zip',
      expectedSha256: 'a1b2c3d4e5f60718293a4b5c6d7e8f90123456789abcdef0123456789abcdef0',
      sizeMb: 68,
      ramRequiredMb: 128,
    ),
    const DownloadablePack(
      id: 'emoji_noto_animated',
      name: 'Google Noto UHD Emojis (Animated)',
      category: PackCategory.emoji,
      archiveName: 'google_noto_emojis_animated_pack.zip',
      sourceUrl: '$kEmojiPackReleaseBaseUrl/google_noto_emojis_animated_pack.zip',
      expectedSha256: 'b2c3d4e5f60718293a4b5c6d7e8f90123456789abcdef0123456789abcdef01a',
      sizeMb: 145,
      ramRequiredMb: 256,
    ),
    const DownloadablePack(
      id: 'emoji_fluent_static',
      name: 'Microsoft FluentUI UHD Emojis (Static)',
      category: PackCategory.emoji,
      archiveName: 'microsoft_fluentui_emoji_non_animated_pack.zip',
      sourceUrl: '$kEmojiPackReleaseBaseUrl/microsoft_fluentui_emoji_non_animated_pack.zip',
      expectedSha256: 'c3d4e5f60718293a4b5c6d7e8f90123456789abcdef0123456789abcdef01ab2',
      sizeMb: 84,
      ramRequiredMb: 128,
    ),
    const DownloadablePack(
      id: 'emoji_fluent_animated',
      name: 'Microsoft FluentUI UHD Emojis (Animated)',
      category: PackCategory.emoji,
      archiveName: 'microsoft_fluentui_emoji_animated_pack.zip',
      sourceUrl: '$kEmojiPackReleaseBaseUrl/microsoft_fluentui_emoji_animated_pack.zip',
      expectedSha256: 'd4e5f60718293a4b5c6d7e8f90123456789abcdef0123456789abcdef01ab2c3',
      sizeMb: 162,
      ramRequiredMb: 256,
    ),
    const DownloadablePack(
      id: 'emoji_openmoji_static',
      name: 'OpenMoji UHD Emojis (Static)',
      category: PackCategory.emoji,
      archiveName: 'openmoji_non_animated_pack.zip',
      sourceUrl: '$kEmojiPackReleaseBaseUrl/openmoji_non_animated_pack.zip',
      expectedSha256: 'e5f60718293a4b5c6d7e8f90123456789abcdef0123456789abcdef01ab2c3d4',
      sizeMb: 54,
      ramRequiredMb: 128,
    ),
    const DownloadablePack(
      id: 'whisper_tiny',
      name: 'Whisper Tiny (Multilingual)',
      category: PackCategory.whisper,
      archiveName: 'ggml-tiny.bin',
      sourceUrl: 'https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin',
      expectedSha256: '1111222233334444555566667777888899990000aaaabbbbccccddddeeeeffff',
      sizeMb: 75,
      ramRequiredMb: 390,
    ),
    const DownloadablePack(
      id: 'whisper_base',
      name: 'Whisper Base (Multilingual)',
      category: PackCategory.whisper,
      archiveName: 'ggml-base.bin',
      sourceUrl: 'https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin',
      expectedSha256: '222233334444555566667777888899990000aaaabbbbccccddddeeeeffff1111',
      sizeMb: 142,
      ramRequiredMb: 500,
    ),
    const DownloadablePack(
      id: 'whisper_small',
      name: 'Whisper Small (Multilingual)',
      category: PackCategory.whisper,
      archiveName: 'ggml-small.bin',
      sourceUrl: 'https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin',
      expectedSha256: '33334444555566667777888899990000aaaabbbbccccddddeeeeffff11112222',
      sizeMb: 466,
      ramRequiredMb: 1024,
    ),
    const DownloadablePack(
      id: 'whisper_medium',
      name: 'Whisper Medium (Multilingual)',
      category: PackCategory.whisper,
      archiveName: 'ggml-medium.bin',
      sourceUrl: 'https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-medium.bin',
      expectedSha256: '4444555566667777888899990000aaaabbbbccccddddeeeeffff111122223333',
      sizeMb: 1536,
      ramRequiredMb: 2600,
    ),
    const DownloadablePack(
      id: 'sfx_creator_pack',
      name: 'CapStudio 53-SFX Creator Pack',
      category: PackCategory.sfx,
      archiveName: 'capstudio_sfx_pack_v1.zip',
      sourceUrl: '$kEmojiPackReleaseBaseUrl/capstudio_sfx_pack_v1.zip',
      expectedSha256: '555566667777888899990000aaaabbbbccccddddeeeeffff1111222233334444',
      sizeMb: 48,
      ramRequiredMb: 64,
    ),
  ];

  static List<VSkillPlugin> plugins() => <VSkillPlugin>[
    const VSkillPlugin(
      id: 'beat_sync_pro',
      name: 'Beat Sync Pro',
      version: '1.2.0',
      archiveFile: 'beat_sync_pro.vskill',
      publisher: 'CapStudio Official',
      signatureStatus: SignatureStatus.verifiedEd25519,
      requestedCapabilities: <PluginCapability>{
        PluginCapability.fsRead,
        PluginCapability.timelineWrite,
      },
    ),
    const VSkillPlugin(
      id: 'cloud_broll_fetcher',
      name: 'Cloud B-Roll Fetcher',
      version: '1.0.4',
      archiveFile: 'cloud_broll_fetcher.vskill',
      publisher: 'CapStudio Official',
      signatureStatus: SignatureStatus.verifiedEd25519,
      requestedCapabilities: <PluginCapability>{
        PluginCapability.network,
        PluginCapability.timelineWrite,
      },
    ),
    const VSkillPlugin(
      id: 'unsigned_lut_bridge',
      name: 'Community LUT Bridge',
      version: '0.9.1',
      archiveFile: 'unsigned_lut_bridge.vskill',
      publisher: 'Unknown Third-Party',
      signatureStatus: SignatureStatus.invalidSignature,
      requestedCapabilities: <PluginCapability>{PluginCapability.fsRead},
    ),
  ];

  static List<CollaborationComment> comments() => <CollaborationComment>[
    CollaborationComment(
      id: 'comment_1',
      timelineMs: 18500,
      author: 'Aarav',
      body: 'Tighten caption pop-in before hook punchline.',
      createdAt: DateTime.utc(2026, 12, 15, 9, 15),
    ),
    CollaborationComment(
      id: 'comment_2',
      timelineMs: 4200,
      author: 'Maya',
      body: 'Swap intro whoosh SFX to -6 dB.',
      createdAt: DateTime.utc(2026, 12, 15, 9, 10),
      resolved: true,
    ),
    CollaborationComment(
      id: 'comment_3',
      timelineMs: 31000,
      author: 'Dev',
      body: 'Check safe-zone margin on CTA badge.',
      createdAt: DateTime.utc(2026, 12, 15, 9, 20),
    ),
  ];
}
