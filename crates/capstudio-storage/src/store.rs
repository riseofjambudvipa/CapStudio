// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Single SQLite WAL Project Store
// Module:      crates/capstudio-storage/src/store.rs
// Purpose:     Implements crash-safe SQLite WAL persistence for CapStudio
//              projects, recovery snapshots, and app settings with atomic
//              transactions, bounded snapshot retention, and integrity checks.
// Platforms:   Windows, macOS, Linux, Android, iOS
// Invariants:  WAL mode on disk, foreign keys enforced, zero hardcoded paths,
//              every mutation runs inside an atomic SQLite transaction.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{StorageError, StorageResult};
use crate::migrations::{LATEST_SCHEMA_VERSION, apply_migrations, current_schema_version};

/// Maximum permitted byte length for an `app_settings` key.
pub const MAX_SETTING_KEY_BYTES: usize = 128;

/// Maximum permitted byte length for a serialized `app_settings` JSON value.
pub const MAX_SETTING_VALUE_BYTES: usize = 65_536;

/// Persistent CapStudio project record stored in SQLite.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectRecord {
    /// Stable unique project identifier (non-empty).
    pub id: String,
    /// Human-readable project display title (non-empty).
    pub name: String,
    /// Serialized timeline document JSON payload.
    pub timeline_payload: Value,
    /// Last modification timestamp in UTC epoch milliseconds.
    pub updated_at_epoch_ms: i64,
}

/// Lightweight summary returned by [`ProjectStore::list_projects`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSummary {
    /// Stable unique project identifier.
    pub id: String,
    /// Human-readable project display title.
    pub name: String,
    /// Last modification timestamp in UTC epoch milliseconds.
    pub updated_at_epoch_ms: i64,
}

/// Crash-recovery snapshot belonging to a project.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecoverySnapshot {
    /// Monotonic SQLite snapshot ID.
    pub snapshot_id: i64,
    /// Owning project identifier.
    pub project_id: String,
    /// Descriptive label (e.g., `"autosave"`, `"pre-ai-turn"`).
    pub label: String,
    /// Serialized snapshot JSON payload.
    pub payload: Value,
    /// Creation timestamp in UTC epoch milliseconds.
    pub created_at_epoch_ms: i64,
}

/// Single SQLite WAL project store for CapStudio.
pub struct ProjectStore {
    pub(crate) conn: Connection,
}

impl ProjectStore {
    /// Opens or creates a disk-backed CapStudio SQLite database in WAL mode.
    pub fn open(path: impl AsRef<Path>) -> StorageResult<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let mut conn = Connection::open(path)?;
        configure_connection(&conn, true)?;
        apply_migrations(&mut conn)?;
        Ok(Self { conn })
    }

    /// Opens an ephemeral in-memory SQLite database (useful for tests/sandboxes).
    pub fn open_in_memory() -> StorageResult<Self> {
        let mut conn = Connection::open_in_memory()?;
        configure_connection(&conn, false)?;
        apply_migrations(&mut conn)?;
        Ok(Self { conn })
    }

    /// Returns the active SQLite `journal_mode` pragma (e.g. `"wal"` on disk).
    pub fn journal_mode(&self) -> StorageResult<String> {
        let mode: String = self
            .conn
            .query_row("PRAGMA journal_mode;", [], |row| row.get(0))?;
        Ok(mode.to_ascii_lowercase())
    }

    /// Returns the active SQLite `PRAGMA user_version`.
    pub fn schema_version(&self) -> StorageResult<u32> {
        current_schema_version(&self.conn)
    }

    /// Atomically inserts or updates a project record.
    pub fn save_project(&mut self, record: &ProjectRecord) -> StorageResult<()> {
        validate_project(record)?;
        let timeline_json = serde_json::to_string(&record.timeline_payload)?;
        let tx = self.conn.transaction()?;
        tx.execute(
            r#"
            INSERT INTO projects (id, name, schema_version, timeline_json, updated_at_epoch_ms)
            VALUES (?1, ?2, ?3, ?4, ?5)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                schema_version = excluded.schema_version,
                timeline_json = excluded.timeline_json,
                updated_at_epoch_ms = excluded.updated_at_epoch_ms
            "#,
            params![
                record.id,
                record.name,
                LATEST_SCHEMA_VERSION,
                timeline_json,
                record.updated_at_epoch_ms
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Loads a full project record by ID.
    pub fn load_project(&self, id: &str) -> StorageResult<ProjectRecord> {
        if id.trim().is_empty() {
            return Err(StorageError::InvalidInput("project id cannot be empty".into()));
        }
        let row = self
            .conn
            .query_row(
                r#"
                SELECT id, name, timeline_json, updated_at_epoch_ms
                FROM projects
                WHERE id = ?1
                "#,
                params![id],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, i64>(3)?,
                    ))
                },
            )
            .optional()?;

        let Some((id, name, timeline_json, updated_at_epoch_ms)) = row else {
            return Err(StorageError::NotFound(id.to_owned()));
        };

        let timeline_payload: Value = serde_json::from_str(&timeline_json)?;
        Ok(ProjectRecord {
            id,
            name,
            timeline_payload,
            updated_at_epoch_ms,
        })
    }

    /// Lists all projects ordered from most recently updated to oldest.
    pub fn list_projects(&self) -> StorageResult<Vec<ProjectSummary>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, name, updated_at_epoch_ms
            FROM projects
            ORDER BY updated_at_epoch_ms DESC, id ASC
            "#,
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(ProjectSummary {
                id: r.get(0)?,
                name: r.get(1)?,
                updated_at_epoch_ms: r.get(2)?,
            })
        })?;
        let mut summaries = Vec::new();
        for item in rows {
            summaries.push(item?);
        }
        Ok(summaries)
    }

    /// Atomically deletes a project and cascades deletion to its recovery snapshots.
    pub fn delete_project(&mut self, id: &str) -> StorageResult<()> {
        if id.trim().is_empty() {
            return Err(StorageError::InvalidInput("project id cannot be empty".into()));
        }
        let tx = self.conn.transaction()?;
        let affected = tx.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
        if affected == 0 {
            return Err(StorageError::NotFound(id.to_owned()));
        }
        tx.commit()?;
        Ok(())
    }

    /// Saves a crash-recovery snapshot and prunes older snapshots beyond `max_keep`.
    pub fn save_snapshot(
        &mut self,
        project_id: &str,
        label: &str,
        payload: &Value,
        created_at_epoch_ms: i64,
        max_keep: usize,
    ) -> StorageResult<i64> {
        if project_id.trim().is_empty() || label.trim().is_empty() {
            return Err(StorageError::InvalidInput(
                "project_id and label must be non-empty".into(),
            ));
        }
        if max_keep == 0 {
            return Err(StorageError::InvalidInput(
                "max_keep must be at least 1".into(),
            ));
        }
        let payload_json = serde_json::to_string(payload)?;
        let tx = self.conn.transaction()?;
        tx.execute(
            r#"
            INSERT INTO recovery_snapshots (project_id, label, payload_json, created_at_epoch_ms)
            VALUES (?1, ?2, ?3, ?4)
            "#,
            params![project_id, label, payload_json, created_at_epoch_ms],
        )?;
        let snapshot_id = tx.last_insert_rowid();

        tx.execute(
            r#"
            DELETE FROM recovery_snapshots
            WHERE project_id = ?1
              AND snapshot_id NOT IN (
                  SELECT snapshot_id
                  FROM recovery_snapshots
                  WHERE project_id = ?1
                  ORDER BY created_at_epoch_ms DESC, snapshot_id DESC
                  LIMIT ?2
              )
            "#,
            params![project_id, i64::try_from(max_keep).unwrap_or(i64::MAX)],
        )?;
        tx.commit()?;
        Ok(snapshot_id)
    }

    /// Loads the newest recovery snapshot for a project, if one exists.
    pub fn load_latest_snapshot(
        &self,
        project_id: &str,
    ) -> StorageResult<Option<RecoverySnapshot>> {
        if project_id.trim().is_empty() {
            return Err(StorageError::InvalidInput(
                "project_id cannot be empty".into(),
            ));
        }
        let row = self
            .conn
            .query_row(
                r#"
                SELECT snapshot_id, project_id, label, payload_json, created_at_epoch_ms
                FROM recovery_snapshots
                WHERE project_id = ?1
                ORDER BY created_at_epoch_ms DESC, snapshot_id DESC
                LIMIT 1
                "#,
                params![project_id],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, i64>(4)?,
                    ))
                },
            )
            .optional()?;

        match row {
            Some((snapshot_id, project_id, label, payload_json, created_at_epoch_ms)) => {
                Ok(Some(RecoverySnapshot {
                    snapshot_id,
                    project_id,
                    label,
                    payload: serde_json::from_str(&payload_json)?,
                    created_at_epoch_ms,
                }))
            }
            None => Ok(None),
        }
    }

    /// Atomically inserts or updates a validated JSON setting in `app_settings`.
    pub fn set_setting(&self, key: &str, value_json: &str, updated_at_ms: i64) -> StorageResult<()> {
        validate_setting_key(key)?;
        validate_setting_value_json(value_json)?;
        if updated_at_ms < 0 {
            return Err(StorageError::InvalidInput(
                "updated_at_ms must be non-negative".into(),
            ));
        }
        self.conn.execute(
            r#"
            INSERT INTO app_settings (key, value_json, updated_at_ms)
            VALUES (?1, ?2, ?3)
            ON CONFLICT(key) DO UPDATE SET
                value_json = excluded.value_json,
                updated_at_ms = excluded.updated_at_ms
            "#,
            params![key, value_json, updated_at_ms],
        )?;
        Ok(())
    }

    /// Reads a single setting's JSON string from `app_settings` by validated `key`.
    pub fn get_setting(&self, key: &str) -> StorageResult<Option<String>> {
        validate_setting_key(key)?;
        let value = self
            .conn
            .query_row(
                "SELECT value_json FROM app_settings WHERE key = ?1",
                params![key],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        Ok(value)
    }

    /// Lists all persisted `(key, value_json, updated_at_ms)` tuples ordered by `key ASC`.
    pub fn list_settings(&self) -> StorageResult<Vec<(String, String, i64)>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT key, value_json, updated_at_ms
            FROM app_settings
            ORDER BY key ASC
            "#,
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?;
        let mut entries = Vec::new();
        for item in rows {
            entries.push(item?);
        }
        Ok(entries)
    }

    /// Runs a WAL truncate checkpoint to flush pages cleanly back into the main DB file.
    pub fn checkpoint(&self) -> StorageResult<()> {
        self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        Ok(())
    }

    /// Runs SQLite `PRAGMA quick_check` to verify structural database integrity.
    pub fn quick_check(&self) -> StorageResult<()> {
        let status: String = self
            .conn
            .query_row("PRAGMA quick_check;", [], |row| row.get(0))?;
        if status.eq_ignore_ascii_case("ok") {
            Ok(())
        } else {
            Err(StorageError::IntegrityFailure(status))
        }
    }
}

fn configure_connection(conn: &Connection, enable_wal: bool) -> StorageResult<()> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "busy_timeout", 5000_i64)?;
    if enable_wal {
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
    }
    Ok(())
}

fn validate_project(record: &ProjectRecord) -> StorageResult<()> {
    if record.id.trim().is_empty() {
        return Err(StorageError::InvalidInput("project id cannot be empty".into()));
    }
    if record.name.trim().is_empty() {
        return Err(StorageError::InvalidInput(
            "project name cannot be empty".into(),
        ));
    }
    Ok(())
}

fn validate_setting_key(key: &str) -> StorageResult<()> {
    if key.trim().is_empty() {
        return Err(StorageError::InvalidInput(
            "setting key cannot be empty".into(),
        ));
    }
    if key != key.trim() {
        return Err(StorageError::InvalidInput(
            "setting key must not have leading or trailing whitespace".into(),
        ));
    }
    if key.len() > MAX_SETTING_KEY_BYTES {
        return Err(StorageError::InvalidInput(format!(
            "setting key length {} exceeds maximum {MAX_SETTING_KEY_BYTES} bytes",
            key.len()
        )));
    }
    if key.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return Err(StorageError::InvalidInput(
            "setting key contains disallowed control characters".into(),
        ));
    }
    Ok(())
}

fn validate_setting_value_json(value_json: &str) -> StorageResult<()> {
    if value_json.trim().is_empty() {
        return Err(StorageError::InvalidInput(
            "setting value_json cannot be empty".into(),
        ));
    }
    if value_json.len() > MAX_SETTING_VALUE_BYTES {
        return Err(StorageError::InvalidInput(format!(
            "setting value_json length {} exceeds maximum {MAX_SETTING_VALUE_BYTES} bytes",
            value_json.len()
        )));
    }
    serde_json::from_str::<Value>(value_json).map_err(|err| {
        StorageError::InvalidInput(format!("setting value_json is not valid JSON: {err}"))
    })?;
    Ok(())
}
