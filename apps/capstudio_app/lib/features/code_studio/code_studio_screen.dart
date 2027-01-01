// SPDX-License-Identifier: Apache-2.0

import 'package:material_ui/material_ui.dart';

import 'code_preview_painter.dart';
import 'code_studio_controller.dart';

/// Adaptive Live Code-to-Video Editor & Instant Scrub Preview screen.
///
/// Supports `120x240dp` micro-screens through `3840x2160dp` 4K desktops with zero
/// `RenderFlex` overflow, instant scrub preview (`RepaintBoundary`), and 1-click AI
/// code-edit Undo/Redo.
class CodeStudioScreen extends StatefulWidget {
  /// Creates the Live Code-to-Video studio workspace screen.
  const CodeStudioScreen({super.key, this.controller});

  /// Optional external controller for state inspection and testing.
  final CodeStudioController? controller;

  @override
  State<CodeStudioScreen> createState() => _CodeStudioScreenState();
}

class _CodeStudioScreenState extends State<CodeStudioScreen> {
  late final CodeStudioController _controller;
  late final bool _ownsController;
  late final TextEditingController _textController;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? CodeStudioController();
    _textController = TextEditingController(text: _controller.sourceCode);
    _controller.addListener(_syncTextFromController);
  }

  @override
  void dispose() {
    _controller.removeListener(_syncTextFromController);
    _textController.dispose();
    if (_ownsController) {
      _controller.dispose();
    }
    super.dispose();
  }

  void _syncTextFromController() {
    if (_textController.text != _controller.sourceCode) {
      _textController.value = TextEditingValue(
        text: _controller.sourceCode,
        selection: TextSelection.collapsed(
          offset: _controller.sourceCode.length,
        ),
      );
    }
  }

  void _triggerSampleAiEdit() {
    final String updated =
        '${_controller.sourceCode}\n  wgsl_effect("vignette_glow", intensity: 0.35);';
    _controller.applyAiCodeEdit(
      label: 'AI: Add WGSL vignette glow',
      nextSource: updated,
    );
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: SafeArea(
        child: ListenableBuilder(
          listenable: _controller,
          builder: (BuildContext context, Widget? _) {
            return LayoutBuilder(
              builder: (BuildContext context, BoxConstraints constraints) {
                final bool isMicro = constraints.maxWidth < 260;
                final bool isWide = constraints.maxWidth >= 900;
                final double pad = isMicro ? 6 : 16;

                if (isWide) {
                  return Padding(
                    padding: EdgeInsets.all(pad),
                    child: Row(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: <Widget>[
                        Expanded(
                          flex: 5,
                          child: SingleChildScrollView(
                            child: _buildPreviewPane(context, isMicro: false),
                          ),
                        ),
                        const SizedBox(width: 16),
                        Expanded(
                          flex: 5,
                          child: SingleChildScrollView(
                            child: _buildEditorPane(context, isMicro: false),
                          ),
                        ),
                      ],
                    ),
                  );
                }

                return SingleChildScrollView(
                  padding: EdgeInsets.all(pad),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      _buildPreviewPane(context, isMicro: isMicro),
                      SizedBox(height: isMicro ? 8 : 14),
                      _buildEditorPane(context, isMicro: isMicro),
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

  Widget _buildPreviewPane(BuildContext context, {required bool isMicro}) {
    final ColorScheme colors = Theme.of(context).colorScheme;
    final int lineCount = _controller.sourceCode.split('\n').length;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Text(
          'Code-to-Video Studio',
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: isMicro
              ? Theme.of(context).textTheme.titleSmall
              : Theme.of(context).textTheme.titleLarge,
        ),
        const SizedBox(height: 6),
        RepaintBoundary(
          key: const Key('code_studio_preview_canvas'),
          child: SizedBox(
            height: isMicro ? 64 : 180,
            child: CustomPaint(
              painter: CodeStudioPreviewPainter(
                progress: _controller.progress,
                springValue: _controller.previewSpringValue(),
                lineCount: lineCount,
                accentColor: colors.primary,
                surfaceColor: colors.surfaceContainerHighest,
              ),
              child: const SizedBox.expand(),
            ),
          ),
        ),
        const SizedBox(height: 6),
        Text(
          'Frame ${_controller.currentFrame} / ${_controller.totalFrames}',
          key: const Key('code_studio_frame_label'),
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: Theme.of(context).textTheme.labelMedium,
        ),
        Semantics(
          label: 'Timeline frame scrubber',
          child: Slider(
            key: const Key('code_studio_scrub_slider'),
            min: 0,
            max: _controller.totalFrames.toDouble(),
            value: _controller.currentFrame.toDouble(),
            semanticFormatterCallback: (double v) => 'Frame ${v.round()} of ${_controller.totalFrames}',
            onChanged: (double value) => _controller.scrubToFrame(value.round()),
          ),
        ),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: <Widget>[
            FilledButton.tonal(
              key: const Key('code_studio_play_button'),
              onPressed: _controller.togglePlayback,
              child: Text(_controller.isPlaying ? 'Pause' : 'Play'),
            ),
            for (final String preset in const <String>[
              'Kinetic Type',
              'Animated Chart',
              'Stickman Rig',
            ])
              ChoiceChip(
                label: Text(preset),
                selected: _controller.selectedPreset == preset,
                onSelected: (_) => _controller.selectPreset(preset),
              ),
          ],
        ),
      ],
    );
  }

  Widget _buildEditorPane(BuildContext context, {required bool isMicro}) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: <Widget>[
            FilledButton(
              key: const Key('code_studio_ai_edit_button'),
              onPressed: _triggerSampleAiEdit,
              child: const Text('AI Edit'),
            ),
            OutlinedButton(
              key: const Key('code_studio_undo_ai_button'),
              onPressed: _controller.hasAiUndoAvailable
                  ? _controller.undoLastAiEdit
                  : null,
              child: const Text('Undo AI'),
            ),
            OutlinedButton(
              key: const Key('code_studio_redo_button'),
              onPressed: _controller.canRedo ? _controller.redo : null,
              child: const Text('Redo'),
            ),
          ],
        ),
        const SizedBox(height: 8),
        TextField(
          key: const Key('code_studio_editor_field'),
          controller: _textController,
          maxLines: isMicro ? 3 : 8,
          style: TextStyle(
            fontFamily: 'monospace',
            fontSize: isMicro ? 10 : 13,
          ),
          decoration: const InputDecoration(
            border: OutlineInputBorder(),
            labelText: 'Scene Code',
          ),
          onChanged: _controller.applyManualEdit,
        ),
      ],
    );
  }
}
