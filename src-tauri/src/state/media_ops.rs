use std::path::Path;

use crate::media::mime_for_path;
use crate::media::storage::{detect_media_kind, remove_managed_file_if_unused, store_media_file};

use super::models::{
    MediaAsset, MediaKind, OverrideMode, PresentationItem, ProjectionSnapshot, ScheduleEntry, Slide,
};
use super::projection::{build_snapshot, AppState, EngineData};

pub(super) fn import_or_find_media(
    data: &mut EngineData,
    media_dir: Option<&Path>,
    db: Option<&crate::db::Database>,
    raw_path: &str,
    explicit_kind: Option<MediaKind>,
) -> Result<Option<MediaAsset>, String> {
    let p = Path::new(raw_path);
    if !p.exists() {
        return Ok(None);
    }
    let kind = explicit_kind.unwrap_or_else(|| detect_media_kind(p));
    let (stored_path, managed_copy, content_hash) =
        store_media_file(p, media_dir, data.copy_media_on_import)?;
    if let Some(existing) = data.media.iter().find(|m| {
        m.kind != MediaKind::Logo
            && (m.path == stored_path || (content_hash.is_some() && m.content_hash == content_hash))
    }) {
        return Ok(Some(existing.clone()));
    }
    data.next_seq += 1;
    let id = format!("media-{}", data.next_seq);
    let name = p.file_stem().and_then(|s| s.to_str()).unwrap_or("Untitled").to_string();
    let asset = MediaAsset {
        id,
        name,
        kind,
        path: stored_path,
        mime: mime_for_path(p).to_string(),
        is_favorite: false,
        collections: vec![],
        managed_copy,
        content_hash,
        file_exists: true,
        has_thumbnail: false,
    };
    if let Some(db) = db {
        let _ = db.save_media(&asset);
    }
    data.media.insert(0, asset.clone());
    Ok(Some(asset))
}

impl AppState {
    pub fn search_songs(&self, query: &str) -> Result<Vec<String>, String> {
        if let Some(db) = &self.db {
            return db.search_item_ids(query);
        }
        let q = query.trim().to_lowercase();
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        Ok(data
            .library
            .iter()
            .filter(|i| {
                i.title.to_lowercase().contains(&q)
                    || i.author.to_lowercase().contains(&q)
                    || i.slides.iter().any(|s| s.lines.to_lowercase().contains(&q))
            })
            .map(|i| i.id.clone())
            .collect())
    }

    pub fn import_media_paths(
        &self,
        paths: Vec<String>,
        explicit_kind: Option<MediaKind>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        for raw_path in paths {
            let _ = import_or_find_media(
                &mut data,
                self.media_dir.as_deref(),
                self.db.as_ref(),
                &raw_path,
                explicit_kind,
            )?;
        }
        Ok(build_snapshot(&data))
    }

    pub fn project_media_clip(
        &self,
        media_id: String,
        target: String,
        index: Option<usize>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let asset = data
            .media
            .iter()
            .find(|m| m.id == media_id)
            .ok_or_else(|| format!("Unknown media id: {media_id}"))?
            .clone();

        let is_video = matches!(asset.kind, MediaKind::BgVideo | MediaKind::ClipVideo)
            || asset.mime.starts_with("video/");
        let is_image = matches!(asset.kind, MediaKind::BgImage | MediaKind::Logo | MediaKind::LiveInput)
            || asset.mime.starts_with("image/");
        if !is_video && !is_image {
            return Err("Only Video, Image, or Live Input can be added to Schedule or Output".into());
        }

        let item_id = format!("clip-{}", asset.id);
        let item = if let Some(existing) = data
            .library
            .iter()
            .find(|i| i.id == item_id || i.clip_media_id.as_deref() == Some(&media_id))
            .cloned()
        {
            existing
        } else {
            let new_item = PresentationItem {
                id: item_id.clone(),
                title: asset.name.clone(),
                kind: if is_video { "video".into() } else { "image".into() },
                author: if is_video { "Video".into() } else { "Image".into() },
                background_preset: "obsidian-gold".into(),
                background_media_id: if is_image { Some(asset.id.clone()) } else { None },
                clip_media_id: if is_video { Some(asset.id.clone()) } else { None },
                slides: vec![Slide {
                    id: "slide-1".into(),
                    label: if is_video { "VID".into() } else { "IMG".into() },
                    ..Default::default()
                }],
                ..Default::default()
            };
            if let Some(db) = &self.db {
                let _ = db.save_item(&new_item);
            }
            data.library.push(new_item.clone());
            new_item
        };

        if target == "schedule" {
            data.next_seq += 1;
            let entry = ScheduleEntry {
                entry_id: format!("sch-{}", data.next_seq),
                item_id: item.id,
                inline_item: None,
                section_header: None,
                section_color: None,
                on_live_prop_actions: Vec::new(),
            };
            let pos = index.unwrap_or(data.schedule.len()).min(data.schedule.len());
            data.schedule.insert(pos, entry);
            if let Some(db) = &self.db {
                let _ = db.save_schedule(&data.schedule);
            }
        } else if target == "live" {
            data.live_item_id = Some(item.id.clone());
            data.live_frozen_item = Some(item.clone());
            data.live_slide_index = 0;
            data.live_reveal_step = 0;
            data.preview_item_id = Some(item.id);
            data.preview_slide_index = 0;
            data.override_mode = OverrideMode::Live;
            if is_video {
                data.video_transport.playing = true;
                data.video_transport.seek_seconds = 0.0;
                data.video_transport.seek_nonce += 1;
            }
        } else {
            data.preview_item_id = Some(item.id);
            data.preview_slide_index = 0;
        }
        Ok(build_snapshot(&data))
    }

    pub fn remove_media(&self, media_id: String) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let removed = data.media.iter().find(|m| m.id == media_id).cloned();
        data.media.retain(|m| m.id != media_id);
        let removed_item_ids: Vec<String> = data
            .library
            .iter()
            .filter(|i| {
                i.clip_media_id.as_deref() == Some(&media_id)
                    || (i.kind == "image" && i.background_media_id.as_deref() == Some(&media_id))
            })
            .map(|i| i.id.clone())
            .collect();
        data.library.retain(|i| !removed_item_ids.contains(&i.id));
        data.schedule.retain(|e| !removed_item_ids.contains(&e.item_id));
        if data.global_bg_media_id.as_deref() == Some(&media_id) {
            data.global_bg_media_id = None;
        }
        data.audio_deck.queue.retain(|q| q != &media_id);
        if data.audio_deck.track_id.as_deref() == Some(&media_id) {
            data.audio_deck.track_id = None;
            data.audio_deck.playing = false;
        }
        if !data.audio_deck.queue.is_empty() && data.audio_deck.queue_index >= data.audio_deck.queue.len() {
            data.audio_deck.queue_index = data.audio_deck.queue.len() - 1;
        }
        data.audio_meta.remove(&media_id);
        for pl in &mut data.audio_playlists { pl.track_ids.retain(|id| id != &media_id); }
        super::audio_ops::persist_audio_deck(self.db.as_ref(), &data.audio_deck);
        super::audio_ops::persist_audio_playlists(self.db.as_ref(), &data.audio_playlists);
        super::audio_ops::persist_audio_meta(self.db.as_ref(), &data.audio_meta);
        for item in &mut data.library {
            let mut changed = false;
            if item.background_media_id.as_deref() == Some(&media_id) {
                item.background_media_id = None;
                changed = true;
            }
            if item.audio_media_id.as_deref() == Some(&media_id) {
                item.audio_media_id = None;
                changed = true;
            }
            for slide in &mut item.slides {
                if slide.background_media_id.as_deref() == Some(&media_id) {
                    slide.background_media_id = None;
                    changed = true;
                }
            }
            if changed {
                if let Some(db) = &self.db {
                    let _ = db.save_item(item);
                }
            }
        }
        if let Some(asset) = removed {
            let still_used = data.media.iter().any(|m| m.path == asset.path);
            if asset.managed_copy && !still_used {
                remove_managed_file_if_unused(&asset.path, self.media_dir.as_deref());
            }
            crate::media::storage::remove_thumbnail(self.thumbs_dir.as_deref(), &asset.id);
        }
        if let Some(db) = &self.db {
            let _ = db.delete_media(&media_id);
            for item_id in &removed_item_ids {
                let _ = db.delete_item(item_id);
            }
            let _ = db.save_schedule(&data.schedule);
        }
        Ok(build_snapshot(&data))
    }

    pub fn set_background_media(
        &self,
        media_id: Option<String>,
        item_id: Option<String>,
        slide_index: Option<usize>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(target_item) = item_id {
            if let Some(item) = data.library.iter_mut().find(|i| i.id == target_item) {
                if let Some(idx) = slide_index {
                    if let Some(slide) = item.slides.get_mut(idx) {
                        slide.background_media_id = media_id;
                    }
                } else {
                    item.background_media_id = media_id;
                }
                if let Some(db) = &self.db {
                    let _ = db.save_item(item);
                }
            }
        } else {
            data.global_bg_media_id = media_id.clone();
            if media_id.is_some() {
                data.global_bg_preset = None;
                if let Some(db) = &self.db {
                    let _ = db.save_kv("global_bg_preset", "");
                }
            }
            if let Some(db) = &self.db {
                let _ = db.save_kv("global_bg_media_id", media_id.as_deref().unwrap_or(""));
            }
        }
        Ok(build_snapshot(&data))
    }
}
