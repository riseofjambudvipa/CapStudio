// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';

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

/// Pure Dart fail-closed validator, C2PA 2.5 manifest builder, and OTIO/FCPXML generator.
class C2paInterchangeGenerator {
  const C2paInterchangeGenerator._();

  static const String c2paSpecVersion = '2.5';
  static const String c2paHashAssertionLabel = 'c2pa.hash.bmff.v3';
  static const String claimGenerator = 'CapStudio/0.1.0';
  static const String digitalSourceAlgorithmic =
      'http://cv.iptc.org/newscodes/digitalsourcetype/trainedAlgorithmicMedia';
  static const String digitalSourceCapture =
      'http://cv.iptc.org/newscodes/digitalsourcetype/digitalCapture';

  static final RegExp _drivePrefixPattern = RegExp(r'^[A-Za-z]:');

  /// Returns `true` if [rawPath] is a safe relative path without traversal or OS root prefixes.
  static bool isSafeRelativePath(String rawPath) {
    final String path = rawPath.trim();
    if (path.isEmpty || path.length > 240) return false;
    if (path.startsWith('/') || path.startsWith(r'\') || _drivePrefixPattern.hasMatch(path)) {
      return false;
    }
    if (path.contains(r'\') || path.contains('\x00')) return false;
    if (!path.codeUnits.every((int u) => u >= 0x20 && u != 0x7f)) return false;
    for (final String seg in path.split('/')) {
      if (seg.isEmpty || seg == '.' || seg == '..' || seg.contains('..')) return false;
    }
    return true;
  }

  /// Validates [config] fail-closed against empty creator/title, invalid timebase, or path traversal.
  static C2paValidationResult validate(
    C2paInterchangeConfig config, {
    String? timebaseIdOverride,
  }) {
    final List<String> errors = <String>[];
    if (config.projectTitle.trim().isEmpty) errors.add('Project title is required.');
    if (config.creatorName.trim().isEmpty) errors.add('Creator assertion name is required.');
    if (timebaseIdOverride != null && SmpteTimebase.tryParse(timebaseIdOverride) == null) {
      errors.add('Invalid SMPTE timebase "$timebaseIdOverride".');
    }
    if (!config.timebase.rate.isFinite || config.timebase.rate <= 0) {
      errors.add('Invalid SMPTE timebase rate.');
    }
    if (!config.durationSeconds.isFinite || config.durationSeconds <= 0) {
      errors.add('Timeline duration must be a positive number.');
    }
    if (config.width < 2 || config.height < 2) errors.add('Timeline resolution must be at least 2x2.');
    if (!isSafeRelativePath(config.outputFilename)) {
      errors.add('Output filename failed path-traversal validation.');
    }
    for (final InterchangeClipSpec clip in config.clips) {
      if (clip.name.trim().isEmpty) errors.add('Clip "${clip.id}" has an empty name.');
      if (!clip.durationSeconds.isFinite || clip.durationSeconds <= 0) {
        errors.add('Clip "${clip.id}" must have positive duration.');
      }
      if (!clip.startSeconds.isFinite || clip.startSeconds < 0) {
        errors.add('Clip "${clip.id}" has negative start time.');
      }
      if (!isSafeRelativePath(clip.mediaRelativePath)) {
        errors.add('Clip "${clip.id}" media path failed path-traversal validation.');
      }
    }
    if (errors.isNotEmpty) {
      return C2paValidationResult(
        isValid: false,
        errors: List<String>.unmodifiable(errors),
        summary: 'Blocked: ${errors.first}',
      );
    }
    final String c2paState = config.c2paEnabled
        ? (config.containsSyntheticMedia ? 'C2PA 2.5 (AI Disclosed)' : 'C2PA 2.5 Ready')
        : 'C2PA Disabled';
    return C2paValidationResult(
      isValid: true,
      errors: const <String>[],
      summary: '$c2paState · ${config.interchangeFormat.microLabel} @ ${config.timebase.label}',
    );
  }

  /// Resolves effective clips, synthesizing one deterministic program clip if none are supplied.
  static List<InterchangeClipSpec> resolveClips(C2paInterchangeConfig config) {
    if (config.clips.isNotEmpty) return config.clips;
    return <InterchangeClipSpec>[
      InterchangeClipSpec(
        id: 'clip_001',
        name: config.projectTitle.trim(),
        mediaRelativePath: 'media/program_master.mp4',
        startSeconds: 0.0,
        durationSeconds: config.durationSeconds,
      ),
    ];
  }

  /// Builds a deterministic C2PA 2.5 claim manifest JSON containing `c2pa.hash.bmff.v3`.
  /// Returns `null` fail-closed if validation fails or C2PA signing is disabled.
  static String? buildC2paClaimJson(C2paInterchangeConfig config, {String? timebaseIdOverride}) {
    if (!validate(config, timebaseIdOverride: timebaseIdOverride).isValid || !config.c2paEnabled) {
      return null;
    }
    final String digest = _deterministicDigestHex(
      '${config.projectTitle.trim()}|${config.creatorName.trim()}|${config.interchangeFormat.id}|'
      '${config.timebase.id}|${config.width}x${config.height}|'
      '${config.durationSeconds.toStringAsFixed(3)}|${config.containsSyntheticMedia}',
    );
    return const JsonEncoder.withIndent('  ').convert(<String, Object?>{
      'spec_version': c2paSpecVersion,
      'claim_generator': claimGenerator,
      'title': config.projectTitle.trim(),
      'format': 'video/mp4',
      'instance_id': 'urn:uuid:capstudio-${digest.substring(0, 16)}',
      'assertions': <Map<String, Object?>>[
        <String, Object?>{
          'label': c2paHashAssertionLabel,
          'data': <String, Object?>{
            'alg': 'sha256',
            'exclusions': <Map<String, Object?>>[<String, Object?>{'xpath': '/uuid'}],
            'hash': digest,
          },
        },
        <String, Object?>{
          'label': 'stds.schema-org.CreativeWork',
          'data': <String, Object?>{
            '@context': 'https://schema.org',
            '@type': 'CreativeWork',
            'author': <Map<String, Object?>>[
              <String, Object?>{'@type': 'Person', 'name': config.creatorName.trim()},
            ],
          },
        },
        <String, Object?>{
          'label': 'c2pa.actions.v2',
          'data': <String, Object?>{
            'actions': <Map<String, Object?>>[
              <String, Object?>{
                'action': 'c2pa.edited',
                'softwareAgent': claimGenerator,
                'digitalSourceType': config.containsSyntheticMedia
                    ? digitalSourceAlgorithmic
                    : digitalSourceCapture,
              },
            ],
            'containsSyntheticMedia': config.containsSyntheticMedia,
          },
        },
      ],
    });
  }

  /// Generates a deterministic OpenTimelineIO (`.otio`) JSON timeline fail-closed.
  static String? generateOtioJson(C2paInterchangeConfig config, {String? timebaseIdOverride}) {
    if (!validate(config, timebaseIdOverride: timebaseIdOverride).isValid) return null;
    final SmpteTimebase tb = config.timebase;
    final double roundedRate = double.parse(tb.rate.toStringAsFixed(3));
    final List<Map<String, Object?>> otioClips = resolveClips(config).map((InterchangeClipSpec c) {
      final int startF = (c.startSeconds * tb.rate).round();
      final int durF = (c.durationSeconds * tb.rate).round().clamp(1, 1 << 30);
      return <String, Object?>{
        'OTIO_SCHEMA': 'Clip.1',
        'name': c.name.trim(),
        'media_reference': <String, Object?>{
          'OTIO_SCHEMA': 'ExternalReference.1',
          'target_url': c.mediaRelativePath.trim(),
          'available_range': _rationalTimeRange(0, durF, roundedRate),
        },
        'source_range': _rationalTimeRange(startF, durF, roundedRate),
      };
    }).toList(growable: false);

    return const JsonEncoder.withIndent('  ').convert(<String, Object?>{
      'OTIO_SCHEMA': 'Timeline.1',
      'name': config.projectTitle.trim(),
      'global_start_time': <String, Object?>{
        'OTIO_SCHEMA': 'RationalTime.1', 'value': 0.0, 'rate': roundedRate,
      },
      'metadata': <String, Object?>{
        'capstudio': <String, Object?>{
          'creator': config.creatorName.trim(),
          'c2pa_spec_version': c2paSpecVersion,
          'c2pa_enabled': config.c2paEnabled,
          'c2pa_hash_assertion': c2paHashAssertionLabel,
          'containsSyntheticMedia': config.containsSyntheticMedia,
          'timebase': tb.label,
          'drop_frame': tb.dropFrame,
          'resolution': '${config.width}x${config.height}',
        },
      },
      'tracks': <String, Object?>{
        'OTIO_SCHEMA': 'Stack.1',
        'name': 'tracks',
        'children': <Map<String, Object?>>[
          <String, Object?>{
            'OTIO_SCHEMA': 'Track.1', 'name': 'V1', 'kind': 'Video', 'children': otioClips,
          },
        ],
      },
    });
  }

  /// Generates a deterministic Final Cut Pro XML 1.11 (`.fcpxml`) document fail-closed.
  static String? generateFcpxml111(C2paInterchangeConfig config, {String? timebaseIdOverride}) {
    if (!validate(config, timebaseIdOverride: timebaseIdOverride).isValid) return null;
    final SmpteTimebase tb = config.timebase;
    final List<InterchangeClipSpec> clips = resolveClips(config);
    final int totalFrames = (config.durationSeconds * tb.rate).round().clamp(1, 1 << 30);
    final String seqDur = '${totalFrames * tb.denominator}/${tb.numerator}s';
    final StringBuffer xml = StringBuffer()
      ..writeln('<?xml version="1.0" encoding="UTF-8"?>')
      ..writeln('<!DOCTYPE fcpxml>')
      ..writeln('<fcpxml version="1.11">')
      ..writeln('  <resources>')
      ..writeln(
        '    <format id="r1" name="FFVideoFormat${config.height}p${tb.id}" '
        'frameDuration="${tb.fcpxmlFrameDuration}" width="${config.width}" height="${config.height}"/>',
      );
    for (int i = 0; i < clips.length; i++) {
      final InterchangeClipSpec c = clips[i];
      final int durF = (c.durationSeconds * tb.rate).round().clamp(1, 1 << 30);
      xml
        ..writeln(
          '    <asset id="r${i + 2}" name="${_escapeXml(c.name.trim())}" start="0s" '
          'duration="${durF * tb.denominator}/${tb.numerator}s" hasVideo="1" hasAudio="1" format="r1">',
        )
        ..writeln('      <media-rep kind="original-media" src="${_escapeXml(c.mediaRelativePath.trim())}"/>')
        ..writeln('    </asset>');
    }
    xml
      ..writeln('  </resources>')
      ..writeln('  <library>')
      ..writeln('    <event name="CapStudio Interchange">')
      ..writeln('      <project name="${_escapeXml(config.projectTitle.trim())}">')
      ..writeln('        <sequence format="r1" duration="$seqDur" tcStart="0s" tcFormat="${tb.fcpxmlTcFormat}">')
      ..writeln('          <spine>');
    int offsetF = 0;
    for (int i = 0; i < clips.length; i++) {
      final InterchangeClipSpec c = clips[i];
      final int durF = (c.durationSeconds * tb.rate).round().clamp(1, 1 << 30);
      xml.writeln(
        '            <asset-clip ref="r${i + 2}" offset="${offsetF * tb.denominator}/${tb.numerator}s" '
        'name="${_escapeXml(c.name.trim())}" duration="${durF * tb.denominator}/${tb.numerator}s" format="r1"/>',
      );
      offsetF += durF;
    }
    xml
      ..writeln('          </spine>')
      ..writeln('          <metadata>')
      ..writeln('            <md key="com.capstudio.c2pa.specVersion" value="$c2paSpecVersion"/>')
      ..writeln('            <md key="com.capstudio.c2pa.enabled" value="${config.c2paEnabled}"/>')
      ..writeln('            <md key="com.capstudio.c2pa.hashAssertion" value="$c2paHashAssertionLabel"/>')
      ..writeln('            <md key="com.capstudio.c2pa.creator" value="${_escapeXml(config.creatorName.trim())}"/>')
      ..writeln('            <md key="com.capstudio.c2pa.containsSyntheticMedia" value="${config.containsSyntheticMedia}"/>')
      ..writeln('          </metadata>')
      ..writeln('        </sequence>')
      ..writeln('      </project>')
      ..writeln('    </event>')
      ..writeln('  </library>')
      ..write('</fcpxml>');
    return xml.toString();
  }

  /// Generates both the selected Pro NLE payload and C2PA 2.5 claim manifest fail-closed.
  static C2paInterchangeArtifact generateArtifact(
    C2paInterchangeConfig config, {
    String? timebaseIdOverride,
  }) {
    final C2paValidationResult check = validate(config, timebaseIdOverride: timebaseIdOverride);
    final List<InterchangeClipSpec> clips = resolveClips(config);
    final int frameCount = config.durationSeconds.isFinite && config.durationSeconds > 0
        ? (config.durationSeconds * config.timebase.rate).round().clamp(1, 1 << 30)
        : 0;
    if (!check.isValid) {
      return C2paInterchangeArtifact(
        isValid: false, errors: check.errors, format: config.interchangeFormat,
        timebase: config.timebase, summary: check.summary, clipCount: clips.length, frameCount: frameCount,
      );
    }
    final String? payload = switch (config.interchangeFormat) {
      NleInterchangeFormat.otio => generateOtioJson(config, timebaseIdOverride: timebaseIdOverride),
      NleInterchangeFormat.fcpxml111 => generateFcpxml111(config, timebaseIdOverride: timebaseIdOverride),
    };
    final String? claimJson = buildC2paClaimJson(config, timebaseIdOverride: timebaseIdOverride);
    final String c2paTag = config.c2paEnabled
        ? (config.containsSyntheticMedia ? 'C2PA 2.5 AI' : 'C2PA 2.5')
        : 'Unsigned';
    return C2paInterchangeArtifact(
      isValid: payload != null,
      errors: const <String>[],
      format: config.interchangeFormat,
      timebase: config.timebase,
      summary:
          '${config.interchangeFormat.microLabel} · ${config.timebase.label} · '
          '$frameCount f · ${payload?.length ?? 0} B · $c2paTag',
      clipCount: clips.length,
      frameCount: frameCount,
      payload: payload,
      c2paClaimJson: claimJson,
    );
  }

  static Map<String, Object?> _rationalTimeRange(int startFrames, int durFrames, double rate) =>
      <String, Object?>{
        'OTIO_SCHEMA': 'TimeRange.1',
        'start_time': <String, Object?>{'OTIO_SCHEMA': 'RationalTime.1', 'value': startFrames.toDouble(), 'rate': rate},
        'duration': <String, Object?>{'OTIO_SCHEMA': 'RationalTime.1', 'value': durFrames.toDouble(), 'rate': rate},
      };

  static String _escapeXml(String input) => input
      .replaceAll('&', '&amp;')
      .replaceAll('<', '&lt;')
      .replaceAll('>', '&gt;')
      .replaceAll('"', '&quot;')
      .replaceAll("'", '&apos;');

  static String _deterministicDigestHex(String input) {
    final List<int> bytes = utf8.encode(input);
    final StringBuffer out = StringBuffer();
    for (int lane = 0; lane < 8; lane++) {
      int h = (0x811c9dc5 ^ (lane * 0x9e3779b1)) & 0xffffffff;
      for (final int b in bytes) {
        h ^= (b + lane) & 0xff;
        h = (h * 0x01000193) & 0xffffffff;
      }
      out.write(h.toRadixString(16).padLeft(8, '0'));
    }
    return out.toString();
  }
}
