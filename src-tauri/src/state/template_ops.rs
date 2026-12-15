use super::models::{
    PresentationItem, PresentationTemplate, ProjectionSnapshot, Slide, SongStyleOverride,
};
use super::projection::{build_snapshot, AppState};
use super::song_parser::parse_lyrics_to_slides;

impl AppState {
    pub fn upsert_template(&self, mut tpl: PresentationTemplate) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if tpl.id.trim().is_empty() {
            data.next_seq += 1;
            tpl.id = format!("tpl-{}", data.next_seq);
        }
        tpl.name = if tpl.name.trim().is_empty() {
            "Untitled Template".into()
        } else {
            tpl.name.trim().to_string()
        };
        tpl.glow_strength = tpl.glow_strength.clamp(0.0, 1.0);
        tpl.depth_3d_px = tpl.depth_3d_px.clamp(0.0, 24.0);
        tpl.perspective_tilt = tpl.perspective_tilt.clamp(0.0, 1.0);
        tpl.particle_amount = tpl.particle_amount.clamp(0.0, 1.0);
        tpl.transition_ms = tpl.transition_ms.clamp(80, 1200);
        tpl.line_stagger_ms = tpl.line_stagger_ms.clamp(0, 150);
        tpl.exit_ms = tpl.exit_ms.clamp(80, 2400);
        tpl.bg_blur_px = tpl.bg_blur_px.map(|v| v.clamp(0, 16));
        tpl.bg_playback_rate = tpl.bg_playback_rate.map(|v| v.clamp(0.25, 2.0));
        tpl.bg_transition_ms = tpl.bg_transition_ms.map(|v| v.clamp(0, 3000));
        if !matches!(tpl.blend_mode.as_str(), "normal" | "screen" | "soft-light") {
            tpl.blend_mode = "normal".into();
        }

        if let Some(pos) = data.templates.iter().position(|t| t.id == tpl.id) {
            data.templates[pos] = tpl.clone();
        } else {
            data.templates.push(tpl.clone());
        }

        if tpl.id == data.active_template_id {
            data.theme.font_family = tpl.font_family.clone();
            data.theme.font_size_px = tpl.font_size_px;
            data.theme.scrim_opacity = tpl.scrim_opacity;
            data.theme.shadow_strength = tpl.shadow_strength;
            data.theme.text_align = tpl.text_align;
            data.theme.safe_margin_pct = tpl.safe_margin_pct;
        }

        if let Some(db) = &self.db {
            db.save_template(&tpl)?;
            let _ = db.save_theme(&data.theme);
        }
        Ok(build_snapshot(&data))
    }

    pub fn delete_template(&self, template_id: String) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if data.templates.len() <= 1 {
            return Err("At least one template must remain".to_string());
        }
        data.templates.retain(|t| t.id != template_id);
        if data.active_template_id == template_id {
            data.active_template_id = data.templates[0].id.clone();
            if let Some(db) = &self.db {
                let _ = db.save_kv("active_template_id", &data.active_template_id);
            }
        }
        for item in &mut data.library {
            if item.template_id.as_deref() == Some(&template_id) {
                item.template_id = None;
                if let Some(db) = &self.db {
                    let _ = db.save_item(item);
                }
            }
        }
        if let Some(db) = &self.db {
            db.delete_template(&template_id)?;
        }
        Ok(build_snapshot(&data))
    }

    pub fn set_active_template(&self, template_id: String) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let tpl = data
            .templates
            .iter()
            .find(|t| t.id == template_id)
            .ok_or_else(|| format!("Unknown template: {template_id}"))?
            .clone();
        data.active_template_id = template_id.clone();
        data.theme.font_family = tpl.font_family;
        data.theme.font_size_px = tpl.font_size_px;
        data.theme.scrim_opacity = tpl.scrim_opacity;
        data.theme.shadow_strength = tpl.shadow_strength;
        data.theme.text_align = tpl.text_align;
        data.theme.safe_margin_pct = tpl.safe_margin_pct;
        if let Some(db) = &self.db {
            let _ = db.save_kv("active_template_id", &template_id);
            let _ = db.save_theme(&data.theme);
        }
        Ok(build_snapshot(&data))
    }

    pub fn apply_template_to_item(
        &self,
        template_id: Option<String>,
        item_id: String,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(tid) = &template_id {
            if !data.templates.iter().any(|t| &t.id == tid) {
                return Err(format!("Unknown template: {tid}"));
            }
        }
        if let Some(item) = data.library.iter_mut().find(|i| i.id == item_id) {
            item.template_id = template_id;
            if let Some(db) = &self.db {
                let _ = db.save_item(item);
            }
        } else if let Some(item) = data
            .schedule
            .iter_mut()
            .filter_map(|e| e.inline_item.as_mut())
            .find(|i| i.id == item_id)
        {
            item.template_id = template_id;
            if let Some(db) = &self.db {
                let _ = db.save_schedule(&data.schedule);
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn upsert_song_full(
        &self,
        id: Option<String>,
        title: String,
        author: String,
        raw_lyrics: String,
        explicit_slides: Option<Vec<Slide>>,
        template_id: Option<String>,
        style_override: Option<SongStyleOverride>,
        background_media_id: Option<Option<String>>,
        background_preset: Option<String>,
        apply_to_live: bool,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let slides = match explicit_slides {
            Some(list) if !list.is_empty() => list,
            _ => parse_lyrics_to_slides(&raw_lyrics),
        };
        let item_id = id.unwrap_or_else(|| {
            data.next_seq += 1;
            format!("song-{}", data.next_seq)
        });
        let existing = data.library.iter().find(|i| i.id == item_id).cloned();
        let resolved_bg = match background_media_id {
            Some(explicit) => explicit,
            None => existing.as_ref().and_then(|i| i.background_media_id.clone()),
        };

        let item = PresentationItem {
            id: item_id.clone(),
            title: title.trim().to_string(),
            kind: existing
                .as_ref()
                .map(|i| i.kind.clone())
                .unwrap_or_else(|| "song".into()),
            author: if author.trim().is_empty() {
                "Unknown".into()
            } else {
                author.trim().to_string()
            },
            background_preset: background_preset
                .filter(|s| !s.trim().is_empty())
                .or_else(|| existing.as_ref().map(|i| i.background_preset.clone()))
                .unwrap_or_else(|| "slate-amber".into()),
            background_media_id: resolved_bg,
            clip_media_id: existing.as_ref().and_then(|i| i.clip_media_id.clone()),
            audio_media_id: existing.as_ref().and_then(|i| i.audio_media_id.clone()),
            template_id,
            style_override,
            is_favorite: existing.as_ref().map(|i| i.is_favorite).unwrap_or(false),
            collections: existing.clone().map(|i| i.collections).unwrap_or_default(),
            slides,
            send_to_stream: existing.as_ref().map(|i| i.send_to_stream).unwrap_or(true),
            loop_enabled: existing.as_ref().map(|i| i.loop_enabled).unwrap_or(false),
            loop_interval_sec: existing.as_ref().map(|i| i.loop_interval_sec).unwrap_or(8),
            transition: existing.and_then(|i| i.transition),
        };

        if let Some(pos) = data.library.iter().position(|i| i.id == item_id) {
            data.library[pos] = item.clone();
        } else {
            data.library.insert(0, item.clone());
        }
        if let Some(db) = &self.db {
            let _ = db.save_item(&item);
        }

        data.preview_item_id = Some(item_id.clone());
        data.preview_slide_index = 0;

        // Live-worship safety: only update Live projection if operator explicitly chooses Push Live!
        if apply_to_live && data.live_item_id.as_deref() == Some(&item_id) {
            let max_idx = item.slides.len().saturating_sub(1);
            data.live_slide_index = data.live_slide_index.min(max_idx);
            data.live_reveal_step = 0;
            data.live_frozen_item = Some(item);
        } else if apply_to_live {
            data.live_item_id = Some(item_id);
            data.live_slide_index = 0;
            data.live_reveal_step = 0;
            data.live_frozen_item = Some(item);
        }

        Ok(build_snapshot(&data))
    }

    pub fn duplicate_song(&self, item_id: String) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let source = data
            .library
            .iter()
            .find(|i| i.id == item_id)
            .ok_or_else(|| format!("Unknown item id: {item_id}"))?
            .clone();
        data.next_seq += 1;
        let new_id = format!("song-{}", data.next_seq);
        let copy = PresentationItem {
            id: new_id.clone(),
            title: format!("{} (Copy)", source.title),
            ..source
        };
        data.library.insert(0, copy.clone());
        data.preview_item_id = Some(new_id);
        data.preview_slide_index = 0;
        if let Some(db) = &self.db {
            db.save_item(&copy)?;
        }
        Ok(build_snapshot(&data))
    }
}
