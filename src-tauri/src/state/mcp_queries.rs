use std::collections::HashSet;

use serde_json::{json, Value};

use super::models::PresentationItem;
use super::projection::AppState;

impl AppState {
    pub fn mcp_list_items(
        &self,
        query: &str,
        kind_filter: Option<&str>,
        limit: usize,
    ) -> Result<Value, String> {
        let q = query.trim().to_lowercase();
        let matched_set: Option<HashSet<String>> = if !q.is_empty() {
            self.search_songs(&q).ok().map(|v| v.into_iter().collect())
        } else {
            None
        };
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        let items: Vec<Value> = data
            .library
            .iter()
            .filter(|i| kind_filter.map(|k| i.kind.eq_ignore_ascii_case(k)).unwrap_or(true))
            .filter(|i| {
                if q.is_empty() {
                    true
                } else if let Some(ref ids) = matched_set {
                    ids.contains(&i.id) || i.title.to_lowercase().contains(&q)
                } else {
                    i.title.to_lowercase().contains(&q) || i.author.to_lowercase().contains(&q)
                }
            })
            .take(limit)
            .map(|i| {
                json!({
                    "id": i.id,
                    "title": i.title,
                    "author": i.author,
                    "kind": i.kind,
                    "slideCount": i.slides.len(),
                    "templateId": i.template_id,
                    "hasBackgroundMedia": i.background_media_id.is_some(),
                    "hasAudio": i.audio_media_id.is_some(),
                })
            })
            .collect();
        Ok(json!({ "count": items.len(), "items": items }))
    }

    pub fn mcp_get_item(&self, item_id: &str) -> Result<PresentationItem, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        data.library
            .iter()
            .find(|i| i.id == item_id)
            .cloned()
            .ok_or_else(|| format!("Item not found: {item_id}"))
    }

    /// Resolves any internal ID (song, inline schedule item, prop, template, media, bg, macro) to a human title.
    pub fn resolve_entity_label(&self, id: &str) -> Option<String> {
        let key = id.trim();
        if key.is_empty() { return None; }
        let data = self.inner.read().ok()?;
        if let Some(it) = data.library.iter().find(|i| i.id == key) {
            return Some(it.title.clone());
        }
        for entry in &data.schedule {
            if let Some(it) = entry.inline_item.as_ref().filter(|i| i.id == key) {
                return Some(it.title.clone());
            }
        }
        if let Some(p) = data.props.iter().find(|p| p.id == key) { return Some(p.name.clone()); }
        if let Some(t) = data.templates.iter().find(|t| t.id == key) { return Some(t.name.clone()); }
        if let Some(m) = data.media.iter().find(|m| m.id == key) { return Some(m.name.clone()); }
        if let Some(b) = data.custom_backgrounds.iter().find(|b| b.id == key) { return Some(b.name.clone()); }
        if let Some(mac) = data.action_macros.iter().find(|m| m.id == key) { return Some(mac.name.clone()); }
        None
    }

    pub fn mcp_get_schedule(&self) -> Result<Value, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        let entries: Vec<Value> = data
            .schedule
            .iter()
            .enumerate()
            .map(|(i, e)| {
                if let Some(ref hdr) = e.section_header {
                    json!({
                        "index": i,
                        "entryId": e.entry_id,
                        "type": "section",
                        "title": hdr,
                        "color": e.section_color,
                    })
                } else {
                    let item = e
                        .inline_item
                        .as_ref()
                        .or_else(|| data.library.iter().find(|it| it.id == e.item_id));
                    json!({
                        "index": i,
                        "entryId": e.entry_id,
                        "type": "item",
                        "itemId": e.item_id,
                        "title": item.map(|x| x.title.as_str()).unwrap_or("(unknown)"),
                        "kind": item.map(|x| x.kind.as_str()).unwrap_or(""),
                        "hasBackground": item.map(|x| x.background_media_id.is_some() || x.background_preset.starts_with("shader:")).unwrap_or(false),
                    })
                }
            })
            .collect();
        Ok(json!({
            "entries": entries,
            "liveItemId": data.live_item_id,
            "liveSlideIndex": data.live_slide_index,
            "overrideMode": data.override_mode,
            "outputOpen": data.output_open,
        }))
    }

    pub fn mcp_get_live_status(&self) -> Result<Value, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        let live_summary = data.live_frozen_item.as_ref().map(|it| {
            let slide = it.slides.get(data.live_slide_index);
            json!({
                "itemId": it.id,
                "title": it.title,
                "kind": it.kind,
                "slideIndex": data.live_slide_index,
                "slideCount": it.slides.len(),
                "slideLabel": slide.map(|s| s.label.as_str()),
                "revealStep": data.live_reveal_step,
            })
        });
        let preview_title = data
            .preview_item_id
            .as_deref()
            .and_then(|pid| data.library.iter().find(|i| i.id == pid))
            .map(|i| i.title.as_str());
        let screens: Vec<Value> = data
            .screens
            .iter()
            .map(|s| json!({ "id": s.id, "name": s.name, "role": s.role, "transport": s.transport, "enabled": s.enabled }))
            .collect();
        Ok(json!({
            "outputOpen": data.output_open,
            "stageOpen": data.stage_open,
            "overrideMode": data.override_mode,
            "autoOpenOutputOnLive": data.auto_open_output_on_live,
            "previewItemId": data.preview_item_id,
            "previewTitle": preview_title,
            "previewSlideIndex": data.preview_slide_index,
            "live": live_summary,
            "activePropsCount": data.active_props.len(),
            "activePropIds": data.active_props.iter().map(|p| &p.prop_id).collect::<Vec<_>>(),
            "audioPlaying": data.audio_deck.playing,
            "audioTrackId": data.audio_deck.track_id,
            "scheduleLength": data.schedule.len(),
            "screens": screens,
        }))
    }

    pub fn mcp_list_templates(&self) -> Result<Value, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        let list: Vec<Value> = data
            .templates
            .iter()
            .map(|t| {
                json!({
                    "id": t.id,
                    "name": t.name,
                    "fontFamily": t.font_family,
                    "fontSizePx": t.font_size_px,
                    "renderMode": t.render_mode,
                    "active": t.id == data.active_template_id,
                })
            })
            .collect();
        Ok(json!({ "templates": list }))
    }

    pub fn mcp_list_media(&self, kind_filter: Option<&str>) -> Result<Value, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        let list: Vec<Value> = data
            .media
            .iter()
            .filter(|m| {
                kind_filter
                    .map(|k| format!("{:?}", m.kind).eq_ignore_ascii_case(k))
                    .unwrap_or(true)
            })
            .map(|m| json!({ "id": m.id, "name": m.name, "kind": m.kind, "mime": m.mime }))
            .collect();
        Ok(json!({ "count": list.len(), "media": list }))
    }

    pub fn mcp_list_props(&self) -> Result<Value, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        let list: Vec<Value> = data
            .props
            .iter()
            .map(|p| {
                json!({
                    "id": p.id,
                    "name": p.name,
                    "category": p.category,
                    "autoClearSec": p.auto_clear_sec,
                    "routing": p.routing,
                    "active": data.active_props.iter().any(|a| a.prop_id == p.id),
                })
            })
            .collect();
        Ok(json!({ "props": list }))
    }
}
