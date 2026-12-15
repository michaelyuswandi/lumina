use super::models::{
    MediaAsset, MediaKind, PresentationItem, ProjectionSnapshot, ScheduleEntry, Slide,
};
use super::live_snapshot::{build_live_update, LiveProjectionUpdate};
use super::projection::{build_snapshot, AppState, EngineData};

pub(super) fn find_html_asset<'a>(
    data: &'a EngineData,
    item: Option<&PresentationItem>,
    slide_idx: usize,
) -> Option<&'a MediaAsset> {
    let it = item?;
    let slide_bg = it.slides.get(slide_idx).and_then(|s| s.background_media_id.as_deref());
    let media_id = slide_bg.or(it.background_media_id.as_deref())?;
    data.media
        .iter()
        .find(|m| m.id == media_id && m.kind == MediaKind::LiveInput && m.path.starts_with("live://html/"))
}

pub(super) fn sync_html_on_go_live(data: &mut EngineData) {
    let item = data.live_frozen_item.clone();
    let idx = data.live_slide_index;
    let is_browser_author = item.as_ref().map(|i| i.author == "Web Browser").unwrap_or(false);
    if let Some(asset) = find_html_asset(data, item.as_ref(), idx).cloned() {
        let changed = data.html_nav.active_media_id.as_deref() != Some(asset.id.as_str());
        data.html_nav.active_media_id = Some(asset.id.clone());
        data.html_nav.url = asset.path.strip_prefix("live://html/url:").map(str::to_string);
        if changed {
            data.html_nav.action.clear();
            data.html_nav.total_slides = 0;
            data.html_nav.current_slide = 0;
            data.html_nav.slide_index = None;
            data.html_nav.x_pct = None;
            data.html_nav.y_pct = None;
            data.html_nav.key = None;
            data.html_nav.browser_window = is_browser_author && data.html_nav.url.is_some();
        }
    } else {
        data.html_nav.active_media_id = None;
        data.html_nav.action.clear();
        data.html_nav.total_slides = 0;
        data.html_nav.current_slide = 0;
        data.html_nav.slide_index = None;
        data.html_nav.url = None;
        data.html_nav.browser_window = false;
    }
}

pub(super) fn try_step_html_live(data: &mut EngineData, delta: isize, wrap: bool) -> bool {
    let item = data.live_frozen_item.clone();
    let idx = data.live_slide_index;
    if find_html_asset(data, item.as_ref(), idx).is_none() || delta == 0 {
        return false;
    }
    let sli_len = item.as_ref().map(|i| i.slides.len()).unwrap_or(0);
    let tot = data.html_nav.total_slides;
    let cur = data.html_nav.current_slide;
    if sli_len > 1 {
        if tot <= 1 {
            return false;
        }
        if delta > 0 && cur + 1 >= tot {
            return false;
        }
        if delta < 0 && cur == 0 {
            return false;
        }
    }

    data.html_nav.seq = data.html_nav.seq.saturating_add(1);
    data.html_nav.action = if delta > 0 { "next".into() } else { "prev".into() };
    data.html_nav.slide_index = None;
    data.html_nav.x_pct = None;
    data.html_nav.y_pct = None;
    data.html_nav.key = None;
    if tot > 0 {
        data.html_nav.current_slide = if delta > 0 {
            if cur + 1 < tot { cur + 1 } else if wrap { 0 } else { tot - 1 }
        } else if cur > 0 {
            cur - 1
        } else if wrap {
            tot - 1
        } else {
            0
        };
        data.html_nav.slide_index = Some(data.html_nav.current_slide);
    }
    true
}

impl AppState {
    pub fn create_html_slide_deck(
        &self,
        name: String,
        source: String,
        add_to_schedule: bool,
        browser_window: bool,
    ) -> Result<ProjectionSnapshot, String> {
        let clean_name = name.trim().to_string();
        let clean_src = source.trim().to_string();
        if clean_name.is_empty() {
            return Err("HTML slide name cannot be empty".into());
        }
        if !clean_src.starts_with("live://html/file:") && !clean_src.starts_with("live://html/url:") {
            return Err("Source must start with live://html/file: or live://html/url:".into());
        }

        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let media_id = if let Some(existing) = data
            .media
            .iter_mut()
            .find(|m| m.kind == MediaKind::LiveInput && m.path == clean_src)
        {
            existing.name = clean_name.clone();
            existing.file_exists = true;
            let cloned = existing.clone();
            if let Some(db) = &self.db {
                let _ = db.save_media(&cloned);
            }
            cloned.id
        } else {
            data.next_seq += 1;
            let id = format!("media-{}", data.next_seq);
            let asset = MediaAsset {
                id: id.clone(),
                name: clean_name.clone(),
                kind: MediaKind::LiveInput,
                path: clean_src.clone(),
                mime: "text/html".into(),
                is_favorite: false,
                collections: vec![],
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

        data.next_seq += 1;
        let deck_id = format!("html-{}", data.next_seq);
        let item = PresentationItem {
            id: deck_id.clone(),
            title: clean_name,
            kind: "presentation".into(),
            author: if browser_window { "Web Browser" } else { "HTML Slide" }.into(),
            background_preset: "obsidian-gold".into(),
            background_media_id: Some(media_id.clone()),
            slides: vec![Slide {
                id: "html-1".into(),
                label: if browser_window { "WEB" } else { "HTML" }.into(),
                background_media_id: Some(media_id),
                ..Default::default()
            }],
            ..Default::default()
        };
        if let Some(db) = &self.db {
            let _ = db.save_item(&item);
        }
        data.library.insert(0, item);
        if add_to_schedule {
            data.next_seq += 1;
            let entry_id = format!("sch-{}", data.next_seq);
            data.schedule.push(ScheduleEntry {
                entry_id,
                item_id: deck_id.clone(),
                inline_item: None,
                section_header: None,
                section_color: None,
                on_live_prop_actions: Vec::new(),
            });
            if let Some(db) = &self.db {
                let _ = db.save_schedule(&data.schedule);
            }
        }
        data.preview_item_id = Some(deck_id);
        data.preview_slide_index = 0;
        Ok(build_snapshot(&data))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn control_live_html_live(
        &self,
        action: String,
        slide_index: Option<usize>,
        x_pct: Option<f32>,
        y_pct: Option<f32>,
        key: Option<String>,
        url: Option<String>,
        browser_window: Option<bool>,
    ) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.html_nav.seq = data.html_nav.seq.saturating_add(1);
        data.html_nav.action = action.clone();
        data.html_nav.slide_index = slide_index;
        data.html_nav.x_pct = x_pct;
        data.html_nav.y_pct = y_pct;
        data.html_nav.key = key;
        if let Some(bw) = browser_window {
            data.html_nav.browser_window = bw;
        }
        if let Some(u) = url {
            data.html_nav.url = Some(u);
        }
        if action == "goto" {
            if let Some(idx) = slide_index {
                let tot = data.html_nav.total_slides;
                data.html_nav.current_slide = if tot > 0 { idx.min(tot - 1) } else { idx };
            }
        } else if (action == "next" || action == "prev") && data.html_nav.total_slides > 0 {
            let tot = data.html_nav.total_slides;
            let cur = data.html_nav.current_slide;
            data.html_nav.current_slide = if action == "next" {
                (cur + 1).min(tot - 1)
            } else {
                cur.saturating_sub(1)
            };
        }
        Ok(build_live_update(&data))
    }

    pub fn report_html_deck_meta_live(
        &self,
        media_id: String,
        total_slides: usize,
        current_slide: usize,
    ) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if data.html_nav.active_media_id.as_deref() == Some(media_id.as_str()) {
            data.html_nav.total_slides = total_slides;
            data.html_nav.current_slide = if total_slides > 0 {
                current_slide.min(total_slides - 1)
            } else {
                0
            };
        }
        Ok(build_live_update(&data))
    }
}
