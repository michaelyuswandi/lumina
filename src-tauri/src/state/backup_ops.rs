use serde::Serialize;
use serde_json::json;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use super::bundle_zip::ZipWriter;
use super::hydrate::hydrate_from_db;
use super::models::ProjectionSnapshot;
use super::projection::{build_snapshot, AppState};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FullBackupReport {
    pub db_bytes: u64,
    pub media_files: usize,
    pub media_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreDbReport {
    pub backup_path: String,
    pub snapshot: ProjectionSnapshot,
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<(String, std::path::PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_files(root, &p, out);
        } else if p.is_file() {
            if let Ok(rel) = p.strip_prefix(root) {
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                out.push((rel_str, p));
            }
        }
    }
}

impl AppState {
    pub fn export_full_backup(&self, dest_path: &str) -> Result<FullBackupReport, String> {
        let Some(db) = &self.db else {
            return Err("Database not initialized on disk".into());
        };
        let dest = Path::new(dest_path);
        let tmp_db = dest.with_extension("tmp.db");
        db.backup_to(&tmp_db)?;
        let res = (|| -> Result<FullBackupReport, String> {
            let mut zip = ZipWriter::create(dest)?;
            let db_bytes = zip.add_stored_file("lumina.db", &tmp_db)?;
            let mut files = Vec::new();
            if let Some(media_dir) = &self.media_dir {
                if media_dir.is_dir() {
                    collect_files(media_dir, media_dir, &mut files);
                }
            }
            files.sort_by(|a, b| a.0.cmp(&b.0));
            let mut media_bytes = 0u64;
            for (rel, path) in &files {
                media_bytes += zip.add_stored_file(&format!("media/{rel}"), path)?;
            }
            let now_ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            let manifest = serde_json::to_vec_pretty(&json!({
                "format": "lumina-full-backup",
                "version": 1,
                "createdAtMs": now_ms,
                "dbBytes": db_bytes,
                "mediaFiles": files.len(),
                "mediaBytes": media_bytes,
            }))
            .map_err(|e| e.to_string())?;
            zip.add_deflated_bytes("backup_manifest.json", &manifest)?;
            let total_bytes = zip.finish()?;
            Ok(FullBackupReport {
                db_bytes,
                media_files: files.len(),
                media_bytes,
                total_bytes,
            })
        })();
        let _ = fs::remove_file(&tmp_db);
        res
    }

    pub fn auto_backup_before_update(&self) -> Result<String, String> {
        let Some(db) = &self.db else {
            return Ok("in-memory".into());
        };
        let bak_path = db.db_path().with_extension("db.bak");
        db.backup_to(&bak_path)?;
        Ok(bak_path.to_string_lossy().to_string())
    }

    pub fn restore_database(&self, src_path: &str) -> Result<RestoreDbReport, String> {
        let Some(db) = &self.db else {
            return Err("Database not initialized on disk".into());
        };
        let bak_path = db.restore_from(Path::new(src_path))?;
        let mut h = hydrate_from_db(Some(db));
        if let Some(tdir) = &self.thumbs_dir {
            for m in &mut h.media {
                m.has_thumbnail = crate::media::storage::thumbnail_path(tdir, &m.id).is_file();
            }
        }
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let first_entry = h.schedule.iter().find(|s| s.section_header.is_none());
        let first_id = first_entry.map(|s| s.item_id.clone());
        data.library = h.items;
        data.media = h.media;
        data.templates = h.templates;
        data.collections = h.collections;
        data.media_collections = h.media_collections;
        data.active_template_id = h.active_template_id;
        data.schedule = h.schedule;
        data.preview_item_id = first_id;
        data.preview_slide_index = 0;
        data.live_item_id = None;
        data.live_frozen_item = None;
        data.live_slide_index = 0;
        data.live_reveal_step = 0;
        data.global_bg_media_id = h.global_bg;
        data.global_bg_preset = h.global_bg_preset;
        data.logo_media_id = h.logo_bg;
        data.theme = h.theme;
        data.audio_deck = h.audio_deck;
        data.audio_playlists = h.audio_playlists;
        data.audio_meta = h.audio_meta;
        data.props = h.props;
        data.active_props.clear();
        data.action_macros = h.action_macros;
        data.transitions = h.transitions;
        data.screens = h.screens;
        data.remote_config = h.remote_config;
        data.luxora_config = h.luxora_config;
        data.luxora_cues = h.luxora_cues;
        data.custom_backgrounds = h.custom_backgrounds;
        data.media_tags = h.media_tags;
        data.song_tags = h.song_tags;
        data.copy_media_on_import = h.copy_media_on_import;
        data.auto_open_output_on_live = h.auto_open_output_on_live;
        data.blackout_mutes_audio = h.blackout_mutes_audio;
        data.audio_fade_ms = h.audio_fade_ms;
        data.override_fade_ms = h.override_fade_ms;
        data.clear_text_fade_ms = h.clear_text_fade_ms;
        data.db_error = None;
        let snapshot = build_snapshot(&data);
        Ok(RestoreDbReport {
            backup_path: bak_path.to_string_lossy().to_string(),
            snapshot,
        })
    }
}
