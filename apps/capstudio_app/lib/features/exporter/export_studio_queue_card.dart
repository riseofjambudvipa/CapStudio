// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

part of 'export_studio_cards.dart';

/// Batch Export Queue card with CRUD controls and modal queue sheet trigger.
class BatchExportQueueCard extends StatelessWidget {
  const BatchExportQueueCard({
    super.key,
    required this.controller,
    required this.isMicro,
    required this.onOpenQueueSheet,
  });

  final ExportStudioController controller;
  final bool isMicro;
  final VoidCallback onOpenQueueSheet;

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    final ColorScheme colors = Theme.of(context).colorScheme;
    final List<BatchExportJob> jobs = controller.batchQueue;
    return Card(
      key: const Key('export_batch_queue_card'),
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 14),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            _CardHeader(
              icon: Icons.dynamic_feed_rounded,
              title: isMicro ? 'Batch' : 'Batch Export Queue',
              badge: '${jobs.length}',
              isMicro: isMicro,
            ),
            SizedBox(height: isMicro ? 6 : 10),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                FilledButton.tonal(
                  key: const Key('export_batch_add_current_button'),
                  onPressed: controller.addCurrentConfigToBatch,
                  child: Text(isMicro ? '+ Add' : '+ Queue Current', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
                OutlinedButton(
                  key: const Key('export_batch_add_pack_button'),
                  onPressed: controller.addSocialPackToBatch,
                  child: Text(isMicro ? '+3 Pack' : '+ 16:9 / 9:16 / 1:1', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
                OutlinedButton(
                  key: const Key('export_batch_open_sheet_button'),
                  onPressed: onOpenQueueSheet,
                  child: Text(isMicro ? 'Sheet' : 'Queue Sheet', maxLines: 1, overflow: TextOverflow.ellipsis),
                ),
              ],
            ),
            SizedBox(height: isMicro ? 6 : 8),
            if (jobs.isEmpty)
              Text(
                'No batch jobs queued yet.',
                style: text.bodySmall?.copyWith(color: colors.onSurfaceVariant),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
              )
            else
              Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: jobs.take(4).map((BatchExportJob job) {
                  final ExportEstimate est = ExportStudioController.estimateFor(
                    preset: job.preset,
                    codec: job.codec,
                    aspectRatio: job.aspectRatio,
                    durationSeconds: controller.durationSeconds,
                  );
                  return Padding(
                    padding: const EdgeInsets.only(bottom: 4),
                    child: Row(
                      children: <Widget>[
                        Expanded(
                          child: Text(
                            '${job.label} · ${est.estimatedSizeMb.toStringAsFixed(1)} MB (${job.status.name})',
                            style: text.bodySmall,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                          ),
                        ),
                        IconButton(
                          key: Key('export_batch_remove_${job.id}'),
                          tooltip: 'Remove from batch queue',
                          icon: const Icon(Icons.delete_outline_rounded, size: 16),
                          visualDensity: VisualDensity.compact,
                          padding: EdgeInsets.zero,
                          constraints: const BoxConstraints(minWidth: 28, minHeight: 28),
                          onPressed: () => controller.removeBatchJob(job.id),
                        ),
                      ],
                    ),
                  );
                }).toList(),
              ),
          ],
        ),
      ),
    );
  }
}

/// Modal bottom sheet displaying the full Batch Export Queue with reorder & clear actions.
Future<void> showBatchExportQueueSheet(
  BuildContext context,
  ExportStudioController controller,
) {
  return showModalBottomSheet<void>(
    context: context,
    isScrollControlled: true,
    builder: (BuildContext _) {
      return SafeArea(
        child: ListenableBuilder(
          listenable: controller,
          builder: (BuildContext ctx, Widget? _) {
            final List<BatchExportJob> jobs = controller.batchQueue;
            final bool isMicro = MediaQuery.sizeOf(ctx).width < 220;
            return Padding(
              padding: EdgeInsets.all(isMicro ? 8 : 16),
              child: SingleChildScrollView(
                child: Column(
                  key: const Key('export_batch_queue_sheet'),
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: <Widget>[
                    Wrap(
                      alignment: WrapAlignment.spaceBetween,
                      crossAxisAlignment: WrapCrossAlignment.center,
                      spacing: 8,
                      children: <Widget>[
                        Text('Batch Export Queue (${jobs.length})', style: Theme.of(ctx).textTheme.titleMedium),
                        TextButton(
                          onPressed: jobs.isEmpty ? null : controller.clearBatchQueue,
                          child: const Text('Clear All'),
                        ),
                      ],
                    ),
                    const SizedBox(height: 8),
                    if (jobs.isEmpty)
                      const Text('Queue is empty. Add presets or a social pack to begin.')
                    else
                      ...jobs.asMap().entries.map((MapEntry<int, BatchExportJob> entry) {
                        final int index = entry.key;
                        final BatchExportJob job = entry.value;
                        final List<Widget> actions = <Widget>[
                          IconButton(
                            tooltip: 'Move job up',
                            visualDensity: VisualDensity.compact,
                            constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
                            padding: EdgeInsets.zero,
                            icon: const Icon(Icons.arrow_upward_rounded, size: 18),
                            onPressed: index > 0 ? () => controller.moveBatchJob(index, index - 1) : null,
                          ),
                          IconButton(
                            tooltip: 'Remove job',
                            visualDensity: VisualDensity.compact,
                            constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
                            padding: EdgeInsets.zero,
                            icon: const Icon(Icons.close_rounded, size: 18),
                            onPressed: () => controller.removeBatchJob(job.id),
                          ),
                        ];
                        if (isMicro) {
                          return Padding(
                            padding: const EdgeInsets.symmetric(vertical: 4),
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: <Widget>[
                                Text(job.label, maxLines: 1, overflow: TextOverflow.ellipsis),
                                Text(
                                  '${job.preset.label} · ${job.codec.label} · ${job.aspectRatio.label} · ${job.status.name}',
                                  maxLines: 1, overflow: TextOverflow.ellipsis,
                                  style: Theme.of(ctx).textTheme.bodySmall,
                                ),
                                Wrap(spacing: 4, children: actions),
                              ],
                            ),
                          );
                        }
                        return ListTile(
                          dense: true,
                          contentPadding: EdgeInsets.zero,
                          title: Text(job.label, maxLines: 1, overflow: TextOverflow.ellipsis),
                          subtitle: Text(
                            '${job.preset.label} · ${job.codec.label} · ${job.aspectRatio.label} · ${job.status.name}',
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                          ),
                          trailing: Row(mainAxisSize: MainAxisSize.min, children: actions),
                        );
                      }),
                  ],
                ),
              ),
            );
          },
        ),
      );
    },
  );
}

