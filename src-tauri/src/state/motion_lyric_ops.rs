use std::path::Path;

use crate::media::alpha_transcode::prepare_alpha_media;
use crate::media::mime_for_path;

use super::models::{MediaAsset, MediaKind, PresentationItem, ProjectionSnapshot, ScheduleEntry, Slide};
use super::motion_lyric_parse::{detect_section_from_filename, natural_cmp, DetectedMotionMeta};
use super::projection::{build_snapshot, AppState};

impl AppState {
    pub fn import_motion_lyric_pack(
        &self,
        title: String,
        mut paths: Vec<String>,
        blend_mode: String,
        auto_transcode_alpha: bool,
        add_to_schedule: bool,
    ) -> Result<ProjectionSnapshot, String> {
        paths.retain(|p| !p.trim().is_empty() && Path::new(p).exists());
        if paths.is_empty() {
            return Err("Tidak ada file video motion lyric yang valid".into());
        }
        paths.sort_by(|a, b| {
            let fa = Path::new(a).file_name().and_then(|n| n.to_str()).unwrap_or(a);
            let fb = Path::new(b).file_name().and_then(|n| n.to_str()).unwrap_or(b);
            natural_cmp(fa, fb)
        });

        let clean_blend = match blend_mode.as_str() {
            "screen" | "lighten" | "alpha" => blend_mode,
            _ => "screen".into(),
        };

        let media_dir = self.media_dir.as_deref();
        let mut resolved_items: Vec<(String, String, DetectedMotionMeta)> = Vec::with_capacity(paths.len());
        for (idx, raw_path) in paths.iter().enumerate() {
            let p = Path::new(raw_path);
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let meta = detect_section_from_filename(stem, idx);
            let final_path = if auto_transcode_alpha && clean_blend == "alpha" {
                prepare_alpha_media(p, media_dir)
            } else {
                p.to_path_buf()
            };
            let final_str = final_path.to_string_lossy().to_string();
            let mime = mime_for_path(&final_path).to_string();
            resolved_items.push((final_str, mime, meta));
        }

        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let mut slides = Vec::with_capacity(resolved_items.len());
        for (idx, (file_path, mime, meta)) in resolved_items.into_iter().enumerate() {
            let media_id = if let Some(existing) = data.media.iter().find(|m| paths_match(&m.path, &file_path)) {
                existing.id.clone()
            } else {
                data.next_seq += 1;
                let id = format!("media-{}", data.next_seq);
                let asset = MediaAsset {
                    id: id.clone(),
                    name: meta.label.clone(),
                    kind: MediaKind::ClipVideo,
                    path: file_path,
                    mime,
                    is_favorite: false,
                    collections: vec!["Motion Lyrics".into()],
                    managed_copy: false,
                    content_hash: None,
                    file_exists: true,
                    has_thumbnail: false,
                };
                if let Some(db) = &self.db {
                    let _ = db.save_media(&asset);
                }
                data.media.insert(0, asset);
                id
            };

            slides.push(Slide {
                id: format!("ml-{}", idx + 1),
                label: meta.label.clone(),
                lines: String::new(),
                group_label: meta.group_label,
                group_color: meta.group_color,
                foreground_media_id: Some(media_id),
                foreground_blend_mode: Some(clean_blend.clone()),
                foreground_loop: Some(meta.should_loop),
                ..Slide::default()
            });
        }

        data.next_seq += 1;
        let item_id = format!("song-ml-{}", data.next_seq);
        let song_title = if title.trim().is_empty() {
            "Motion Lyric Song".to_string()
        } else {
            title.trim().to_string()
        };
        let item = PresentationItem {
            id: item_id.clone(),
            title: song_title,
            kind: "song".into(),
            author: "Motion Lyric Pack".into(),
            background_preset: "slate-amber".into(),
            background_media_id: None,
            clip_media_id: None,
            audio_media_id: None,
            template_id: Some(data.active_template_id.clone()),
            style_override: None,
            is_favorite: false,
            collections: vec!["Motion Lyrics".into()],
            slides,
            send_to_stream: true,
            loop_enabled: false,
            loop_interval_sec: 8,
            transition: None,
        };
        if !data.collections.iter().any(|c| c == "Motion Lyrics") {
            data.collections.push("Motion Lyrics".into());
        }
        if !data.media_collections.iter().any(|c| c == "Motion Lyrics") {
            data.media_collections.push("Motion Lyrics".into());
        }
        if let Some(db) = &self.db {
            let _ = db.save_item(&item);
            if let Ok(raw) = serde_json::to_string(&data.collections) { let _ = db.save_kv("collections", &raw); }
            if let Ok(raw) = serde_json::to_string(&data.media_collections) { let _ = db.save_kv("media_collections", &raw); }
        }
        data.library.insert(0, item);
        data.preview_item_id = Some(item_id.clone());
        data.preview_slide_index = 0;

        if add_to_schedule {
            data.next_seq += 1;
            let entry_id = format!("sched-{}", data.next_seq);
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

    pub fn update_slide_foreground(
        &self,
        item_id: String,
        slide_index: usize,
        foreground_media_id: Option<String>,
        foreground_blend_mode: Option<String>,
        foreground_loop: Option<bool>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let item = data
            .library
            .iter_mut()
            .find(|i| i.id == item_id)
            .ok_or_else(|| "Item tidak ditemukan".to_string())?;
        let slide = item
            .slides
            .get_mut(slide_index)
            .ok_or_else(|| "Slide index di luar batas".to_string())?;
        if let Some(mid) = foreground_media_id {
            slide.foreground_media_id = if mid.trim().is_empty() { None } else { Some(mid) };
        }
        if let Some(bm) = foreground_blend_mode {
            slide.foreground_blend_mode = match bm.as_str() {
                "alpha" | "screen" | "lighten" => Some(bm),
                "" => None,
                _ => slide.foreground_blend_mode.clone(),
            };
        }
        if let Some(lp) = foreground_loop {
            slide.foreground_loop = Some(lp);
        }
        let cloned = item.clone();
        let mut updated_sched = false;
        for entry in &mut data.schedule {
            if entry.inline_item.as_ref().map(|i| i.id.as_str()) == Some(item_id.as_str()) {
                entry.inline_item = Some(cloned.clone());
                updated_sched = true;
            }
        }
        if let Some(db) = &self.db {
            let _ = db.save_item(&cloned);
            if updated_sched {
                let _ = db.save_schedule(&data.schedule);
            }
        }
        if data.live_item_id.as_deref() == Some(item_id.as_str()) {
            data.live_frozen_item = Some(cloned);
        }
        Ok(build_snapshot(&data))
    }
}

fn paths_match(a: &str, b: &str) -> bool {
    #[cfg(windows)]
    { a.eq_ignore_ascii_case(b) }
    #[cfg(not(windows))]
    { a == b }
}
