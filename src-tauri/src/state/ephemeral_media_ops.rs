use std::collections::HashSet;
use std::path::Path;

use super::models::{PresentationItem, ProjectionSnapshot, ScheduleEntry, Slide};
use super::projection::{build_snapshot, AppState};

pub(super) fn compute_dir_bytes(base: Option<&Path>) -> u64 {
    fn walk(dir: &Path) -> u64 {
        let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
        let mut total = 0u64;
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                total = total.saturating_add(walk(&p));
            } else if let Ok(meta) = p.metadata() {
                total = total.saturating_add(meta.len());
            }
        }
        total
    }
    base.map(walk).unwrap_or(0)
}

impl AppState {
    pub fn add_ephemeral_media_to_schedule(
        &self,
        paths: Vec<String>,
        kind: String,
        index: Option<usize>,
    ) -> Result<ProjectionSnapshot, String> {
        let base = self
            .ephemeral_dir
            .as_deref()
            .ok_or_else(|| "Ephemeral directory unavailable".to_string())?;
        let valid_paths: Vec<String> = paths.into_iter().filter(|p| Path::new(p).is_file()).collect();
        if valid_paths.is_empty() {
            return Err("No valid files selected".into());
        }

        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let mut pos = index.map(|i| i.min(data.schedule.len())).unwrap_or(data.schedule.len());

        if kind == "video" {
            for raw in valid_paths {
                let src = Path::new(&raw);
                data.next_seq += 1;
                let deck_id = format!("eph-{}", data.next_seq);
                let folder = base.join(&deck_id);
                std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
                let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("mp4").to_ascii_lowercase();
                let fname = format!("clip.{ext}");
                std::fs::copy(src, folder.join(&fname)).map_err(|e| format!("Failed copying video: {e}"))?;
                let title = src.file_stem().and_then(|s| s.to_str()).unwrap_or("Guest Video").to_string();
                let item = PresentationItem {
                    id: deck_id.clone(),
                    title,
                    kind: "video".into(),
                    author: "Temp Video".into(),
                    background_preset: "obsidian-gold".into(),
                    clip_media_id: Some(format!("eph/{deck_id}/{fname}")),
                    slides: vec![Slide {
                        id: "v-1".into(),
                        label: "VID".into(),
                        ..Default::default()
                    }],
                    ..Default::default()
                };
                data.next_seq += 1;
                let entry_id = format!("sch-{}", data.next_seq);
                data.schedule.insert(pos, ScheduleEntry { entry_id, item_id: deck_id.clone(), inline_item: Some(item), section_header: None, section_color: None, on_live_prop_actions: Vec::new() });
                pos += 1;
                data.preview_item_id = Some(deck_id);
                data.preview_slide_index = 0;
            }
        } else {
            data.next_seq += 1;
            let deck_id = format!("eph-{}", data.next_seq);
            let folder = base.join(&deck_id);
            std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
            let first_title = Path::new(&valid_paths[0]).file_stem().and_then(|s| s.to_str()).unwrap_or("Image Deck").to_string();
            let mut slides = Vec::new();
            for (i, raw) in valid_paths.iter().enumerate() {
                let src = Path::new(raw);
                let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("jpg").to_ascii_lowercase();
                let fname = format!("s{:03}.{ext}", i + 1);
                std::fs::copy(src, folder.join(&fname)).map_err(|e| format!("Failed copying image: {e}"))?;
                slides.push(Slide {
                    id: format!("img-{}", i + 1),
                    label: format!("S{}", i + 1),
                    background_media_id: Some(format!("eph/{deck_id}/{fname}")),
                    ..Default::default()
                });
            }
            let title = if valid_paths.len() == 1 { first_title } else { format!("{first_title} (+{})", valid_paths.len() - 1) };
            let item = PresentationItem {
                id: deck_id.clone(),
                title,
                kind: "presentation".into(),
                author: "Temp Image".into(),
                background_preset: "obsidian-gold".into(),
                background_media_id: slides[0].background_media_id.clone(),
                slides,
                ..Default::default()
            };
            data.next_seq += 1;
            let entry_id = format!("sch-{}", data.next_seq);
            data.schedule.insert(pos, ScheduleEntry { entry_id, item_id: deck_id.clone(), inline_item: Some(item), section_header: None, section_color: None, on_live_prop_actions: Vec::new() });
            data.preview_item_id = Some(deck_id);
            data.preview_slide_index = 0;
        }

        if let Some(db) = &self.db {
            let _ = db.save_schedule(&data.schedule);
        }
        Ok(build_snapshot(&data))
    }

    pub fn clear_ephemeral_cache(&self) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let eph_ids: HashSet<String> = data
            .schedule
            .iter()
            .filter_map(|e| e.inline_item.as_ref().map(|i| i.id.clone()))
            .collect();
        data.schedule.retain(|e| e.inline_item.is_none());
        if let Some(pid) = &data.preview_item_id {
            if eph_ids.contains(pid) {
                data.preview_item_id = data.schedule.first().map(|s| s.item_id.clone());
                data.preview_slide_index = 0;
            }
        }
        if let Some(lid) = &data.live_item_id {
            if eph_ids.contains(lid) {
                data.live_item_id = None;
                data.live_frozen_item = None;
                data.live_slide_index = 0;
                data.video_transport.playing = false;
            }
        }
        if let Some(dir) = &self.ephemeral_dir {
            if dir.is_dir() {
                let _ = std::fs::remove_dir_all(dir);
            }
            let _ = std::fs::create_dir_all(dir);
        }
        if let Some(db) = &self.db {
            let _ = db.save_schedule(&data.schedule);
        }
        Ok(build_snapshot(&data))
    }
}
