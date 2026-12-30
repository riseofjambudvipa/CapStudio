// SPDX-License-Identifier: Apache-2.0

//! Clean-room `dotLottie v2.0` ZIP container parser, cycle-safe precomp/parent
//! resolver, trim-path wrapper, finite-state machine, and Oklab brand-kit theme
//! slot injector (`M38.2`, zero ThorVG C++).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::error::{TextError, TextResult};
use crate::svg_trim::{TrimPathSpec, trim_svg_path};

/// Maximum decompressed `.lottie` archive size accepted (8 MiB).
pub const MAX_LOTTIE_ARCHIVE_BYTES: usize = 8 * 1024 * 1024;
/// Maximum number of entries allowed inside a `.lottie` archive.
pub const MAX_LOTTIE_ENTRIES: usize = 256;
/// Maximum precomp/parent nesting depth before rejecting cycles.
pub const MAX_PRECOMP_DEPTH: usize = 16;

/// Validated `.lottie` v2.0 manifest metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DotLottieManifest {
    /// Spec version (must start with `"2"`).
    pub version: String,
    /// Animation identifiers listed in `manifest.json`.
    pub animations: Vec<String>,
    /// Optional theme identifiers.
    #[serde(default)]
    pub themes: Vec<String>,
    /// Optional state machine identifiers.
    #[serde(default)]
    pub states: Vec<String>,
}

/// Precomp / layer node used for cycle-safe parent & precomp resolution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LottieLayerNode {
    /// Unique layer identifier.
    pub id: String,
    /// Optional parent layer identifier.
    pub parent_id: Option<String>,
    /// Optional referenced precomp asset identifier.
    pub precomp_ref: Option<String>,
}

/// Finite-state machine trigger event for `.lottie` v2.0 interactivity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LottieFsmEvent {
    /// User pointer tap/press trigger.
    PointerDown,
    /// Current animation playback completed.
    Complete,
    /// Audio beat onset trigger from CapStudio timeline.
    AudioBeat,
    /// Named custom event trigger.
    Custom(String),
}

/// Single deterministic FSM transition rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LottieFsmTransition {
    /// Source state name.
    pub from_state: String,
    /// Trigger event.
    pub event: LottieFsmEvent,
    /// Destination state name.
    pub to_state: String,
}

/// Pure-Rust `dotLottie v2.0` state machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DotLottieFsm {
    /// Currently active state name.
    pub current_state: String,
    /// Mapping from state name to animation ID.
    pub state_animations: BTreeMap<String, String>,
    /// Deterministic transition table.
    pub transitions: Vec<LottieFsmTransition>,
}

impl DotLottieFsm {
    /// Validates FSM integrity and advances state on `event`.
    pub fn trigger(&mut self, event: &LottieFsmEvent) -> TextResult<String> {
        if !self.state_animations.contains_key(&self.current_state) {
            return Err(TextError::InvalidArgument(format!(
                "unknown current FSM state `{}`",
                self.current_state
            )));
        }
        if let Some(tr) = self
            .transitions
            .iter()
            .find(|t| t.from_state == self.current_state && &t.event == event)
        {
            if !self.state_animations.contains_key(&tr.to_state) {
                return Err(TextError::InvalidArgument(format!(
                    "transition targets unknown state `{}`",
                    tr.to_state
                )));
            }
            self.current_state = tr.to_state.clone();
        }
        self.state_animations
            .get(&self.current_state)
            .cloned()
            .ok_or_else(|| TextError::InvalidArgument("missing active state animation".into()))
    }
}

/// Oklab perceptual color triplet `(L, a, b)`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OklabColor {
    /// Perceptual lightness in `[0.0, 1.0]`.
    pub l: f64,
    /// Green-red axis.
    pub a: f64,
    /// Blue-yellow axis.
    pub b: f64,
}

/// Summary of a parsed and validated `.lottie` v2.0 rig.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DotLottieRigSummary {
    /// Parsed manifest.
    pub manifest: DotLottieManifest,
    /// Validated safe relative entry paths extracted from the ZIP container.
    pub entry_paths: Vec<String>,
    /// Injected Oklab-adjusted brand theme hex colors keyed by slot ID.
    pub theme_slots: BTreeMap<String, String>,
}

/// Enforces strict Zip-Slip & path-traversal safety for `.lottie` archive entries.
pub fn validate_lottie_archive_entry_path(rel_path: &str) -> TextResult<String> {
    if rel_path.is_empty()
        || rel_path.len() > 256
        || rel_path.contains('\0')
        || rel_path.contains('\\')
        || rel_path.starts_with('/')
        || rel_path.contains(':')
    {
        return Err(TextError::InvalidArgument(format!(
            "unsafe dotLottie archive path `{rel_path}`"
        )));
    }
    for segment in rel_path.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err(TextError::InvalidArgument(format!(
                "path traversal segment in dotLottie entry `{rel_path}`"
            )));
        }
    }
    Ok(rel_path.to_string())
}

/// Parses a stored (uncompressed `method == 0`) `.lottie` v2.0 ZIP byte buffer
/// with strict Zip-Slip and zip-bomb bounds.
pub fn parse_dotlottie_v2_zip(archive_bytes: &[u8]) -> TextResult<BTreeMap<String, Vec<u8>>> {
    if archive_bytes.len() < 30 || archive_bytes.len() > MAX_LOTTIE_ARCHIVE_BYTES {
        return Err(TextError::InvalidArgument(
            "dotLottie archive size out of bounds".into(),
        ));
    }
    let mut entries = BTreeMap::new();
    let mut offset = 0usize;
    let mut total_uncompressed = 0usize;

    while offset + 4 <= archive_bytes.len() {
        let sig = u32::from_le_bytes([
            archive_bytes[offset],
            archive_bytes[offset + 1],
            archive_bytes[offset + 2],
            archive_bytes[offset + 3],
        ]);
        if sig == 0x0201_4b50 || sig == 0x0605_4b50 {
            break;
        }
        if sig != 0x0403_4b50 {
            return Err(TextError::InvalidArgument(
                "invalid ZIP local file header signature".into(),
            ));
        }
        if offset + 30 > archive_bytes.len() {
            return Err(TextError::InvalidArgument(
                "truncated ZIP local file header".into(),
            ));
        }
        let flags = u16::from_le_bytes([archive_bytes[offset + 6], archive_bytes[offset + 7]]);
        if flags & 0x0008 != 0 {
            return Err(TextError::InvalidArgument("ZIP data-descriptor flag is unsupported".into()));
        }
        let method = u16::from_le_bytes([archive_bytes[offset + 8], archive_bytes[offset + 9]]);
        if method != 0 {
            return Err(TextError::InvalidArgument(format!("unsupported ZIP compression method {method}")));
        }
        let comp_size = u32::from_le_bytes(archive_bytes[offset + 18..offset + 22].try_into().unwrap_or([0; 4])) as usize;
        let uncomp_size = u32::from_le_bytes(archive_bytes[offset + 22..offset + 26].try_into().unwrap_or([0; 4])) as usize;
        if uncomp_size != comp_size {
            return Err(TextError::InvalidArgument("stored ZIP compressed/uncompressed size mismatch".into()));
        }
        let name_len = u16::from_le_bytes([archive_bytes[offset + 26], archive_bytes[offset + 27]]) as usize;
        let extra_len = u16::from_le_bytes([archive_bytes[offset + 28], archive_bytes[offset + 29]]) as usize;
        let name_start = offset + 30;
        let name_end = name_start.checked_add(name_len).ok_or_else(|| TextError::InvalidArgument("ZIP header overflow".into()))?;
        let data_start = name_end.checked_add(extra_len).ok_or_else(|| TextError::InvalidArgument("ZIP header overflow".into()))?;
        let data_end = data_start.checked_add(comp_size).ok_or_else(|| TextError::InvalidArgument("ZIP payload overflow".into()))?;
        if data_end > archive_bytes.len() {
            return Err(TextError::InvalidArgument("ZIP entry payload exceeds archive length".into()));
        }
        let name_str = std::str::from_utf8(&archive_bytes[name_start..name_end])
            .map_err(|_| TextError::InvalidArgument("non-UTF8 ZIP entry path".into()))?;
        let safe_name = validate_lottie_archive_entry_path(name_str)?;

        total_uncompressed = total_uncompressed.saturating_add(comp_size);
        if total_uncompressed > MAX_LOTTIE_ARCHIVE_BYTES || entries.len() >= MAX_LOTTIE_ENTRIES {
            return Err(TextError::InvalidArgument("dotLottie archive exceeds entry or byte safety cap".into()));
        }
        if entries.contains_key(&safe_name) {
            return Err(TextError::InvalidArgument(format!("duplicate dotLottie ZIP entry `{safe_name}`")));
        }
        entries.insert(safe_name, archive_bytes[data_start..data_end].to_vec());
        offset = data_end;
    }

    if entries.is_empty() {
        return Err(TextError::InvalidArgument("dotLottie archive contained zero entries".into()));
    }
    Ok(entries)
}

/// Validates a `.lottie` v2.0 archive and injects Oklab brand-kit theme colors.
pub fn inspect_dotlottie_v2_rig(
    archive_bytes: &[u8],
    brand_slot_hex: &BTreeMap<String, String>,
    lightness_boost: f64,
) -> TextResult<DotLottieRigSummary> {
    if !lightness_boost.is_finite() || !(-0.35..=0.35).contains(&lightness_boost) {
        return Err(TextError::InvalidArgument("lightness_boost must be finite within [-0.35, 0.35]".into()));
    }
    let entries = parse_dotlottie_v2_zip(archive_bytes)?;
    let manifest_bytes = entries
        .get("manifest.json")
        .ok_or_else(|| TextError::InvalidArgument("missing manifest.json in .lottie".into()))?;
    let manifest: DotLottieManifest = serde_json::from_slice(manifest_bytes)
        .map_err(|e| TextError::InvalidArgument(format!("invalid manifest.json: {e}")))?;
    if !manifest.version.starts_with('2') || manifest.animations.is_empty() {
        return Err(TextError::InvalidArgument("dotLottie manifest must declare version 2.x and >= 1 animation".into()));
    }
    let mut theme_slots = BTreeMap::new();
    for (slot, hex) in brand_slot_hex {
        let mut lab = hex_to_oklab(hex)?;
        lab.l = (lab.l + lightness_boost).clamp(0.05, 0.98);
        theme_slots.insert(slot.clone(), oklab_to_hex(lab));
    }
    Ok(DotLottieRigSummary {
        manifest,
        entry_paths: entries.keys().cloned().collect(),
        theme_slots,
    })
}

/// Validates that layer parent/precomp references form a cycle-free DAG within `MAX_PRECOMP_DEPTH`.
pub fn validate_precomp_hierarchy(layers: &[LottieLayerNode]) -> TextResult<usize> {
    let by_id: BTreeMap<&str, &LottieLayerNode> =
        layers.iter().map(|l| (l.id.as_str(), l)).collect();
    let mut memo: BTreeMap<&str, usize> = BTreeMap::new();
    let mut visiting: BTreeSet<&str> = BTreeSet::new();
    fn dfs<'a>(
        id: &'a str,
        depth: usize,
        by_id: &BTreeMap<&'a str, &'a LottieLayerNode>,
        memo: &mut BTreeMap<&'a str, usize>,
        visiting: &mut BTreeSet<&'a str>,
    ) -> TextResult<usize> {
        if depth > MAX_PRECOMP_DEPTH {
            return Err(TextError::InvalidArgument(format!("depth overflow detected at layer `{id}`")));
        }
        if let Some(&d) = memo.get(id) {
            if depth.saturating_add(d) > MAX_PRECOMP_DEPTH {
                return Err(TextError::InvalidArgument(format!("depth overflow detected at layer `{id}`")));
            }
            return Ok(d);
        }
        if !visiting.insert(id) {
            return Err(TextError::InvalidArgument(format!("cycle detected at layer `{id}`")));
        }
        let mut best = 0usize;
        if let Some(node) = by_id.get(id) {
            for next_id in [node.parent_id.as_deref(), node.precomp_ref.as_deref()].into_iter().flatten() {
                let child_d = dfs(next_id, depth + 1, by_id, memo, visiting)?;
                let d = child_d.saturating_add(1);
                if d > MAX_PRECOMP_DEPTH {
                    return Err(TextError::InvalidArgument(format!("depth overflow detected at layer `{id}`")));
                }
                best = best.max(d);
            }
        }
        visiting.remove(id);
        memo.insert(id, best);
        Ok(best)
    }
    let mut max_depth = 0usize;
    for layer in layers {
        max_depth = max_depth.max(dfs(layer.id.as_str(), 0, &by_id, &mut memo, &mut visiting)?);
    }
    Ok(max_depth)
}

/// Evaluates Lottie trim-path `(start_pct, end_pct, offset_deg)` with deterministic
/// modulo-360 wrapping and delegates arclength slicing to `kurbo` (`trim_svg_path`).
pub fn trim_lottie_svg_path(
    svg_d: &str,
    start_pct: f64,
    end_pct: f64,
    offset_deg: f64,
) -> TextResult<Vec<String>> {
    if !start_pct.is_finite()
        || !end_pct.is_finite()
        || !offset_deg.is_finite()
        || !(0.0..=100.0).contains(&start_pct)
        || !(0.0..=100.0).contains(&end_pct)
    {
        return Err(TextError::InvalidTrimRange(
            "trim percentages must be in [0, 100] and offset finite".into(),
        ));
    }
    let (lo, hi) = if start_pct <= end_pct {
        (start_pct / 100.0, end_pct / 100.0)
    } else {
        (end_pct / 100.0, start_pct / 100.0)
    };
    let shift = (offset_deg.rem_euclid(360.0)) / 360.0;
    let s = (lo + shift).rem_euclid(1.0);
    let e = (hi + shift).rem_euclid(1.0);
    if (hi - lo).abs() < 1e-6 {
        return Ok(Vec::new());
    }
    if s < e {
        let seg = trim_svg_path(
            svg_d,
            TrimPathSpec {
                start_fraction: s,
                end_fraction: e,
                accuracy: 1e-3,
            },
        )?;
        Ok(vec![seg.svg_path_data])
    } else {
        let mut out = Vec::new();
        if s < 1.0 - 1e-6 {
            out.push(
                trim_svg_path(
                    svg_d,
                    TrimPathSpec {
                        start_fraction: s,
                        end_fraction: 1.0,
                        accuracy: 1e-3,
                    },
                )?
                .svg_path_data,
            );
        }
        if e > 1e-6 {
            out.push(
                trim_svg_path(
                    svg_d,
                    TrimPathSpec {
                        start_fraction: 0.0,
                        end_fraction: e,
                        accuracy: 1e-3,
                    },
                )?
                .svg_path_data,
            );
        }
        Ok(out)
    }
}

/// Converts sRGB `#RRGGBB` to Oklab `(L, a, b)`.
pub fn hex_to_oklab(hex: &str) -> TextResult<OklabColor> {
    let raw = hex.trim();
    if raw.len() != 7 || !raw.is_ascii() || !raw.starts_with('#') {
        return Err(TextError::InvalidArgument(format!(
            "expected #RRGGBB color, got `{hex}`"
        )));
    }
    let r = u8::from_str_radix(&raw[1..3], 16)
        .map_err(|_| TextError::InvalidArgument("invalid hex red".into()))?;
    let g = u8::from_str_radix(&raw[3..5], 16)
        .map_err(|_| TextError::InvalidArgument("invalid hex green".into()))?;
    let b = u8::from_str_radix(&raw[5..7], 16)
        .map_err(|_| TextError::InvalidArgument("invalid hex blue".into()))?;

    let lr = srgb_to_linear(f64::from(r) / 255.0);
    let lg = srgb_to_linear(f64::from(g) / 255.0);
    let lb = srgb_to_linear(f64::from(b) / 255.0);

    let l = (0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb).cbrt();
    let m = (0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb).cbrt();
    let s = (0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb).cbrt();

    Ok(OklabColor {
        l: 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        a: 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        b: 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    })
}

/// Converts Oklab `(L, a, b)` back to sRGB `#RRGGBB`.
#[must_use]
pub fn oklab_to_hex(lab: OklabColor) -> String {
    let l_ = lab.l + 0.3963377774 * lab.a + 0.2158037573 * lab.b;
    let m_ = lab.l - 0.1055613458 * lab.a - 0.0638541728 * lab.b;
    let s_ = lab.l - 0.0894841775 * lab.a - 1.2914855480 * lab.b;

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    let r = linear_to_srgb(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s);
    let g = linear_to_srgb(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s);
    let b = linear_to_srgb(-0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s);

    format!(
        "#{:02X}{:02X}{:02X}",
        (r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (b.clamp(0.0, 1.0) * 255.0).round() as u8
    )
}

fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f64) -> f64 {
    let v = c.clamp(0.0, 1.0);
    if v <= 0.0031308 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}
