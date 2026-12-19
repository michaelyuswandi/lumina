use rusqlite::params;
use std::path::Path;

use super::Database;
use crate::state::models::{MediaAsset, MediaKind, PresentationTemplate, ScheduleEntry, SlideTheme};

impl Database {
    pub fn backup_to(&self, dest: &Path) -> Result<(), String> {
        if dest.exists() {
            std::fs::remove_file(dest).map_err(|e| e.to_string())?;
        }
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        conn.execute("VACUUM INTO ?1", params![dest.to_string_lossy().to_string()])
            .map_err(|e| format!("Backup failed: {e}"))?;
        Ok(())
    }

    pub fn restore_from(&self, src: &Path) -> Result<std::path::PathBuf, String> {
        if !src.is_file() {
            return Err("Selected backup file does not exist.".into());
        }
        {
            let chk = rusqlite::Connection::open_with_flags(
                src,
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )
            .map_err(|e| format!("Invalid SQLite file: {e}"))?;
            let ok: String = chk
                .query_row("PRAGMA quick_check", [], |r| r.get(0))
                .map_err(|e| format!("Database integrity check failed: {e}"))?;
            if ok != "ok" {
                return Err(format!("Backup database failed integrity check: {ok}"));
            }
            let has_items: i64 = chk
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='items'",
                    [],
                    |r| r.get(0),
                )
                .map_err(|e| format!("Invalid Lumina schema: {e}"))?;
            if has_items == 0 {
                return Err("Selected file is not a valid Lumina database backup.".into());
            }
        }
        let bak_path = self.path.with_extension("db.bak");
        let _ = self.backup_to(&bak_path);
        let wal = self.path.with_extension("db-wal");
        let shm = self.path.with_extension("db-shm");
        {
            let mut guard = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
            let tmp = rusqlite::Connection::open_in_memory().map_err(|e| e.to_string())?;
            let old = std::mem::replace(&mut *guard, tmp);
            drop(old);
            let _ = std::fs::remove_file(&wal);
            let _ = std::fs::remove_file(&shm);
            if let Err(e) = std::fs::copy(src, &self.path) {
                if bak_path.is_file() {
                    let _ = std::fs::copy(&bak_path, &self.path);
                }
                if let Ok(reopen) = rusqlite::Connection::open(&self.path) {
                    *guard = reopen;
                }
                return Err(format!("Failed replacing database: {e}"));
            }
            let fresh = rusqlite::Connection::open(&self.path)
                .map_err(|e| format!("Failed opening restored database: {e}"))?;
            *guard = fresh;
        }
        self.migrate()?;
        self.migrate_bible()?;
        Ok(bak_path)
    }

    pub fn load_templates(&self) -> Result<Vec<PresentationTemplate>, String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        let mut stmt = conn
            .prepare("SELECT data_json FROM templates ORDER BY rowid ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                let raw: String = row.get(0)?;
                Ok(serde_json::from_str::<PresentationTemplate>(&raw).ok())
            })
            .map_err(|e| e.to_string())?;
        Ok(rows.flatten().flatten().collect())
    }

    pub fn save_template(&self, tpl: &PresentationTemplate) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        let json = serde_json::to_string(tpl).map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT OR REPLACE INTO templates (id, name, data_json) VALUES (?1, ?2, ?3)",
            params![tpl.id, tpl.name, json],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_template(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        conn.execute("DELETE FROM templates WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn load_media(&self) -> Result<Vec<MediaAsset>, String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, kind, path, mime, COALESCE(is_favorite, 0), \
                 collections_json, COALESCE(managed_copy, 0), content_hash \
                 FROM media_assets ORDER BY rowid DESC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                let kind_str: String = row.get(2)?;
                let kind = serde_json::from_str::<MediaKind>(&format!("\"{kind_str}\""))
                    .unwrap_or(MediaKind::BgImage);
                let path: String = row.get(3)?;
                let fav: i64 = row.get(5)?;
                let col_raw: Option<String> = row.get(6)?;
                let collections = col_raw
                    .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
                    .unwrap_or_default();
                let managed: i64 = row.get(7)?;
                let content_hash: Option<String> = row.get(8)?;
    Ok(MediaAsset {
        id: row.get(0)?,
        name: row.get(1)?,
        kind,
        file_exists: true,
        path,
                    mime: row.get(4)?,
                    is_favorite: fav != 0,
                    collections,
                    managed_copy: managed != 0,
                    content_hash,
                    has_thumbnail: false,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn save_media(&self, asset: &MediaAsset) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        let kind_json = serde_json::to_string(&asset.kind).map_err(|e| e.to_string())?;
        let kind_str = kind_json.trim_matches('"');
        let col_json = serde_json::to_string(&asset.collections).ok();
        conn.execute(
            "INSERT OR REPLACE INTO media_assets \
             (id, name, kind, path, mime, is_favorite, collections_json, managed_copy, content_hash) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                asset.id,
                asset.name,
                kind_str,
                asset.path,
                asset.mime,
                if asset.is_favorite { 1 } else { 0 },
                col_json,
                if asset.managed_copy { 1 } else { 0 },
                asset.content_hash
            ],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_media(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        conn.execute("DELETE FROM media_assets WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn save_kv(&self, key: &str, value: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        conn.execute(
            "INSERT OR REPLACE INTO kv_settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn load_kv(&self, key: &str) -> Result<Option<String>, String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        let mut stmt = conn
            .prepare("SELECT value FROM kv_settings WHERE key = ?1")
            .map_err(|e| e.to_string())?;
        let mut rows = stmt.query(params![key]).map_err(|e| e.to_string())?;
        if let Some(row) = rows.next().map_err(|e| e.to_string())? {
            Ok(Some(row.get(0).map_err(|e| e.to_string())?))
        } else {
            Ok(None)
        }
    }

    pub fn save_schedule(&self, schedule: &[ScheduleEntry]) -> Result<(), String> {
        let raw = serde_json::to_string(schedule).map_err(|e| e.to_string())?;
        self.save_kv("schedule", &raw)
    }

    pub fn save_theme(&self, theme: &SlideTheme) -> Result<(), String> {
        let raw = serde_json::to_string(theme).map_err(|e| e.to_string())?;
        self.save_kv("theme", &raw)
    }

    pub fn load_props(&self) -> Result<Option<Vec<crate::state::prop_models::PropItem>>, String> {
        match self.load_kv("props")? {
            Some(raw) => serde_json::from_str(&raw).map(Some).map_err(|e| e.to_string()),
            None => Ok(None),
        }
    }

    pub fn save_props(&self, props: &[crate::state::prop_models::PropItem]) -> Result<(), String> {
        let raw = serde_json::to_string(props).map_err(|e| e.to_string())?;
        self.save_kv("props", &raw)
    }
}
