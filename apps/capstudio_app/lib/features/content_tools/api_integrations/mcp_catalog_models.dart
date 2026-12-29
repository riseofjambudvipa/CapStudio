// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:math';

/// Default loopback endpoint for the local offline CapStudio MCP server.
const String kDefaultMcpEndpoint = 'http://127.0.0.1:56214/mcp';

/// Specification for a single CapStudio MCP tool exposed to local clients.
class McpToolSpec {
  const McpToolSpec({required this.name, required this.description, required this.parameters});
  final String name;
  final String description;
  final List<String> parameters;
}

/// Specification for a pre-built automation workflow recipe.
class WorkflowRecipeSpec {
  const WorkflowRecipeSpec({
    required this.id,
    required this.title,
    required this.pipeline,
    required this.category,
    required this.accentHex,
  });
  final String id;
  final String title;
  final String pipeline;
  final String category;
  final int accentHex;
}

/// Catalog of 16 local CapStudio MCP tools.
const List<McpToolSpec> kMcpCatalogTools = <McpToolSpec>[
  McpToolSpec(
    name: 'create_project',
    description: 'Initialize a new local editing project from source media.',
    parameters: <String>['title', 'mediaPath', 'aspectRatio'],
  ),
  McpToolSpec(
    name: 'list_projects',
    description: 'List local CapStudio projects with status metadata.',
    parameters: <String>['limit', 'filter'],
  ),
  McpToolSpec(
    name: 'get_transcript',
    description: 'Return timestamped speech transcript for a project timeline.',
    parameters: <String>['projectId', 'language'],
  ),
  McpToolSpec(
    name: 'detect_viral_hooks',
    description: 'Rank high-retention opening segments in long-form footage.',
    parameters: <String>['projectId', 'maxHooks'],
  ),
  McpToolSpec(
    name: 'translate_captions',
    description: 'Translate timeline captions into a target locale.',
    parameters: <String>['projectId', 'targetLocale'],
  ),
  McpToolSpec(
    name: 'apply_style_template',
    description: 'Apply a caption, framing, and motion preset to a project.',
    parameters: <String>['projectId', 'templateId'],
  ),
  McpToolSpec(
    name: 'export_video',
    description: 'Render the final timeline to a local video file.',
    parameters: <String>['projectId', 'preset', 'outputPath'],
  ),
  McpToolSpec(
    name: 'get_b_roll_cues',
    description: 'Suggest cut points where supplemental B-roll fits best.',
    parameters: <String>['projectId', 'density'],
  ),
  McpToolSpec(
    name: 'attach_b_roll',
    description: 'Insert a B-roll clip onto the overlay track at a cue time.',
    parameters: <String>['projectId', 'assetId', 'startMs'],
  ),
  McpToolSpec(
    name: 'list_b_rolls',
    description: 'Search indexed local B-roll assets by keyword or tag.',
    parameters: <String>['query', 'limit'],
  ),
  McpToolSpec(
    name: 'apply_color_grade',
    description: 'Apply a LUT or color grade profile across video clips.',
    parameters: <String>['projectId', 'gradeId', 'intensity'],
  ),
  McpToolSpec(
    name: 'auto_apply_magic_emojis',
    description: 'Place expressive emojis synced with caption keywords.',
    parameters: <String>['projectId', 'style'],
  ),
  McpToolSpec(
    name: 'auto_apply_magic_sfx',
    description: 'Layer subtle transition and emphasis SFX on key beats.',
    parameters: <String>['projectId', 'volumeDb'],
  ),
  McpToolSpec(
    name: 'remove_filler_words',
    description: 'Trim pauses and filler words using transcript alignment.',
    parameters: <String>['projectId', 'thresholdMs'],
  ),
  McpToolSpec(
    name: 'detect_speakers',
    description: 'Diarize active speakers to drive multi-cam reframing.',
    parameters: <String>['projectId', 'minSpeakers'],
  ),
  McpToolSpec(
    name: 'generate_chapters',
    description: 'Build timestamped chapter markers from topic transitions.',
    parameters: <String>['projectId', 'maxChapters'],
  ),
];

/// Pre-built automation recipes linking external triggers to CapStudio.
const List<WorkflowRecipeSpec> kWorkflowRecipes = <WorkflowRecipeSpec>[
  WorkflowRecipeSpec(id: 'drive_youtube', title: 'Drive to YouTube', pipeline: 'Google Drive -> CapStudio -> YouTube', category: 'Publishing', accentHex: 0xFFF97316),
  WorkflowRecipeSpec(id: 'tiktok_shorts', title: 'TikTok Auto-Shorts', pipeline: 'Long Video -> Viral Hooks -> TikTok', category: 'Social', accentHex: 0xFFF472B6),
  WorkflowRecipeSpec(id: 'instagram_reels', title: 'Instagram Reels Pack', pipeline: 'Clip -> Magic Emojis -> Instagram', category: 'Social', accentHex: 0xFFA78BFA),
  WorkflowRecipeSpec(id: 'linkedin_clips', title: 'LinkedIn Thought Clips', pipeline: 'Webinar -> Captions -> LinkedIn', category: 'Publishing', accentHex: 0xFF3B82F6),
  WorkflowRecipeSpec(id: 'ai_avatar', title: 'AI Avatar Pipeline', pipeline: 'AI Avatar -> CapStudio -> Export', category: 'Automation', accentHex: 0xFF34D399),
  WorkflowRecipeSpec(id: 'folder_watcher', title: 'Local Folder Watcher', pipeline: 'Watch Folder -> Trim Fillers -> Draft', category: 'Local', accentHex: 0xFFFB923C),
  WorkflowRecipeSpec(id: 'podcast_clipper', title: 'Podcast Clipper', pipeline: 'Audio/Video -> Speakers -> Chapters', category: 'Repurposing', accentHex: 0xFF38BDF8),
  WorkflowRecipeSpec(id: 'custom_webhook', title: 'Custom Webhook', pipeline: 'Webhook POST -> MCP Tool -> Render', category: 'Developer', accentHex: 0xFFFACC15),
];

/// Generates a cryptographically secure local API key for MCP client auth.
String generateLocalApiKey({int byteLength = 24}) {
  final Random rng = Random.secure();
  final List<int> bytes = List<int>.generate(byteLength, (_) => rng.nextInt(256));
  return 'cap_${base64UrlEncode(bytes).replaceAll('=', '')}';
}

String _encodeMcpJson(String keyName, Map<String, Object> serverConfig) =>
    const JsonEncoder.withIndent('  ').convert(<String, Object>{
      'mcpServers': <String, Object>{keyName: serverConfig},
    });

/// Builds the Claude CLI registration command snippet.
String buildClaudeCliSnippet(String apiKey, {String endpoint = kDefaultMcpEndpoint}) =>
    'claude mcp add --transport http capstudio $endpoint '
    '--header "Authorization: Bearer $apiKey"';

/// Builds the Claude Desktop MCP server JSON configuration snippet.
String buildClaudeDesktopJson(String apiKey, {String endpoint = kDefaultMcpEndpoint}) =>
    _encodeMcpJson('capstudio', <String, Object>{
      'url': endpoint,
      'headers': <String, String>{'Authorization': 'Bearer $apiKey'},
    });

/// Builds the Cursor MCP JSON configuration snippet.
String buildCursorJson(String apiKey, {String endpoint = kDefaultMcpEndpoint}) =>
    _encodeMcpJson('capstudio-local', <String, Object>{
      'type': 'http',
      'url': endpoint,
      'headers': <String, String>{'Authorization': 'Bearer $apiKey'},
    });

/// Builds the Antigravity MCP JSON configuration snippet.
String buildAntigravityJson(String apiKey, {String endpoint = kDefaultMcpEndpoint}) =>
    _encodeMcpJson('capstudio', <String, Object>{
      'serverUrl': endpoint,
      'headers': <String, String>{'Authorization': 'Bearer $apiKey'},
    });
