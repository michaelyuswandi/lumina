pub mod bible;
pub mod extra;

use rusqlite::{params, Connection};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::state::models::{DeckMeta, ElementKind, PresentationItem};

pub struct Database {
    pub(crate) conn: Mutex<Connection>,
    path: PathBuf,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        let db = Self {
            conn: Mutex::new(conn),
            path: path.to_path_buf(),
        };
        db.migrate()?;
        db.migrate_bible()?;
        Ok(db)
    }

    pub fn db_path(&self) -> &Path {
        &self.path
    }

    pub fn db_size_bytes(&self) -> u64 {
        std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0)
    }

    fn migrate(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        conn.execute_batch(
            "
            PRAGMA busy_timeout = 5000;
            PRAGMA journal_mode = WAL;
            CREATE TABLE IF NOT EXISTS media_assets (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                kind TEXT NOT NULL,
                path TEXT NOT NULL UNIQUE,
                mime TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS items (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                kind TEXT NOT NULL,
                author TEXT NOT NULL,
                background_preset TEXT NOT NULL,
                background_media_id TEXT,
                clip_media_id TEXT,
                template_id TEXT,
                style_override_json TEXT,
                slides_json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS templates (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                data_json TEXT NOT NULL
            );
            CREATE VIRTUAL TABLE IF NOT EXISTS items_fts USING fts5(
                id UNINDEXED,
                title,
                author,
                lyrics_text
            );
            CREATE TABLE IF NOT EXISTS kv_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            ",
        )
        .map_err(|e| e.to_string())?;
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap_or(0);
        if version < 2 {
            ensure_column(&conn, "items", "template_id", "TEXT")?;
            ensure_column(&conn, "items", "style_override_json", "TEXT")?;
            ensure_column(&conn, "items", "is_favorite", "INTEGER DEFAULT 0")?;
            ensure_column(&conn, "items", "collections_json", "TEXT")?;
            ensure_column(&conn, "items", "audio_media_id", "TEXT")?;
            ensure_column(&conn, "media_assets", "is_favorite", "INTEGER DEFAULT 0")?;
            ensure_column(&conn, "media_assets", "collections_json", "TEXT")?;
            ensure_column(&conn, "media_assets", "managed_copy", "INTEGER DEFAULT 0")?;
            ensure_column(&conn, "media_assets", "content_hash", "TEXT")?;
            conn.execute_batch("PRAGMA user_version = 2;")
                .map_err(|e| e.to_string())?;
        }
        if version < 3 {
            ensure_column(&conn, "items", "deck_meta_json", "TEXT")?;
            conn.execute_batch("PRAGMA user_version = 3;")
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn load_items(&self) -> Result<Vec<PresentationItem>, String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, title, kind, author, background_preset, background_media_id, clip_media_id, template_id, style_override_json, is_favorite, collections_json, slides_json, audio_media_id, deck_meta_json FROM items ORDER BY rowid ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                let override_raw: Option<String> = row.get(8)?;
                let style_override = override_raw.as_deref().and_then(|s| serde_json::from_str(s).ok());
                let fav: i64 = row.get::<_, Option<i64>>(9)?.unwrap_or(0);
                let col_raw: Option<String> = row.get(10)?;
                let collections = col_raw.as_deref().and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default();
                let slides_raw: String = row.get(11)?;
                let slides = serde_json::from_str(&slides_raw).unwrap_or_default();
                let meta_raw: Option<String> = row.get(13)?;
                let meta: DeckMeta = meta_raw.as_deref().and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default();
                Ok(PresentationItem {
                    id: row.get(0)?, title: row.get(1)?, kind: row.get(2)?, author: row.get(3)?,
                    background_preset: row.get(4)?, background_media_id: row.get(5)?,
                    clip_media_id: row.get(6)?, audio_media_id: row.get(12)?,
                    template_id: row.get(7)?, style_override, is_favorite: fav != 0,
                    collections, slides, send_to_stream: meta.send_to_stream,
                    loop_enabled: meta.loop_enabled, loop_interval_sec: meta.loop_interval_sec,
                    transition: meta.transition,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn save_item(&self, item: &PresentationItem) -> Result<(), String> {
        self.save_items_bulk(std::slice::from_ref(item))
    }

    pub fn save_items_bulk(&self, items: &[PresentationItem]) -> Result<(), String> {
        let mut conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        {
            let mut upsert = tx
                .prepare(
                    "INSERT OR REPLACE INTO items (id, title, kind, author, background_preset, background_media_id, clip_media_id, template_id, style_override_json, is_favorite, collections_json, slides_json, audio_media_id, deck_meta_json)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                )
                .map_err(|e| e.to_string())?;
            let mut del_fts = tx
                .prepare("DELETE FROM items_fts WHERE id = ?1")
                .map_err(|e| e.to_string())?;
            let mut ins_fts = tx
                .prepare("INSERT INTO items_fts (id, title, author, lyrics_text) VALUES (?1, ?2, ?3, ?4)")
                .map_err(|e| e.to_string())?;

            for item in items {
                let slides_json = serde_json::to_string(&item.slides).map_err(|e| e.to_string())?;
                let col_json = serde_json::to_string(&item.collections).ok();
                let override_json = item
                    .style_override
                    .as_ref()
                    .and_then(|o| serde_json::to_string(o).ok());
                let meta_json = serde_json::to_string(&DeckMeta {
                    send_to_stream: item.send_to_stream,
                    loop_enabled: item.loop_enabled,
                    loop_interval_sec: item.loop_interval_sec,
                    transition: item.transition.clone(),
                })
                .ok();
                let mut text_parts: Vec<&str> = Vec::new();
                for s in &item.slides {
                    if !s.lines.is_empty() { text_parts.push(s.lines.as_str()); }
                    for el in &s.elements {
                        if el.kind == ElementKind::Text && !el.text.is_empty() {
                            text_parts.push(el.text.as_str());
                        }
                    }
                }
                let lyrics_text = text_parts.join("\n");
                upsert
                    .execute(params![
                        item.id, item.title, item.kind, item.author, item.background_preset,
                        item.background_media_id, item.clip_media_id, item.template_id,
                        override_json, if item.is_favorite { 1 } else { 0 }, col_json,
                        slides_json, item.audio_media_id, meta_json
                    ])
                    .map_err(|e| e.to_string())?;
                del_fts.execute(params![item.id]).map_err(|e| e.to_string())?;
                ins_fts
                    .execute(params![item.id, item.title, item.author, lyrics_text])
                    .map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())
    }

    pub fn delete_item(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        conn.execute("DELETE FROM items WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM items_fts WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn clear_non_video_items(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        conn.execute("DELETE FROM items WHERE kind != 'video'", [])
            .map_err(|e| e.to_string())?;
        conn.execute(
            "DELETE FROM items_fts WHERE id NOT IN (SELECT id FROM items)",
            [],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn search_item_ids(&self, query: &str) -> Result<Vec<String>, String> {
        let fts_query = query
            .split_whitespace()
            .map(|w| w.replace('"', "").trim().to_string())
            .filter(|w| !w.is_empty())
            .map(|w| format!("\"{w}\"*"))
            .collect::<Vec<_>>()
            .join(" ");
        if fts_query.is_empty() {
            return Ok(vec![]);
        }
        let conn = self.conn.lock().map_err(|_| "DB lock poisoned".to_string())?;
        let mut stmt = conn
            .prepare("SELECT id FROM items_fts WHERE items_fts MATCH ?1 LIMIT 120")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![fts_query], |row| row.get(0))
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<String>, _>>()
            .map_err(|e| e.to_string())
    }
}

fn ensure_column(conn: &Connection, table: &str, col: &str, col_def: &str) -> Result<(), String> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({table})"))
        .map_err(|e| e.to_string())?;
    let exists = stmt
        .query_map([], |r| r.get::<_, String>(1))
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .any(|name| name == col);
    if !exists {
        conn.execute(&format!("ALTER TABLE {table} ADD COLUMN {col} {col_def}"), [])
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
