import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';
import '../../../../../app/theme.dart';
import '../../../../../l10n/app_localizations.dart';

/// Warning banner displayed when the Microsoft Visual C++ redistributable is missing on Windows.
class VcRuntimeWarningCard extends StatelessWidget {
  const VcRuntimeWarningCard({super.key});

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.all(16),
      decoration: AppTheme.glassDecoration(
        color: AppTheme.cardBg,
        borderRadius: 12,
        borderOpacity: 0.12,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(Icons.warning_amber_rounded, color: AppTheme.accentOrange, size: 20),
              const SizedBox(width: 8),
              Text(
                'Microsoft VC++ Runtime Missing',
                style: TextStyle(fontWeight: FontWeight.bold, color: AppTheme.accentOrange),
              ),
            ],
          ),
          const SizedBox(height: 8),
          Text(
            'Whisper JNI requires the MSVC++ 2015-2022 redistributable. Without it, local speech transcription will crash.',
            style: TextStyle(fontSize: 12, color: AppTheme.secondaryText, height: 1.4),
          ),
          const SizedBox(height: 12),
          SizedBox(
            width: double.infinity,
            child: ElevatedButton.icon(
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.accentOrange.withValues(alpha: 0.12),
                foregroundColor: AppTheme.accentOrange,
                elevation: 0,
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(6),
                  side: BorderSide(color: AppTheme.accentOrange.withValues(alpha: 0.3)),
                ),
              ),
              icon: const Icon(Icons.launch, size: 16),
              label: Text(
                AppLocalizations.of(context)?.btnDownloadVcRedist ??
                    'DOWNLOAD VC++ REDISTRIBUTABLE',
              ),
              onPressed: () async {
                final uri = Uri.parse('https://aka.ms/vs/17/release/vc_redist.x64.exe');
                if (await canLaunchUrl(uri)) {
                  await launchUrl(uri);
                } else {
                  if (context.mounted) {
                    ScaffoldMessenger.of(context).showSnackBar(
                      const SnackBar(
                        content: Text('Could not launch download URL. Please visit https://aka.ms/vs/17/release/vc_redist.x64.exe manually.'),
                      ),
                    );
                  }
                }
              },
            ),
          ),
        ],
      ),
    );
  }
}
