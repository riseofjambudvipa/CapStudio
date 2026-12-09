import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../../app/theme.dart';
import '../../../../../core/settings/settings_service.dart';
import '../../../../../core/widgets/app_snackbar.dart';

/// Settings section for optional Bring-Your-Own-Key (BYOK) AI cloud credentials.
///
/// CapStudio operates 100% offline by default using local Whisper and static FFmpeg.
/// Entering API keys is completely optional and enables fast cloud inference fallbacks,
/// LLM transcript summarization, and multi-language AI translation.
class AiSecretsSettingsSection extends ConsumerStatefulWidget {
  const AiSecretsSettingsSection({super.key});

  @override
  ConsumerState<AiSecretsSettingsSection> createState() => _AiSecretsSettingsSectionState();
}

class _AiSecretsSettingsSectionState extends ConsumerState<AiSecretsSettingsSection> {
  final _openAiController = TextEditingController();
  final _groqController = TextEditingController();
  final _anthropicController = TextEditingController();
  final _openRouterController = TextEditingController();

  bool _showOpenAi = false;
  bool _showGroq = false;
  bool _showAnthropic = false;
  bool _showOpenRouter = false;
  bool _isExpanded = false;

  @override
  void initState() {
    super.initState();
    _loadKeys();
  }

  void _loadKeys() {
    final settings = SettingsService.instance;
    _openAiController.text = settings.openAiApiKey;
    _groqController.text = settings.groqApiKey;
    _anthropicController.text = settings.anthropicApiKey;
    _openRouterController.text = settings.openRouterApiKey;
  }

  @override
  void dispose() {
    _openAiController.dispose();
    _groqController.dispose();
    _anthropicController.dispose();
    _openRouterController.dispose();
    super.dispose();
  }

  Future<void> _saveKey(String provider, String key) async {
    final settings = SettingsService.instance;
    switch (provider) {
      case 'openai':
        await settings.setOpenAiApiKey(key);
        break;
      case 'groq':
        await settings.setGroqApiKey(key);
        break;
      case 'anthropic':
        await settings.setAnthropicApiKey(key);
        break;
      case 'openrouter':
        await settings.setOpenRouterApiKey(key);
        break;
    }
    if (!mounted) return;
    setState(() {});
    AppSnackBar.show(
      context,
      key.isEmpty
          ? '$provider API key cleared'
          : '$provider API key saved securely',
      type: SnackBarType.success,
    );
  }

  @override
  Widget build(BuildContext context) {
    final hasAny = SettingsService.instance.hasAnyCloudApiKey;

    return GlassContainer(
      padding: const EdgeInsets.all(16),
      borderRadius: 14,
      borderOpacity: 0.12,
      color: AppTheme.cardBg,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          InkWell(
            onTap: () => setState(() => _isExpanded = !_isExpanded),
            borderRadius: BorderRadius.circular(8),
            child: FittedBox(
              fit: BoxFit.scaleDown,
              alignment: Alignment.centerLeft,
              child: Row(
                children: [
                  Container(
                    padding: const EdgeInsets.all(8),
                    decoration: AppTheme.glassDecoration(
                      color: AppTheme.accentCyan.withValues(alpha: 0.12),
                      borderRadius: 10,
                      borderOpacity: 0.15,
                    ),
                    child: Icon(Icons.vpn_key_rounded, color: AppTheme.accentCyan, size: 20),
                  ),
                  const SizedBox(width: 12),
                  SizedBox(
                    width: 320,
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Wrap(
                          crossAxisAlignment: WrapCrossAlignment.center,
                          spacing: 8,
                          runSpacing: 4,
                          children: [
                            Text(
                              'CLOUD AI & SECRETS (BYOK)',
                              style: TextStyle(
                                fontSize: 13,
                                fontWeight: FontWeight.w900,
                                letterSpacing: 1.2,
                                color: AppTheme.primaryText,
                              ),
                            ),
                            Container(
                              padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                              decoration: AppTheme.glassDecoration(
                                color: hasAny
                                    ? AppTheme.accentGreen.withValues(alpha: 0.15)
                                    : AppTheme.surfaceDim,
                                borderRadius: 4,
                                borderOpacity: 0.2,
                              ),
                              child: Text(
                                hasAny ? 'CONFIGURED' : 'OPTIONAL',
                                style: TextStyle(
                                  fontSize: 9,
                                  fontWeight: FontWeight.bold,
                                  color: hasAny ? AppTheme.accentGreen : AppTheme.mutedText,
                                ),
                              ),
                            ),
                          ],
                        ),
                        const SizedBox(height: 3),
                        Text(
                          'Bring-Your-Own-Key for cloud Whisper fallback, LLM script polish & translation.',
                          style: TextStyle(
                            fontSize: 11,
                            color: AppTheme.secondaryText,
                            height: 1.3,
                          ),
                          maxLines: _isExpanded ? 3 : 1,
                          overflow: TextOverflow.ellipsis,
                        ),
                      ],
                    ),
                  ),
                  const SizedBox(width: 8),
                  Icon(
                    _isExpanded ? Icons.expand_less_rounded : Icons.expand_more_rounded,
                    color: AppTheme.secondaryText,
                    size: 20,
                  ),
                ],
              ),
            ),
          ),
          if (_isExpanded) ...[
            const SizedBox(height: 16),
            Container(
              padding: const EdgeInsets.all(12),
              decoration: AppTheme.glassDecoration(
                color: AppTheme.surfaceDim,
                borderRadius: 8,
                borderOpacity: 0.1,
              ),
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Icon(Icons.shield_outlined, size: 16, color: AppTheme.accentCyan),
                  const SizedBox(width: 8),
                  Expanded(
                    child: Text(
                      'CapStudio runs 100% offline by default using local models. '
                      'Your API keys are stored locally on this machine and are only used for optional cloud features you trigger directly.',
                      style: TextStyle(
                        fontSize: 11,
                        color: AppTheme.mutedText,
                        height: 1.35,
                      ),
                    ),
                  ),
                ],
              ),
            ),
            const SizedBox(height: 16),
            _buildApiKeyInput(
              providerName: 'OpenAI',
              providerId: 'openai',
              hintText: 'sk-...',
              description: 'For cloud Whisper STT, GPT-4o subtitle translation and script summaries.',
              controller: _openAiController,
              isObscured: !_showOpenAi,
              onToggleVisibility: () => setState(() => _showOpenAi = !_showOpenAi),
            ),
            const SizedBox(height: 14),
            _buildApiKeyInput(
              providerName: 'Groq',
              providerId: 'groq',
              hintText: 'gsk_...',
              description: 'For ultra-fast cloud Whisper large-v3 transcription (< 5 seconds).',
              controller: _groqController,
              isObscured: !_showGroq,
              onToggleVisibility: () => setState(() => _showGroq = !_showGroq),
            ),
            const SizedBox(height: 14),
            _buildApiKeyInput(
              providerName: 'Anthropic',
              providerId: 'anthropic',
              hintText: 'sk-ant-...',
              description: 'For Claude 3.5 Sonnet transcript polish and viral caption hooks.',
              controller: _anthropicController,
              isObscured: !_showAnthropic,
              onToggleVisibility: () => setState(() => _showAnthropic = !_showAnthropic),
            ),
            const SizedBox(height: 14),
            _buildApiKeyInput(
              providerName: 'OpenRouter',
              providerId: 'openrouter',
              hintText: 'sk-or-...',
              description: 'Universal gateway for 200+ AI models with single-key flexibility.',
              controller: _openRouterController,
              isObscured: !_showOpenRouter,
              onToggleVisibility: () => setState(() => _showOpenRouter = !_showOpenRouter),
            ),
            if (hasAny) ...[
              const SizedBox(height: 16),
              Align(
                alignment: Alignment.centerRight,
                child: TextButton.icon(
                  style: TextButton.styleFrom(
                    foregroundColor: AppTheme.accentRed,
                    padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                  ),
                  icon: const Icon(Icons.delete_sweep_outlined, size: 16),
                  label: const Text('CLEAR ALL API KEYS', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
                  onPressed: () async {
                    await SettingsService.instance.clearAllApiKeys();
                    if (!mounted) return;
                    _loadKeys();
                    setState(() {});
                    if (!context.mounted) return;
                    AppSnackBar.show(
                      context,
                      'All API keys removed. Reverting to 100% offline engine.',
                      type: SnackBarType.info,
                    );
                  },
                ),
              ),
            ],
          ],
        ],
      ),
    );
  }

  Widget _buildApiKeyInput({
    required String providerName,
    required String providerId,
    required String hintText,
    required String description,
    required TextEditingController controller,
    required bool isObscured,
    required VoidCallback onToggleVisibility,
  }) {
    final hasKey = controller.text.trim().isNotEmpty;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Text(
              providerName,
              style: TextStyle(
                fontSize: 12,
                fontWeight: FontWeight.bold,
                color: AppTheme.primaryText,
              ),
            ),
            if (hasKey)
              Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Icon(Icons.check_circle_rounded, size: 12, color: AppTheme.accentGreen),
                  const SizedBox(width: 4),
                  Text(
                    'Stored Locally',
                    style: TextStyle(
                      fontSize: 10,
                      fontWeight: FontWeight.bold,
                      color: AppTheme.accentGreen,
                    ),
                  ),
                ],
              ),
          ],
        ),
        const SizedBox(height: 3),
        Text(
          description,
          style: TextStyle(fontSize: 10, color: AppTheme.secondaryText),
        ),
        const SizedBox(height: 6),
        Row(
          children: [
            Expanded(
              child: SizedBox(
                height: 36,
                child: TextField(
                  controller: controller,
                  obscureText: isObscured,
                  style: TextStyle(
                    fontSize: 12,
                    fontFamily: isObscured ? null : 'monospace',
                    color: AppTheme.primaryText,
                  ),
                  decoration: InputDecoration(
                    hintText: hintText,
                    hintStyle: TextStyle(fontSize: 11, color: AppTheme.mutedText),
                    contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
                    border: AppTheme.defaultBorder(radius: 8),
                    focusedBorder: AppTheme.focusedBorder(radius: 8),
                    filled: true,
                    fillColor: AppTheme.surfaceDim,
                    suffixIcon: IconButton(
                      icon: Icon(
                        isObscured ? Icons.visibility_outlined : Icons.visibility_off_outlined,
                        size: 16,
                        color: AppTheme.secondaryText,
                      ),
                      padding: EdgeInsets.zero,
                      constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
                      onPressed: onToggleVisibility,
                    ),
                  ),
                ),
              ),
            ),
            const SizedBox(width: 8),
            ElevatedButton(
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.accentCyan,
                foregroundColor: AppTheme.onAccentText,
                padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                minimumSize: const Size(0, 36),
                tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
              ),
              onPressed: () => _saveKey(providerId, controller.text.trim()),
              child: const Text('Save', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
            ),
            if (hasKey) ...[
              const SizedBox(width: 4),
              IconButton(
                icon: Icon(Icons.clear_rounded, size: 16, color: AppTheme.accentRed),
                tooltip: 'Clear $providerName Key',
                padding: EdgeInsets.zero,
                constraints: const BoxConstraints(minWidth: 32, minHeight: 32),
                onPressed: () {
                  controller.clear();
                  _saveKey(providerId, '');
                },
              ),
            ],
          ],
        ),
      ],
    );
  }
}
