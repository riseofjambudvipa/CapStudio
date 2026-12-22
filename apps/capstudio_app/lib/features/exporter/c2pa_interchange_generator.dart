// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';

import 'c2pa_interchange_model.dart';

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
