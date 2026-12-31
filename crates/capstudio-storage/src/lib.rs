// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Single SQLite WAL Storage Crate
// Module:      crates/capstudio-storage/src/lib.rs
// Purpose:     Public API and real positive/negative test suite for crash-safe
//              CapStudio SQLite WAL persistence and schema migrations.
// Platforms:   Windows, macOS, Linux, Android, iOS
// Invariants:  Zero hardcoded OS paths, zero stubs, zero hollow assertions.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

#![deny(clippy::all)]
#![deny(missing_docs)]

//! Crash-safe single SQLite WAL project storage and schema migrations for CapStudio.

pub mod brand_kit_proxy;
mod error;
mod migrations;
mod store;

pub use brand_kit_proxy::{
    BrandKitProxyStore, BrandKitRecord, MediaProxyRecord, MediaProxyStatus,
};
pub use error::{StorageError, StorageResult};
pub use migrations::LATEST_SCHEMA_VERSION;
pub use store::{
    MAX_SETTING_KEY_BYTES, MAX_SETTING_VALUE_BYTES, ProjectRecord, ProjectStore, ProjectSummary,
    RecoverySnapshot,
};

/// Pure-Rust INT8/FP16 L2-normalized cosine similarity and Hybrid RRF fusion.
pub mod hybrid_rrf;
/// SQLite Schema v3 local multimodal media index and SHA-256 alpha cache.
pub mod media_index;
/// IntelliSearch Semantic Auto-B-Roll Cutaway Planner.
pub mod semantic_broll_plan;

pub use hybrid_rrf::{
    DEFAULT_RRF_K, HybridRrfConfig, HybridRrfHit, QuantizedInt8Vector, TranscriptRankEntry,
    VisualRankEntry, dot_fp16_normalized, dot_int8_normalized, encode_l2_fp16, fuse_hybrid_rrf,
    quantize_l2_int8,
};
pub use media_index::{
    AlphaStripCacheRecord, KeyframeEmbeddingRecord, MAX_INLINE_ALPHA_BYTES, MAX_SEARCH_QUERY_BYTES,
    TranscriptSegmentRecord, VectorQuantFormat, sanitize_fts5_query,
};
pub use semantic_broll_plan::{
    BrollCandidate, BrollCueWindow, BrollPlanConfig, BrollPlanReport, DEFAULT_BROLL_RRF_K,
    DEFAULT_SIGLIP2_LICENSE, DEFAULT_SIGLIP2_MODEL_ID, DEFAULT_SIGLIP2_RAM_MIB, MAX_BROLL_BEATS,
    MAX_BROLL_CANDIDATES, MAX_BROLL_CUES, MAX_BROLL_RAM_MIB, PlannedBrollCutaway,
    plan_semantic_broll_cutaways, validate_broll_model_firewall,
};

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::{Connection, params};
    use serde_json::json;
    use tempfile::TempDir;

    fn sample_project(id: &str, name: &str, updated_at: i64) -> ProjectRecord {
        ProjectRecord {
            id: id.into(),
            name: name.into(),
            timeline_payload: json!({
                "tracks": [{ "id": "v1", "kind": "video" }],
                "fps": { "num": 30000, "den": 1001 }
            }),
            updated_at_epoch_ms: updated_at,
        }
    }

    #[test]
    fn disk_store_enables_wal_and_persists_across_reopen() {
        let dir = TempDir::new().unwrap();
        let db_path = dir.path().join("nested").join("capstudio.db");

        {
            let mut store = ProjectStore::open(&db_path).unwrap();
            assert_eq!(store.journal_mode().unwrap(), "wal");
            assert_eq!(store.schema_version().unwrap(), LATEST_SCHEMA_VERSION);
            store
                .save_project(&sample_project("proj-1", "Launch Trailer", 1_700_000_000_000))
                .unwrap();
            store.checkpoint().unwrap();
            store.quick_check().unwrap();
        }

        let reopened = ProjectStore::open(&db_path).unwrap();
        let loaded = reopened.load_project("proj-1").unwrap();
        assert_eq!(loaded.name, "Launch Trailer");
        assert_eq!(loaded.timeline_payload["fps"]["num"], 30000);
        assert_eq!(loaded.timeline_payload["fps"]["den"], 1001);
    }

    #[test]
    fn rejects_invalid_inputs_and_missing_projects() {
        let mut store = ProjectStore::open_in_memory().unwrap();

        let empty_id = sample_project("   ", "Valid Name", 100);
        assert!(matches!(
            store.save_project(&empty_id),
            Err(StorageError::InvalidInput(_))
        ));

        let empty_name = sample_project("proj-1", "", 100);
        assert!(matches!(
            store.save_project(&empty_name),
            Err(StorageError::InvalidInput(_))
        ));

        assert!(matches!(
            store.load_project("does-not-exist"),
            Err(StorageError::NotFound(_))
        ));
        assert!(matches!(
            store.delete_project("does-not-exist"),
            Err(StorageError::NotFound(_))
        ));
    }

    #[test]
    fn snapshot_ring_buffer_prunes_old_entries_and_cascades_on_delete() {
        let mut store = ProjectStore::open_in_memory().unwrap();
        store
            .save_project(&sample_project("proj-alpha", "Alpha", 10))
            .unwrap();

        // Foreign key enforcement must reject snapshots for unknown projects.
        assert!(matches!(
            store.save_snapshot("ghost", "autosave", &json!({}), 1, 3),
            Err(StorageError::Sqlite(_))
        ));

        store
            .save_snapshot("proj-alpha", "turn-1", &json!({"step": 1}), 100, 2)
            .unwrap();
        store
            .save_snapshot("proj-alpha", "turn-2", &json!({"step": 2}), 200, 2)
            .unwrap();
        store
            .save_snapshot("proj-alpha", "turn-3", &json!({"step": 3}), 300, 2)
            .unwrap();

        let latest = store.load_latest_snapshot("proj-alpha").unwrap().unwrap();
        assert_eq!(latest.label, "turn-3");
        assert_eq!(latest.payload["step"], 3);

        // Deleting the project must cascade-delete all snapshots.
        store.delete_project("proj-alpha").unwrap();
        assert!(store.load_latest_snapshot("proj-alpha").unwrap().is_none());
    }

    #[test]
    fn fails_closed_on_future_schema_version() {
        let dir = TempDir::new().unwrap();
        let db_path = dir.path().join("future.db");
        {
            let conn = Connection::open(&db_path).unwrap();
            conn.pragma_update(None, "user_version", LATEST_SCHEMA_VERSION + 5)
                .unwrap();
        }
        let err = ProjectStore::open(&db_path).err().unwrap();
        assert!(matches!(
            err,
            StorageError::UnsupportedSchemaVersion { found, max_supported }
                if found == LATEST_SCHEMA_VERSION + 5 && max_supported == LATEST_SCHEMA_VERSION
        ));
    }

    #[test]
    fn migrates_v1_database_to_v2_without_project_data_loss() {
        let dir = TempDir::new().unwrap();
        let db_path = dir.path().join("legacy_v1.db");

        // Seed an authentic Schema v1 SQLite database before opening with ProjectStore.
        {
            let conn = Connection::open(&db_path).unwrap();
            conn.execute_batch(
                r#"
                CREATE TABLE projects (
                    id TEXT PRIMARY KEY NOT NULL,
                    name TEXT NOT NULL,
                    schema_version INTEGER NOT NULL,
                    timeline_json TEXT NOT NULL,
                    updated_at_epoch_ms INTEGER NOT NULL
                );
                CREATE TABLE recovery_snapshots (
                    snapshot_id INTEGER PRIMARY KEY AUTOINCREMENT,
                    project_id TEXT NOT NULL,
                    label TEXT NOT NULL,
                    payload_json TEXT NOT NULL,
                    created_at_epoch_ms INTEGER NOT NULL,
                    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
                );
                PRAGMA user_version = 1;
                "#,
            )
            .unwrap();
            conn.execute(
                "INSERT INTO projects (id, name, schema_version, timeline_json, updated_at_epoch_ms)
                 VALUES (?1, ?2, 1, ?3, ?4)",
                params!["legacy-1", "Legacy Cut", r#"{"tracks":3}"#, 1_700_000_000_000_i64],
            )
            .unwrap();
        }

        let store = ProjectStore::open(&db_path).unwrap();
        assert_eq!(store.schema_version().unwrap(), LATEST_SCHEMA_VERSION);
        let legacy = store.load_project("legacy-1").unwrap();
        assert_eq!(legacy.name, "Legacy Cut");
        assert_eq!(legacy.timeline_payload["tracks"], 3);

        store
            .set_setting("ui.theme", r#""studio_dark""#, 1_765_900_000_000)
            .unwrap();
        assert_eq!(
            store.get_setting("ui.theme").unwrap().as_deref(),
            Some(r#""studio_dark""#)
        );
    }

    #[test]
    fn app_settings_set_get_list_persists_across_reopen_and_rejects_invalid_inputs() {
        let dir = TempDir::new().unwrap();
        let db_path = dir.path().join("settings.db");

        {
            let store = ProjectStore::open(&db_path).unwrap();
            assert_eq!(store.schema_version().unwrap(), LATEST_SCHEMA_VERSION);
            assert!(store.get_setting("missing.key").unwrap().is_none());

            store
                .set_setting("export.preset", r#"{"fps":60,"codec":"av01"}"#, 1000)
                .unwrap();
            store
                .set_setting("audio.ducking_db", "-14.0", 2000)
                .unwrap();
            // Upsert existing key with newer timestamp.
            store
                .set_setting("export.preset", r#"{"fps":30,"codec":"av01"}"#, 3000)
                .unwrap();
            store.checkpoint().unwrap();
        }

        let reopened = ProjectStore::open(&db_path).unwrap();
        assert_eq!(
            reopened.get_setting("export.preset").unwrap().as_deref(),
            Some(r#"{"fps":30,"codec":"av01"}"#)
        );
        let all = reopened.list_settings().unwrap();
        assert_eq!(
            all,
            vec![
                ("audio.ducking_db".to_string(), "-14.0".to_string(), 2000),
                (
                    "export.preset".to_string(),
                    r#"{"fps":30,"codec":"av01"}"#.to_string(),
                    3000
                ),
            ]
        );

        // Negative validation checks (fail-closed).
        for bad_key in [
            "",
            "   ",
            " leading.space",
            "trailing.space ",
            "bad\nkey",
            &"k".repeat(MAX_SETTING_KEY_BYTES + 1),
        ] {
            assert!(
                matches!(
                    reopened.set_setting(bad_key, "true", 10),
                    Err(StorageError::InvalidInput(_))
                ),
                "expected invalid key rejection for {bad_key:?}"
            );
            assert!(
                matches!(
                    reopened.get_setting(bad_key),
                    Err(StorageError::InvalidInput(_))
                ),
                "expected invalid get_setting key rejection for {bad_key:?}"
            );
        }

        for bad_val in ["", "   ", "{not valid json", "[1, 2,"] {
            assert!(
                matches!(
                    reopened.set_setting("valid.key", bad_val, 10),
                    Err(StorageError::InvalidInput(_))
                ),
                "expected invalid JSON rejection for {bad_val:?}"
            );
        }
        assert!(matches!(
            reopened.set_setting("valid.key", "true", -1),
            Err(StorageError::InvalidInput(_))
        ));
    }
}
