// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';
import '../../../../app/theme.dart';
import '../../../../core/audio/audio_service.dart';
import '../../../../core/settings/settings_service.dart';
import '../../data/local_mcp_server_service.dart';
import '../../domain/mcp_server_config.dart';

/// Full screen API & Integrations hub for CapStudio local automation & MCP:
/// - Model Context Protocol (MCP) server configuration for Claude, Cursor, Windsurf, Antigravity
/// - Local offline API Key generation & token management
/// - Webhook & automation recipes and popular creator workflows
class ApiIntegrationsScreen extends StatefulWidget {
  const ApiIntegrationsScreen({super.key});

  @override
  State<ApiIntegrationsScreen> createState() => _ApiIntegrationsScreenState();
}

class _ApiIntegrationsScreenState extends State<ApiIntegrationsScreen> {
  String _apiKey = 'capstudio_live_9f82bc71e4a05d6e';
  bool _showSecret = false;
  int _selectedClientTab = 0; // 0: Claude CLI, 1: Claude Desktop, 2: Cursor, 3: Antigravity

  @override
  void initState() {
    super.initState();
    if (SettingsService.instance.isInitialized) {
      _apiKey = SettingsService.instance.mcpApiKey;
    }
    LocalMcpServerService.instance.startServer().then((_) {
      if (mounted) setState(() {});
    });
  }

  final List<Map<String, dynamic>> _popularWorkflows = [
    {
      'title': 'When a video is added to my Drive folder, create a project. Once ready upload to Google Drive.',
      'apps': ['Google Drive', 'CapStudio', 'Google Drive'],
      'integration': 'via n8n',
      'accent': AppTheme.accentOrange,
    },
    {
      'title': 'Generate an AI avatar clip and auto-transcribe & style in CapStudio.',
      'apps': ['AI Avatar', 'CapStudio'],
      'integration': 'via Workflow',
      'accent': AppTheme.accentCyan,
    },
    {
      'title': 'When a video is added to my Drive folder, create a project and auto-export to YouTube & Drive.',
      'apps': ['Google Drive', 'CapStudio', 'YouTube'],
      'integration': 'via n8n',
      'accent': AppTheme.accentRed,
    },
    {
      'title': 'Auto-detect viral short hooks and upload ready-to-post clips to TikTok & Google Drive.',
      'apps': ['Google Drive', 'CapStudio', 'TikTok'],
      'integration': 'via n8n',
      'accent': AppTheme.accentPink,
    },
    {
      'title': 'When a vertical Reel is rendered, auto-publish to Instagram & save archive to Google Drive.',
      'apps': ['Google Drive', 'CapStudio', 'Instagram'],
      'integration': 'via n8n',
      'accent': AppTheme.accentLime,
    },
    {
      'title': 'When podcast episode finishes, auto-create project and distribute summary to LinkedIn.',
      'apps': ['Google Drive', 'CapStudio', 'LinkedIn'],
      'integration': 'via n8n',
      'accent': AppTheme.accentCyan,
    },
    {
      'title': 'Local Folder Watcher: Auto-ingest dropped raw footage and burn viral animated captions.',
      'apps': ['Local Folder', 'Whisper STT', 'Export'],
      'integration': 'Built-in',
      'accent': AppTheme.accentGreen,
    },
    {
      'title': 'Create custom Webhook trigger from scratch with REST endpoints.',
      'apps': ['Webhook', 'CapStudio'],
      'integration': 'via Webhook',
      'accent': AppTheme.accentOrange,
    },
  ];

  void _showMcpQuickstartDialog() {
    final port = LocalMcpServerService.instance.isRunning
        ? LocalMcpServerService.instance.port
        : McpServerConfig.defaultPort;
    final endpointUrl = 'http://127.0.0.1:$port/mcp';
    final isRunning = LocalMcpServerService.instance.isRunning;

    showDialog<void>(
      context: context,
      builder: (ctx) => AlertDialog(
        backgroundColor: AppTheme.cardBgElevated,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(14),
          side: BorderSide(color: AppTheme.borderGlass),
        ),
        title: Row(
          children: [
            Icon(Icons.power_rounded, size: 20, color: AppTheme.accentOrange),
            const SizedBox(width: 8),
            Text(
              'Local MCP Server Setup',
              style: TextStyle(fontSize: 15, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
            ),
          ],
        ),
        content: SizedBox(
          width: 440,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                isRunning
                    ? 'Server status: Running locally on $endpointUrl'
                    : 'Server status: Configured for $endpointUrl (start CapStudio desktop to accept requests)',
                style: TextStyle(
                  fontSize: 12,
                  fontWeight: FontWeight.w600,
                  color: isRunning ? AppTheme.accentGreen : AppTheme.accentOrange,
                ),
              ),
              const SizedBox(height: 12),
              Text(
                '1. Ensure CapStudio is running.\n'
                '2. Point your MCP client (Claude, Cursor, Windsurf, or Antigravity) at $endpointUrl.\n'
                '3. Pass Authorization: Bearer <your API key> in client configuration.',
                style: TextStyle(fontSize: 12, color: AppTheme.secondaryText, height: 1.5),
              ),
              const SizedBox(height: 12),
              Container(
                width: double.infinity,
                padding: const EdgeInsets.all(10),
                decoration: BoxDecoration(
                  color: AppTheme.background,
                  borderRadius: BorderRadius.circular(8),
                  border: Border.all(color: AppTheme.borderGlass),
                ),
                child: SelectableText(
                  McpServerConfig.getClaudeCommand(_apiKey),
                  style: TextStyle(fontFamily: 'monospace', fontSize: 11, color: AppTheme.primaryText),
                ),
              ),
            ],
          ),
        ),
        actions: [
          TextButton(
            onPressed: () {
              _copy(endpointUrl, 'Copied MCP Endpoint URL!');
            },
            child: Text('Copy Endpoint', style: TextStyle(color: AppTheme.accentOrange)),
          ),
          ElevatedButton(
            onPressed: () {
              _copy(McpServerConfig.getClaudeCommand(_apiKey), 'Copied CLI Setup Command!');
              Navigator.pop(ctx);
            },
            style: ElevatedButton.styleFrom(
              backgroundColor: AppTheme.accentOrange,
              foregroundColor: AppTheme.onAccentText,
            ),
            child: const Text('Copy Setup Command'),
          ),
        ],
      ),
    );
  }

  void _copy(String text, String message) {
    Clipboard.setData(ClipboardData(text: text));
    AudioService.instance.playSfx('pop', 0.4);
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text(message),
        behavior: SnackBarBehavior.floating,
        duration: const Duration(seconds: 2),
      ),
    );
  }

  void _generateNewApiKey() {
    AudioService.instance.playSfx('click', 0.4);
    final now = DateTime.now().millisecondsSinceEpoch.toRadixString(16);
    final nextKey = 'capstudio_live_${now}0f4b';
    setState(() {
      _apiKey = nextKey;
    });
    if (SettingsService.instance.isInitialized) {
      SettingsService.instance.setMcpApiKey(nextKey);
    }
    ScaffoldMessenger.of(context).showSnackBar(
      const SnackBar(
        content: Text('Generated fresh CapStudio API Key!'),
        behavior: SnackBarBehavior.floating,
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: AppTheme.background,
      body: SafeArea(
        child: Column(
          children: [
            _buildTopAppBar(context),
            Expanded(
              child: SingleChildScrollView(
                padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 20),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    _buildMcpHeroBanner(),
                    const SizedBox(height: 20),
                    _buildUsageSection(),
                    const SizedBox(height: 20),
                    _buildApiKeySection(),
                    const SizedBox(height: 20),
                    _buildAgentClientConnectingSection(),
                    const SizedBox(height: 24),
                    _buildMcpToolsCatalogSection(),
                    const SizedBox(height: 28),
                    _buildPopularWorkflowsSection(),
                    const SizedBox(height: 32),
                  ],
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildTopAppBar(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 14),
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated,
        border: Border(bottom: BorderSide(color: AppTheme.borderGlass)),
      ),
      child: Row(
        children: [
          IconButton(
            icon: Icon(Icons.arrow_back_rounded, size: 20, color: AppTheme.primaryText),
            tooltip: 'Back to Studio',
            onPressed: () {
              if (GoRouter.of(context).canPop()) {
                GoRouter.of(context).pop();
              } else {
                GoRouter.of(context).go('/');
              }
            },
          ),
          const SizedBox(width: 8),
          Icon(Icons.hub_rounded, size: 20, color: AppTheme.accentOrange),
          const SizedBox(width: 10),
          Text(
            'API & Integrations',
            style: TextStyle(fontSize: 16, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
          ),
          const Spacer(),
          OutlinedButton.icon(
            onPressed: _showMcpQuickstartDialog,
            icon: Icon(Icons.menu_book_rounded, size: 14, color: AppTheme.secondaryText),
            label: Text('Quickstart', style: TextStyle(fontSize: 11.5, color: AppTheme.secondaryText)),
            style: OutlinedButton.styleFrom(
              side: BorderSide(color: AppTheme.borderGlass),
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildMcpHeroBanner() {
    return Container(
      padding: const EdgeInsets.all(20),
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated,
        borderRadius: BorderRadius.circular(14),
        border: Border.all(color: AppTheme.borderGlass),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Container(
            width: 44,
            height: 44,
            decoration: BoxDecoration(
              color: AppTheme.accentOrange.withValues(alpha: 0.15),
              borderRadius: BorderRadius.circular(10),
            ),
            child: Icon(Icons.power_rounded, size: 24, color: AppTheme.accentOrange),
          ),
          const SizedBox(width: 16),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                      decoration: BoxDecoration(
                        color: AppTheme.accentOrange.withValues(alpha: 0.18),
                        borderRadius: BorderRadius.circular(4),
                      ),
                      child: Text(
                        'MODEL CONTEXT PROTOCOL',
                        style: TextStyle(
                          fontSize: 9.5,
                          fontWeight: FontWeight.w900,
                          letterSpacing: 1.0,
                          color: AppTheme.accentOrange,
                        ),
                      ),
                    ),
                    const SizedBox(width: 8),
                    Text(
                      'AI Agent Automation',
                      style: TextStyle(fontSize: 11, color: AppTheme.mutedText),
                    ),
                  ],
                ),
                const SizedBox(height: 6),
                Text(
                  'Connect your AI agent in one click',
                  style: TextStyle(fontSize: 16, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
                ),
                const SizedBox(height: 4),
                Text(
                  'Plug Claude, Cursor, Windsurf, or Antigravity into CapStudio with the MCP server and let your agent create projects, transcribe, and burn captions automatically.',
                  style: TextStyle(fontSize: 12, color: AppTheme.secondaryText, height: 1.4),
                ),
                const SizedBox(height: 12),
                Row(
                  children: [
                    ElevatedButton.icon(
                      onPressed: _showMcpQuickstartDialog,
                      icon: const Icon(Icons.play_circle_outline_rounded, size: 14),
                      label: const Text('See how to use it', style: TextStyle(fontSize: 11.5, fontWeight: FontWeight.bold)),
                      style: ElevatedButton.styleFrom(
                        backgroundColor: AppTheme.accentOrange,
                        foregroundColor: AppTheme.onAccentText,
                        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                      ),
                    ),
                    const SizedBox(width: 10),
                    OutlinedButton.icon(
                      onPressed: () {
                        final port = LocalMcpServerService.instance.isRunning
                            ? LocalMcpServerService.instance.port
                            : McpServerConfig.defaultPort;
                        _copy(
                          'http://127.0.0.1:$port/mcp',
                          'Copied Local MCP Endpoint URL!',
                        );
                      },
                      icon: const Icon(Icons.link_rounded, size: 13),
                      label: const Text('Copy MCP Endpoint', style: TextStyle(fontSize: 11.5)),
                      style: OutlinedButton.styleFrom(
                        foregroundColor: AppTheme.primaryText,
                        side: BorderSide(color: AppTheme.borderGlass),
                        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                      ),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildUsageSection() {
    return Container(
      padding: const EdgeInsets.all(18),
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated,
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: AppTheme.borderGlass),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'Compute & Quota',
                style: TextStyle(fontSize: 14, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
              ),
              Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Icon(Icons.all_inclusive_rounded, size: 16, color: AppTheme.accentGreen),
                  const SizedBox(width: 4),
                  Text(
                    '100% Free & Unlimited',
                    style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: AppTheme.accentGreen),
                  ),
                ],
              ),
            ],
          ),
          const SizedBox(height: 8),
          ClipRRect(
            borderRadius: BorderRadius.circular(4),
            child: LinearProgressIndicator(
              value: 1.0,
              minHeight: 6,
              backgroundColor: AppTheme.surfaceDim,
              valueColor: AlwaysStoppedAnimation(AppTheme.accentGreen),
            ),
          ),
          const SizedBox(height: 8),
          Text(
            'CapStudio runs entirely on your local hardware. Whisper transcription, PyAnnote diarization, and FFmpeg renders are unlimited with zero paywalls, zero tokens, and zero subscriptions.',
            style: TextStyle(fontSize: 11, color: AppTheme.mutedText, height: 1.3),
          ),
          const SizedBox(height: 14),
          Divider(height: 1, color: AppTheme.dividerColor),
          const SizedBox(height: 12),
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                'Privacy & Processing',
                style: TextStyle(fontSize: 12, fontWeight: FontWeight.w600, color: AppTheme.primaryText),
              ),
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                decoration: BoxDecoration(
                  color: AppTheme.background,
                  borderRadius: BorderRadius.circular(6),
                  border: Border.all(color: AppTheme.borderGlass),
                ),
                child: Row(
                  children: [
                    Text('100% Local / Offline', style: TextStyle(fontSize: 10.5, color: AppTheme.secondaryText)),
                  ],
                ),
              ),
            ],
          ),
          const SizedBox(height: 10),
          Container(
            padding: const EdgeInsets.all(10),
            decoration: BoxDecoration(
              color: AppTheme.background,
              borderRadius: BorderRadius.circular(8),
              border: Border.all(color: AppTheme.borderGlass),
            ),
            child: Row(
              children: [
                Icon(Icons.check_circle_rounded, size: 14, color: AppTheme.accentGreen),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    'All processing stays private on this device. Unlimited renders always included.',
                    style: TextStyle(fontSize: 11, color: AppTheme.secondaryText),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildApiKeySection() {
    final masked = _showSecret
        ? _apiKey
        : '${_apiKey.substring(0, _apiKey.length < 15 ? _apiKey.length : 15)}${'•' * 18}';

    return Container(
      padding: const EdgeInsets.all(18),
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated,
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: AppTheme.borderGlass),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Text(
                'Authentication & API Key',
                style: TextStyle(fontSize: 13, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
              ),
              const Spacer(),
              TextButton.icon(
                onPressed: _generateNewApiKey,
                icon: Icon(Icons.refresh_rounded, size: 14, color: AppTheme.accentOrange),
                label: Text('Generate New Key', style: TextStyle(fontSize: 11.5, color: AppTheme.accentOrange)),
              ),
            ],
          ),
          const SizedBox(height: 8),
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
            decoration: BoxDecoration(
              color: AppTheme.background,
              borderRadius: BorderRadius.circular(8),
              border: Border.all(color: AppTheme.borderGlass),
            ),
            child: Row(
              children: [
                Icon(Icons.key_rounded, size: 16, color: AppTheme.secondaryText),
                const SizedBox(width: 10),
                Expanded(
                  child: Text(
                    'Authorization: Bearer $masked',
                    style: TextStyle(
                      fontFamily: 'monospace',
                      fontSize: 12,
                      color: AppTheme.primaryText,
                    ),
                  ),
                ),
                IconButton(
                  icon: Icon(
                    _showSecret ? Icons.visibility_off_rounded : Icons.visibility_rounded,
                    size: 16,
                    color: AppTheme.secondaryText,
                  ),
                  tooltip: _showSecret ? 'Hide secret' : 'Show secret',
                  onPressed: () => setState(() => _showSecret = !_showSecret),
                ),
                IconButton(
                  icon: Icon(Icons.copy_rounded, size: 16, color: AppTheme.accentOrange),
                  tooltip: 'Copy API Key',
                  onPressed: () => _copy(_apiKey, 'Copied API Key to clipboard!'),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildAgentClientConnectingSection() {
    String commandSnippet = '';
    if (_selectedClientTab == 0) {
      commandSnippet = McpServerConfig.getClaudeCommand(_apiKey);
    } else if (_selectedClientTab == 1) {
      commandSnippet = McpServerConfig.getClaudeDesktopJsonConfig(_apiKey);
    } else if (_selectedClientTab == 2) {
      commandSnippet = McpServerConfig.getCursorJsonConfig(_apiKey);
    } else {
      commandSnippet = 'agy mcp add capstudio http://127.0.0.1:${McpServerConfig.defaultPort}/mcp --key "$_apiKey"';
    }

    return Container(
      padding: const EdgeInsets.all(18),
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated,
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: AppTheme.borderGlass),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            'Connecting Clients',
            style: TextStyle(fontSize: 13, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
          ),
          const SizedBox(height: 10),
          Row(
            children: [
              _buildTabPill(0, 'Claude CLI'),
              const SizedBox(width: 8),
              _buildTabPill(1, 'Claude Desktop'),
              const SizedBox(width: 8),
              _buildTabPill(2, 'Cursor / Windsurf'),
              const SizedBox(width: 8),
              _buildTabPill(3, 'Antigravity (AGY)'),
            ],
          ),
          const SizedBox(height: 12),
          Container(
            padding: const EdgeInsets.all(12),
            decoration: BoxDecoration(
              color: AppTheme.background,
              borderRadius: BorderRadius.circular(8),
              border: Border.all(color: AppTheme.borderGlass),
            ),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Expanded(
                  child: SelectableText(
                    commandSnippet,
                    style: TextStyle(
                      fontFamily: 'monospace',
                      fontSize: 11.5,
                      color: AppTheme.accentLime,
                      height: 1.4,
                    ),
                  ),
                ),
                IconButton(
                  icon: Icon(Icons.copy_rounded, size: 16, color: AppTheme.accentOrange),
                  tooltip: 'Copy Command',
                  onPressed: () => _copy(commandSnippet, 'Copied MCP configuration to clipboard!'),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildTabPill(int index, String label) {
    final isSelected = _selectedClientTab == index;

    return InkWell(
      onTap: () => setState(() => _selectedClientTab = index),
      borderRadius: BorderRadius.circular(8),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
        decoration: BoxDecoration(
          color: isSelected ? AppTheme.accentOrange.withValues(alpha: 0.18) : AppTheme.background,
          borderRadius: BorderRadius.circular(8),
          border: Border.all(color: isSelected ? AppTheme.accentOrange : AppTheme.borderGlass),
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: 11,
            fontWeight: isSelected ? FontWeight.bold : FontWeight.w500,
            color: isSelected ? AppTheme.accentOrange : AppTheme.secondaryText,
          ),
        ),
      ),
    );
  }

  Widget _buildMcpToolsCatalogSection() {
    return Container(
      padding: const EdgeInsets.all(18),
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated,
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: AppTheme.borderGlass),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.terminal_rounded, size: 16, color: AppTheme.accentCyan),
              const SizedBox(width: 8),
              Text(
                'Available Agent Tools (7 Built-in)',
                style: TextStyle(fontSize: 13, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
              ),
            ],
          ),
          const SizedBox(height: 12),
          ...McpServerConfig.exposedTools.map((tool) {
            return Padding(
              padding: const EdgeInsets.only(bottom: 8),
              child: Container(
                padding: const EdgeInsets.all(10),
                decoration: BoxDecoration(
                  color: AppTheme.background,
                  borderRadius: BorderRadius.circular(8),
                  border: Border.all(color: AppTheme.borderGlass),
                ),
                child: Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                      decoration: BoxDecoration(
                        color: AppTheme.accentCyan.withValues(alpha: 0.15),
                        borderRadius: BorderRadius.circular(4),
                      ),
                      child: Text(
                        tool.name,
                        style: TextStyle(
                          fontFamily: 'monospace',
                          fontSize: 11,
                          fontWeight: FontWeight.bold,
                          color: AppTheme.accentCyan,
                        ),
                      ),
                    ),
                    const SizedBox(width: 10),
                    Expanded(
                      child: Text(
                        tool.description,
                        style: TextStyle(fontSize: 11, color: AppTheme.secondaryText),
                      ),
                    ),
                  ],
                ),
              ),
            );
          }),
        ],
      ),
    );
  }

  Widget _buildPopularWorkflowsSection() {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: [
            Text(
              'Most Popular Workflows',
              style: TextStyle(fontSize: 14, fontWeight: FontWeight.bold, color: AppTheme.primaryText),
            ),
            const Spacer(),
            Text(
              '8 Templates',
              style: TextStyle(fontSize: 11, color: AppTheme.mutedText),
            ),
          ],
        ),
        const SizedBox(height: 12),
        LayoutBuilder(
          builder: (context, constraints) {
            final int crossAxisCount = constraints.maxWidth < 700 ? 1 : 2;

            return GridView.builder(
              shrinkWrap: true,
              physics: const NeverScrollableScrollPhysics(),
              gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(
                crossAxisCount: crossAxisCount,
                childAspectRatio: 2.2,
                crossAxisSpacing: 12,
                mainAxisSpacing: 12,
              ),
              itemCount: _popularWorkflows.length,
              itemBuilder: (ctx, idx) {
                final wf = _popularWorkflows[idx];
                final apps = (wf['apps'] is List) ? (wf['apps'] as List).map((e) => e.toString()).toList() : const <String>[];
                final accent = wf['accent'] as Color;

                return Container(
                  padding: const EdgeInsets.all(14),
                  decoration: BoxDecoration(
                    color: AppTheme.cardBgElevated,
                    borderRadius: BorderRadius.circular(10),
                    border: Border.all(color: AppTheme.borderGlass),
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Row(
                        children: [
                          ...apps.map((app) {
                            return Padding(
                              padding: const EdgeInsets.only(right: 6),
                              child: Container(
                                padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
                                decoration: BoxDecoration(
                                  color: accent.withValues(alpha: 0.12),
                                  borderRadius: BorderRadius.circular(5),
                                  border: Border.all(color: accent.withValues(alpha: 0.25)),
                                ),
                                child: Text(
                                  app,
                                  style: TextStyle(fontSize: 9.5, fontWeight: FontWeight.bold, color: accent),
                                ),
                              ),
                            );
                          }),
                          const Spacer(),
                          Text(
                            wf['integration'] as String,
                            style: TextStyle(fontSize: 10, color: AppTheme.mutedText),
                          ),
                        ],
                      ),
                      const SizedBox(height: 8),
                      Expanded(
                        child: Text(
                          wf['title'] as String,
                          style: TextStyle(fontSize: 11.5, color: AppTheme.primaryText, height: 1.3),
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                        ),
                      ),
                      Row(
                        mainAxisAlignment: MainAxisAlignment.end,
                        children: [
                          InkWell(
                            onTap: () => _copy(wf['title'] as String, 'Workflow template copied to clipboard!'),
                            borderRadius: BorderRadius.circular(4),
                            child: Padding(
                              padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                              child: Row(
                                children: [
                                  Text(
                                    'Try It',
                                    style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: accent),
                                  ),
                                  const SizedBox(width: 4),
                                  Icon(Icons.arrow_forward_rounded, size: 12, color: accent),
                                ],
                              ),
                            ),
                          ),
                        ],
                      ),
                    ],
                  ),
                );
              },
            );
          },
        ),
      ],
    );
  }
}
