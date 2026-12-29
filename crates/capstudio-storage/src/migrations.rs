// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — SQLite Schema Migrations
// Module:      crates/capstudio-storage/src/migrations.rs
// Purpose:     Deterministic, idempotent, transactional SQLite schema
//              migrations tracked via `PRAGMA user_version`.
// Platforms:   Windows, macOS, Linux, Android, iOS
// Invariants:  Each migration executes atomically inside a transaction;
//              downgrading a newer database fails closed.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use rusqlite::Connection;

use crate::error::{StorageError, StorageResult};

/// Current authoritative CapStudio SQLite schema version.
pub const LATEST_SCHEMA_VERSION: u32 = 3;

struct Migration {
    version: u32,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        sql: r#"
        CREATE TABLE IF NOT EXISTS projects (
            id TEXT PRIMARY KEY NOT NULL,
            name TEXT NOT NULL,
            schema_version INTEGER NOT NULL,
            timeline_json TEXT NOT NULL,
            updated_at_epoch_ms INTEGER NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_projects_updated_at
            ON projects (updated_at_epoch_ms DESC);

        CREATE TABLE IF NOT EXISTS recovery_snapshots (
            snapshot_id INTEGER PRIMARY KEY AUTOINCREMENT,
            project_id TEXT NOT NULL,
            label TEXT NOT NULL,
            payload_json TEXT NOT NULL,
            created_at_epoch_ms INTEGER NOT NULL,
            FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_snapshots_project_created
            ON recovery_snapshots (project_id, created_at_epoch_ms DESC, snapshot_id DESC);
    "#,
    },
    Migration {
        version: 2,
        sql: r#"
        CREATE TABLE IF NOT EXISTS app_settings (
            key TEXT PRIMARY KEY,
            value_json TEXT NOT NULL,
            updated_at_ms INTEGER NOT NULL
        );
    "#,
    },
    Migration {
        version: 3,
        sql: r#"
        CREATE TABLE IF NOT EXISTS keyframe_embeddings (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            project_id TEXT NOT NULL,
            media_id TEXT NOT NULL,
            scene_cut_index INTEGER NOT NULL CHECK (scene_cut_index >= 0),
            timestamp_ms INTEGER NOT NULL CHECK (timestamp_ms >= 0),
            duration_ms INTEGER NOT NULL DEFAULT 0 CHECK (duration_ms >= 0),
            model_id TEXT NOT NULL,
            vector_format TEXT NOT NULL CHECK (vector_format IN ('int8', 'fp16')),
            vector_dim INTEGER NOT NULL CHECK (vector_dim > 0),
            vector_scale REAL NOT NULL DEFAULT 1.0 CHECK (vector_scale > 0.0),
            vector_blob BLOB NOT NULL,
            aesthetic_score REAL,
            updated_at_epoch_ms INTEGER NOT NULL,
            UNIQUE (project_id, media_id, scene_cut_index, model_id),
            FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_keyframe_emb_project_model
            ON keyframe_embeddings (project_id, model_id, vector_format, vector_dim);

        CREATE INDEX IF NOT EXISTS idx_keyframe_emb_media_ts
            ON keyframe_embeddings (media_id, timestamp_ms ASC);

        CREATE TABLE IF NOT EXISTS media_transcripts (
            segment_id INTEGER PRIMARY KEY AUTOINCREMENT,
            project_id TEXT NOT NULL,
            media_id TEXT NOT NULL,
            start_ms INTEGER NOT NULL CHECK (start_ms >= 0),
            end_ms INTEGER NOT NULL CHECK (end_ms >= start_ms),
            speaker_label TEXT,
            language_tag TEXT NOT NULL DEFAULT 'und',
            text_content TEXT NOT NULL,
            updated_at_epoch_ms INTEGER NOT NULL,
            FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_media_transcripts_project_media
            ON media_transcripts (project_id, media_id, start_ms ASC);

        CREATE VIRTUAL TABLE IF NOT EXISTS media_transcripts_fts USING fts5(
            text_content,
            media_id UNINDEXED,
            project_id UNINDEXED,
            start_ms UNINDEXED,
            end_ms UNINDEXED,
            content='media_transcripts',
            content_rowid='segment_id',
            tokenize='unicode61 remove_diacritics 2'
        );

        CREATE TRIGGER IF NOT EXISTS trg_media_transcripts_ai
        AFTER INSERT ON media_transcripts BEGIN
            INSERT INTO media_transcripts_fts(rowid, text_content, media_id, project_id, start_ms, end_ms)
            VALUES (new.segment_id, new.text_content, new.media_id, new.project_id, new.start_ms, new.end_ms);
        END;

        CREATE TRIGGER IF NOT EXISTS trg_media_transcripts_ad
        AFTER DELETE ON media_transcripts BEGIN
            INSERT INTO media_transcripts_fts(media_transcripts_fts, rowid, text_content, media_id, project_id, start_ms, end_ms)
            VALUES ('delete', old.segment_id, old.text_content, old.media_id, old.project_id, old.start_ms, old.end_ms);
        END;

        CREATE TRIGGER IF NOT EXISTS trg_media_transcripts_au
        AFTER UPDATE ON media_transcripts BEGIN
            INSERT INTO media_transcripts_fts(media_transcripts_fts, rowid, text_content, media_id, project_id, start_ms, end_ms)
            VALUES ('delete', old.segment_id, old.text_content, old.media_id, old.project_id, old.start_ms, old.end_ms);
            INSERT INTO media_transcripts_fts(rowid, text_content, media_id, project_id, start_ms, end_ms)
            VALUES (new.segment_id, new.text_content, new.media_id, new.project_id, new.start_ms, new.end_ms);
        END;

        CREATE TABLE IF NOT EXISTS mask_alpha_cache (
            strip_sha256 TEXT PRIMARY KEY NOT NULL,
            media_id TEXT NOT NULL,
            frame_index INTEGER NOT NULL,
            width INTEGER NOT NULL,
            height INTEGER NOT NULL,
            encoding TEXT NOT NULL,
            byte_len INTEGER NOT NULL,
            blob_path TEXT,
            alpha_blob BLOB,
            created_at_ms INTEGER NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_mask_alpha_media_frame
            ON mask_alpha_cache (media_id, frame_index);
    "#,
    },
];

/// Reads `PRAGMA user_version` from an open SQLite connection.
pub fn current_schema_version(conn: &Connection) -> StorageResult<u32> {
    let version: u32 = conn.query_row("PRAGMA user_version;", [], |row| row.get(0))?;
    Ok(version)
}

/// Applies all pending schema migrations atomically. Fails closed if the
/// database was created by a newer incompatible schema version.
pub fn apply_migrations(conn: &mut Connection) -> StorageResult<u32> {
    let mut current = current_schema_version(conn)?;
    if current > LATEST_SCHEMA_VERSION {
        return Err(StorageError::UnsupportedSchemaVersion {
            found: current,
            max_supported: LATEST_SCHEMA_VERSION,
        });
    }

    for migration in MIGRATIONS {
        if migration.version > current {
            let tx = conn.transaction()?;
            tx.execute_batch(migration.sql)?;
            tx.pragma_update(None, "user_version", migration.version)?;
            tx.commit()?;
            current = migration.version;
        }
    }

    Ok(current)
}
