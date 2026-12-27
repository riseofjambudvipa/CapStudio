// SPDX-License-Identifier: Apache-2.0

//! Clean-room creator writing intelligence suite: Dumbify readability analyzer,
//! Anti-AI slop linter, Viral Hooks 4-killer auditor, and Voice DNA profiler/enforcer.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::error::{SkillsError, SkillsResult};
use crate::gameplay_story::PolicyLintSeverity;

const CLICHE_VOCAB: &[&str] = &[
    "delve", "tapestry", "leverage", "synergy", "unlock", "game-changer", "seamless", "elevate",
    "revolutionize", "unleash", "landscape", "realm", "testament", "embark", "crucial", "pivotal",
    "paramount", "meticulous", "harness", "foster",
];
const DEAD_TRANSITIONS: &[&str] = &[
    "furthermore", "moreover", "additionally", "in conclusion", "it is important to note",
    "in today's fast-paced world", "at the end of the day", "that being said", "in essence",
];
const DELAY_PHRASES: &[&str] = &[
    "let me explain", "hey friends", "hey guys", "wait till you see", "in this video",
    "today i want to", "before we begin", "welcome back", "hello everyone", "so basically",
];
const CONTRAST_WORDS: &[&str] = &[
    "but", "except", "instead", "never", "stop", "wrong", "myth", "secret", "actually", "versus",
    "vs", "not", "without", "nobody", "only",
];
const UNIT_TOKENS: &[&str] = &[
    "%", "$", "ms", "sec", "min", "hr", "hrs", "km", "px", "fps", "kb", "mb", "gb", "days",
    "hours", "minutes", "seconds", "years", "weeks",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReadabilityTarget { HookGrade6, BodyGrade8, Technical }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReadabilityMetrics {
    pub word_count: usize,
    pub sentence_count: usize,
    pub avg_words_per_sentence: f32,
    pub avg_syllables_per_word: f32,
    pub fk_grade_level: f32,
    pub long_sentence_count: usize,
    pub polysyllabic_word_count: usize,
    pub passes_target: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WritingModality { Written, Spoken }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlopIssueKind {
    EmDash,
    ClichéVocab,
    HollowReframe,
    DeadTransition,
    RoboticCadence,
    LowSpecificity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlopFinding {
    pub kind: SlopIssueKind,
    pub severity: PolicyLintSeverity,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AntiAiReport {
    pub human_likeness_0_100: u8,
    pub specificity_level_1_to_4: u8,
    pub burstiness_cv: f32,
    pub findings: Vec<SlopFinding>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HookPlatform { ReelTikTok, YouTube, LinkedIn, XTwitter, Newsletter, Carousel }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HookKiller { Delay, Confusion, Irrelevance, Disinterest }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HookAuditReport {
    pub platform: HookPlatform,
    pub score_0_100: u8,
    pub word_count: usize,
    pub estimated_sec: f32,
    pub killers_triggered: Vec<HookKiller>,
    pub has_you_pivot: bool,
    pub has_specificity: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceDnaProfile {
    pub creator_id: String,
    pub avg_sentence_words: f32,
    pub sentence_len_cv: f32,
    pub question_ratio: f32,
    pub ellipsis_per_100_words: f32,
    pub first_person_ratio: f32,
    pub lexical_diversity_ttr: f32,
    pub forbidden_tokens: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceDriftReport {
    pub fidelity_score_0_100: u8,
    pub within_tolerance: bool,
    pub forbidden_hits: Vec<String>,
    pub drift_notes: Vec<String>,
}

fn split_sentences(text: &str) -> Vec<&str> {
    text.split(['.', '!', '?', '\n'])
        .map(str::trim)
        .filter(|s| s.chars().any(char::is_alphanumeric))
        .collect()
}

fn extract_words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-').to_owned())
        .filter(|w| !w.is_empty())
        .collect()
}

fn estimate_syllables(word: &str) -> usize {
    let chars: Vec<char> = word.to_ascii_lowercase().chars().filter(|c| c.is_ascii_alphabetic()).collect();
    if chars.is_empty() {
        return 1;
    }
    let mut groups = 0usize;
    let mut prev_vowel = false;
    for &c in &chars {
        let v = matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y');
        if v && !prev_vowel {
            groups += 1;
        }
        prev_vowel = v;
    }
    if chars.len() > 2 && chars.last() == Some(&'e') && groups > 1 {
        groups -= 1;
    }
    groups.max(1)
}

fn sentence_stats(sentences: &[&str]) -> (f32, f32, usize) {
    let lengths: Vec<usize> = sentences.iter().map(|s| extract_words(s).len()).filter(|&n| n > 0).collect();
    if lengths.is_empty() {
        return (0.0, 0.0, 0);
    }
    let mean = lengths.iter().sum::<usize>() as f32 / lengths.len() as f32;
    let var = lengths.iter().map(|&n| (n as f32 - mean).powi(2)).sum::<f32>() / lengths.len() as f32;
    let cv = if mean > 0.0 { var.sqrt() / mean } else { 0.0 };
    let (mut max_run, mut cur_run) = (1usize, 1usize);
    for pair in lengths.windows(2) {
        if pair[0].abs_diff(pair[1]) <= 2 {
            cur_run += 1;
            max_run = max_run.max(cur_run);
        } else {
            cur_run = 1;
        }
    }
    (mean, cv, max_run)
}

fn specificity_signals(text: &str) -> (usize, bool) {
    let has_digit = text.chars().any(|c| c.is_ascii_digit());
    let has_unit = text.contains('%') || text.contains('$') || extract_words(text).iter().any(|w| {
        let lw = w.to_ascii_lowercase();
        UNIT_TOKENS.iter().any(|&u| u != "%" && u != "$" && lw == u)
    });
    let mut named_entities = 0usize;
    for s in split_sentences(text) {
        for w in s.split_whitespace().skip(1) {
            let clean = w.trim_matches(|c: char| !c.is_alphanumeric());
            if clean.len() > 1 && clean.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                && !matches!(clean, "I" | "I'm" | "I've" | "I'll")
            {
                named_entities += 1;
            }
        }
    }
    let score = usize::from(has_digit) + usize::from(has_unit) + usize::from(named_entities > 0);
    (score, score > 0)
}

/// A. Dumbify Readability Analyzer.
pub fn analyze_readability(text: &str, target: ReadabilityTarget) -> SkillsResult<ReadabilityMetrics> {
    let trimmed = text.trim();
    let words = extract_words(trimmed);
    if trimmed.is_empty() || words.is_empty() {
        return Err(SkillsError::MissingField { field: "text" });
    }
    let sentences = split_sentences(trimmed);
    let sentence_count = sentences.len().max(1);
    let word_count = words.len();
    let (mut total_syl, mut polysyllabic_word_count) = (0usize, 0usize);
    for w in &words {
        let syl = estimate_syllables(w);
        total_syl += syl;
        if syl > 3 {
            polysyllabic_word_count += 1;
        }
    }
    let long_sentence_count = sentences.iter().filter(|s| extract_words(s).len() > 25).count();
    let avg_words_per_sentence = word_count as f32 / sentence_count as f32;
    let avg_syllables_per_word = total_syl as f32 / word_count as f32;
    let fk_grade_level = (0.39 * avg_words_per_sentence) + (11.8 * avg_syllables_per_word) - 15.59;
    let passes_target = match target {
        ReadabilityTarget::HookGrade6 => fk_grade_level <= 6.5,
        ReadabilityTarget::BodyGrade8 => fk_grade_level <= 8.5,
        ReadabilityTarget::Technical => true,
    };
    Ok(ReadabilityMetrics {
        word_count, sentence_count, avg_words_per_sentence, avg_syllables_per_word,
        fk_grade_level, long_sentence_count, polysyllabic_word_count, passes_target,
    })
}

/// B. Anti-AI Writing Linter.
pub fn lint_anti_ai_writing(text: &str, modality: WritingModality) -> SkillsResult<AntiAiReport> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(SkillsError::MissingField { field: "text" });
    }
    let lower = trimmed.to_ascii_lowercase();
    let mut findings = Vec::new();
    let mut penalty = 0u32;

    if modality == WritingModality::Written && (trimmed.contains('—') || trimmed.contains("--")) {
        findings.push(SlopFinding { kind: SlopIssueKind::EmDash, severity: PolicyLintSeverity::Warning, detail: "em-dash formatting tell detected in written modality".to_owned() });
        penalty += 10;
    }
    for &term in CLICHE_VOCAB {
        if lower.contains(term) {
            findings.push(SlopFinding { kind: SlopIssueKind::ClichéVocab, severity: PolicyLintSeverity::Warning, detail: format!("cliché vocabulary token: '{term}'") });
            penalty += 8;
        }
    }
    for &phrase in DEAD_TRANSITIONS {
        if lower.contains(phrase) {
            findings.push(SlopFinding { kind: SlopIssueKind::DeadTransition, severity: PolicyLintSeverity::Warning, detail: format!("dead transition phrase: '{phrase}'") });
            penalty += 8;
        }
    }
    if let Some(pos) = lower.find("not ").and_then(|n| {
        lower[n..].find("it's ").or_else(|| lower[n..].find("it is ")).map(|r| n + r)
    }) && !specificity_signals(&trimmed[pos..]).1
    {
        findings.push(SlopFinding { kind: SlopIssueKind::HollowReframe, severity: PolicyLintSeverity::Warning, detail: "hollow 'not X, it's Y' reframe lacks concrete backing".to_owned() });
        penalty += 15;
    }
    let (_, burstiness_cv, max_flat_run) = sentence_stats(&split_sentences(trimmed));
    if max_flat_run >= 3 {
        findings.push(SlopFinding { kind: SlopIssueKind::RoboticCadence, severity: PolicyLintSeverity::Warning, detail: format!("{max_flat_run} consecutive flat same-length sentences") });
        penalty += 12;
    }
    let specificity_level_1_to_4 = (specificity_signals(trimmed).0 + 1).clamp(1, 4) as u8;
    if specificity_level_1_to_4 == 1 {
        findings.push(SlopFinding { kind: SlopIssueKind::LowSpecificity, severity: PolicyLintSeverity::Info, detail: "no concrete digits, units, or named entities detected".to_owned() });
        penalty += 10;
    }
    Ok(AntiAiReport {
        human_likeness_0_100: 100u32.saturating_sub(penalty).min(100) as u8,
        specificity_level_1_to_4,
        burstiness_cv,
        findings,
    })
}

/// C. Viral Hooks 4-Killer Auditor.
pub fn audit_viral_hook(hook_text: &str, platform: HookPlatform) -> SkillsResult<HookAuditReport> {
    let trimmed = hook_text.trim();
    if trimmed.is_empty() {
        return Err(SkillsError::MissingField { field: "hook_text" });
    }
    let readability = analyze_readability(trimmed, ReadabilityTarget::HookGrade6)?;
    let lower = trimmed.to_ascii_lowercase();
    let lower_words: Vec<String> = extract_words(trimmed).iter().map(|w| w.to_ascii_lowercase()).collect();
    let word_count = lower_words.len();
    let mut killers_triggered = Vec::new();
    if DELAY_PHRASES.iter().any(|p| lower.contains(p)) {
        killers_triggered.push(HookKiller::Delay);
    }
    if readability.fk_grade_level > 7.0 || (platform == HookPlatform::Carousel && word_count > 9) {
        killers_triggered.push(HookKiller::Confusion);
    }
    let has_you_pivot = lower_words.iter().any(|w| matches!(w.as_str(), "you" | "your" | "you're" | "yours"));
    let i_framed = lower_words.iter().any(|w| matches!(w.as_str(), "i" | "i'm" | "i've" | "my" | "me" | "we"));
    if i_framed && !has_you_pivot {
        killers_triggered.push(HookKiller::Irrelevance);
    }
    let has_specificity = specificity_signals(trimmed).1;
    let has_contrast = lower_words.iter().any(|w| CONTRAST_WORDS.contains(&w.as_str()));
    if !has_contrast && !trimmed.contains('?') && !trimmed.chars().any(|c| c.is_ascii_digit()) {
        killers_triggered.push(HookKiller::Disinterest);
    }
    Ok(HookAuditReport {
        platform,
        score_0_100: 100u32.saturating_sub((killers_triggered.len() as u32) * 25) as u8,
        word_count,
        estimated_sec: word_count as f32 / 2.5,
        killers_triggered,
        has_you_pivot,
        has_specificity,
    })
}

fn measure_voice_metrics(text: &str) -> (f32, f32, f32, f32, f32, f32) {
    let sentences = split_sentences(text);
    let (avg_sw, cv, _) = sentence_stats(&sentences);
    let lower_words: Vec<String> = extract_words(text).iter().map(|w| w.to_ascii_lowercase()).collect();
    let wc = lower_words.len().max(1) as f32;
    let q_ratio = text.chars().filter(|&c| c == '?').count() as f32 / sentences.len().max(1) as f32;
    let ellip = (text.matches("...").count() as f32 / wc) * 100.0;
    let fp = lower_words.iter().filter(|w| matches!(w.as_str(), "i" | "i'm" | "i've" | "my" | "me" | "we" | "our")).count() as f32 / wc;
    let unique: HashSet<&str> = lower_words.iter().map(String::as_str).collect();
    (avg_sw, cv, q_ratio, ellip, fp, unique.len() as f32 / wc)
}

/// D. Extract a creator's stylometric `VoiceDnaProfile`.
pub fn extract_voice_dna(creator_id: &str, samples: &[&str], forbidden_tokens: Vec<String>) -> SkillsResult<VoiceDnaProfile> {
    if creator_id.trim().is_empty() {
        return Err(SkillsError::MissingField { field: "creator_id" });
    }
    let joined = samples.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n");
    if joined.is_empty() {
        return Err(SkillsError::MissingField { field: "samples" });
    }
    let (avg_sentence_words, sentence_len_cv, question_ratio, ellipsis_per_100_words, first_person_ratio, lexical_diversity_ttr) =
        measure_voice_metrics(&joined);
    Ok(VoiceDnaProfile {
        creator_id: creator_id.trim().to_owned(), avg_sentence_words, sentence_len_cv,
        question_ratio, ellipsis_per_100_words, first_person_ratio, lexical_diversity_ttr, forbidden_tokens,
    })
}

/// D. Enforce a `VoiceDnaProfile` against candidate copy within `tolerance_pct`.
pub fn enforce_voice_dna(profile: &VoiceDnaProfile, candidate: &str, tolerance_pct: f32) -> SkillsResult<VoiceDriftReport> {
    let trimmed = candidate.trim();
    if trimmed.is_empty() {
        return Err(SkillsError::MissingField { field: "candidate" });
    }
    let lower = trimmed.to_ascii_lowercase();
    let forbidden_hits: Vec<String> = profile.forbidden_tokens.iter()
        .filter(|t| !t.trim().is_empty() && lower.contains(&t.to_ascii_lowercase()))
        .cloned()
        .collect();
    let (avg_sw, cv, q_ratio, ellip, fp_ratio, ttr) = measure_voice_metrics(trimmed);
    let checks = [
        ("avg_sentence_words", profile.avg_sentence_words, avg_sw),
        ("sentence_len_cv", profile.sentence_len_cv, cv),
        ("question_ratio", profile.question_ratio, q_ratio),
        ("ellipsis_per_100_words", profile.ellipsis_per_100_words, ellip),
        ("first_person_ratio", profile.first_person_ratio, fp_ratio),
        ("lexical_diversity_ttr", profile.lexical_diversity_ttr, ttr),
    ];
    let mut drift_notes = Vec::new();
    let mut drift_sum = 0.0f32;
    for (name, base, actual) in checks {
        let d = if base.abs() < 0.01 { (actual - base).abs() } else { (actual - base).abs() / base.abs() }.min(1.0);
        drift_sum += d;
        if d * 100.0 > tolerance_pct {
            drift_notes.push(format!("{name}: expected {base:.2}, got {actual:.2}"));
        }
    }
    let avg_drift_pct = (drift_sum / checks.len() as f32) * 100.0;
    let penalty = (forbidden_hits.len() as f32) * 20.0;
    Ok(VoiceDriftReport {
        fidelity_score_0_100: (100.0 - avg_drift_pct - penalty).clamp(0.0, 100.0) as u8,
        within_tolerance: forbidden_hits.is_empty() && avg_drift_pct <= tolerance_pct,
        forbidden_hits,
        drift_notes,
    })
}
