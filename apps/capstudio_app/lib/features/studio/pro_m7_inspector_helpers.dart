// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';

/// Shared compact action chip that scales down gracefully on micro viewports.
Widget buildProM7FitChip({
  required Key key,
  required IconData icon,
  required String label,
  required bool active,
  Color accent = StudioTokens.accentCyan,
  required VoidCallback onTap,
}) =>
    FittedBox(
      fit: BoxFit.scaleDown,
      alignment: AlignmentDirectional.centerStart,
      child: StudioGlassActionChip(
        key: key,
        icon: icon,
        label: label,
        active: active,
        accent: accent,
        onTap: onTap,
      ),
    );

/// Shared inspector section header with overflow-safe badge pill.
Widget buildProM7Header(String title, String badge) => Wrap(
      alignment: WrapAlignment.spaceBetween,
      crossAxisAlignment: WrapCrossAlignment.center,
      spacing: 6,
      runSpacing: 4,
      children: <Widget>[
        Text(
          title,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: const TextStyle(
            color: StudioTokens.textPrimary,
            fontSize: 12,
            fontWeight: FontWeight.w700,
          ),
        ),
        StudioBadgePill(label: badge, accent: StudioTokens.accentCyan),
      ],
    );

/// Shared compact Liquid Glass slider row.
Widget buildProM7Slider(
  BuildContext context, {
  required String label,
  required String valueText,
  required Key key,
  required double value,
  required double min,
  required double max,
  required ValueChanged<double> onChanged,
}) =>
    Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Row(
          children: <Widget>[
            Expanded(
              child: Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: const TextStyle(
                  color: StudioTokens.textSecondary,
                  fontSize: 10.5,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ),
            const SizedBox(width: 6),
            Text(
              valueText,
              style: TextStyle(
                color: adaptiveAccentInk(context),
                fontSize: 10.5,
                fontWeight: FontWeight.w700,
              ),
            ),
          ],
        ),
        SliderTheme(
          data: SliderTheme.of(context).copyWith(
            trackHeight: 3,
            thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 6),
            overlayShape: const RoundSliderOverlayShape(overlayRadius: 12),
            activeTrackColor: StudioTokens.accentCyan,
            inactiveTrackColor: Colors.white.withValues(alpha: 0.12),
            thumbColor: StudioTokens.textPrimary,
          ),
          child: Semantics(
            slider: true,
            label: label,
            value: valueText,
            child: Slider(
              key: key,
              value: value,
              min: min,
              max: max,
              semanticFormatterCallback: (_) => valueText,
              onChanged: onChanged,
            ),
          ),
        ),
      ],
    );

/// Shared compact switch toggle row.
Widget buildProM7Toggle({
  required String label,
  required bool value,
  required Key key,
  required ValueChanged<bool> onChanged,
}) =>
    Row(
      children: <Widget>[
        Expanded(
          child: Text(
            label,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: const TextStyle(
              color: StudioTokens.textSecondary,
              fontSize: 11,
              fontWeight: FontWeight.w600,
            ),
          ),
        ),
        Switch(
          key: key,
          value: value,
          activeThumbColor: StudioTokens.accentCyan,
          onChanged: onChanged,
        ),
      ],
    );

/// Shared FFI telemetry status line.
Widget buildProM7FfiLine(Key key, String text, bool live) => Text(
      text,
      key: key,
      maxLines: 1,
      overflow: TextOverflow.ellipsis,
      style: TextStyle(
        color: live ? StudioTokens.accentMint : StudioTokens.textMuted,
        fontSize: 10,
        fontWeight: FontWeight.w600,
      ),
    );
