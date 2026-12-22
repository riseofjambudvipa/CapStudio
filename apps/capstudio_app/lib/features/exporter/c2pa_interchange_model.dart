// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

export 'c2pa_interchange_generator.dart';

/// Supported Pro NLE timeline interchange formats.
enum NleInterchangeFormat {
  otio('otio', 'OpenTimelineIO (.otio)', 'OTIO', '.otio', 'application/json'),
  fcpxml111('fcpxml_1_11', 'Final Cut Pro (.fcpxml 1.11)', 'FCPXML', '.fcpxml', 'application/xml');

  const NleInterchangeFormat(this.id, this.label, this.microLabel, this.extension, this.mimeType);

  final String id;
  final String label;
  final String microLabel;
  final String extension;
  final String mimeType;
}

/// Supported SMPTE broadcast and cinema timebases.
enum SmpteTimebase {
  fps23976('23.976', '23.976', '23.98', 24000 / 1001, 24000, 1001, false),
  fps24('24', '24', '24', 24.0, 24, 1, false),
  fps2997df('29.97_df', '29.97 DF', '29.97DF', 30000 / 1001, 30000, 1001, true),
  fps30('30', '30', '30', 30.0, 30, 1, false),
  fps60('60', '60', '60', 60.0, 60, 1, false);

  const SmpteTimebase(
    this.id, this.label, this.microLabel, this.rate, this.numerator, this.denominator, this.dropFrame,
  );

  final String id;
  final String label;
  final String microLabel;
  final double rate;
  final int numerator;
  final int denominator;
  final bool dropFrame;

  /// FCPXML rational frame duration string (e.g. `1001/30000s`, `1/24s`).
  String get fcpxmlFrameDuration => '$denominator/${numerator}s';

  /// FCPXML timecode format attribute (`DF` or `NDF`).
  String get fcpxmlTcFormat => dropFrame ? 'DF' : 'NDF';

  /// Looks up a [SmpteTimebase] by canonical ID or display label; returns `null` if invalid.
  static SmpteTimebase? tryParse(String raw) {
    final String normalized = raw.trim().toLowerCase();
    for (final SmpteTimebase tb in SmpteTimebase.values) {
      if (tb.id.toLowerCase() == normalized || tb.label.toLowerCase() == normalized) return tb;
    }
    return null;
  }
}

/// Portable timeline clip descriptor referencing a relative media path.
class InterchangeClipSpec {
  const InterchangeClipSpec({
    required this.id,
    required this.name,
    required this.mediaRelativePath,
    required this.startSeconds,
    required this.durationSeconds,
  });

  final String id;
  final String name;
  final String mediaRelativePath;
  final double startSeconds;
  final double durationSeconds;
}

/// Immutable configuration for C2PA 2.5 Content Credentials and Pro NLE interchange.
class C2paInterchangeConfig {
  const C2paInterchangeConfig({
    this.c2paEnabled = true,
    this.containsSyntheticMedia = false,
    this.creatorName = 'CapStudio Creator',
    this.projectTitle = 'CapStudio Launch Reel',
    this.interchangeFormat = NleInterchangeFormat.otio,
    this.timebase = SmpteTimebase.fps24,
    this.durationSeconds = 60.0,
    this.width = 1920,
    this.height = 1080,
    this.outputFilename = 'capstudio_timeline.otio',
    this.clips = const <InterchangeClipSpec>[],
  });

  final bool c2paEnabled;
  final bool containsSyntheticMedia;
  final String creatorName;
  final String projectTitle;
  final NleInterchangeFormat interchangeFormat;
  final SmpteTimebase timebase;
  final double durationSeconds;
  final int width;
  final int height;
  final String outputFilename;
  final List<InterchangeClipSpec> clips;

  C2paInterchangeConfig copyWith({
    bool? c2paEnabled,
    bool? containsSyntheticMedia,
    String? creatorName,
    String? projectTitle,
    NleInterchangeFormat? interchangeFormat,
    SmpteTimebase? timebase,
    double? durationSeconds,
    int? width,
    int? height,
    String? outputFilename,
    List<InterchangeClipSpec>? clips,
  }) {
    return C2paInterchangeConfig(
      c2paEnabled: c2paEnabled ?? this.c2paEnabled,
      containsSyntheticMedia: containsSyntheticMedia ?? this.containsSyntheticMedia,
      creatorName: creatorName ?? this.creatorName,
      projectTitle: projectTitle ?? this.projectTitle,
      interchangeFormat: interchangeFormat ?? this.interchangeFormat,
      timebase: timebase ?? this.timebase,
      durationSeconds: durationSeconds ?? this.durationSeconds,
      width: width ?? this.width,
      height: height ?? this.height,
      outputFilename: outputFilename ?? this.outputFilename,
      clips: clips ?? this.clips,
    );
  }
}

/// Result of fail-closed validation for C2PA & NLE interchange configuration.
class C2paValidationResult {
  const C2paValidationResult({required this.isValid, required this.errors, required this.summary});

  final bool isValid;
  final List<String> errors;
  final String summary;
}

/// Generated Pro NLE interchange artifact paired with optional C2PA 2.5 manifest.
class C2paInterchangeArtifact {
  const C2paInterchangeArtifact({
    required this.isValid,
    required this.errors,
    required this.format,
    required this.timebase,
    required this.summary,
    required this.clipCount,
    required this.frameCount,
    this.payload,
    this.c2paClaimJson,
  });

  final bool isValid;
  final List<String> errors;
  final NleInterchangeFormat format;
  final SmpteTimebase timebase;
  final String summary;
  final int clipCount;
  final int frameCount;
  final String? payload;
  final String? c2paClaimJson;
}

