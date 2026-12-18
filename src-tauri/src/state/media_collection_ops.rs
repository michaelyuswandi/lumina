use std::path::Path;

use crate::media::storage::{save_thumbnail_jpeg, store_media_file};

use super::models::{MediaKind, PresentationItem, ProjectionSnapshot, ScheduleEntry, Slide};
use super::projection::{build_snapshot, AppState};

impl AppState {
    pub fn toggle_media_favorite(&self, media_id: String) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(asset) = data.media.iter_mut().find(|m| m.id == media_id) {
            asset.is_favorite = !asset.is_favorite;
            if let Some(db) = &self.db {
                let _ = db.save_media(asset);
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn set_media_collections(
        &self,
        media_id: String,
        collections: Vec<String>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(asset) = data.media.iter_mut().find(|m| m.id == media_id) {
            asset.collections = collections;
            if let Some(db) = &self.db {
                let _ = db.save_media(asset);
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn create_media_collection(&self, name: String) -> Result<ProjectionSnapshot, String> {
        let clean = name.trim().to_string();
        if clean.is_empty() {
            return Err("Group name cannot be empty".into());
        }
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if !data.media_collections.iter().any(|c| c.eq_ignore_ascii_case(&clean)) {
            data.media_collections.push(clean);
            if let Some(db) = &self.db {
                if let Ok(raw) = serde_json::to_string(&data.media_collections) {
                    let _ = db.save_kv("media_collections", &raw);
                }
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn delete_media_collection(&self, name: String) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.media_collections.retain(|c| c != &name);
        let mut modified = Vec::new();
        for asset in &mut data.media {
            let before = asset.collections.len();
            asset.collections.retain(|c| c != &name);
            if asset.collections.len() != before {
                modified.push(asset.clone());
            }
        }
        if let Some(db) = &self.db {
            if let Ok(raw) = serde_json::to_string(&data.media_collections) {
                let _ = db.save_kv("media_collections", &raw);
            }
            for asset in &modified {
                let _ = db.save_media(asset);
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn set_copy_media_on_import(&self, enabled: bool) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.copy_media_on_import = enabled;
        if let Some(db) = &self.db {
            let _ = db.save_kv("copy_media_on_import", if enabled { "1" } else { "0" });
        }
        Ok(build_snapshot(&data))
    }

    pub fn consolidate_external_media(&self) -> Result<(usize, ProjectionSnapshot), String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let mut copied = 0usize;
        let media_dir = self.media_dir.as_deref();
        let mut updated = Vec::new();
        for asset in &mut data.media {
            if asset.managed_copy {
                continue;
            }
            let src = Path::new(&asset.path);
            if !src.exists() {
                asset.file_exists = false;
                continue;
            }
            if let Ok((dest_path, true, hash)) = store_media_file(src, media_dir, true) {
                asset.path = dest_path;
                asset.managed_copy = true;
                asset.content_hash = hash;
                asset.file_exists = true;
                updated.push(asset.clone());
                copied += 1;
            }
        }
        if let Some(db) = &self.db {
            for asset in &updated {
                let _ = db.save_media(asset);
            }
        }
        Ok((copied, build_snapshot(&data)))
    }

    pub fn save_media_thumbnail(&self, media_id: &str, jpeg_bytes: &[u8]) -> Result<(), String> {
        save_thumbnail_jpeg(self.thumbs_dir.as_deref(), media_id, jpeg_bytes)?;
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(asset) = data.media.iter_mut().find(|m| m.id == media_id) {
            asset.has_thumbnail = true;
        }
        Ok(())
    }

    pub fn verify_media_files_bg(&self) -> bool {
        let pairs: Vec<(String, String)> = match self.inner.read() {
            Ok(data) => data.media.iter().map(|m| (m.id.clone(), m.path.clone())).collect(),
            Err(_) => return false,
        };
        if pairs.is_empty() {
            return false;
        }
        let checked: Vec<(String, bool)> = pairs
            .into_iter()
            .map(|(id, path)| (id, path.starts_with("live://") || Path::new(&path).exists()))
            .collect();
        let Ok(mut data) = self.inner.write() else { return false };
        let mut changed = false;
        for (id, exists) in checked {
            if let Some(m) = data.media.iter_mut().find(|m| m.id == id) {
                if m.file_exists != exists {
                    m.file_exists = exists;
                    changed = true;
                }
            }
        }
        changed
    }

    pub fn create_image_deck(
        &self,
        title: String,
        media_ids: Vec<String>,
        add_to_schedule: bool,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let mut slides = Vec::new();
        for (idx, mid) in media_ids.iter().enumerate() {
            let valid = data.media.iter().any(|m| {
                &m.id == mid
                    && !m.mime.starts_with("video/")
                    && (matches!(m.kind, MediaKind::BgImage | MediaKind::Logo)
                        || m.mime.starts_with("image/"))
            });
            if valid {
                slides.push(Slide {
                    id: format!("img-{}", idx + 1),
                    label: format!("S{}", idx + 1),
                    background_media_id: Some(mid.clone()),
                    ..Default::default()
                });
            }
        }
        if slides.is_empty() {
            return Err("Select at least one image asset for Image Deck".into());
        }
        data.next_seq += 1;
        let item_id = format!("deck-{}", data.next_seq);
        let clean_title = if title.trim().is_empty() {
            format!("Image Deck ({})", slides.len())
        } else {
            title.trim().to_string()
        };
        let deck_item = PresentationItem {
            id: item_id.clone(),
            title: clean_title,
            kind: "image".into(),
            author: "Announcement / Deck".into(),
            background_preset: "obsidian-gold".into(),
            background_media_id: slides[0].background_media_id.clone(),
            slides,
            ..Default::default()
        };
        if let Some(db) = &self.db {
            let _ = db.save_item(&deck_item);
        }
        data.library.insert(0, deck_item);
        data.preview_item_id = Some(item_id.clone());
        data.preview_slide_index = 0;

        if add_to_schedule {
            data.next_seq += 1;
            let entry_id = format!("sch-{}", data.next_seq);
            data.schedule.push(ScheduleEntry {
                entry_id,
                item_id,
                inline_item: None,
                section_header: None,
                section_color: None,
                on_live_prop_actions: Vec::new(),
            });
            if let Some(db) = &self.db {
                let _ = db.save_schedule(&data.schedule);
            }
        }
        Ok(build_snapshot(&data))
    }
}
