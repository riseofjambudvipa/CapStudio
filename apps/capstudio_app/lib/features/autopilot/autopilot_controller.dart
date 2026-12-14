// SPDX-License-Identifier: Apache-2.0

import 'package:material_ui/material_ui.dart';

/// Lifecycle status of an autonomous creator pipeline job in the UI.
enum AutopilotJobStatus {
  /// Waiting in the deduplicated topic queue.
  queued,

  /// Actively rendering / compiling Code-to-Video assets.
  rendering,

  /// Rendered, C2PA-signed, and paused at the mandatory human approval gate.
  awaitingApproval,

  /// Explicitly approved by the creator and ready to publish.
  approved,

  /// Dispatched to connected official platform uploaders.
  published,

  /// Rejected by the creator at the approval gate.
  rejected,
}

/// View model representing a single topic/video in the Autopilot queue.
class AutopilotJobItem {
  /// Creates an autopilot queue item.
  const AutopilotJobItem({
    required this.id,
    required this.topicTitle,
    required this.hookScore,
    required this.stageLabel,
    required this.status,
    required this.containsSyntheticMedia,
  });

  /// Stable job identifier.
  final String id;

  /// Discovered video topic title.
  final String topicTitle;

  /// Deterministic hook/angle score (`0..=100`).
  final int hookScore;

  /// Current pipeline stage description.
  final String stageLabel;

  /// Current approval/publishing status.
  final AutopilotJobStatus status;

  /// Whether `containsSyntheticMedia` / `is_aigc` disclosure is enabled.
  final bool containsSyntheticMedia;

  /// Returns a copy with updated status and stage label.
  AutopilotJobItem copyWith({
    AutopilotJobStatus? status,
    String? stageLabel,
  }) {
    return AutopilotJobItem(
      id: id,
      topicTitle: topicTitle,
      hookScore: hookScore,
      stageLabel: stageLabel ?? this.stageLabel,
      status: status ?? this.status,
      containsSyntheticMedia: containsSyntheticMedia,
    );
  }
}

/// Delivery / publishing connector state shown in the dashboard.
class PlatformConnector {
  /// Creates a platform connector descriptor.
  const PlatformConnector({
    required this.id,
    required this.label,
    required this.isPublisher,
    required this.connected,
  });

  /// Connector slug (`telegram`, `youtube`, `instagram`, `facebook`).
  final String id;

  /// Display label.
  final String label;

  /// `true` for video publishing targets (`youtube`, `instagram`, `facebook`).
  final bool isPublisher;

  /// Whether this connector is currently enabled/linked.
  final bool connected;

  /// Returns a copy with updated [connected] flag.
  PlatformConnector copyWith({bool? connected}) {
    return PlatformConnector(
      id: id,
      label: label,
      isPublisher: isPublisher,
      connected: connected ?? this.connected,
    );
  }
}

/// State controller for the Autonomous Creator Autopilot Dashboard.
class AutopilotDashboardController extends ChangeNotifier {
  /// Creates a controller seeded with realistic creator queue items and connectors.
  AutopilotDashboardController()
      : _connectors = <PlatformConnector>[
          const PlatformConnector(
            id: 'telegram',
            label: 'Telegram Bot',
            isPublisher: false,
            connected: true,
          ),
          const PlatformConnector(
            id: 'youtube',
            label: 'YouTube',
            isPublisher: true,
            connected: true,
          ),
          const PlatformConnector(
            id: 'instagram',
            label: 'Instagram Reels',
            isPublisher: true,
            connected: true,
          ),
          const PlatformConnector(
            id: 'facebook',
            label: 'Facebook Reels',
            isPublisher: true,
            connected: false,
          ),
        ],
        _jobs = <AutopilotJobItem>[
          const AutopilotJobItem(
            id: 'job-1',
            topicTitle: 'Why Pure-Rust 1:1 GPU Rendering Beats Proxy Lag',
            hookScore: 94,
            stageLabel: 'C2PA Signed · Awaiting Approval',
            status: AutopilotJobStatus.awaitingApproval,
            containsSyntheticMedia: true,
          ),
          const AutopilotJobItem(
            id: 'job-2',
            topicTitle: 'Captiono-Style Sound-Synced Kinetic Typography Guide',
            hookScore: 88,
            stageLabel: 'C2PA Signed · Awaiting Approval',
            status: AutopilotJobStatus.awaitingApproval,
            containsSyntheticMedia: true,
          ),
          const AutopilotJobItem(
            id: 'job-3',
            topicTitle: 'Offline Ultra-HD Emoji Packs on 2GB Android',
            hookScore: 82,
            stageLabel: 'Queued in Topic Discovery',
            status: AutopilotJobStatus.queued,
            containsSyntheticMedia: false,
          ),
        ];

  final List<PlatformConnector> _connectors;
  final List<AutopilotJobItem> _jobs;

  /// Unmodifiable view of platform connectors.
  List<PlatformConnector> get connectors =>
      List<PlatformConnector>.unmodifiable(_connectors);

  /// Unmodifiable view of autopilot jobs.
  List<AutopilotJobItem> get jobs => List<AutopilotJobItem>.unmodifiable(_jobs);

  /// `true` iff at least one video publishing target is connected.
  bool get hasActivePublisher => _connectors.any(
        (PlatformConnector c) => c.isPublisher && c.connected,
      );

  /// Number of jobs paused at the human approval gate.
  int get pendingApprovalCount => _jobs
      .where((AutopilotJobItem j) => j.status == AutopilotJobStatus.awaitingApproval)
      .length;

  /// Number of published jobs.
  int get publishedCount => _jobs
      .where((AutopilotJobItem j) => j.status == AutopilotJobStatus.published)
      .length;

  /// Toggles a connector on or off by [connectorId].
  void toggleConnector(String connectorId) {
    final int idx =
        _connectors.indexWhere((PlatformConnector c) => c.id == connectorId);
    if (idx < 0) {
      return;
    }
    _connectors[idx] =
        _connectors[idx].copyWith(connected: !_connectors[idx].connected);
    notifyListeners();
  }

  /// Explicitly approves a job waiting at the human approval gate.
  bool approveJob(String jobId) {
    final int idx = _jobs.indexWhere((AutopilotJobItem j) => j.id == jobId);
    if (idx < 0 || _jobs[idx].status != AutopilotJobStatus.awaitingApproval) {
      return false;
    }
    _jobs[idx] = _jobs[idx].copyWith(
      status: AutopilotJobStatus.approved,
      stageLabel: 'Approved · Ready to Publish',
    );
    notifyListeners();
    return true;
  }

  /// Publishes an already-approved job iff at least one publishing connector is active.
  bool publishJob(String jobId) {
    final int idx = _jobs.indexWhere((AutopilotJobItem j) => j.id == jobId);
    if (idx < 0 ||
        _jobs[idx].status != AutopilotJobStatus.approved ||
        !hasActivePublisher) {
      return false;
    }
    _jobs[idx] = _jobs[idx].copyWith(
      status: AutopilotJobStatus.published,
      stageLabel: 'Published via Official APIs',
    );
    notifyListeners();
    return true;
  }

  /// 1-click human Approve & Publish action (fails closed if no publisher is linked).
  bool approveAndPublishJob(String jobId) {
    if (!hasActivePublisher) {
      return false;
    }
    if (!approveJob(jobId)) {
      return false;
    }
    return publishJob(jobId);
  }

  /// Rejects a job at the human approval gate.
  bool rejectJob(String jobId) {
    final int idx = _jobs.indexWhere((AutopilotJobItem j) => j.id == jobId);
    if (idx < 0 || _jobs[idx].status != AutopilotJobStatus.awaitingApproval) {
      return false;
    }
    _jobs[idx] = _jobs[idx].copyWith(
      status: AutopilotJobStatus.rejected,
      stageLabel: 'Rejected at Approval Gate',
    );
    notifyListeners();
    return true;
  }
}
