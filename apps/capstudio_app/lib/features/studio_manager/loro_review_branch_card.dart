// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_ai_offline_ffi.dart';
import '../../core/ffi/capstudio_native_bridge.dart';
import 'studio_manager_collab_views.dart';
import 'studio_manager_controller.dart';

/// Callback signature for invoking Loro 1.0 review branch CRDT operations.
typedef LoroReviewBranchInvoker =
    Map<String, Object?> Function(Map<String, Object?> request);

/// Responsive Loro 1.0 CRDT Live Review Branch panel embedded inside
/// [CollaborationCommentsView] (`120x240` through `3840x2160` overflow-safe).
class LoroReviewBranchCard extends StatefulWidget {
  const LoroReviewBranchCard({
    super.key,
    required this.controller,
    required this.isMicro,
    this.invoker,
  });

  final StudioManagerController controller;
  final bool isMicro;
  final LoroReviewBranchInvoker? invoker;

  @override
  State<LoroReviewBranchCard> createState() => _LoroReviewBranchCardState();
}

class _LoroReviewBranchCardState extends State<LoroReviewBranchCard> {
  static const List<String> _branches = <String>[
    'main',
    'review/cut-v2',
    'client-signoff',
  ];

  final TextEditingController _deltaCtrl = TextEditingController();
  CapStudioNativeBridge? _nativeBridge;
  String _activeBranch = 'main';
  String _snapshotHex = '';
  String _lastDeltaHex = '';
  int _snapshotBytes = 0;
  int _crdtOpenCount = 0;
  int _crdtResolvedCount = 0;
  String _peerLabel = 'local';
  String _statusMessage = 'Loro 1.0 CRDT ready';
  bool _isError = false;
  bool _nativeBacked = false;

  @override
  void initState() {
    super.initState();
    _initBridge();
    _syncBranchSnapshot();
  }

  @override
  void dispose() {
    _deltaCtrl.dispose();
    super.dispose();
  }

  void _initBridge() {
    if (widget.invoker != null) {
      _nativeBacked = true;
      return;
    }
    try {
      _nativeBridge = CapStudioNativeBridge.open();
      _nativeBacked = true;
    } catch (_) {
      _nativeBacked = false;
    }
  }

  Map<String, Object?> _invoke(Map<String, Object?> req) {
    if (widget.invoker != null) {
      return widget.invoker!(req);
    }
    if (_nativeBridge != null) {
      return _nativeBridge!.collabReviewBranch(req);
    }
    // Deterministic pure-Dart fallback when native .so/.dylib is unavailable.
    final String action = (req['action'] as String?) ?? 'snapshot';
    if (action == 'merge_delta') {
      final String raw = ((req['delta_hex'] as String?) ?? '').trim();
      final bool validHex =
          raw.isNotEmpty &&
          raw.length.isEven &&
          RegExp(r'^[0-9a-fA-F]+$').hasMatch(raw);
      if (!validHex) {
        return <String, Object?>{
          'ok': false,
          'error': 'delta_hex must be valid non-empty hexadecimal',
        };
      }
    }
    final List<CollaborationComment> comments =
        widget.controller.visibleComments;
    final int resolved = comments.where((c) => c.resolved).length;
    return <String, Object?>{
      'ok': true,
      'peer_id': 1,
      'branch_name': _activeBranch,
      'open_count': comments.length - resolved,
      'resolved_count': resolved,
      'snapshot_bytes': 64 + comments.length * 24,
      'snapshot_hex': '6c6f726f3130',
      'delta_bytes': 16,
      'delta_hex': '6c6f726f64656c7461',
      'comments': comments
          .map(
            (c) => <String, Object?>{
              'id': c.id,
              'timeline_ms': c.timelineMs,
              'author': c.author,
              'body': c.body,
              'resolved': c.resolved,
              'branch_name': _activeBranch,
            },
          )
          .toList(growable: false),
    };
  }

  void _syncBranchSnapshot() {
    final List<Map<String, Object?>> seedComments = widget
        .controller
        .visibleComments
        .map(
          (CollaborationComment c) => <String, Object?>{
            'timeline_ms': c.timelineMs,
            'author': c.author,
            'body': c.body,
            'branch_name': _activeBranch,
          },
        )
        .toList(growable: false);

    final Map<String, Object?> resp = _invoke(<String, Object?>{
      'action': 'snapshot',
      'branch_name': _activeBranch,
      'add_comments': seedComments,
    });
    _applyResponse(resp, successLabel: 'Synced branch $_activeBranch');
  }

  void _mergeDelta() {
    final String rawDelta = _deltaCtrl.text.trim();
    final Map<String, Object?> req = <String, Object?>{
      'action': 'merge_delta',
      'branch_name': _activeBranch,
      'delta_hex': rawDelta,
      if (_snapshotHex.isNotEmpty) 'snapshot_hex': _snapshotHex,
    };
    final Map<String, Object?> resp = _invoke(req);
    _applyResponse(resp, successLabel: 'Merged Loro 1.0 binary delta');
    if (resp['ok'] == true) {
      _deltaCtrl.clear();
    }
  }

  void _applyResponse(
    Map<String, Object?> resp, {
    required String successLabel,
  }) {
    if (!mounted) return;
    if (resp['ok'] != true) {
      setState(() {
        _isError = true;
        _statusMessage =
            (resp['error'] as String?) ?? 'Loro CRDT operation rejected';
      });
      return;
    }
    setState(() {
      _isError = false;
      _activeBranch = (resp['branch_name'] as String?) ?? _activeBranch;
      _snapshotHex = (resp['snapshot_hex'] as String?) ?? _snapshotHex;
      _lastDeltaHex = (resp['delta_hex'] as String?) ?? _lastDeltaHex;
      _snapshotBytes = (resp['snapshot_bytes'] as int?) ?? 0;
      _crdtOpenCount = (resp['open_count'] as int?) ?? 0;
      _crdtResolvedCount = (resp['resolved_count'] as int?) ?? 0;
      _peerLabel = 'peer:${resp['peer_id'] ?? 'local'}';
      _statusMessage = successLabel;
    });
  }

  @override
  Widget build(BuildContext context) {
    final bool isMicro = widget.isMicro;
    final double pad = isMicro ? 6 : 12;

    return Card(
      key: const Key('loro_review_branch_card'),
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
                  isMicro ? 'Loro 1.0' : 'Loro 1.0 Live Review Branch',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    fontSize: isMicro ? 10.5 : 13,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                StudioStatusBadge(
                  key: const Key('loro_engine_badge'),
                  label: _nativeBacked ? 'CRDT FFI' : 'CRDT Local',
                  color: const Color(0xFF1B8A5A),
                  isMicro: isMicro,
                ),
                StudioStatusBadge(
                  key: const Key('loro_counts_badge'),
                  label: '$_crdtOpenCount open · $_crdtResolvedCount done',
                  color: const Color(0xFF1A73E8),
                  isMicro: isMicro,
                ),
              ],
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 4,
              children: <Widget>[
                for (final String branch in _branches)
                  ChoiceChip(
                    key: Key('loro_branch_${branch.replaceAll('/', '_')}'),
                    label: Text(
                      branch,
                      style: TextStyle(fontSize: isMicro ? 9 : 11),
                    ),
                    selected: _activeBranch == branch,
                    onSelected: (_) {
                      _activeBranch = branch;
                      _snapshotHex = '';
                      _syncBranchSnapshot();
                    },
                  ),
              ],
            ),
            const SizedBox(height: 6),
            Text(
              '$_peerLabel · $_snapshotBytes B · $_statusMessage',
              key: const Key('loro_status_msg'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                fontSize: isMicro ? 9 : 11,
                color: _isError ? const Color(0xFFD93025) : null,
              ),
            ),
            const SizedBox(height: 6),
            TextField(
              key: const Key('loro_delta_hex_field'),
              controller: _deltaCtrl,
              style: TextStyle(fontSize: isMicro ? 9.5 : 11.5),
              decoration: const InputDecoration(
                labelText: 'Peer .loro delta hex',
                isDense: true,
              ),
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                FilledButton(
                  key: const Key('loro_sync_comments_btn'),
                  onPressed: _syncBranchSnapshot,
                  child: Text(isMicro ? 'Sync' : 'Sync CRDT'),
                ),
                OutlinedButton(
                  key: const Key('loro_merge_delta_btn'),
                  onPressed: _mergeDelta,
                  child: Text(isMicro ? 'Merge' : 'Merge Delta'),
                ),
                OutlinedButton(
                  key: const Key('loro_copy_snapshot_btn'),
                  onPressed: _snapshotHex.isEmpty
                      ? null
                      : () => Clipboard.setData(
                          ClipboardData(text: _snapshotHex),
                        ),
                  child: Text(isMicro ? 'Copy' : 'Copy Snapshot'),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
