use std::path::Path;

use crate::media::mime_for_path;
use crate::media::storage::{
    detect_media_kind, store_media_file_with_limit, LARGE_VIDEO_LINK_THRESHOLD_BYTES,
};

use super::models::{
    MediaAsset, MediaKind, PresentationItem, ProjectionSnapshot, ScheduleEntry, Slide,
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
    let max_copy = if matches!(kind, MediaKind::BgVideo | MediaKind::ClipVideo) {
        Some(LARGE_VIDEO_LINK_THRESHOLD_BYTES)
    } else {
        None
    };
    let (stored_path, managed_copy, content_hash) =
        store_media_file_with_limit(p, media_dir, data.copy_media_on_import, max_copy)?;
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

        let is_live_input = matches!(asset.kind, MediaKind::LiveInput) || asset.path.starts_with("live://");
        let is_video = !is_live_input
            && (matches!(asset.kind, MediaKind::BgVideo | MediaKind::ClipVideo)
                || asset.mime.starts_with("video/"));
        let is_image = !is_live_input
            && !asset.mime.starts_with("video/")
            && (matches!(asset.kind, MediaKind::BgImage | MediaKind::Logo)
                || asset.mime.starts_with("image/"));
        if !is_live_input && !is_video && !is_image {
            return Err("Only Video, Image, or Live Input can be added to Schedule or Output".into());
        }

        let item_id = format!("clip-{}", asset.id);
        let item = if let Some(pos) = data
            .library
            .iter()
            .position(|i| i.id == item_id || i.clip_media_id.as_deref() == Some(&media_id))
        {
            if is_live_input && data.library[pos].kind != "live" {
                let it = &mut data.library[pos];
                it.kind = "live".into();
                it.author = "Live Input".into();
                it.background_media_id = Some(asset.id.clone());
                it.clip_media_id = None;
                if let Some(s) = it.slides.first_mut() {
                    s.label = "LIVE".into();
                }
                if let Some(db) = &self.db {
                    let _ = db.save_item(it);
                }
            }
            data.library[pos].clone()
        } else {
            let new_item = PresentationItem {
                id: item_id.clone(),
                title: asset.name.clone(),
                kind: if is_live_input { "live".into() } else if is_video { "video".into() } else { "image".into() },
                author: if is_live_input { "Live Input".into() } else if is_video { "Video".into() } else { "Image".into() },
                background_preset: "obsidian-gold".into(),
                background_media_id: if is_image || is_live_input { Some(asset.id.clone()) } else { None },
                clip_media_id: if is_video { Some(asset.id.clone()) } else { None },
                slides: vec![Slide {
                    id: "slide-1".into(),
                    label: if is_live_input { "LIVE".into() } else if is_video { "VID".into() } else { "IMG".into() },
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
            super::go_live_ops::preserve_override_on_live_change(&mut data);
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
        self.remove_media_many(vec![media_id])
    }
}
