// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/material.dart';
import '../../../app/theme.dart';

/// Category of social and media content tools.
enum ContentToolCategory {
  youtube,
  instagram,
  tiktok,
  general,
}

/// A specific tool definition providing 16 native creator content tools.
class ContentToolItem {
  final String id;
  final String title;
  final String description;
  final ContentToolCategory category;
  final IconData icon;
  final Color accentColor;
  final List<String> bulletPoints;
  final String inputLabel;
  final String inputPlaceholder;
  final String actionButtonLabel;
  final bool isDownloader;
  final bool isConverter;
  final bool isGenerator;
  final bool isTranscriber;

  ContentToolItem({
    required this.id,
    required this.title,
    required this.description,
    required this.category,
    required this.icon,
    required this.accentColor,
    required this.bulletPoints,
    required this.inputLabel,
    required this.inputPlaceholder,
    required this.actionButtonLabel,
    this.isDownloader = false,
    this.isConverter = false,
    this.isGenerator = false,
    this.isTranscriber = false,
  });
}

/// Catalog containing all 16 professional content tools matching live studio specs.
class ContentToolsCatalog {
  static List<ContentToolItem> get allTools => [
    // --- YOUTUBE TOOLS (6) ---
    ContentToolItem(
      id: 'yt_downloader',
      title: 'YouTube Downloader',
      description: 'Download and edit YouTube videos with professional tools',
      category: ContentToolCategory.youtube,
      icon: Icons.video_library_rounded,
      accentColor: AppTheme.accentOrange,
      bulletPoints: [
        'Download videos up to 8K',
        'Add professional captions',
        'Edit and enhance content',
      ],
      inputLabel: 'YouTube Video URL',
      inputPlaceholder: 'https://www.youtube.com/watch?v=...',
      actionButtonLabel: 'Download & Open in Editor',
      isDownloader: true,
    ),
    ContentToolItem(
      id: 'yt_mp3_converter',
      title: 'YouTube MP3 Converter',
      description: 'Convert and download YouTube videos to high quality MP3',
      category: ContentToolCategory.youtube,
      icon: Icons.music_note_rounded,
      accentColor: AppTheme.accentCyan,
      bulletPoints: [
        'High quality audio conversion',
        'Fast MP3 downloads',
        'No quality loss',
      ],
      inputLabel: 'YouTube Video URL or Audio Path',
      inputPlaceholder: 'https://www.youtube.com/watch?v=...',
      actionButtonLabel: 'Convert to MP3',
      isConverter: true,
    ),
    ContentToolItem(
      id: 'yt_name_generator',
      title: 'YouTube Name Generator',
      description: 'Create the perfect channel name that reflects your content and style',
      category: ContentToolCategory.youtube,
      icon: Icons.badge_outlined,
      accentColor: AppTheme.accentPink,
      bulletPoints: [
        'Memorable and unique name ideas',
        'Reflective of your content niche',
        'Brand-friendly suggestions',
      ],
      inputLabel: 'Channel Niche / Topic',
      inputPlaceholder: 'e.g., Tech Reviews, Fitness Coaching, True Crime...',
      actionButtonLabel: 'Generate Names',
      isGenerator: true,
    ),
    ContentToolItem(
      id: 'yt_hashtag_generator',
      title: 'YouTube Hashtag Generator',
      description: 'Generate relevant hashtags for your YouTube videos',
      category: ContentToolCategory.youtube,
      icon: Icons.tag_rounded,
      accentColor: AppTheme.accentLime,
      bulletPoints: [
        'AI-powered suggestions',
        'Trending hashtags',
        'Niche-specific options',
      ],
      inputLabel: 'Video Title or Topic',
      inputPlaceholder: 'e.g., How to Edit Viral Shorts in 60 Seconds',
      actionButtonLabel: 'Generate Hashtags',
      isGenerator: true,
    ),
    ContentToolItem(
      id: 'yt_title_generator',
      title: 'YouTube Title Generator',
      description: 'Create engaging titles that drive clicks and views',
      category: ContentToolCategory.youtube,
      icon: Icons.title_rounded,
      accentColor: AppTheme.accentOrange,
      bulletPoints: [
        'SEO-optimized titles',
        'Attention-grabbing suggestions',
        'Customizable options',
      ],
      inputLabel: 'Video Content Summary',
      inputPlaceholder: 'e.g., Guide on investing for beginners in 2026',
      actionButtonLabel: 'Generate Viral Titles',
      isGenerator: true,
    ),
    ContentToolItem(
      id: 'yt_desc_generator',
      title: 'YouTube Description Generator',
      description: 'Create SEO-optimized descriptions that rank better',
      category: ContentToolCategory.youtube,
      icon: Icons.description_outlined,
      accentColor: AppTheme.accentGreen,
      bulletPoints: [
        'Keyword-rich descriptions',
        'Engaging call-to-action',
        'YouTube best practices',
      ],
      inputLabel: 'Video Key Points & Links',
      inputPlaceholder: 'e.g., 3 tips to boost productivity, link to template',
      actionButtonLabel: 'Generate Description',
      isGenerator: true,
    ),

    // --- INSTAGRAM TOOLS (5) ---
    ContentToolItem(
      id: 'ig_downloader',
      title: 'Instagram Downloader',
      description: 'Download photos, videos, and stories from Instagram',
      category: ContentToolCategory.instagram,
      icon: Icons.camera_alt_outlined,
      accentColor: AppTheme.accentPink,
      bulletPoints: [
        'Download photos and videos',
        'Save Instagram stories',
        'Batch download support',
      ],
      inputLabel: 'Instagram Reel or Post URL',
      inputPlaceholder: 'https://www.instagram.com/reel/...',
      actionButtonLabel: 'Download Media',
      isDownloader: true,
    ),
    ContentToolItem(
      id: 'ig_hashtag_generator',
      title: 'Instagram Hashtag Generator',
      description: 'Generate effective hashtags for better post reach',
      category: ContentToolCategory.instagram,
      icon: Icons.tag_rounded,
      accentColor: AppTheme.accentOrange,
      bulletPoints: [
        'Trending hashtags',
        'Niche-specific suggestions',
        'Engagement boosting',
      ],
      inputLabel: 'Post Theme or Aesthetic',
      inputPlaceholder: 'e.g., Street photography in Tokyo at night',
      actionButtonLabel: 'Generate Hashtags',
      isGenerator: true,
    ),
    ContentToolItem(
      id: 'ig_username_generator',
      title: 'Instagram Username Generator',
      description: 'Find the perfect username for your Instagram account',
      category: ContentToolCategory.instagram,
      icon: Icons.person_outline_rounded,
      accentColor: AppTheme.accentCyan,
      bulletPoints: [
        'Creative suggestions',
        'Brand-aligned options',
        'Easy to remember',
      ],
      inputLabel: 'Your Brand or Topic',
      inputPlaceholder: 'e.g., Artisan Coffee Roasters',
      actionButtonLabel: 'Generate Usernames',
      isGenerator: true,
    ),
    ContentToolItem(
      id: 'ig_caption_generator',
      title: 'Instagram Caption Generator',
      description: 'Create engaging captions that boost your post engagement',
      category: ContentToolCategory.instagram,
      icon: Icons.chat_bubble_outline_rounded,
      accentColor: AppTheme.accentLime,
      bulletPoints: [
        'AI-powered caption suggestions',
        'Engagement-optimized content',
        'Professional formatting',
      ],
      inputLabel: 'Post Details or Mood',
      inputPlaceholder: 'e.g., Behind the scenes of launching our new product',
      actionButtonLabel: 'Generate Captions',
      isGenerator: true,
    ),
    ContentToolItem(
      id: 'ig_funny_caption_generator',
      title: 'Funny Instagram Caption Generator',
      description: 'Create witty, humorous captions that make your followers laugh',
      category: ContentToolCategory.instagram,
      icon: Icons.sentiment_very_satisfied_rounded,
      accentColor: AppTheme.accentOrange,
      bulletPoints: [
        'Witty and engaging humor',
        'Multiple humor styles',
        'Context-aware suggestions',
      ],
      inputLabel: 'Funny Context or Blunder',
      inputPlaceholder: 'e.g., Tried baking sourdough for the first time',
      actionButtonLabel: 'Generate Funny Captions',
      isGenerator: true,
    ),

    // --- TIKTOK TOOLS (4) ---
    ContentToolItem(
      id: 'tt_downloader',
      title: 'TikTok Downloader',
      description: 'Download TikTok videos without watermark',
      category: ContentToolCategory.tiktok,
      icon: Icons.music_video_rounded,
      accentColor: AppTheme.accentCyan,
      bulletPoints: [
        'Watermark-free downloads',
        'High-quality video support',
        'Batch download capability',
      ],
      inputLabel: 'TikTok Video URL',
      inputPlaceholder: 'https://www.tiktok.com/@user/video/...',
      actionButtonLabel: 'Download Without Watermark',
      isDownloader: true,
    ),
    ContentToolItem(
      id: 'tt_hashtag_generator',
      title: 'TikTok Hashtag Generator',
      description: 'Get trending TikTok hashtags for better visibility',
      category: ContentToolCategory.tiktok,
      icon: Icons.trending_up_rounded,
      accentColor: AppTheme.accentLime,
      bulletPoints: [
        'Trending hashtags',
        'Niche-specific suggestions',
        'Viral potential boost',
      ],
      inputLabel: 'Video Hook or Category',
      inputPlaceholder: 'e.g., Life hacks you wish you knew earlier',
      actionButtonLabel: 'Generate FYP Hashtags',
      isGenerator: true,
    ),
    ContentToolItem(
      id: 'tt_caption_generator',
      title: 'TikTok Caption Generator',
      description: 'Create engaging captions that get more views',
      category: ContentToolCategory.tiktok,
      icon: Icons.subtitles_outlined,
      accentColor: AppTheme.accentPink,
      bulletPoints: [
        'Attention-grabbing text',
        'Emoji suggestions',
        'Trend-aligned content',
      ],
      inputLabel: 'What happens in the video?',
      inputPlaceholder: 'e.g., Coding an entire app in 10 minutes',
      actionButtonLabel: 'Generate TikTok Caption',
      isGenerator: true,
    ),
    ContentToolItem(
      id: 'tt_name_generator',
      title: 'TikTok Name Generator',
      description: 'Create a memorable TikTok username that stands out',
      category: ContentToolCategory.tiktok,
      icon: Icons.alternate_email_rounded,
      accentColor: AppTheme.accentOrange,
      bulletPoints: [
        'Unique, on-trend username ideas',
        'Reflect your content style',
        'Easy to spell and recall',
      ],
      inputLabel: 'Content Vibe & Style',
      inputPlaceholder: 'e.g., Cyberpunk gaming streamer',
      actionButtonLabel: 'Generate TikTok Names',
      isGenerator: true,
    ),

    // --- GENERAL TOOLS (1) ---
    ContentToolItem(
      id: 'general_transcription',
      title: 'Transcription Tool',
      description: 'Convert audio and video to text with AI-powered accuracy',
      category: ContentToolCategory.general,
      icon: Icons.record_voice_over_rounded,
      accentColor: AppTheme.accentGreen,
      bulletPoints: [
        'Multiple output formats',
        'Support for 100+ languages',
        'High accuracy transcription',
      ],
      inputLabel: 'Video or Audio File Path',
      inputPlaceholder: 'Select or drag local video / audio file',
      actionButtonLabel: 'Transcribe with Whisper',
      isTranscriber: true,
    ),
  ];
}
