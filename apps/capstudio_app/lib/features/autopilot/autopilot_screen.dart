// SPDX-License-Identifier: Apache-2.0

import 'package:material_ui/material_ui.dart';

import 'autopilot_controller.dart';

/// Responsive Autonomous Creator Autopilot Dashboard (`120x240dp` to `3840x2160dp`).
///
/// Displays the deduplicated topic queue, Telegram/YouTube/Instagram/Facebook
/// connector toggles, and 1-click human Approve & Publish / Reject controls.
class AutopilotDashboardScreen extends StatefulWidget {
  /// Creates the Autopilot Dashboard screen.
  const AutopilotDashboardScreen({super.key, this.controller});

  /// Optional external controller for state inspection and testing.
  final AutopilotDashboardController? controller;

  @override
  State<AutopilotDashboardScreen> createState() =>
      _AutopilotDashboardScreenState();
}

class _AutopilotDashboardScreenState extends State<AutopilotDashboardScreen> {
  late final AutopilotDashboardController _controller;
  late final bool _ownsController;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? AutopilotDashboardController();
  }

  @override
  void dispose() {
    if (_ownsController) {
      _controller.dispose();
    }
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final ColorScheme colors = Theme.of(context).colorScheme;

    return Scaffold(
      body: SafeArea(
        child: ListenableBuilder(
          listenable: _controller,
          builder: (BuildContext context, Widget? _) {
            return LayoutBuilder(
              builder: (BuildContext context, BoxConstraints constraints) {
                final bool isMicro = constraints.maxWidth < 260;
                final double pad = isMicro ? 6 : 16;

                return SingleChildScrollView(
                  padding: EdgeInsets.all(pad),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      Text(
                        'Creator Autopilot',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: isMicro
                            ? Theme.of(context).textTheme.titleSmall
                            : Theme.of(context).textTheme.titleLarge,
                      ),
                      const SizedBox(height: 6),
                      Wrap(
                        spacing: 6,
                        runSpacing: 6,
                        children: <Widget>[
                          Chip(
                            key: const Key('autopilot_pending_chip'),
                            label: Text(
                              'Pending: ${_controller.pendingApprovalCount}',
                            ),
                          ),
                          Chip(
                            key: const Key('autopilot_published_chip'),
                            label: Text(
                              'Published: ${_controller.publishedCount}',
                            ),
                          ),
                        ],
                      ),
                      SizedBox(height: isMicro ? 8 : 14),
                      _buildConnectorsCard(context, colors, isMicro: isMicro),
                      SizedBox(height: isMicro ? 8 : 14),
                      Text(
                        'Topic & Approval Queue',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: isMicro
                            ? Theme.of(context).textTheme.labelLarge
                            : Theme.of(context).textTheme.titleMedium,
                      ),
                      const SizedBox(height: 6),
                      for (final AutopilotJobItem job in _controller.jobs)
                        Padding(
                          padding: const EdgeInsets.only(bottom: 8),
                          child: _buildJobCard(
                            context,
                            colors,
                            job,
                            isMicro: isMicro,
                          ),
                        ),
                    ],
                  ),
                );
              },
            );
          },
        ),
      ),
    );
  }

  Widget _buildConnectorsCard(
    BuildContext context,
    ColorScheme colors, {
    required bool isMicro,
  }) {
    return Container(
      key: const Key('autopilot_connectors_card'),
      padding: EdgeInsets.all(isMicro ? 6 : 12),
      decoration: BoxDecoration(
        color: colors.surfaceContainerHigh,
        borderRadius: BorderRadius.circular(8),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: <Widget>[
          Text(
            'Delivery & Social Connectors',
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: Theme.of(context).textTheme.labelLarge,
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              for (final PlatformConnector conn in _controller.connectors)
                FilterChip(
                  key: Key('connector_${conn.id}'),
                  label: Text(conn.label),
                  selected: conn.connected,
                  onSelected: (_) => _controller.toggleConnector(conn.id),
                ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildJobCard(
    BuildContext context,
    ColorScheme colors,
    AutopilotJobItem job, {
    required bool isMicro,
  }) {
    final bool canAct = job.status == AutopilotJobStatus.awaitingApproval;
    final bool canPublish = canAct && _controller.hasActivePublisher;

    return Container(
      key: Key('autopilot_job_${job.id}'),
      padding: EdgeInsets.all(isMicro ? 6 : 12),
      decoration: BoxDecoration(
        color: colors.surfaceContainerHighest,
        borderRadius: BorderRadius.circular(8),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: <Widget>[
          Text(
            job.topicTitle,
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: isMicro
                ? Theme.of(context).textTheme.labelMedium
                : Theme.of(context).textTheme.titleSmall,
          ),
          const SizedBox(height: 4),
          Text(
            'Hook ${job.hookScore}/100 · ${job.stageLabel}',
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: Theme.of(context).textTheme.bodySmall,
          ),
          if (canAct) ...<Widget>[
            const SizedBox(height: 8),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                FilledButton(
                  key: Key('autopilot_approve_publish_${job.id}'),
                  onPressed: canPublish
                      ? () => _controller.approveAndPublishJob(job.id)
                      : null,
                  child: const Text('Approve & Publish'),
                ),
                OutlinedButton(
                  key: Key('autopilot_reject_${job.id}'),
                  onPressed: () => _controller.rejectJob(job.id),
                  child: const Text('Reject'),
                ),
              ],
            ),
          ],
        ],
      ),
    );
  }
}
