// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

/// Definition of an MCP tool exposed by CapStudio to AI agents (Claude, Cursor, Windsurf, Antigravity).
class McpToolDefinition {
  final String name;
  final String description;
  final Map<String, String> parameters;

  const McpToolDefinition({
    required this.name,
    required this.description,
    required this.parameters,
  });
}

/// Catalog of all Model Context Protocol (MCP) tools supported by CapStudio.
class McpServerConfig {
  static const String serverName = 'capstudio';
  static const int defaultPort = 56214;

  static const List<McpToolDefinition> exposedTools = [
    McpToolDefinition(
      name: 'create_project',
      description: 'Import a local video, transcribe audio with offline Whisper STT, and create a new CapStudio project.',
      parameters: {
        'video_path': 'Absolute path to the video file on disk',
        'name': 'Optional title for the project',
        'language': 'Optional Whisper language code (e.g. en, es, fr, de, hi, ja)',
        'template_id': 'Optional style preset (e.g. cap_popular_1, cap_floatingNeonBox)',
      },
    ),
    McpToolDefinition(
      name: 'list_projects',
      description: 'List all video projects in the local Isar database with durations and creation dates.',
      parameters: {
        'limit': 'Maximum number of projects to return (default 20)',
      },
    ),
    McpToolDefinition(
      name: 'get_transcript',
      description: 'Get frame-accurate word timestamps, text, and speaker labels for a project.',
      parameters: {
        'project_id': 'Unique UUID of the project',
      },
    ),
    McpToolDefinition(
      name: 'detect_viral_hooks',
      description: 'Analyze podcast or long-form video transcript with ViralHookDetector to find high-CTR short clips.',
      parameters: {
        'project_id': 'Unique UUID of the project',
        'target_duration_seconds': 'Target duration for clips (30, 60, 90)',
      },
    ),
    McpToolDefinition(
      name: 'translate_captions',
      description: 'Translate all subtitles to target language while preserving frame-accurate word-level timestamps.',
      parameters: {
        'project_id': 'Unique UUID of the project',
        'target_language_code': 'ISO code (e.g. es, fr, de, hi, zh, ar)',
      },
    ),
    McpToolDefinition(
      name: 'apply_style_template',
      description: 'Apply high-converting viral font, stroke, tri-color highlight, and animation styles.',
      parameters: {
        'project_id': 'Unique UUID of the project',
        'template_id': 'cap_popular_1 | cap_floatingNeonBox | cap_boldStatement | cap_standard',
      },
    ),
    McpToolDefinition(
      name: 'export_video',
      description: 'Render final video with burned animated captions, custom B-rolls, and hardware encoding.',
      parameters: {
        'project_id': 'Unique UUID of the project',
        'output_path': 'Destination file path for exported video',
        'resolution': '1080p | 4k | original',
        'burn_subtitles': 'Whether to burn animated ASS captions into video (default true)',
      },
    ),
    McpToolDefinition(
      name: 'get_b_roll_cues',
      description: 'Analyze transcript words and detect visual B-roll opportunities with timestamps, keywords, and search topics.',
      parameters: {
        'project_id': 'Unique UUID of the project',
      },
    ),
    McpToolDefinition(
      name: 'attach_b_roll',
      description: 'Attach a B-roll video or still image cutaway or split/PiP overlay to a project timeline.',
      parameters: {
        'project_id': 'Unique UUID of the project',
        'media_path': 'Absolute path to the video or image on disk',
        'start_time': 'Start timestamp in seconds (default 0.0)',
        'end_time': 'End timestamp in seconds (default start + 3.0)',
        'layout': 'fullscreen | split_35_65 | split_50_50 | pip (default fullscreen)',
        'pip_position': 'top_right | top_left | bottom_right | bottom_left',
      },
    ),
    McpToolDefinition(
      name: 'list_b_rolls',
      description: 'List all attached B-roll video and image overlays for a project.',
      parameters: {
        'project_id': 'Unique UUID of the project',
      },
    ),
    McpToolDefinition(
      name: 'apply_color_grade',
      description: 'Adjust video brightness, contrast, saturation, and warmth for export and studio preview.',
      parameters: {
        'project_id': 'Unique UUID of the project',
        'brightness': 'Brightness multiplier (0.0 to 2.0, default 1.0)',
        'contrast': 'Contrast multiplier (0.0 to 2.0, default 1.0)',
        'saturation': 'Saturation multiplier (0.0 to 2.0, default 1.0)',
        'temperature': 'Color temperature multiplier (0.0 to 2.0, default 1.0)',
      },
    ),
  ];

  static String getClaudeCommand(String apiKey) {
    return 'claude mcp add --transport http $serverName http://127.0.0.1:$defaultPort/mcp \\\n  --header "Authorization: Bearer $apiKey"';
  }

  static String getCursorJsonConfig(String apiKey) {
    return '''{
  "mcpServers": {
    "capstudio": {
      "url": "http://127.0.0.1:$defaultPort/mcp",
      "headers": {
        "Authorization": "Bearer $apiKey"
      }
    }
  }
}''';
  }

  static String getClaudeDesktopJsonConfig(String apiKey) {
    return '''{
  "mcpServers": {
    "capstudio": {
      "command": "dart",
      "args": ["run", "bin/mcp_server.dart"],
      "env": {
        "CAPSTUDIO_API_KEY": "$apiKey"
      }
    }
  }
}''';
  }
}
