// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Async background MP4 export job registry & C-ABI hooks (`start`, `poll`, `cancel`).
//!
//! Spawns a dedicated `std::thread` running the live `capstudio-render` compositor +
//! `capstudio-container` AV1+Opus MP4 muxer pipeline with an `AtomicBool` cancellation
//! token checked between every frame.

use std::collections::BTreeMap;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;

use capstudio_container::mp4_pipeline::{
    EncodedAudioPacket, EncodedVideoPacket, Mp4ExportConfig, Mp4MediaMuxer,
};
use capstudio_render::compositor::{CompositorEngine, rgba8_to_yuv420p};
use capstudio_render::graph::RenderMode;
use capstudio_render::oracle::{render_cpu_reference_frame, verify_preview_export_parity};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_media::{SampleMp4ExportParams, build_animated_plans, validate_safe_mp4_path};

/// Lifecycle state of an asynchronous background export job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportJobState {
    Queued,
    Running,
    Completed,
    Cancelled,
    Failed,
}

impl ExportJobState {
    const fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Cancelled | Self::Failed)
    }
}

/// JSON request payload accepted by [`capstudio_export_job_start`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportJobRequest {
    /// Destination `.mp4` path (validated against path traversal).
    pub output_path: String,
    /// Optional render and muxing parameters (defaults match `SampleMp4ExportParams`).
    #[serde(flatten)]
    pub params: SampleMp4ExportParams,
}

#[derive(Debug, Clone)]
struct ExportJobStatus {
    state: ExportJobState,
    progress_pct: u8,
    frames_completed: u32,
    frame_count: u32,
    output_path: String,
    file_size_bytes: Option<u64>,
    error: Option<String>,
}

struct ExportJobEntry {
    cancel_token: Arc<AtomicBool>,
    status: Mutex<ExportJobStatus>,
}

static NEXT_JOB_ID: AtomicU64 = AtomicU64::new(1);
static JOB_REGISTRY: OnceLock<Mutex<BTreeMap<u64, Arc<ExportJobEntry>>>> = OnceLock::new();

fn registry() -> &'static Mutex<BTreeMap<u64, Arc<ExportJobEntry>>> {
    JOB_REGISTRY.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn update_status(entry: &ExportJobEntry, updater: impl FnOnce(&mut ExportJobStatus)) {
    if let Ok(mut guard) = entry.status.lock() {
        updater(&mut guard);
    }
}

const MAX_ACTIVE_EXPORT_JOBS: usize = 8;

fn run_export_job(
    entry: Arc<ExportJobEntry>,
    output_path: PathBuf,
    params: SampleMp4ExportParams,
) {
    let outcome = catch_unwind(AssertUnwindSafe(|| -> Result<u64, Option<String>> {
        let mut cancelled_before_start = false;
        update_status(&entry, |s| {
            if entry.cancel_token.load(Ordering::SeqCst) || s.state == ExportJobState::Cancelled {
                s.state = ExportJobState::Cancelled;
                cancelled_before_start = true;
            } else {
                s.state = ExportJobState::Running;
            }
        });
        if cancelled_before_start {
            return Err(None);
        }

        let compositor = CompositorEngine::new(params.surface_tier, false);
        let plans = build_animated_plans(&params);
        let total_frames = plans.len();

        let video_timescale = params
            .fps
            .checked_mul(1_000)
            .ok_or_else(|| Some("video timescale overflow".to_string()))?;

        let mp4_config = Mp4ExportConfig {
            width: params.width,
            height: params.height,
            video_timescale,
            audio_sample_rate: params.audio_sample_rate,
            audio_channels: params.audio_channels,
            expected_video_samples: total_frames,
            expected_audio_samples: if params.include_audio {
                total_frames
            } else {
                0
            },
        };
        let mut muxer = Mp4MediaMuxer::new(mp4_config)
            .map_err(|e| Some(format!("mp4 muxer init failed: {e}")))?;

        let audio_ticks_per_frame = (params.audio_sample_rate / params.fps).max(1);

        for (idx, plan) in plans.iter().enumerate() {
            if entry.cancel_token.load(Ordering::SeqCst) {
                return Err(None);
            }

            let pass = compositor
                .render_pass(plan)
                .map_err(|e| Some(format!("compositor render failed at frame {idx}: {e}")))?;

            if params.verify_parity {
                let mut counterpart = plan.clone();
                counterpart.mode = match plan.mode {
                    RenderMode::Preview => RenderMode::Export,
                    RenderMode::Export => RenderMode::Preview,
                };
                let reference = render_cpu_reference_frame(&counterpart)
                    .map_err(|e| Some(format!("parity reference failed at frame {idx}: {e}")))?;
                verify_preview_export_parity(&pass.rgba_frame, &reference, 0)
                    .map_err(|e| Some(format!("preview/export parity failed at frame {idx}: {e}")))?;
            }

            let yuv = rgba8_to_yuv420p(&pass.rgba_frame)
                .map_err(|e| Some(format!("yuv420p conversion failed at frame {idx}: {e}")))?;
            muxer
                .push_video_packet(&EncodedVideoPacket {
                    duration_ticks: 1_000,
                    keyframe: (idx as u32).is_multiple_of(params.fps.max(1)),
                    payload: yuv.to_contiguous_bytes(),
                })
                .map_err(|e| Some(format!("video mux failed at frame {idx}: {e}")))?;

            if params.include_audio {
                let mut opus_silence = vec![0xF8_u8, 0xFF, 0xFE, 0x00, 0x00, 0x00, 0x00, 0x00];
                opus_silence.extend_from_slice(&(idx as u32).to_be_bytes());
                muxer
                    .push_audio_packet(&EncodedAudioPacket {
                        duration_ticks: audio_ticks_per_frame,
                        payload: opus_silence,
                    })
                    .map_err(|e| Some(format!("audio mux failed at frame {idx}: {e}")))?;
            }

            let completed = (idx + 1) as u32;
            let pct = (((idx + 1) * 95) / total_frames.max(1)).min(95) as u8;
            update_status(&entry, |s| {
                s.frames_completed = completed;
                s.progress_pct = pct;
            });
        }

        if entry.cancel_token.load(Ordering::SeqCst) {
            return Err(None);
        }

        let file_size_bytes = muxer
            .finalize_to_file(&output_path)
            .map_err(|e| Some(format!("mp4 finalize failed: {e}")))?;
        Ok(file_size_bytes)
    }));

    match outcome {
        Ok(Ok(file_size_bytes)) => {
            let mut cancelled_late = false;
            update_status(&entry, |s| {
                if entry.cancel_token.load(Ordering::SeqCst) {
                    s.state = ExportJobState::Cancelled;
                    s.error = None;
                    cancelled_late = true;
                } else {
                    s.state = ExportJobState::Completed;
                    s.progress_pct = 100;
                    s.frames_completed = s.frame_count;
                    s.file_size_bytes = Some(file_size_bytes);
                    s.error = None;
                }
            });
            if cancelled_late {
                let _ = std::fs::remove_file(&output_path);
            }
        }
        Ok(Err(None)) => {
            update_status(&entry, |s| {
                s.state = ExportJobState::Cancelled;
                s.error = None;
            });
        }
        Ok(Err(Some(err_msg))) => {
            update_status(&entry, |s| {
                s.state = ExportJobState::Failed;
                s.error = Some(err_msg);
            });
        }
        Err(_) => {
            update_status(&entry, |s| {
                s.state = ExportJobState::Failed;
                s.error = Some("internal panic inside background export worker".to_string());
            });
        }
    }
}

/// Starts an asynchronous background MP4 export job from `request_json` and returns a JSON
/// payload containing `job_id`, initial `state` (`"queued"`), and `output_path`.
///
/// The caller must release the returned pointer with `capstudio_string_free`.
///
/// # Safety
/// `request_json` must be null or a valid NUL-terminated UTF-8 C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_export_job_start(request_json: *const c_char) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if request_json.is_null() {
            return error_json("null request_json pointer");
        }

        // SAFETY: Non-null pointer validated above; caller guarantees NUL-terminated C string.
        let raw_bytes = unsafe { CStr::from_ptr(request_json) }.to_bytes();
        if raw_bytes.len() > 4 * 1024 * 1024 {
            return error_json("request_json exceeds 4 MiB payload limit");
        }
        let req_str = match std::str::from_utf8(raw_bytes) {
            Ok(s) => s,
            Err(err) => return error_json(&format!("invalid utf-8 in request_json: {err}")),
        };
        let req: ExportJobRequest = match serde_json::from_str(req_str) {
            Ok(parsed) => parsed,
            Err(err) => return error_json(&format!("invalid export job request json: {err}")),
        };

        let safe_path = match validate_safe_mp4_path(&req.output_path, false) {
            Ok(p) => p,
            Err(err) => return error_json(&err),
        };
        if let Err(err) = req.params.validate() {
            return error_json(&err);
        }

        let job_id = NEXT_JOB_ID.fetch_add(1, Ordering::Relaxed);
        let output_path_str = safe_path.to_string_lossy().into_owned();
        let entry = Arc::new(ExportJobEntry {
            cancel_token: Arc::new(AtomicBool::new(false)),
            status: Mutex::new(ExportJobStatus {
                state: ExportJobState::Queued,
                progress_pct: 0,
                frames_completed: 0,
                frame_count: req.params.frame_count,
                output_path: output_path_str.clone(),
                file_size_bytes: None,
                error: None,
            }),
        });

        match registry().lock() {
            Ok(mut map) => {
                let active_count = map
                    .values()
                    .filter(|e| {
                        e.status.lock().ok().is_some_and(|s| {
                            matches!(s.state, ExportJobState::Queued | ExportJobState::Running)
                        })
                    })
                    .count();
                if active_count >= MAX_ACTIVE_EXPORT_JOBS {
                    return error_json("maximum concurrent export jobs reached");
                }
                let terminal_ids: Vec<u64> = map
                    .iter()
                    .filter_map(|(&id, e)| {
                        e.status.lock().ok().and_then(|s| {
                            matches!(
                                s.state,
                                ExportJobState::Completed
                                    | ExportJobState::Failed
                                    | ExportJobState::Cancelled
                            )
                            .then_some(id)
                        })
                    })
                    .collect();
                if terminal_ids.len() >= 64 {
                    let drop_n = terminal_ids.len() - 63;
                    for old_id in terminal_ids.into_iter().take(drop_n) {
                        map.remove(&old_id);
                    }
                }
                map.insert(job_id, Arc::clone(&entry));
            }
            Err(_) => return error_json("export job registry lock poisoned"),
        }

        let worker_entry = Arc::clone(&entry);
        let worker_params = req.params;
        if let Err(err) = thread::Builder::new()
            .name(format!("capstudio-export-{job_id}"))
            .spawn(move || run_export_job(worker_entry, safe_path, worker_params))
        {
            if let Ok(mut map) = registry().lock() {
                map.remove(&job_id);
            }
            return error_json(&format!("failed to spawn export thread: {err}"));
        }

        let payload = json!({
            "ok": true,
            "job_id": job_id,
            "state": ExportJobState::Queued,
            "output_path": output_path_str,
        })
        .to_string();
        into_c_string(&payload)
    }));

    result.unwrap_or_else(|_| error_json("internal panic while starting export job"))
}

/// Polls the live status of an asynchronous export job by `job_id`, returning JSON with
/// `state` (`queued`/`running`/`completed`/`cancelled`/`failed`), `progress_pct`,
/// `output_path`, and `error`.
///
/// The caller must release the returned pointer with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_export_job_poll(job_id: u64) -> *mut c_char {
    let result = catch_unwind(|| {
        let entry = match registry().lock() {
            Ok(map) => map.get(&job_id).cloned(),
            Err(_) => return error_json("export job registry lock poisoned"),
        };
        let Some(entry) = entry else {
            return error_json(&format!("unknown export job id {job_id}"));
        };

        let status = match entry.status.lock() {
            Ok(guard) => guard.clone(),
            Err(_) => return error_json("export job status lock poisoned"),
        };

        let payload = json!({
            "ok": true,
            "job_id": job_id,
            "state": status.state,
            "progress_pct": status.progress_pct,
            "frames_completed": status.frames_completed,
            "frame_count": status.frame_count,
            "output_path": status.output_path,
            "file_size_bytes": status.file_size_bytes,
            "error": status.error,
        })
        .to_string();
        into_c_string(&payload)
    });

    result.unwrap_or_else(|_| error_json("internal panic while polling export job"))
}

/// Requests cancellation of an in-flight background export job by setting its `AtomicBool`
/// cancellation token. The worker checks the token between frames and transitions cleanly
/// to `cancelled`.
///
/// The caller must release the returned pointer with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_export_job_cancel(job_id: u64) -> *mut c_char {
    let result = catch_unwind(|| {
        let entry = match registry().lock() {
            Ok(map) => map.get(&job_id).cloned(),
            Err(_) => return error_json("export job registry lock poisoned"),
        };
        let Some(entry) = entry else {
            return error_json(&format!("unknown export job id {job_id}"));
        };

        entry.cancel_token.store(true, Ordering::SeqCst);
        let current_state = match entry.status.lock() {
            Ok(mut guard) => {
                if guard.state == ExportJobState::Queued {
                    guard.state = ExportJobState::Cancelled;
                }
                guard.state
            }
            Err(_) => return error_json("export job status lock poisoned"),
        };

        let cancel_requested = !current_state.is_terminal()
            || current_state == ExportJobState::Cancelled;
        let payload = json!({
            "ok": true,
            "job_id": job_id,
            "cancel_requested": cancel_requested,
            "state": current_state,
        })
        .to_string();
        into_c_string(&payload)
    });

    result.unwrap_or_else(|_| error_json("internal panic while cancelling export job"))
}
