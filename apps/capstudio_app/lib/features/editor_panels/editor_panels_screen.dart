// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import 'editor_panels_controller.dart';
import 'editor_panels_widgets.dart';

/// Responsive zero-overflow Editor Panels screen (`120x240` to `3840x2160`)
/// switching between B-Roll & Stock, Transitions/Zoom, Hook Title, and WGSL FX.
class EditorPanelsScreen extends StatefulWidget {
  /// Creates an [EditorPanelsScreen].
  const EditorPanelsScreen({super.key, this.controller});

  /// Optional external controller for state inspection and testing.
  final EditorPanelsController? controller;

  @override
  State<EditorPanelsScreen> createState() => _EditorPanelsScreenState();
}

class _EditorPanelsScreenState extends State<EditorPanelsScreen> {
  late final EditorPanelsController _controller;
  late final bool _ownsController;
  late final TextEditingController _stockSearchController;
  late final TextEditingController _hookTextController;
  late final TextEditingController _hookBadgeController;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? EditorPanelsController();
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

  @override
  void dispose() {
    _stockSearchController.dispose();
    _hookTextController.dispose();
    _hookBadgeController.dispose();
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
            selected: _controller.activeTab == tab,
            visualDensity: VisualDensity.compact,
            onSelected: (_) => _controller.selectTab(tab),
          ),
      ],
    );
  }

  Widget _buildActiveTabBody({
    required bool isMicro,
    required bool isWide,
    required double gap,
  }) {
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
        if (isWide) {
          return Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              Expanded(child: transitionsCard),
              SizedBox(width: gap),
              Expanded(child: zoomsCard),
            ],
          );
        }
        return Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[transitionsCard, SizedBox(height: gap), zoomsCard],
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
