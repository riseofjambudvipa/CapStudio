// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import 'denoise_depth_panel.dart';
import 'diarization_bgm_broll_panel.dart';
import 'editor_panels_controller.dart';
import 'editor_panels_sfx_anims.dart';
import 'editor_panels_widgets.dart';
import 'viral_clipper_panel.dart';

/// Responsive zero-overflow Editor Panels screen (`120x240` to `3840x2160`)
/// switching between B-Roll & Stock, Transitions/Zoom, Hook Title, WGSL FX,
/// Speakers/BGM, Viral Clipper, and Denoise & Depth WGSL.
class EditorPanelsScreen extends StatefulWidget {
  /// Creates an [EditorPanelsScreen].
  const EditorPanelsScreen({
    super.key,
    this.controller,
    this.diarizationController,
    this.engineService,
  });

  /// Optional external controller for state inspection and testing.
  final EditorPanelsController? controller;

  /// Optional external controller for Speaker Diarization, BGM & Magnetic B-Roll.
  final DiarizationBgmBrollController? diarizationController;

  /// Optional live Rust FFI engine forwarded to on-device AI panels.
  final CapStudioEngineService? engineService;

  @override
  State<EditorPanelsScreen> createState() => _EditorPanelsScreenState();
}

class _EditorPanelsScreenState extends State<EditorPanelsScreen> {
  late final EditorPanelsController _controller;
  late final bool _ownsController;
  late final DiarizationBgmBrollController _diarizationController;
  late final bool _ownsDiarizationController;
  late final TextEditingController _stockSearchController;
  late final TextEditingController _hookTextController;
  late final TextEditingController _hookBadgeController;
  late EditorPanelTab _lastControllerTab;
  bool _showSpeakersBgm = false;
  bool _showViralClipper = false;
  bool _showDenoiseDepth = false;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? EditorPanelsController();
    _lastControllerTab = _controller.activeTab;
    _controller.addListener(_onControllerChanged);
    _ownsDiarizationController = widget.diarizationController == null;
    _diarizationController =
        widget.diarizationController ??
        DiarizationBgmBrollController(engineService: widget.engineService);
    _stockSearchController = TextEditingController(
      text: _controller.stockSearchQuery,
    );
    _hookTextController = TextEditingController(
      text: _controller.hookTitle.text,
    );
    _hookBadgeController = TextEditingController(
      text: _controller.hookTitle.badge,
    );
  }

  void _onControllerChanged() {
    if (_controller.activeTab != _lastControllerTab) {
      _lastControllerTab = _controller.activeTab;
      if ((_showSpeakersBgm || _showViralClipper || _showDenoiseDepth) &&
          mounted) {
        setState(() {
          _showSpeakersBgm = false;
          _showViralClipper = false;
          _showDenoiseDepth = false;
        });
      }
    }
  }

  @override
  void dispose() {
    _controller.removeListener(_onControllerChanged);
    _stockSearchController.dispose();
    _hookTextController.dispose();
    _hookBadgeController.dispose();
    if (_ownsDiarizationController) _diarizationController.dispose();
    if (_ownsController) _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final TextTheme text = Theme.of(context).textTheme;
    return Scaffold(
      body: SafeArea(
        child: ListenableBuilder(
          listenable: _controller,
          builder: (BuildContext context, Widget? _) {
            return LayoutBuilder(
              builder: (BuildContext context, BoxConstraints constraints) {
                final bool isMicro = constraints.maxWidth < 260;
                final bool isWide = constraints.maxWidth >= 960;
                final double pad = isMicro ? 4 : 16;
                final double gap = isMicro ? 6 : 12;

                return SingleChildScrollView(
                  padding: EdgeInsets.all(pad),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      Text(
                        'Editor Panels',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: isMicro ? text.titleSmall : text.titleLarge,
                      ),
                      SizedBox(height: gap),
                      _buildTabBar(isMicro: isMicro),
                      SizedBox(height: gap),
                      _buildActiveTabBody(
                        isMicro: isMicro,
                        isWide: isWide,
                        gap: gap,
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

  Widget _buildTabBar({required bool isMicro}) {
    return Wrap(
      spacing: isMicro ? 4 : 8,
      runSpacing: isMicro ? 4 : 6,
      children: <Widget>[
        for (final EditorPanelTab tab in EditorPanelTab.values)
          ChoiceChip(
            key: Key('editor_panel_tab_${tab.name}'),
            label: Text(isMicro ? tab.shortLabel : tab.label),
            selected: !_showSpeakersBgm &&
                !_showViralClipper &&
                !_showDenoiseDepth &&
                _controller.activeTab == tab,
            visualDensity: VisualDensity.compact,
            onSelected: (_) {
              setState(() {
                _showSpeakersBgm = false;
                _showViralClipper = false;
                _showDenoiseDepth = false;
              });
              _controller.selectTab(tab);
            },
          ),
        ChoiceChip(
          key: const Key('editor_panel_tab_speakersBgm'),
          label: Text(isMicro ? 'BGM' : 'Speakers & BGM'),
          selected: _showSpeakersBgm,
          visualDensity: VisualDensity.compact,
          onSelected: (_) => setState(() {
            _showSpeakersBgm = true;
            _showViralClipper = false;
            _showDenoiseDepth = false;
          }),
        ),
        ChoiceChip(
          key: const Key('editor_panel_tab_viralClipper'),
          label: Text(isMicro ? 'Clips' : 'Viral Clipper'),
          selected: _showViralClipper,
          visualDensity: VisualDensity.compact,
          onSelected: (_) => setState(() {
            _showViralClipper = true;
            _showSpeakersBgm = false;
            _showDenoiseDepth = false;
          }),
        ),
        ChoiceChip(
          key: const Key('editor_panel_tab_denoiseDepth'),
          label: Text(isMicro ? 'Denoise' : 'Denoise & Depth'),
          selected: _showDenoiseDepth,
          visualDensity: VisualDensity.compact,
          onSelected: (_) => setState(() {
            _showDenoiseDepth = true;
            _showSpeakersBgm = false;
            _showViralClipper = false;
          }),
        ),
      ],
    );
  }

  Widget _buildActiveTabBody({
    required bool isMicro,
    required bool isWide,
    required double gap,
  }) {
    if (_showSpeakersBgm) {
      return DiarizationBgmBrollPanel(
        key: const Key('editor_panels_diarization_bgm_broll'),
        controller: _diarizationController,
      );
    }
    if (_showViralClipper) {
      return ViralClipperPanel(
        key: const Key('editor_panels_viral_clipper'),
        engineService: widget.engineService,
      );
    }
    if (_showDenoiseDepth) {
      return DenoiseDepthPanel(
        key: const Key('editor_panels_denoise_depth'),
        engineService: widget.engineService,
      );
    }

    switch (_controller.activeTab) {
      case EditorPanelTab.bRoll:
        final Widget timelineCard = BRollTimelineCard(
          controller: _controller,
          isMicro: isMicro,
        );
        final Widget stockCard = StockMediaPickerCard(
          controller: _controller,
          searchController: _stockSearchController,
          isMicro: isMicro,
        );
        if (isWide) {
          return Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Expanded(flex: 5, child: timelineCard),
              SizedBox(width: gap),
              Expanded(flex: 5, child: stockCard),
            ],
          );
        }
        return Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[timelineCard, SizedBox(height: gap), stockCard],
        );

      case EditorPanelTab.transitionsZoom:
        final Widget transitionsCard = TransitionsGalleryCard(
          controller: _controller,
          isMicro: isMicro,
        );
        final Widget zoomsCard = CameraZoomGalleryCard(
          controller: _controller,
          isMicro: isMicro,
        );
        final Widget quickFxCard = QuickAnimationsSfxCard(
          controller: _controller,
          isMicro: isMicro,
        );
        if (isWide) {
          return Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  Expanded(child: transitionsCard),
                  SizedBox(width: gap),
                  Expanded(child: zoomsCard),
                ],
              ),
              SizedBox(height: gap),
              quickFxCard,
            ],
          );
        }
        return Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            transitionsCard,
            SizedBox(height: gap),
            zoomsCard,
            SizedBox(height: gap),
            quickFxCard,
          ],
        );

      case EditorPanelTab.hookTitle:
        return HookTitleEditorCard(
          controller: _controller,
          textController: _hookTextController,
          badgeController: _hookBadgeController,
          isMicro: isMicro,
        );

      case EditorPanelTab.wgslEffects:
        return WgslEffectsCard(controller: _controller, isMicro: isMicro);
    }
  }
}
