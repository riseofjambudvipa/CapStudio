// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../../core/theme/studio_glass.dart';
import 'api_integrations_sections.dart';
import 'mcp_catalog_models.dart';

/// Clean-room local offline API & MCP Integrations Hub screen.
///
/// Displays a locally generated API key, copyable MCP client configs,
/// the 16-tool MCP catalog, and 8 automation workflow recipes without
/// automatically binding sockets or starting HTTP servers.
class ApiIntegrationsScreen extends StatefulWidget {
  const ApiIntegrationsScreen({super.key, this.onClose});

  final VoidCallback? onClose;

  @override
  State<ApiIntegrationsScreen> createState() => _ApiIntegrationsScreenState();
}

class _ApiIntegrationsScreenState extends State<ApiIntegrationsScreen> {
  late String _apiKey;
  bool _obscureKey = true;
  int _selectedClientTab = 0;

  @override
  void initState() {
    super.initState();
    _apiKey = generateLocalApiKey();
  }

  String get _displayKey {
    if (!_obscureKey) return _apiKey;
    final int visibleTail = _apiKey.length > 8 ? 4 : 0;
    final String suffix = visibleTail > 0
        ? _apiKey.substring(_apiKey.length - visibleTail)
        : '';
    return 'cap_••••••••••••••••$suffix';
  }

  Future<void> _copyToClipboard(String value, String label) async {
    await Clipboard.setData(ClipboardData(text: value));
    if (!mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text('$label copied to clipboard'),
        duration: const Duration(seconds: 2),
      ),
    );
  }

  void _regenerateKey() {
    setState(() {
      _apiKey = generateLocalApiKey();
    });
  }

  @override
  Widget build(BuildContext context) {
    final double screenWidth = MediaQuery.sizeOf(context).width;
    final double horizontalPadding = screenWidth < 240 ? 8 : 18;

    return Scaffold(
      key: const Key('api_integrations_screen'),
      backgroundColor: StudioTokens.bgCanvas,
      body: SafeArea(
        child: SingleChildScrollView(
          padding: EdgeInsets.symmetric(
            horizontal: horizontalPadding,
            vertical: 14,
          ),
          child: Center(
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 1200),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: <Widget>[
                  _buildHeader(),
                  const SizedBox(height: 14),
                  _buildApiKeyCard(),
                  const SizedBox(height: 14),
                  McpClientConfigCard(
                    apiKey: _apiKey,
                    displayApiKey: _obscureKey ? _displayKey : _apiKey,
                    selectedTabIndex: _selectedClientTab,
                    onTabChanged: (int idx) {
                      setState(() => _selectedClientTab = idx);
                    },
                    onCopy: (String snippet) {
                      _copyToClipboard(snippet, kMcpClientTabs[_selectedClientTab]);
                    },
                  ),
                  const SizedBox(height: 18),
                  const McpToolCatalogGrid(),
                  const SizedBox(height: 18),
                  const WorkflowRecipesGrid(),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildHeader() {
    return Wrap(
      spacing: 10,
      runSpacing: 8,
      alignment: WrapAlignment.spaceBetween,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: <Widget>[
        Wrap(
          spacing: 8,
          runSpacing: 6,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: <Widget>[
            if (widget.onClose != null)
              IconButton(
                onPressed: widget.onClose,
                tooltip: 'Back',
                icon: const Icon(
                  Icons.arrow_back_rounded,
                  color: StudioTokens.textPrimary,
                ),
              ),
            const Text(
              'API & MCP Integrations',
              style: TextStyle(
                color: StudioTokens.textPrimary,
                fontSize: 19,
                fontWeight: FontWeight.w700,
              ),
            ),
          ],
        ),
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
          decoration: BoxDecoration(
            color: StudioTokens.cardElevated,
            borderRadius: BorderRadius.circular(999),
            border: Border.all(
              color: StudioTokens.accentMint.withValues(alpha: 0.45),
            ),
          ),
          child: Wrap(
            spacing: 6,
            runSpacing: 2,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: <Widget>[
              Container(
                width: 7,
                height: 7,
                decoration: const BoxDecoration(
                  color: StudioTokens.accentMint,
                  shape: BoxShape.circle,
                ),
              ),
              const Text(
                '127.0.0.1:56214 · Local Offline',
                style: TextStyle(
                  color: StudioTokens.textSecondary,
                  fontSize: 11.5,
                  fontWeight: FontWeight.w500,
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }

  Widget _buildApiKeyCard() {
    return Container(
      key: const Key('mcp_api_key_card'),
      width: double.infinity,
      padding: const EdgeInsets.all(14),
      decoration: StudioTokens.glassBox(
        radius: 16,
        borderColor: StudioTokens.borderAccent.withValues(alpha: 0.45),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: <Widget>[
          const Text(
            'Local API Key',
            style: TextStyle(
              color: StudioTokens.textPrimary,
              fontSize: 15,
              fontWeight: FontWeight.w600,
            ),
          ),
          const SizedBox(height: 4),
          const Text(
            'Used by local MCP clients when authenticating to $kDefaultMcpEndpoint.',
            style: TextStyle(
              color: StudioTokens.textMuted,
              fontSize: 12,
            ),
          ),
          const SizedBox(height: 10),
          Container(
            width: double.infinity,
            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
            decoration: BoxDecoration(
              color: StudioTokens.bgStage,
              borderRadius: BorderRadius.circular(10),
              border: Border.all(color: StudioTokens.borderGlass),
            ),
            child: SelectableText(
              _displayKey,
              style: const TextStyle(
                color: StudioTokens.textPrimary,
                fontFamily: 'monospace',
                fontSize: 12.5,
              ),
            ),
          ),
          const SizedBox(height: 10),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: <Widget>[
              OutlinedButton.icon(
                onPressed: () {
                  setState(() => _obscureKey = !_obscureKey);
                },
                icon: Icon(
                  _obscureKey
                      ? Icons.visibility_rounded
                      : Icons.visibility_off_rounded,
                  size: 16,
                ),
                label: Text(_obscureKey ? 'Show' : 'Hide'),
                style: OutlinedButton.styleFrom(
                  foregroundColor: StudioTokens.textSecondary,
                  side: const BorderSide(color: StudioTokens.borderGlass),
                ),
              ),
              OutlinedButton.icon(
                onPressed: () => _copyToClipboard(_apiKey, 'API key'),
                icon: const Icon(Icons.copy_rounded, size: 16),
                label: const Text('Copy'),
                style: OutlinedButton.styleFrom(
                  foregroundColor: StudioTokens.accentAmber,
                  side: const BorderSide(color: StudioTokens.borderAccent),
                ),
              ),
              OutlinedButton.icon(
                key: const Key('mcp_regenerate_key_btn'),
                onPressed: _regenerateKey,
                icon: const Icon(Icons.refresh_rounded, size: 16),
                label: const Text('Regenerate'),
                style: OutlinedButton.styleFrom(
                  foregroundColor: StudioTokens.textPrimary,
                  side: const BorderSide(color: StudioTokens.borderSpecular),
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }
}
