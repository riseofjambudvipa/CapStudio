// SPDX-License-Identifier: Apache-2.0
// CapStudio — SQLite WAL persistence for Brand Kits and 540p Media Proxies.

//! SQLite WAL persistence for CapStudio Brand Kits and 540p Media Proxies.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::error::{StorageError, StorageResult};

const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS brand_kits (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    primary_hex TEXT NOT NULL,
    accent_hex TEXT NOT NULL,
    font_family TEXT NOT NULL,
    logo_path TEXT,
    updated_at_ms INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_brand_kits_updated_at
    ON brand_kits (updated_at_ms DESC, id ASC);
CREATE TABLE IF NOT EXISTS media_proxies (
    media_id TEXT PRIMARY KEY NOT NULL,
    original_path TEXT NOT NULL,
    proxy_540p_path TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    status TEXT NOT NULL
);
"#;

/// Persistent Brand Kit record stored in SQLite `brand_kits`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrandKitRecord {
    /// Stable unique brand kit identifier (non-empty).
    pub id: String,
    /// Human-readable brand kit display name (non-empty).
    pub name: String,
    /// Primary brand color in `#RRGGBB` format.
    pub primary_hex: String,
    /// Accent brand color in `#RRGGBB` format.
    pub accent_hex: String,
    /// Font family name (non-empty).
    pub font_family: String,
    /// Optional validated local path to the brand logo image.
    pub logo_path: Option<String>,
    /// Last modification timestamp in UTC epoch milliseconds.
    pub updated_at_ms: i64,
}

/// Lifecycle status of a 540p media proxy record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MediaProxyStatus {
    /// Original media and 540p proxy are ready.
    Ready,
    /// Original media file is missing at its recorded path.
    Missing,
    /// Missing media was relinked to a validated path.
    Relinked,
}

impl MediaProxyStatus {
    /// Serializes status to its canonical SQLite text token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Missing => "missing",
            Self::Relinked => "relinked",
        }
    }

    /// Parses a SQLite status token into [`MediaProxyStatus`].
    pub fn parse_str(raw: &str) -> StorageResult<Self> {
        match raw {
            "ready" => Ok(Self::Ready),
            "missing" => Ok(Self::Missing),
            "relinked" => Ok(Self::Relinked),
            other => Err(StorageError::IntegrityFailure(format!(
                "unknown media_proxies.status value: {other}"
            ))),
        }
    }
}

/// Persistent 540p proxy and relink state stored in SQLite `media_proxies`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaProxyRecord {
    /// Stable unique media identifier (non-empty).
    pub media_id: String,
    /// Validated path to original source media.
    pub original_path: String,
    /// Validated path to generated 540p proxy media.
    pub proxy_540p_path: String,
    /// 64-character SHA-256 hex digest.
    pub sha256: String,
    /// Current availability/relink status.
    pub status: MediaProxyStatus,
}

/// SQLite WAL store for Brand Kits and Media Proxy / Relink records.
pub struct BrandKitProxyStore {
    conn: Connection,
}

impl BrandKitProxyStore {
    /// Opens or creates a disk-backed SQLite database in WAL mode.
    pub fn open(path: impl AsRef<Path>) -> StorageResult<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        configure_wal_connection(&conn, true)?;
        conn.execute_batch(SCHEMA_SQL)?;
        Ok(Self { conn })
    }

    /// Opens an ephemeral in-memory SQLite database for tests and sandboxes.
    pub fn open_in_memory() -> StorageResult<Self> {
        let conn = Connection::open_in_memory()?;
        configure_wal_connection(&conn, false)?;
        conn.execute_batch(SCHEMA_SQL)?;
        Ok(Self { conn })
    }

    /// Returns the active SQLite `journal_mode` pragma (e.g. `"wal"` on disk).
    pub fn journal_mode(&self) -> StorageResult<String> {
        let mode: String = self.conn.query_row("PRAGMA journal_mode;", [], |r| r.get(0))?;
        Ok(mode.to_ascii_lowercase())
    }

    /// Atomically inserts or updates a [`BrandKitRecord`] after validation.
    pub fn save_brand_kit(&mut self, record: &BrandKitRecord) -> StorageResult<()> {
        validate_brand_kit(record)?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO brand_kits (id, name, primary_hex, accent_hex, font_family, logo_path, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name, primary_hex = excluded.primary_hex,
               accent_hex = excluded.accent_hex, font_family = excluded.font_family,
               logo_path = excluded.logo_path, updated_at_ms = excluded.updated_at_ms",
            params![
                record.id.trim(),
                record.name.trim(),
                record.primary_hex.to_ascii_uppercase(),
                record.accent_hex.to_ascii_uppercase(),
                record.font_family.trim(),
                record.logo_path.as_deref().map(str::trim),
                record.updated_at_ms,
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Loads a [`BrandKitRecord`] by its unique `id`.
    pub fn load_brand_kit(&self, id: &str) -> StorageResult<BrandKitRecord> {
        validate_non_empty("brand_kit.id", id)?;
        self.conn
            .query_row(
                "SELECT id, name, primary_hex, accent_hex, font_family, logo_path, updated_at_ms
                 FROM brand_kits WHERE id = ?1",
                params![id.trim()],
                map_brand_kit_row,
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(id.to_owned()))
    }

    /// Lists all persisted [`BrandKitRecord`] entries ordered by `updated_at_ms DESC`.
    pub fn list_brand_kits(&self) -> StorageResult<Vec<BrandKitRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, primary_hex, accent_hex, font_family, logo_path, updated_at_ms
             FROM brand_kits ORDER BY updated_at_ms DESC, id ASC",
        )?;
        let mut kits = Vec::new();
        for row in stmt.query_map([], map_brand_kit_row)? {
            kits.push(row?);
        }
        Ok(kits)
    }

    /// Deletes a [`BrandKitRecord`] by its unique `id`.
    pub fn delete_brand_kit(&mut self, id: &str) -> StorageResult<()> {
        validate_non_empty("brand_kit.id", id)?;
        let tx = self.conn.transaction()?;
        let affected = tx.execute("DELETE FROM brand_kits WHERE id = ?1", params![id.trim()])?;
        tx.commit()?;
        if affected == 0 {
            return Err(StorageError::NotFound(id.to_owned()));
        }
        Ok(())
    }

    /// Atomically inserts or updates a [`MediaProxyRecord`] after validation.
    pub fn save_media_proxy(&mut self, record: &MediaProxyRecord) -> StorageResult<()> {
        validate_media_proxy(record)?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO media_proxies (media_id, original_path, proxy_540p_path, sha256, status)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(media_id) DO UPDATE SET
               original_path = excluded.original_path, proxy_540p_path = excluded.proxy_540p_path,
               sha256 = excluded.sha256, status = excluded.status",
            params![
                record.media_id.trim(),
                record.original_path.trim(),
                record.proxy_540p_path.trim(),
                record.sha256.to_ascii_lowercase(),
                record.status.as_str(),
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Loads a [`MediaProxyRecord`] by `media_id`.
    pub fn load_media_proxy(&self, media_id: &str) -> StorageResult<MediaProxyRecord> {
        validate_non_empty("media_proxy.media_id", media_id)?;
        let row = self
            .conn
            .query_row(
                "SELECT media_id, original_path, proxy_540p_path, sha256, status
                 FROM media_proxies WHERE media_id = ?1",
                params![media_id.trim()],
                map_proxy_tuple,
            )
            .optional()?;
        match row {
            Some(tuple) => build_proxy_record(tuple),
            None => Err(StorageError::NotFound(media_id.to_owned())),
        }
    }

    /// Lists all persisted [`MediaProxyRecord`] entries ordered by `media_id ASC`.
    pub fn list_media_proxies(&self) -> StorageResult<Vec<MediaProxyRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT media_id, original_path, proxy_540p_path, sha256, status
             FROM media_proxies ORDER BY media_id ASC",
        )?;
        let mut records = Vec::new();
        for item in stmt.query_map([], map_proxy_tuple)? {
            records.push(build_proxy_record(item?)?);
        }
        Ok(records)
    }

    /// Relinks a media proxy record to a validated `new_path` and marks status `Relinked`.
    pub fn relink_missing_media(
        &mut self,
        media_id: &str,
        new_path: &str,
    ) -> StorageResult<MediaProxyRecord> {
        validate_non_empty("media_proxy.media_id", media_id)?;
        validate_safe_path("media_proxy.new_path", new_path)?;
        let tx = self.conn.transaction()?;
        let affected = tx.execute(
            "UPDATE media_proxies SET original_path = ?1, status = ?2 WHERE media_id = ?3",
            params![new_path.trim(), MediaProxyStatus::Relinked.as_str(), media_id.trim()],
        )?;
        tx.commit()?;
        if affected == 0 {
            return Err(StorageError::NotFound(media_id.to_owned()));
        }
        self.load_media_proxy(media_id)
    }
}

type ProxyTuple = (String, String, String, String, String);

fn map_proxy_tuple(r: &rusqlite::Row<'_>) -> rusqlite::Result<ProxyTuple> {
    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
}

fn build_proxy_record(t: ProxyTuple) -> StorageResult<MediaProxyRecord> {
    Ok(MediaProxyRecord {
        media_id: t.0,
        original_path: t.1,
        proxy_540p_path: t.2,
        sha256: t.3,
        status: MediaProxyStatus::parse_str(&t.4)?,
    })
}

fn configure_wal_connection(conn: &Connection, on_disk: bool) -> StorageResult<()> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "busy_timeout", 5_000i64)?;
    if on_disk {
        let mode: String = conn.query_row("PRAGMA journal_mode = WAL;", [], |r| r.get(0))?;
        if !mode.eq_ignore_ascii_case("wal") {
            return Err(StorageError::IntegrityFailure(format!(
                "expected WAL journal_mode, got '{mode}'"
            )));
        }
        conn.pragma_update(None, "synchronous", "NORMAL")?;
    }
    Ok(())
}

fn map_brand_kit_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<BrandKitRecord> {
    Ok(BrandKitRecord {
        id: row.get(0)?,
        name: row.get(1)?,
        primary_hex: row.get(2)?,
        accent_hex: row.get(3)?,
        font_family: row.get(4)?,
        logo_path: row.get(5)?,
        updated_at_ms: row.get(6)?,
    })
}

/// Validates a hex color string strictly against `#RRGGBB`.
pub fn validate_hex_color(field: &str, value: &str) -> StorageResult<()> {
    let b = value.as_bytes();
    if b.len() != 7 || b[0] != b'#' || !b[1..].iter().all(u8::is_ascii_hexdigit) {
        return Err(StorageError::InvalidInput(format!("{field} must be #RRGGBB")));
    }
    Ok(())
}

/// Rejects empty paths, NUL bytes, and parent-directory (`..`) path traversal segments.
pub fn validate_safe_path(field: &str, raw_path: &str) -> StorageResult<()> {
    let trimmed = raw_path.trim();
    let lower = trimmed.to_ascii_lowercase();
    if trimmed.is_empty() || trimmed.bytes().any(|b| b < 0x20 || b == 0x7f) || lower.contains("%2e") || lower.contains("%2f") || lower.contains("%5c") {
        return Err(StorageError::InvalidInput(format!("{field} contains forbidden path characters")));
    }
    if trimmed.starts_with('/')
        || trimmed.starts_with('\\')
        || (trimmed.len() >= 2 && trimmed.as_bytes()[1] == b':')
    {
        return Err(StorageError::InvalidInput(format!("{field} must be a relative path")));
    }
    if trimmed.split(['/', '\\']).any(|seg| seg == "..") {
        return Err(StorageError::InvalidInput(format!("{field} contains path traversal '..'")));
    }
    Ok(())
}

fn validate_non_empty(field: &str, value: &str) -> StorageResult<()> {
    if value.trim().is_empty() {
        return Err(StorageError::InvalidInput(format!("{field} must not be empty")));
    }
    Ok(())
}

fn validate_brand_kit(r: &BrandKitRecord) -> StorageResult<()> {
    validate_non_empty("brand_kit.id", &r.id)?;
    validate_non_empty("brand_kit.name", &r.name)?;
    validate_non_empty("brand_kit.font_family", &r.font_family)?;
    validate_hex_color("brand_kit.primary_hex", &r.primary_hex)?;
    validate_hex_color("brand_kit.accent_hex", &r.accent_hex)?;
    if let Some(ref logo_path) = r.logo_path {
        validate_safe_path("brand_kit.logo_path", logo_path)?;
    }
    Ok(())
}

fn validate_media_proxy(r: &MediaProxyRecord) -> StorageResult<()> {
    validate_non_empty("media_proxy.media_id", &r.media_id)?;
    validate_safe_path("media_proxy.original_path", &r.original_path)?;
    validate_safe_path("media_proxy.proxy_540p_path", &r.proxy_540p_path)?;
    if r.sha256.len() != 64 || !r.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(StorageError::InvalidInput("media_proxy.sha256 must be 64 hex chars".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn sample_kit(id: &str) -> BrandKitRecord {
        BrandKitRecord {
            id: id.into(),
            name: "Creator Neon".into(),
            primary_hex: "#1a2b3c".into(),
            accent_hex: "#FF6B00".into(),
            font_family: "Montserrat".into(),
            logo_path: Some("assets/brand/logo.png".into()),
            updated_at_ms: 1_797_400_000_000,
        }
    }

    fn sample_proxy(media_id: &str, status: MediaProxyStatus) -> MediaProxyRecord {
        MediaProxyRecord {
            media_id: media_id.into(),
            original_path: "media/clip_01.mp4".into(),
            proxy_540p_path: "proxies/clip_01_540p.mp4".into(),
            sha256: "a".repeat(64),
            status,
        }
    }

    #[test]
    fn brand_kit_and_proxy_persist_in_wal_across_reopen() {
        let dir = TempDir::new().unwrap();
        let db_path = dir.path().join("studio").join("brand_proxy.db");
        {
            let mut store = BrandKitProxyStore::open(&db_path).unwrap();
            assert_eq!(store.journal_mode().unwrap(), "wal");
            store.save_brand_kit(&sample_kit("kit-1")).unwrap();
            store.save_media_proxy(&sample_proxy("media-1", MediaProxyStatus::Missing)).unwrap();
            let relinked = store.relink_missing_media("media-1", "recovered/clip_01.mp4").unwrap();
            assert_eq!(relinked.status, MediaProxyStatus::Relinked);
        }
        let mut reopened = BrandKitProxyStore::open(&db_path).unwrap();
        let kit = reopened.load_brand_kit("kit-1").unwrap();
        assert_eq!(kit.primary_hex, "#1A2B3C");
        assert_eq!(reopened.list_brand_kits().unwrap().len(), 1);
        assert_eq!(reopened.list_media_proxies().unwrap().len(), 1);
        let proxy = reopened.load_media_proxy("media-1").unwrap();
        assert_eq!(proxy.status, MediaProxyStatus::Relinked);
        assert_eq!(proxy.original_path, "recovered/clip_01.mp4");
        reopened.delete_brand_kit("kit-1").unwrap();
        assert!(matches!(reopened.load_brand_kit("kit-1"), Err(StorageError::NotFound(_))));
    }

    #[test]
    fn rejects_invalid_hex_colors() {
        let mut store = BrandKitProxyStore::open_in_memory().unwrap();
        for bad in ["123456", "#FFF", "#12345G", "#1234567", ""] {
            let mut kit = sample_kit("kit-bad-hex");
            kit.primary_hex = bad.into();
            assert!(matches!(store.save_brand_kit(&kit), Err(StorageError::InvalidInput(_))));
        }
    }

    #[test]
    fn rejects_path_traversal_on_logo_proxy_and_relink() {
        let mut store = BrandKitProxyStore::open_in_memory().unwrap();
        for bad_path in ["../secret.png", "media/../../etc/passwd", r"a\..\b.mp4", ""] {
            let mut kit = sample_kit("kit-bad-path");
            kit.logo_path = Some(bad_path.into());
            assert!(matches!(store.save_brand_kit(&kit), Err(StorageError::InvalidInput(_))));
            let mut proxy = sample_proxy("media-bad", MediaProxyStatus::Ready);
            proxy.original_path = bad_path.into();
            assert!(matches!(store.save_media_proxy(&proxy), Err(StorageError::InvalidInput(_))));
        }
        store.save_media_proxy(&sample_proxy("media-miss", MediaProxyStatus::Missing)).unwrap();
        assert!(matches!(
            store.relink_missing_media("media-miss", "../escape/clip.mp4"),
            Err(StorageError::InvalidInput(_))
        ));
        assert!(matches!(
            store.relink_missing_media("does-not-exist", "valid/clip.mp4"),
            Err(StorageError::NotFound(_))
        ));
    }
}
