// SPDX-License-Identifier: Apache-2.0
// Positive & negative regression tests for caption SFX PerCharacter u128 overflow protection.

use capstudio_templates::{
    builtin_caption_preset, schedule_caption_sfx_cues, CaptionPresetId, CaptionSfxTriggerMode,
    TimedCaptionWord,
};

#[test]
fn per_character_caption_sfx_handles_normal_and_u64_max_span_without_overflow() {
    let mut preset = builtin_caption_preset(CaptionPresetId::HormoziPop);
    preset.trigger_mode = CaptionSfxTriggerMode::PerCharacter;

    // Positive: normal word timing.
    let normal = vec![TimedCaptionWord {
        text: "Cap".to_string(),
        start_ms: 100,
        end_ms: 700,
        emphasized: false,
    }];
    let cues = schedule_caption_sfx_cues(&preset, &normal).expect("normal per-char cues");
    assert_eq!(cues.len(), 3);

    // Negative: extreme span near u64::MAX must not overflow u64 multiplication.
    let extreme = vec![TimedCaptionWord {
        text: "Studio".to_string(),
        start_ms: 0,
        end_ms: u64::MAX - 10,
        emphasized: false,
    }];
    let extreme_cues = schedule_caption_sfx_cues(&preset, &extreme).expect("extreme per-char cues");
    assert_eq!(extreme_cues.len(), 6);
}
