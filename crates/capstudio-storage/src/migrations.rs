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
pub const LATEST_SCHEMA_VERSION: u32 = 2;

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
