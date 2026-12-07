use super::models::{
    MediaKind, PresentationItem, ProjectionSnapshot, ScheduleEntry, Slide, SlideVideoSettings,
    TransitionConfig, TransitionSpec,
};
use super::projection::{build_snapshot, AppState, EngineData};

pub(super) fn slide_max_reveal_step(slide: &Slide) -> usize {
    slide.elements.iter().map(|el| el.motion.reveal_step as usize).max().unwrap_or(0)
}

pub(super) fn apply_step_live(data: &mut EngineData, delta: isize, wrap: bool) {
    let Some(item) = &data.live_frozen_item else { return };
    let len = item.slides.len();
    if len == 0 {
        return;
    }
    let max_step = item
        .slides
        .get(data.live_slide_index)
        .map(slide_max_reveal_step)
        .unwrap_or(0);

    if delta == 1 && data.live_reveal_step < max_step {
        data.live_reveal_step += 1;
        return;
    }
    if delta == -1 && data.live_reveal_step > 0 {
        data.live_reveal_step -= 1;
        return;
    }

    let mut next_idx = data.live_slide_index;
    for step_try in 0..len {
        let cand = if wrap {
            (((next_idx as isize + delta) % len as isize + len as isize) % len as isize) as usize
        } else {
            let raw = next_idx as isize + delta;
            if raw < 0 || raw >= len as isize { break; }
            raw as usize
        };
        next_idx = cand;
        if !item.slides.get(cand).map(|s| s.disabled).unwrap_or(false) { break; }
        if step_try + 1 == len { return; }
    }

    if next_idx == data.live_slide_index && delta < 0 {
        data.live_reveal_step = 0;
        return;
    }

    data.live_slide_index = next_idx;
    data.live_reveal_step = if delta == -1 {
        item.slides.get(next_idx).map(slide_max_reveal_step).unwrap_or(0)
    } else {
        0
    };
}

fn mutate_item<F: FnMut(&mut PresentationItem)>(
    data: &mut EngineData,
    db: Option<&crate::db::Database>,
    item_id: &str,
    mirror_to_live: bool,
    mut f: F,
) -> Result<(), String> {
    let mut found = false;
    let mut updated_lib: Option<PresentationItem> = None;
    let mut updated_sched = false;

    if let Some(item) = data.library.iter_mut().find(|i| i.id == item_id) {
        f(item);
        updated_lib = Some(item.clone());
        found = true;
    }
    for entry in &mut data.schedule {
        if let Some(inline) = entry.inline_item.as_mut() {
            if inline.id == item_id {
                f(inline);
                updated_sched = true;
                found = true;
            }
        }
    }
    if !found {
        return Err(format!("Unknown item id: {item_id}"));
    }
    if mirror_to_live && data.live_item_id.as_deref() == Some(item_id) {
        if let Some(live) = data.live_frozen_item.as_mut() {
            f(live);
        }
    }
    if let Some(d) = db {
        if let Some(ref item) = updated_lib {
            let _ = d.save_item(item);
        }
        if updated_sched {
            let _ = d.save_schedule(&data.schedule);
        }
    }
    Ok(())
}

impl AppState {
    pub fn upsert_presentation_deck(
        &self,
        mut item: PresentationItem,
        add_to_schedule: bool,
        apply_to_live: bool,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if item.title.trim().is_empty() {
            item.title = "Untitled Presentation".into();
        } else {
            item.title = item.title.trim().to_string();
        }
        if item.kind.trim().is_empty() {
            item.kind = "presentation".into();
        }
        if item.slides.is_empty() {
            item.slides.push(Slide { id: "s-1".into(), label: "S1".into(), ..Default::default() });
        }
        if item.id.trim().is_empty() {
            data.next_seq += 1;
            item.id = format!("pres-{}", data.next_seq);
        }
        if item.background_media_id.is_none() {
            item.background_media_id = item.slides.first().and_then(|s| s.background_media_id.clone());
        }

        let item_id = item.id.clone();
        let mut updated_inline = false;
        for entry in &mut data.schedule {
            if entry.inline_item.as_ref().map(|i| i.id.as_str()) == Some(&item_id) {
                entry.inline_item = Some(item.clone());
                updated_inline = true;
            }
        }
        if !updated_inline {
            if let Some(pos) = data.library.iter().position(|i| i.id == item_id) {
                data.library[pos] = item.clone();
            } else {
                data.library.insert(0, item.clone());
            }
            if let Some(db) = &self.db {
                let _ = db.save_item(&item);
            }
        } else if let Some(db) = &self.db {
            let _ = db.save_schedule(&data.schedule);
        }

        if add_to_schedule && !data.schedule.iter().any(|e| e.item_id == item_id) {
            data.next_seq += 1;
            let entry_id = format!("sch-{}", data.next_seq);
            data.schedule.push(ScheduleEntry {
                entry_id,
                item_id: item_id.clone(),
                inline_item: None,
                section_header: None,
                section_color: None,
                on_live_prop_actions: Vec::new(),
            });
            if let Some(db) = &self.db {
                let _ = db.save_schedule(&data.schedule);
            }
        }

        data.preview_item_id = Some(item_id.clone());
        data.preview_slide_index = data.preview_slide_index.min(item.slides.len().saturating_sub(1));

        if apply_to_live {
            if data.live_item_id.as_deref() == Some(&item_id) {
                let max_idx = item.slides.len().saturating_sub(1);
                data.live_slide_index = data.live_slide_index.min(max_idx);
                let max_step = item.slides.get(data.live_slide_index).map(slide_max_reveal_step).unwrap_or(0);
                data.live_reveal_step = data.live_reveal_step.min(max_step);
                data.live_frozen_item = Some(item);
            } else {
                data.live_item_id = Some(item_id);
                data.live_slide_index = 0;
                data.live_reveal_step = 0;
                data.live_frozen_item = Some(item);
            }
        }

        Ok(build_snapshot(&data))
    }

    pub fn update_deck_settings(
        &self,
        item_id: String,
        send_to_stream: Option<bool>,
        loop_enabled: Option<bool>,
        loop_interval_sec: Option<u32>,
        transition: Option<Option<TransitionSpec>>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let db = self.db.as_ref();
        mutate_item(&mut data, db, &item_id, true, |item| {
            if let Some(v) = send_to_stream { item.send_to_stream = v; }
            if let Some(v) = loop_enabled { item.loop_enabled = v; }
            if let Some(v) = loop_interval_sec { item.loop_interval_sec = v.clamp(2, 120); }
            if let Some(ref tx) = transition { item.transition = tx.clone(); }
        })?;
        Ok(build_snapshot(&data))
    }

    pub fn toggle_slide_stream(
        &self,
        item_id: String,
        slide_index: usize,
        send_to_stream: Option<bool>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let db = self.db.as_ref();
        mutate_item(&mut data, db, &item_id, true, |item| {
            if let Some(slide) = item.slides.get_mut(slide_index) {
                slide.send_to_stream = send_to_stream;
            }
        })?;
        Ok(build_snapshot(&data))
    }

    pub fn set_slide_transitions(
        &self,
        item_id: String,
        slide_index: usize,
        transition_in: Option<Option<TransitionSpec>>,
        transition_out: Option<Option<TransitionSpec>>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let db = self.db.as_ref();
        mutate_item(&mut data, db, &item_id, true, |item| {
            if let Some(slide) = item.slides.get_mut(slide_index) {
                if let Some(ref tx) = transition_in { slide.transition_in = tx.clone(); }
                if let Some(ref tx) = transition_out { slide.transition_out = tx.clone(); }
            }
        })?;
        Ok(build_snapshot(&data))
    }

    pub fn update_transitions_config(&self, config: TransitionConfig) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.transitions = config.clone();
        if let Some(db) = &self.db {
            if let Ok(raw) = serde_json::to_string(&config) {
                let _ = db.save_kv("transitions", &raw);
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn create_presentation_from_media(
        &self,
        title: String,
        media_ids: Vec<String>,
        add_to_schedule: bool,
    ) -> Result<ProjectionSnapshot, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        let mut slides = Vec::new();
        for (idx, mid) in media_ids.iter().enumerate() {
            let Some(asset) = data.media.iter().find(|m| &m.id == mid) else { continue };
            let is_vid = matches!(asset.kind, MediaKind::BgVideo | MediaKind::ClipVideo)
                || asset.mime.starts_with("video/");
            let is_img = matches!(asset.kind, MediaKind::BgImage | MediaKind::Logo)
                || asset.mime.starts_with("image/");
            if !is_vid && !is_img {
                continue;
            }
            slides.push(Slide {
                id: format!("m-{}", idx + 1),
                label: format!("S{}", slides.len() + 1),
                background_media_id: Some(mid.clone()),
                video_settings: if is_vid { Some(SlideVideoSettings::default()) } else { None },
                ..Default::default()
            });
        }
        if slides.is_empty() {
            return Err("Select at least one image or video asset".into());
        }
        drop(data);
        let deck_title = if title.trim().is_empty() {
            format!("Media Deck ({})", slides.len())
        } else {
            title.trim().to_string()
        };
        let item = PresentationItem {
            title: deck_title,
            kind: "presentation".into(),
            author: "Presentation Deck".into(),
            background_preset: "obsidian-gold".into(),
            background_media_id: slides[0].background_media_id.clone(),
            slides,
            ..Default::default()
        };
        self.upsert_presentation_deck(item, add_to_schedule, false)
    }
}
