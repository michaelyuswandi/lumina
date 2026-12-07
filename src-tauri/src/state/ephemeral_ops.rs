use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::models::{PresentationItem, ProjectionSnapshot, ScheduleEntry, Slide};
use super::projection::{build_snapshot, AppState, EngineData};

pub(super) fn find_any_item<'a>(data: &'a EngineData, item_id: &str) -> Option<&'a PresentationItem> {
    data.library.iter().find(|i| i.id == item_id).or_else(|| {
        data.schedule
            .iter()
            .filter_map(|e| e.inline_item.as_ref())
            .find(|i| i.id == item_id)
    })
}

fn is_safe_segment(seg: &str) -> bool {
    !seg.is_empty()
        && seg.len() <= 80
        && seg
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
        && !seg.contains("..")
}

pub fn ephemeral_file_path(base: &Path, sub: &str) -> Option<PathBuf> {
    let clean = sub.trim_start_matches('/');
    let (deck_id, file_name) = clean.split_once('/')?;
    if !is_safe_segment(deck_id) || !is_safe_segment(file_name) || file_name.contains('/') {
        return None;
    }
    let path = base.join(deck_id).join(file_name);
    if path.is_file() {
        Some(path)
    } else {
        None
    }
}

pub(super) fn remove_ephemeral_dir(base: Option<&Path>, deck_id: &str) {
    let Some(dir) = base else { return };
    if !is_safe_segment(deck_id) {
        return;
    }
    let target = dir.join(deck_id);
    if target.is_dir() {
        let _ = std::fs::remove_dir_all(target);
    }
}

pub(super) fn prune_orphaned_ephemeral(base: Option<&Path>, schedule: &[ScheduleEntry]) {
    let Some(dir) = base else { return };
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let active: HashSet<&str> = schedule
        .iter()
        .filter_map(|e| e.inline_item.as_ref().map(|i| i.id.as_str()))
        .collect();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if !active.contains(name) {
                    let _ = std::fs::remove_dir_all(path);
                }
            }
        }
    }
}

impl AppState {
    pub fn ephemeral_file(&self, sub: &str) -> Option<PathBuf> {
        let base = self.ephemeral_dir.as_deref()?;
        ephemeral_file_path(base, sub)
    }

    pub fn begin_ephemeral_deck(&self) -> Result<String, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.next_seq += 1;
        let deck_id = format!("eph-{}", data.next_seq);
        if let Some(base) = &self.ephemeral_dir {
            std::fs::create_dir_all(base.join(&deck_id))
                .map_err(|e| format!("Failed creating ephemeral folder: {e}"))?;
        }
        Ok(deck_id)
    }

    pub fn save_ephemeral_slide(
        &self,
        deck_id: &str,
        slide_index: usize,
        jpeg_bytes: &[u8],
    ) -> Result<String, String> {
        if !is_safe_segment(deck_id) {
            return Err("Invalid deck id".into());
        }
        let base = self
            .ephemeral_dir
            .as_deref()
            .ok_or_else(|| "Ephemeral directory unavailable".to_string())?;
        let folder = base.join(deck_id);
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        let file_name = format!("s{:03}.jpg", slide_index + 1);
        std::fs::write(folder.join(&file_name), jpeg_bytes).map_err(|e| e.to_string())?;
        Ok(format!("eph/{deck_id}/{file_name}"))
    }

    pub fn commit_ephemeral_deck(
        &self,
        deck_id: String,
        title: String,
        slide_media_ids: Vec<String>,
        index: Option<usize>,
    ) -> Result<ProjectionSnapshot, String> {
        if slide_media_ids.is_empty() {
            self.cancel_ephemeral_deck(&deck_id);
            return Err("PDF has no rendered slides".into());
        }
        let slides: Vec<Slide> = slide_media_ids
            .into_iter()
            .enumerate()
            .map(|(i, mid)| Slide {
                id: format!("p-{}", i + 1),
                label: format!("S{}", i + 1),
                background_media_id: Some(mid),
                ..Default::default()
            })
            .collect();
        let clean_title = if title.trim().is_empty() {
            format!("PDF Slides ({})", slides.len())
        } else {
            title.trim().to_string()
        };
        let item = PresentationItem {
            id: deck_id.clone(),
            title: clean_title,
            kind: "presentation".into(),
            author: "PDF (Schedule Only)".into(),
            background_preset: "obsidian-gold".into(),
            background_media_id: slides[0].background_media_id.clone(),
            slides,
            ..Default::default()
        };

        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.next_seq += 1;
        let entry_id = format!("sch-{}", data.next_seq);
        let entry = ScheduleEntry {
            entry_id,
            item_id: deck_id,
            inline_item: Some(item.clone()),
            section_header: None,
            section_color: None,
            on_live_prop_actions: Vec::new(),
        };
        let pos = index.map(|i| i.min(data.schedule.len())).unwrap_or(data.schedule.len());
        data.schedule.insert(pos, entry);
        data.preview_item_id = Some(item.id);
        data.preview_slide_index = 0;
        if let Some(db) = &self.db {
            let _ = db.save_schedule(&data.schedule);
        }
        Ok(build_snapshot(&data))
    }

    pub fn cancel_ephemeral_deck(&self, deck_id: &str) {
        remove_ephemeral_dir(self.ephemeral_dir.as_deref(), deck_id);
    }
}
