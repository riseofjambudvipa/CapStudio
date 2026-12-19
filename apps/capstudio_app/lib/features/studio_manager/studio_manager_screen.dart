// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../plugins/wasm_plugin_manager_screen.dart';
import 'brand_kit_proxy_fonts_panel.dart';
import 'studio_manager_controller.dart';
import 'studio_manager_views.dart';

/// Top-level tabs for `StudioManagerScreen`.
enum StudioManagerTab {
  onboarding('Onboarding', 'Setup'),
  packs('Packs', 'Packs'),
  plugins('Plugins', 'Plugins'),
  comments('Comments', 'Notes'),
  brandKit('Brand & Fonts', 'Brand'),
  wasmPlugins('WASM Sandbox', 'WASM');

  const StudioManagerTab(this.label, this.shortLabel);

  final String label;
  final String shortLabel;
}

/// Responsive zero-overflow Studio Manager hub covering Onboarding & Asset
/// Recovery, Downloadable Packs, `.vskill` Plugin Manager, Collaboration
/// Comments, Brand Kits/Proxies/Fonts, and WASM Sandbox across `120x240`..`4K`.
class StudioManagerScreen extends StatefulWidget {
  const StudioManagerScreen({
    super.key,
    this.controller,
    this.engineService,
    this.initialTab = StudioManagerTab.onboarding,
  });

  final StudioManagerController? controller;
  final CapStudioEngineService? engineService;
  final StudioManagerTab initialTab;

  @override
  State<StudioManagerScreen> createState() => _StudioManagerScreenState();
}

class _StudioManagerScreenState extends State<StudioManagerScreen> {
  late StudioManagerController _controller;
  late bool _ownsController;
  late StudioManagerTab _activeTab;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? StudioManagerController();
    _activeTab = widget.initialTab;
  }

  @override
  void dispose() {
    if (_ownsController) {
      _controller.dispose();
    }
    super.dispose();
  }

  Widget _buildActiveView(bool isMicro, double viewportHeight) {
    final double wasmHeight = math.max(180.0, viewportHeight * 0.72);
    return switch (_activeTab) {
      StudioManagerTab.onboarding => OnboardingRecoveryView(
        controller: _controller,
        isMicro: isMicro,
      ),
      StudioManagerTab.packs => DownloadablePacksView(
        controller: _controller,
        isMicro: isMicro,
      ),
      StudioManagerTab.plugins => PluginManagerView(
        controller: _controller,
        isMicro: isMicro,
      ),
      StudioManagerTab.comments => CollaborationCommentsView(
        controller: _controller,
        isMicro: isMicro,
      ),
      StudioManagerTab.brandKit => const BrandKitProxyFontsPanel(
        key: Key('studio_manager_brand_kit_panel'),
      ),
      StudioManagerTab.wasmPlugins => SizedBox(
        height: wasmHeight,
        child: WasmPluginManagerScreen(
          key: const Key('studio_manager_wasm_plugin_screen'),
          engineService: widget.engineService,
        ),
      ),
    };
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: SafeArea(
        child: ListenableBuilder(
          listenable: _controller,
          builder: (BuildContext context, _) {
            return LayoutBuilder(
              builder: (BuildContext context, BoxConstraints constraints) {
                final bool isMicro = constraints.maxWidth < 260;
                final double maxContentWidth = constraints.maxWidth >= 1400
                    ? 1200
                    : constraints.maxWidth;

                return SingleChildScrollView(
                  padding: EdgeInsets.all(isMicro ? 4 : 12),
                  child: Center(
                    child: ConstrainedBox(
                      constraints: BoxConstraints(maxWidth: maxContentWidth),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: <Widget>[
                          Wrap(
                            spacing: 6,
                            runSpacing: 4,
                            crossAxisAlignment: WrapCrossAlignment.center,
                            children: <Widget>[
                              Text(
                                isMicro ? 'Studio' : 'CapStudio Manager',
                                key: const Key('studio_manager_title'),
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: TextStyle(
                                  fontSize: isMicro ? 13 : 20,
                                  fontWeight: FontWeight.w700,
                                ),
                              ),
                              Text(
                                '${_controller.onboardingHealthScore}%',
                                key: const Key('studio_manager_header_health'),
                                style: TextStyle(
                                  fontSize: isMicro ? 10 : 12,
                                  fontWeight: FontWeight.w600,
                                ),
                              ),
                            ],
                          ),
                          SizedBox(height: isMicro ? 6 : 10),
                          Wrap(
                            spacing: isMicro ? 4 : 8,
                            runSpacing: 4,
                            children: <Widget>[
                              for (final StudioManagerTab tab
                                  in StudioManagerTab.values)
                                ChoiceChip(
                                  key: Key('studio_tab_${tab.name}'),
                                  label: Text(
                                    isMicro ? tab.shortLabel : tab.label,
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                    style: TextStyle(
                                      fontSize: isMicro ? 10 : 12,
                                    ),
                                  ),
                                  selected: _activeTab == tab,
                                  onSelected: (_) {
                                    setState(() => _activeTab = tab);
                                  },
                                ),
                            ],
                          ),
                          SizedBox(height: isMicro ? 6 : 12),
                          _buildActiveView(isMicro, constraints.maxHeight),
                        ],
                      ),
                    ),
                  ),
                );
              },
            );
          },
        ),
      ),
    );
  }
}
