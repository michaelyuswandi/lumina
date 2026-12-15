use std::collections::HashSet;
use std::path::Path;

use super::audio_ops::{parse_schedule_v2, serialize_schedule_v2};
use super::ephemeral_ops::{prune_orphaned_ephemeral, remove_ephemeral_dir};
use super::models::{MediaAsset, MediaKind, ProjectionSnapshot, ScheduleEntry};
use super::projection::{build_snapshot, AppState};
use crate::media::mime_for_path;

impl AppState {
    #[cfg(test)]
    pub fn add_to_schedule(&self, item_id: String) -> Result<ProjectionSnapshot, String> {
        self.add_to_schedule_at(item_id, None)
    }

    pub fn add_to_schedule_at(
        &self,
        item_id: String,
        index: Option<usize>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if !data.library.iter().any(|i| i.id == item_id) {
            return Err(format!("Unknown item id: {item_id}"));
        }
        data.next_seq += 1;
        let entry_id = format!("sch-{}", data.next_seq);
        let entry = ScheduleEntry {
            entry_id,
            item_id,
            inline_item: None,
            section_header: None,
            section_color: None,
            on_live_prop_actions: Vec::new(),
        };
        let pos = index.map(|i| i.min(data.schedule.len())).unwrap_or(data.schedule.len());
        data.schedule.insert(pos, entry);
        if let Some(db) = &self.db {
            let _ = db.save_schedule(&data.schedule);
        }
        Ok(build_snapshot(&data))
    }

    pub fn add_schedule_section(
        &self,
        title: String,
        color: Option<String>,
        index: Option<usize>,
    ) -> Result<ProjectionSnapshot, String> {
        let clean = title.trim().to_string();
        if clean.is_empty() {
            return Err("Section title cannot be empty".into());
        }
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.next_seq += 1;
        let entry_id = format!("sec-{}", data.next_seq);
        let entry = ScheduleEntry {
            entry_id,
            item_id: String::new(),
            inline_item: None,
            section_header: Some(clean),
            section_color: Some(color.unwrap_or_else(|| "#3b82f6".into())),
            on_live_prop_actions: Vec::new(),
        };
        let pos = index.map(|i| i.min(data.schedule.len())).unwrap_or(data.schedule.len());
        data.schedule.insert(pos, entry);
        if let Some(db) = &self.db {
            let _ = db.save_schedule(&data.schedule);
        }
        Ok(build_snapshot(&data))
    }

    pub fn update_schedule_section(
        &self,
        entry_id: String,
        title: String,
        color: Option<String>,
    ) -> Result<ProjectionSnapshot, String> {
        let clean = title.trim().to_string();
        if clean.is_empty() {
            return Err("Section title cannot be empty".into());
        }
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(entry) = data.schedule.iter_mut().find(|e| e.entry_id == entry_id && e.section_header.is_some()) {
            entry.section_header = Some(clean);
            if let Some(c) = color {
                entry.section_color = Some(c);
            }
            if let Some(db) = &self.db {
                let _ = db.save_schedule(&data.schedule);
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn reorder_schedule(&self, entry_id: String, target_index: usize) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(from) = data.schedule.iter().position(|e| e.entry_id == entry_id) {
            let item = data.schedule.remove(from);
            let to = target_index.min(data.schedule.len());
            data.schedule.insert(to, item);
            if let Some(db) = &self.db {
                let _ = db.save_schedule(&data.schedule);
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn remove_from_schedule(&self, entry_id: String) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let removed_eph: Vec<String> = data
            .schedule
            .iter()
            .filter(|e| e.entry_id == entry_id)
            .filter_map(|e| e.inline_item.as_ref().map(|i| i.id.clone()))
            .collect();
        data.schedule.retain(|e| e.entry_id != entry_id);
        for deck_id in removed_eph {
            let still_used = data
                .schedule
                .iter()
                .any(|e| e.inline_item.as_ref().map(|i| i.id == deck_id).unwrap_or(false));
            if !still_used {
                remove_ephemeral_dir(self.ephemeral_dir.as_deref(), &deck_id);
            }
        }
        if let Some(db) = &self.db {
            let _ = db.save_schedule(&data.schedule);
        }
        Ok(build_snapshot(&data))
    }

    pub fn move_schedule_item(&self, entry_id: String, delta: isize) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(pos) = data.schedule.iter().position(|e| e.entry_id == entry_id) {
            let target = (pos as isize + delta).clamp(0, data.schedule.len().saturating_sub(1) as isize) as usize;
            if target != pos {
                let item = data.schedule.remove(pos);
                data.schedule.insert(target, item);
                if let Some(db) = &self.db {
                    let _ = db.save_schedule(&data.schedule);
                }
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn delete_song(&self, item_id: String) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.library.retain(|i| i.id != item_id);
        data.schedule.retain(|e| e.item_id != item_id);
        if data.preview_item_id.as_deref() == Some(&item_id) {
            data.preview_item_id = data.library.first().map(|i| i.id.clone());
            data.preview_slide_index = 0;
        }
        if data.live_item_id.as_deref() == Some(&item_id) {
            data.live_item_id = None;
            data.live_frozen_item = None;
            data.live_slide_index = 0;
            data.live_reveal_step = 0;
        }
        remove_ephemeral_dir(self.deck_media_dir.as_deref(), &item_id);
        if let Some(db) = &self.db {
            let _ = db.delete_item(&item_id);
            let _ = db.save_schedule(&data.schedule);
        }
        Ok(build_snapshot(&data))
    }

    pub fn set_logo_media_path(&self, raw_path: Option<String>) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let Some(path_str) = raw_path else {
            data.logo_media_id = None;
            if let Some(db) = &self.db {
                let _ = db.save_kv("logo_media_id", "");
            }
            return Ok(build_snapshot(&data));
        };

        let p = Path::new(&path_str);
        if !p.exists() {
            return Err("Logo file does not exist".to_string());
        }
        let copy_to_dir = data.copy_media_on_import;
        let (stored_path, managed_copy, content_hash) =
            crate::media::storage::store_media_file(p, self.media_dir.as_deref(), copy_to_dir)?;
        let id = "church-logo".to_string();
        let mime = mime_for_path(p).to_string();
        let asset = MediaAsset {
            id: id.clone(),
            name: p
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Church Logo")
                .to_string(),
            kind: MediaKind::Logo,
            path: stored_path,
            mime,
            is_favorite: false,
            collections: vec![],
            managed_copy,
            content_hash,
            file_exists: true,
            has_thumbnail: false,
        };
        data.media.retain(|m| m.id != id);
        data.media.insert(0, asset.clone());
        data.logo_media_id = Some(id.clone());
        if let Some(db) = &self.db {
            let _ = db.save_media(&asset);
            let _ = db.save_kv("logo_media_id", &id);
        }
        Ok(build_snapshot(&data))
    }

    pub fn jump_live_section(&self, prefix: &str) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let wanted = prefix.trim().to_ascii_uppercase();
        if let Some(item) = &data.live_frozen_item {
            if let Some(idx) = item
                .slides
                .iter()
                .position(|s| s.label.to_ascii_uppercase().starts_with(&wanted))
            {
                data.live_slide_index = idx;
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn save_schedule_to_file(&self, file_path: &str) -> Result<(), String> {
        if file_path.to_ascii_lowercase().ends_with(".lumina") {
            self.export_service_bundle(file_path)?;
            return Ok(());
        }
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        let json = serialize_schedule_v2(&data)?;
        std::fs::write(file_path, json).map_err(|e| e.to_string())
    }

    pub fn load_schedule_from_file(&self, file_path: &str) -> Result<ProjectionSnapshot, String> {
        if super::bundle_zip::is_zip_file(Path::new(file_path)) {
            return Ok(self.import_service_bundle(file_path)?.snapshot);
        }
        let raw = std::fs::read_to_string(file_path).map_err(|e| e.to_string())?;
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let entries = parse_schedule_v2(&raw, &mut data, self.db.as_ref())?;
        let valid_ids: HashSet<&str> = data.library.iter().map(|i| i.id.as_str()).collect();
        data.schedule = entries
            .into_iter()
            .filter(|e| e.section_header.is_some() || e.inline_item.is_some() || valid_ids.contains(e.item_id.as_str()))
            .collect();
        prune_orphaned_ephemeral(self.ephemeral_dir.as_deref(), &data.schedule);
        if let Some(db) = &self.db { let _ = db.save_schedule(&data.schedule); }
        Ok(build_snapshot(&data))
    }

    pub fn clear_schedule(&self) -> Result<ProjectionSnapshot, String> {
        self.clear_schedule_mode(false)
    }

    pub fn clear_schedule_mode(&self, keep_sections: bool) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if keep_sections {
            data.schedule.retain(|e| e.section_header.is_some());
        } else {
            data.schedule.clear();
        }
        prune_orphaned_ephemeral(self.ephemeral_dir.as_deref(), &data.schedule);
        if let Some(db) = &self.db {
            let _ = db.save_schedule(&data.schedule);
        }
        Ok(build_snapshot(&data))
    }
}
