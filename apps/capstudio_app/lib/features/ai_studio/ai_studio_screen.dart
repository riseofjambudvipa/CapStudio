// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'ai_studio_controller.dart';

/// Responsive AI Studio screen with OpenRouter (:free & BYOK) + Local Ollama
/// setup, dry-run diff preview card, and 1-click Undo AI Turn controls.
class AiStudioScreen extends StatefulWidget {
  const AiStudioScreen({super.key, this.controller});

  final AiStudioController? controller;

  @override
  State<AiStudioScreen> createState() => _AiStudioScreenState();
}

class _AiStudioScreenState extends State<AiStudioScreen> {
  late final AiStudioController _controller;
  late final bool _ownsController;
  late final TextEditingController _promptController;
  late final TextEditingController _byokKeyController;
  late final TextEditingController _ollamaEndpointController;
  late final TextEditingController _ollamaModelController;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? AiStudioController();
    _promptController = TextEditingController();
    _byokKeyController = TextEditingController();
    _ollamaEndpointController = TextEditingController(
      text: _controller.ollamaEndpoint,
    );
    _ollamaModelController = TextEditingController(
      text: _controller.ollamaModel,
    );
  }

  @override
  void dispose() {
    _promptController.dispose();
    _byokKeyController.dispose();
    _ollamaEndpointController.dispose();
    _ollamaModelController.dispose();
    if (_ownsController) {
      _controller.dispose();
    }
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Scaffold(
      body: SafeArea(
        child: ListenableBuilder(
          listenable: _controller,
          builder: (context, _) {
            return SingleChildScrollView(
              padding: const EdgeInsets.all(12),
              child: Center(
                child: ConstrainedBox(
                  constraints: const BoxConstraints(maxWidth: 1200),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                children: <Widget>[
                  _buildHeader(theme),
                  const SizedBox(height: 12),
                  _buildProviderSetupCard(theme),
                  const SizedBox(height: 12),
                  _buildPromptCard(theme),
                  if (_controller.validationError != null) ...<Widget>[
                    const SizedBox(height: 10),
                    _buildErrorBanner(theme, _controller.validationError!),
                  ],
                  if (_controller.statusMessage != null) ...<Widget>[
                    const SizedBox(height: 10),
                    Text(
                      _controller.statusMessage!,
                      key: const Key('ai_studio_status_text'),
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: theme.textTheme.bodySmall,
                    ),
                  ],
                  if (_controller.pendingProposal != null) ...<Widget>[
                    const SizedBox(height: 12),
                    _buildDryRunDiffCard(theme, _controller.pendingProposal!),
                  ],
                  const SizedBox(height: 12),
                  _buildHistorySection(theme),
                ],
              ),
                ),
              ),
            );
          },
        ),
      ),
    );
  }

  Widget _buildHeader(ThemeData theme) {
    return Wrap(
      alignment: WrapAlignment.spaceBetween,
      crossAxisAlignment: WrapCrossAlignment.center,
      spacing: 8,
      runSpacing: 8,
      children: <Widget>[
        Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Text(
              'AI Studio',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.titleLarge,
            ),
            Text(
              'Timeline Rev ${_controller.timelineRevision}',
              key: const Key('ai_studio_revision_text'),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.bodySmall,
            ),
          ],
        ),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: <Widget>[
            FilledButton.tonal(
              key: const Key('ai_studio_undo_btn'),
              onPressed: _controller.canUndo
                  ? _controller.undoLastAiTurn
                  : null,
              child: const Text(
                'Undo AI Turn',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
            ),
            OutlinedButton(
              key: const Key('ai_studio_redo_btn'),
              onPressed: _controller.canRedo ? _controller.redoAiTurn : null,
              child: const Text(
                'Redo',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
            ),
          ],
        ),
      ],
    );
  }

  Widget _buildProviderSetupCard(ThemeData theme) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Text(
              'AI Backend Setup',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.titleMedium,
            ),
            const SizedBox(height: 8),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: AiProviderMode.values.map((mode) {
                return ChoiceChip(
                  key: Key('ai_provider_chip_${mode.name}'),
                  label: Text(
                    mode.label,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                  selected: _controller.providerMode == mode,
                  onSelected: (_) => _controller.selectProviderMode(mode),
                );
              }).toList(),
            ),
            const SizedBox(height: 10),
            if (_controller.providerMode == AiProviderMode.openRouterFree)
              Text(
                'Zero-cost model: ${_controller.openRouterFreeModel}',
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: theme.textTheme.bodySmall,
              ),
            if (_controller.providerMode ==
                AiProviderMode.openRouterByok) ...<Widget>[
              TextField(
                key: const Key('ai_byok_key_field'),
                controller: _byokKeyController,
                obscureText: true,
                decoration: const InputDecoration(
                  labelText: 'OpenRouter API Key (BYOK)',
                  border: OutlineInputBorder(),
                  isDense: true,
                ),
                onChanged: _controller.setByokApiKey,
              ),
              const SizedBox(height: 6),
              Text(
                'Key status: ${_controller.maskedApiKey} • Model: ${_controller.openRouterByokModel}',
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: theme.textTheme.bodySmall,
              ),
            ],
            if (_controller.providerMode ==
                AiProviderMode.localOllama) ...<Widget>[
              TextField(
                key: const Key('ai_ollama_endpoint_field'),
                controller: _ollamaEndpointController,
                decoration: const InputDecoration(
                  labelText: 'Loopback Ollama URL',
                  border: OutlineInputBorder(),
                  isDense: true,
                ),
                onChanged: _controller.setOllamaEndpoint,
              ),
              const SizedBox(height: 8),
              TextField(
                key: const Key('ai_ollama_model_field'),
                controller: _ollamaModelController,
                decoration: const InputDecoration(
                  labelText: 'Local Ollama Model',
                  border: OutlineInputBorder(),
                  isDense: true,
                ),
                onChanged: _controller.setOllamaModel,
              ),
            ],
          ],
        ),
      ),
    );
  }

  Widget _buildPromptCard(ThemeData theme) {
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            TextField(
              key: const Key('ai_studio_prompt_field'),
              controller: _promptController,
              maxLines: 2,
              decoration: const InputDecoration(
                labelText: 'Describe timeline edit for dry-run diff',
                border: OutlineInputBorder(),
                isDense: true,
              ),
            ),
            const SizedBox(height: 8),
            Align(
              alignment: AlignmentDirectional.centerEnd,
              child: FilledButton(
                key: const Key('ai_studio_dry_run_btn'),
                onPressed: () =>
                    _controller.stageDryRun(_promptController.text),
                child: const Text(
                  'Preview Dry-Run Diff',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildErrorBanner(ThemeData theme, String errorText) {
    return Container(
      key: const Key('ai_studio_config_error'),
      padding: const EdgeInsets.all(10),
      decoration: BoxDecoration(
        color: theme.colorScheme.error.withValues(alpha: 0.12),
        borderRadius: BorderRadius.circular(8),
      ),
      child: Text(
        errorText,
        maxLines: 3,
        overflow: TextOverflow.ellipsis,
        style: theme.textTheme.bodySmall?.copyWith(
          color: theme.colorScheme.error,
        ),
      ),
    );
  }

  Widget _buildDryRunDiffCard(ThemeData theme, AiTurnProposal proposal) {
    return Card(
      key: const Key('ai_studio_diff_card'),
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Text(
              'Dry-Run Diff Preview (Turn #${proposal.turnId})',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.titleMedium,
            ),
            const SizedBox(height: 4),
            Text(
              '${proposal.providerMode.label} • ${proposal.modelId}',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.bodySmall,
            ),
            const SizedBox(height: 8),
            ...proposal.operations.map(
              (op) => Padding(
                padding: const EdgeInsets.only(bottom: 6),
                child: Container(
                  width: double.infinity,
                  padding: const EdgeInsets.all(8),
                  decoration: BoxDecoration(
                    color: theme.colorScheme.primary.withValues(alpha: 0.08),
                    borderRadius: BorderRadius.circular(6),
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Text(
                        '${op.op.toUpperCase()} ${op.path}',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: theme.textTheme.labelMedium,
                      ),
                      Text(
                        '${op.beforeValue} -> ${op.afterValue}',
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                        style: theme.textTheme.bodySmall,
                      ),
                    ],
                  ),
                ),
              ),
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 8,
              runSpacing: 6,
              children: <Widget>[
                FilledButton(
                  key: const Key('ai_studio_apply_btn'),
                  onPressed: _controller.applyStagedProposal,
                  child: const Text(
                    'Apply Turn',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
                OutlinedButton(
                  key: const Key('ai_studio_discard_btn'),
                  onPressed: _controller.discardStagedProposal,
                  child: const Text(
                    'Discard',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildHistorySection(ThemeData theme) {
    final turns = _controller.appliedTurns;
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Text(
              'Applied AI Turns (${turns.length})',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.titleMedium,
            ),
            const SizedBox(height: 6),
            if (turns.isEmpty)
              Text(
                'No AI turns applied yet.',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: theme.textTheme.bodySmall,
              )
            else
              ...turns.reversed.map(
                (turn) => Padding(
                  padding: const EdgeInsets.only(bottom: 4),
                  child: Text(
                    '#${turn.turnId} (rev ${turn.previousRevision}->${turn.appliedRevision}): ${turn.prompt}',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: theme.textTheme.bodySmall,
                  ),
                ),
              ),
          ],
        ),
      ),
    );
  }
}
