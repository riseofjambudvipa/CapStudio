// SPDX-License-Identifier: Apache-2.0

//! Multi-Roll Director Engine (`M29.1`): deterministic A-Roll, B-Roll, C-Roll, V-Roll
//! (Visual/Motion/Callout/Chart/GIF), S-Roll (SFX/Ambience/BGM auto-duck), and J-Cut /
//! L-Cut / Pattern-Interrupt pacing compiler for short-form, documentary, podcast, and
//! faceless creator workflows.

use crate::error::{AutopilotError, AutopilotResult};

pub use crate::multi_roll_types::{
    MultiRollCoverageStats, MultiRollDirectorPlan, MultiRollRequest, RollCutStyle, RollKind,
    RollLayoutMode, RollPacingPreset, RollPlacement, RollScriptBeat, MAX_MULTI_ROLL_DURATION_MS,
    MAX_ROLL_BEATS, MAX_ROLL_CADENCE_MS, MIN_ROLL_CADENCE_MS,
};

/// Compiles a deterministic, overlap-free Multi-Roll Director Plan covering A-Roll,
/// B-Roll, C-Roll, V-Roll, S-Roll, and J/L-Cut transitions.
pub fn plan_multi_roll(req: &MultiRollRequest) -> AutopilotResult<MultiRollDirectorPlan> {
    let title = req.title.trim();
    if title.is_empty() {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "multi-roll title cannot be empty",
        });
    }
    if req.total_duration_ms == 0 || req.total_duration_ms > MAX_MULTI_ROLL_DURATION_MS {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "total_duration_ms must be in 1..=3_600_000",
        });
    }
    let cadence_ms = req
        .cadence_ms
        .unwrap_or_else(|| req.preset.default_cadence_ms());
    if !(MIN_ROLL_CADENCE_MS..=MAX_ROLL_CADENCE_MS).contains(&cadence_ms) {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "cadence_ms must be in 500..=30_000",
        });
    }
    if req.beats.is_empty() || req.beats.len() > MAX_ROLL_BEATS {
        return Err(AutopilotError::InvalidJobSpec {
            reason: "beats count must be in 1..=256",
        });
    }

    let mut prev_end = 0_u64;
    for beat in &req.beats {
        if beat.text.trim().is_empty() {
            return Err(AutopilotError::InvalidJobSpec {
                reason: "beat text cannot be empty",
            });
        }
        if beat.end_ms <= beat.start_ms || beat.end_ms > req.total_duration_ms {
            return Err(AutopilotError::InvalidJobSpec {
                reason: "beat interval is out of timeline bounds",
            });
        }
        if beat.start_ms < prev_end {
            return Err(AutopilotError::InvalidJobSpec {
                reason: "beats must be non-overlapping and sorted by start_ms",
            });
        }
        prev_end = beat.end_ms;
    }

    let mut placements = Vec::new();
    let mut seq = 0_usize;

    let a_roll_active =
        req.has_talking_head_a_roll && req.preset != RollPacingPreset::FacelessExplainer;
    if a_roll_active {
        seq += 1;
        placements.push(RollPlacement {
            id: format!("aroll_{seq:02}"),
            roll_kind: RollKind::ARoll,
            track_index: RollKind::ARoll.track_index(),
            start_ms: 0,
            end_ms: req.total_duration_ms,
            layout_mode: RollLayoutMode::FullFrame,
            cut_style: RollCutStyle::HardCut,
            audio_offset_ms: 0,
            trigger_keyword: "primary_spine".to_owned(),
            visual_prompt: format!("Primary A-Roll host spine for '{title}'"),
            sfx_cue: "room_tone_clean".to_owned(),
            duck_bgm_db: -14.0,
        });
    }

    let (j_offset_ms, l_offset_ms) = req.preset.jl_offsets_ms();
    let mut last_end_b = 0_u64;
    let mut last_end_c = 0_u64;
    let mut last_end_v = 0_u64;
    let mut last_end_s = 0_u64;
    let mut j_cut_count = 0_usize;
    let mut l_cut_count = 0_usize;
    let mut s_roll_cue_count = 0_usize;
    let mut b_roll_ms = 0_u64;
    let mut c_roll_ms = 0_u64;
    let mut v_roll_ms = 0_u64;

    for (idx, beat) in req.beats.iter().enumerate() {
        let lower = beat.text.to_lowercase();
        let keyword = extract_primary_keyword(&beat.text);
        let has_stat_or_list = lower.chars().any(|c| c.is_ascii_digit())
            || lower.contains('%')
            || lower.contains("step ")
            || lower.contains("vs ")
            || lower.contains("secret")
            || lower.contains("hook");
        let speaker_changed = idx > 0 && req.beats[idx - 1].speaker_id != beat.speaker_id;
        let is_reaction_or_detail = speaker_changed
            || lower.contains("reaction")
            || lower.contains("close")
            || lower.contains("detail")
            || lower.contains("look")
            || (req.preset == RollPacingPreset::PodcastMultiCam && idx % 2 == 1);

        let cut_style = if !req.enable_jl_cuts || idx == 0 {
            if req.preset == RollPacingPreset::ViralShort && idx > 0 && idx % 3 == 0 {
                RollCutStyle::WhipPan
            } else {
                RollCutStyle::HardCut
            }
        } else if idx % 2 == 1 {
            j_cut_count += 1;
            RollCutStyle::JCut
        } else {
            l_cut_count += 1;
            RollCutStyle::LCut
        };
        let audio_offset_ms = match cut_style {
            RollCutStyle::JCut => j_offset_ms,
            RollCutStyle::LCut => l_offset_ms,
            _ => 0,
        };

        let want_b_roll = !a_roll_active
            || idx == 0
            || (beat.start_ms >= last_end_b.saturating_add(cadence_ms / 2)
                && !is_reaction_or_detail)
            || lower.contains("show")
            || lower.contains("footage")
            || lower.contains("city")
            || lower.contains("studio");
        if want_b_roll && beat.start_ms >= last_end_b {
            let b_end = beat.end_ms.min(beat.start_ms.saturating_add(cadence_ms.max(1_500)));
            if b_end > beat.start_ms {
                seq += 1;
                let layout = if req.preset == RollPacingPreset::ViralShort && idx % 3 == 1 {
                    RollLayoutMode::SplitScreen
                } else {
                    RollLayoutMode::FullFrame
                };
                placements.push(RollPlacement {
                    id: format!("broll_{seq:02}"),
                    roll_kind: RollKind::BRoll,
                    track_index: RollKind::BRoll.track_index(),
                    start_ms: beat.start_ms,
                    end_ms: b_end,
                    layout_mode: layout,
                    cut_style,
                    audio_offset_ms,
                    trigger_keyword: keyword.clone(),
                    visual_prompt: format!("Cinematic B-Roll cutaway illustrating '{keyword}'"),
                    sfx_cue: "soft_whoosh_in".to_owned(),
                    duck_bgm_db: -12.0,
                });
                last_end_b = b_end;
                b_roll_ms = b_roll_ms.saturating_add(b_end - beat.start_ms);
            }
        }

        if is_reaction_or_detail && beat.start_ms >= last_end_c {
            let c_end = beat.end_ms.min(beat.start_ms.saturating_add(cadence_ms));
            if c_end > beat.start_ms {
                seq += 1;
                let layout = if req.preset == RollPacingPreset::PodcastMultiCam {
                    RollLayoutMode::FullFrame
                } else {
                    RollLayoutMode::PipCorner
                };
                placements.push(RollPlacement {
                    id: format!("croll_{seq:02}"),
                    roll_kind: RollKind::CRoll,
                    track_index: RollKind::CRoll.track_index(),
                    start_ms: beat.start_ms,
                    end_ms: c_end,
                    layout_mode: layout,
                    cut_style,
                    audio_offset_ms,
                    trigger_keyword: keyword.clone(),
                    visual_prompt: format!(
                        "C-Roll secondary angle / close-up reaction on '{}' ({})",
                        keyword,
                        beat.speaker_id.trim()
                    ),
                    sfx_cue: "subtle_camera_cut".to_owned(),
                    duck_bgm_db: -15.0,
                });
                last_end_c = c_end;
                c_roll_ms = c_roll_ms.saturating_add(c_end - beat.start_ms);
            }
        }

        let want_v_roll = has_stat_or_list
            || idx == 0
            || req.preset == RollPacingPreset::FacelessExplainer
            || (req.preset == RollPacingPreset::ViralShort && idx % 2 == 0);
        if want_v_roll && beat.start_ms >= last_end_v {
            let v_end = beat.end_ms.min(beat.start_ms.saturating_add(2_400));
            if v_end > beat.start_ms {
                seq += 1;
                let v_prompt = if idx == 0 {
                    format!("V-Roll hook title card + animated kinetic callout for '{title}'")
                } else if has_stat_or_list {
                    format!("V-Roll animated data callout / stat badge for '{keyword}'")
                } else {
                    format!("V-Roll lower-third + emoji/sticker punch-in for '{keyword}'")
                };
                placements.push(RollPlacement {
                    id: format!("vroll_{seq:02}"),
                    roll_kind: RollKind::VRoll,
                    track_index: RollKind::VRoll.track_index(),
                    start_ms: beat.start_ms,
                    end_ms: v_end,
                    layout_mode: RollLayoutMode::OverlayHud,
                    cut_style: RollCutStyle::MatchCut,
                    audio_offset_ms: 0,
                    trigger_keyword: keyword.clone(),
                    visual_prompt: v_prompt,
                    sfx_cue: "ui_pop_accent".to_owned(),
                    duck_bgm_db: -13.0,
                });
                last_end_v = v_end;
                v_roll_ms = v_roll_ms.saturating_add(v_end - beat.start_ms);
            }
        }

        if req.enable_s_roll_sfx && beat.start_ms >= last_end_s {
            let s_end = beat.end_ms.min(beat.start_ms.saturating_add(750));
            if s_end > beat.start_ms {
                seq += 1;
                s_roll_cue_count += 1;
                let sfx = if idx == 0 {
                    "hook_riser_impact"
                } else if has_stat_or_list {
                    "callout_chime_pop"
                } else if is_reaction_or_detail {
                    "cinematic_sub_hit"
                } else {
                    "transition_whoosh_soft"
                };
                placements.push(RollPlacement {
                    id: format!("sroll_{seq:02}"),
                    roll_kind: RollKind::SRoll,
                    track_index: RollKind::SRoll.track_index(),
                    start_ms: beat.start_ms,
                    end_ms: s_end,
                    layout_mode: RollLayoutMode::AudioBed,
                    cut_style: RollCutStyle::HardCut,
                    audio_offset_ms: 0,
                    trigger_keyword: keyword,
                    visual_prompt: format!("S-Roll audio cue: {sfx} (BGM duck -14 dB)"),
                    sfx_cue: sfx.to_owned(),
                    duck_bgm_db: -14.0,
                });
                last_end_s = s_end;
            }
        }
    }

    let dur_f = req.total_duration_ms as f32;
    let a_roll_pct = if a_roll_active { 100.0 } else { 0.0 };
    let b_roll_pct = ((b_roll_ms as f32 / dur_f) * 100.0).min(100.0);
    let c_roll_pct = ((c_roll_ms as f32 / dur_f) * 100.0).min(100.0);
    let v_roll_pct = ((v_roll_ms as f32 / dur_f) * 100.0).min(100.0);

    let visual_changes = placements
        .iter()
        .filter(|p| p.roll_kind != RollKind::SRoll)
        .count()
        .max(1) as u64;
    let pattern_interrupt_avg_ms = req.total_duration_ms / visual_changes;

    let mut score: i32 = 62;
    if (20.0..=55.0).contains(&b_roll_pct) {
        score += 14;
    } else if b_roll_pct > 55.0 {
        score += 8;
    }
    if v_roll_pct >= 10.0 {
        score += 10;
    }
    if c_roll_pct > 0.0 {
        score += 6;
    }
    if j_cut_count + l_cut_count > 0 {
        score += 5;
    }
    if s_roll_cue_count > 0 {
        score += 5;
    }
    let retention_score_0_100 = score.clamp(0, 100) as u8;

    Ok(MultiRollDirectorPlan {
        title: title.to_owned(),
        preset: req.preset,
        aspect_ratio: req.preset.aspect_ratio().to_owned(),
        total_duration_ms: req.total_duration_ms,
        effective_cadence_ms: cadence_ms,
        placements,
        stats: MultiRollCoverageStats {
            a_roll_pct,
            b_roll_pct,
            c_roll_pct,
            v_roll_pct,
            s_roll_cue_count,
            j_cut_count,
            l_cut_count,
            pattern_interrupt_avg_ms,
            retention_score_0_100,
        },
    })
}

fn extract_primary_keyword(text: &str) -> String {
    text.split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .find(|w| w.len() >= 4)
        .unwrap_or("scene")
        .to_lowercase()
}
