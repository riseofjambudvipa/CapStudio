// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'loro_review_branch_card.dart';
import 'studio_manager_controller.dart';

/// Shared compact status pill safe across `120x240` through `3840x2160`.
class StudioStatusBadge extends StatelessWidget {
  const StudioStatusBadge({
    super.key,
    required this.label,
    required this.color,
    required this.isMicro,
  });

  final String label;
  final Color color;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: EdgeInsets.symmetric(
        horizontal: isMicro ? 4 : 8,
        vertical: isMicro ? 2 : 4,
      ),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.14),
        borderRadius: BorderRadius.circular(6),
        border: Border.all(color: color.withValues(alpha: 0.5)),
      ),
      child: Text(
        label,
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: TextStyle(
          fontSize: isMicro ? 9 : 11,
          fontWeight: FontWeight.w600,
          color: color,
        ),
      ),
    );
  }
}

/// View 3: `.vskill` Plugin Manager with Ed25519 signature & permission gate.
class PluginManagerView extends StatelessWidget {
  const PluginManagerView({
    super.key,
    required this.controller,
    required this.isMicro,
  });

  final StudioManagerController controller;
  final bool isMicro;

  Color _sigColor(SignatureStatus s) => switch (s) {
    SignatureStatus.verifiedEd25519 => const Color(0xFF1B8A5A),
    SignatureStatus.untrusted => const Color(0xFFB06000),
    SignatureStatus.invalidSignature => const Color(0xFFD93025),
  };

  @override
  Widget build(BuildContext context) {
    final double pad = isMicro ? 6 : 12;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        for (final VSkillPlugin plugin in controller.plugins)
          Card(
            key: Key('plugin_card_${plugin.id}'),
            margin: const EdgeInsets.only(bottom: 8),
            child: Padding(
              padding: EdgeInsets.all(pad),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  Wrap(
                    spacing: 6,
                    runSpacing: 4,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: <Widget>[
                      Text(
                        '${plugin.name} v${plugin.version}',
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          fontSize: isMicro ? 11 : 14,
                          fontWeight: FontWeight.w600,
                        ),
                      ),
                      StudioStatusBadge(
                        label: plugin.signatureStatus.label,
                        color: _sigColor(plugin.signatureStatus),
                        isMicro: isMicro,
                      ),
                    ],
                  ),
                  const SizedBox(height: 4),
                  Text(
                    '${plugin.archiveFile} · ${plugin.publisher}',
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(fontSize: isMicro ? 9 : 11),
                  ),
                  const SizedBox(height: 6),
                  Wrap(
                    spacing: 6,
                    runSpacing: 4,
                    children: <Widget>[
                      for (final PluginCapability cap
                          in plugin.requestedCapabilities)
                        FilterChip(
                          key: Key('plugin_cap_${plugin.id}_${cap.wireName}'),
                          label: Text(
                            cap.wireName,
                            style: TextStyle(fontSize: isMicro ? 9 : 11),
                          ),
                          selected: plugin.approvedCapabilities.contains(cap),
                          onSelected: (_) =>
                              controller.togglePluginCapability(plugin.id, cap),
                        ),
                    ],
                  ),
                  if (plugin.lastGateMessage != null) ...<Widget>[
                    const SizedBox(height: 4),
                    Text(
                      plugin.lastGateMessage!,
                      key: Key('plugin_gate_msg_${plugin.id}'),
                      style: TextStyle(
                        fontSize: isMicro ? 9 : 11,
                        color: const Color(0xFFD93025),
                      ),
                    ),
                  ],
                  const SizedBox(height: 6),
                  Align(
                    alignment: AlignmentDirectional.centerStart,
                    child: FilledButton(
                      key: Key('plugin_toggle_${plugin.id}'),
                      onPressed: () =>
                          controller.setPluginEnabled(plugin.id, !plugin.enabled),
                      child: Text(plugin.enabled ? 'Disable' : 'Enable'),
                    ),
                  ),
                ],
              ),
            ),
          ),
      ],
    );
  }
}

/// View 4: Timestamped Project Collaboration Comments panel.
class CollaborationCommentsView extends StatefulWidget {
  const CollaborationCommentsView({
    super.key,
    required this.controller,
    required this.isMicro,
  });

  final StudioManagerController controller;
  final bool isMicro;

  @override
  State<CollaborationCommentsView> createState() =>
      _CollaborationCommentsViewState();
}

class _CollaborationCommentsViewState extends State<CollaborationCommentsView> {
  final TextEditingController _msCtrl = TextEditingController(text: '12000');
  final TextEditingController _authorCtrl = TextEditingController(
    text: 'Creator',
  );
  final TextEditingController _bodyCtrl = TextEditingController();

  @override
  void dispose() {
    _msCtrl.dispose();
    _authorCtrl.dispose();
    _bodyCtrl.dispose();
    super.dispose();
  }

  void _submit() {
    final int? parsedMs = int.tryParse(_msCtrl.text.trim());
    if (parsedMs == null) {
      return;
    }
    final CollaborationComment? added = widget.controller.addComment(
      timelineMs: parsedMs,
      author: _authorCtrl.text,
      body: _bodyCtrl.text,
    );
    if (added != null) {
      _bodyCtrl.clear();
    }
  }

  @override
  Widget build(BuildContext context) {
    final StudioManagerController ctrl = widget.controller;
    final bool isMicro = widget.isMicro;
    final double pad = isMicro ? 6 : 12;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        LoroReviewBranchCard(controller: ctrl, isMicro: isMicro),
        Card(
          child: Padding(
            padding: EdgeInsets.all(pad),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                TextField(
                  key: const Key('comment_ms_field'),
                  controller: _msCtrl,
                  decoration: const InputDecoration(
                    labelText: 'Timeline (ms)',
                    isDense: true,
                  ),
                ),
                const SizedBox(height: 6),
                TextField(
                  key: const Key('comment_author_field'),
                  controller: _authorCtrl,
                  decoration: const InputDecoration(
                    labelText: 'Author',
                    isDense: true,
                  ),
                ),
                const SizedBox(height: 6),
                TextField(
                  key: const Key('comment_body_field'),
                  controller: _bodyCtrl,
                  decoration: const InputDecoration(
                    labelText: 'Comment',
                    isDense: true,
                  ),
                ),
                const SizedBox(height: 8),
                Wrap(
                  spacing: 8,
                  runSpacing: 6,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  children: <Widget>[
                    FilledButton(
                      key: const Key('comment_add_btn'),
                      onPressed: _submit,
                      child: const Text('Add'),
                    ),
                    FilterChip(
                      key: const Key('comments_unresolved_filter'),
                      label: Text(isMicro ? 'Open' : 'Unresolved only'),
                      selected: ctrl.showUnresolvedOnly,
                      onSelected: ctrl.setShowUnresolvedOnly,
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 8),
        for (final CollaborationComment comment in ctrl.visibleComments)
          Card(
            key: Key('comment_card_${comment.id}'),
            margin: const EdgeInsets.only(bottom: 8),
            child: Padding(
              padding: EdgeInsets.all(pad),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  Wrap(
                    spacing: 6,
                    runSpacing: 4,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    children: <Widget>[
                      StudioStatusBadge(
                        label: comment.formattedTimestamp,
                        color: const Color(0xFF1A73E8),
                        isMicro: isMicro,
                      ),
                      Text(
                        comment.author,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          fontSize: isMicro ? 10 : 12,
                          fontWeight: FontWeight.w600,
                        ),
                      ),
                      StudioStatusBadge(
                        label: comment.resolved ? 'Resolved' : 'Open',
                        color: comment.resolved
                            ? const Color(0xFF1B8A5A)
                            : const Color(0xFFB06000),
                        isMicro: isMicro,
                      ),
                    ],
                  ),
                  const SizedBox(height: 4),
                  Text(
                    comment.body,
                    style: TextStyle(fontSize: isMicro ? 10 : 12),
                  ),
                  const SizedBox(height: 6),
                  Align(
                    alignment: AlignmentDirectional.centerStart,
                    child: OutlinedButton(
                      key: Key('comment_resolve_${comment.id}'),
                      onPressed: () => ctrl.toggleCommentResolved(comment.id),
                      child: Text(comment.resolved ? 'Reopen' : 'Resolve'),
                    ),
                  ),
                ],
              ),
            ),
          ),
      ],
    );
  }
}
