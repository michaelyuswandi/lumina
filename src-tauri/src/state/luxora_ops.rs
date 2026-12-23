use std::collections::HashMap;

use crate::luxora::models::LuxoraCueAction;

use super::models::{LuxoraConfig, LuxoraCue, ProjectionSnapshot};
use super::projection::{build_snapshot, AppState, EngineData};

pub(super) fn persist_luxora_config(state: &AppState, cfg: &LuxoraConfig) {
    if let Some(db) = &state.db {
        if let Ok(raw) = serde_json::to_string(cfg) {
            let _ = db.save_kv("luxora_config", &raw);
        }
    }
}

pub(super) fn persist_luxora_cues(state: &AppState, cues: &HashMap<String, LuxoraCue>) {
    if let Some(db) = &state.db {
        if let Ok(raw) = serde_json::to_string(cues) {
            let _ = db.save_kv("luxora_cues", &raw);
        }
    }
}

pub(crate) fn normalize_section_key(raw: &str) -> String {
    raw.trim()
        .to_ascii_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn canonical_section_group(raw: &str) -> Option<&'static str> {
    let norm = normalize_section_key(raw);
    if norm.is_empty() {
        return None;
    }
    if norm.contains("pre-chorus") || norm.contains("pre chorus") || norm.contains("prechorus") {
        return Some("pre-chorus");
    }
    let first = norm.split(|c: char| !c.is_ascii_alphanumeric()).next().unwrap_or("");
    if first.starts_with("chorus") || first.starts_with("reff") || first.starts_with("refrain") || first == "koor" {
        return Some("chorus");
    }
    if first.starts_with("verse") || first.starts_with("bait") || first.starts_with("stanza")
        || (first.starts_with('v') && first.len() > 1 && first[1..].chars().all(|c| c.is_ascii_digit()))
    {
        return Some("verse");
    }
    if first.starts_with("bridge") || first.starts_with("jembatan") {
        return Some("bridge");
    }
    if first.starts_with("intro") || first.starts_with("pembuka") {
        return Some("intro");
    }
    if first.starts_with("outro") || first.starts_with("ending") || first.starts_with("penutup") {
        return Some("outro");
    }
    if first.starts_with("tag") || first.starts_with("coda") {
        return Some("tag");
    }
    if first.starts_with("interlude") || first.starts_with("instrumental") || first.starts_with("musik") {
        return Some("instrumental");
    }
    None
}

pub(super) fn resolve_cue_for_live_data(data: &EngineData) -> Option<LuxoraCue> {
    if !data.luxora_config.enabled || data.luxora_config.paused || !data.luxora_config.auto_trigger_items {
        return None;
    }
    let item = data.live_frozen_item.as_ref()?;
    if let Some(slide) = item.slides.get(data.live_slide_index) {
        let slide_key = format!("slide:{}:{}", item.id, slide.id);
        if let Some(cue) = data.luxora_cues.get(&slide_key) {
            return Some(cue.clone());
        }
        let exact_sec = normalize_section_key(&slide.label);
        if !exact_sec.is_empty() {
            if let Some(cue) = data.luxora_cues.get(&format!("sec:{}:{}", item.id, exact_sec)) {
                return Some(cue.clone());
            }
        }
        if let Some(canon) = canonical_section_group(&slide.label) {
            if let Some(cue) = data.luxora_cues.get(&format!("sec:{}:{}", item.id, canon)) {
                return Some(cue.clone());
            }
        }
        if let Some(grp) = slide.group_label.as_deref() {
            let norm_grp = normalize_section_key(grp);
            if !norm_grp.is_empty() {
                if let Some(cue) = data.luxora_cues.get(&format!("sec:{}:{}", item.id, norm_grp)) {
                    return Some(cue.clone());
                }
            }
        }
    }
    if let Some(entry) = data.schedule.iter().find(|e| e.item_id == item.id) {
        let sch_key = format!("sch:{}", entry.entry_id);
        if let Some(cue) = data.luxora_cues.get(&sch_key) {
            return Some(cue.clone());
        }
    }
    data.luxora_cues.get(&format!("item:{}", item.id)).cloned()
}

pub(super) fn resolve_slide_only_cue_data(data: &EngineData) -> Option<LuxoraCue> {
    resolve_cue_for_live_data(data)
}

fn has_load_showfile_cue_for_media(data: &EngineData, media_id: &str) -> bool {
    let is_load_show = |k: &str| matches!(data.luxora_cues.get(k), Some(c) if c.action == LuxoraCueAction::LoadShowfile);
    if let Some(live) = data.live_frozen_item.as_ref().filter(|i| i.clip_media_id.as_deref() == Some(media_id)) {
        if is_load_show(&format!("item:{}", live.id)) {
            return true;
        }
    }
    data.library.iter().filter(|i| i.clip_media_id.as_deref() == Some(media_id)).any(|i| {
        is_load_show(&format!("item:{}", i.id))
            || data.schedule.iter().any(|e| e.item_id == i.id && is_load_show(&format!("sch:{}", e.entry_id)))
    })
}

impl AppState {
    pub fn luxora_config(&self) -> LuxoraConfig {
        self.inner.read().map(|d| d.luxora_config.clone()).unwrap_or_default()
    }

    pub fn luxora_cues(&self) -> HashMap<String, LuxoraCue> {
        self.inner.read().map(|d| d.luxora_cues.clone()).unwrap_or_default()
    }

    pub fn update_luxora_config(&self, mut cfg: LuxoraConfig) -> Result<ProjectionSnapshot, String> {
        cfg.host = cfg.host.trim().to_string();
        if cfg.port < 1024 {
            cfg.port = 7878;
        }
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if cfg.token.is_none() && cfg.host == data.luxora_config.host && cfg.port == data.luxora_config.port && cfg.pin == data.luxora_config.pin {
            cfg.token = data.luxora_config.token.clone();
        }
        data.luxora_config = cfg.clone();
        persist_luxora_config(self, &cfg);
        Ok(build_snapshot(&data))
    }

    pub fn set_luxora_token(&self, pin: String, token: String) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.luxora_config.pin = pin;
        data.luxora_config.token = Some(token);
        let cfg = data.luxora_config.clone();
        persist_luxora_config(self, &cfg);
        Ok(build_snapshot(&data))
    }

    pub fn set_luxora_cue(&self, key: String, cue: Option<LuxoraCue>) -> Result<ProjectionSnapshot, String> {
        let clean = key.trim().to_string();
        if clean.is_empty() {
            return Err("Cue key cannot be empty".into());
        }
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        match cue {
            Some(c) => { data.luxora_cues.insert(clean, c); }
            None => { data.luxora_cues.remove(&clean); }
        }
        persist_luxora_cues(self, &data.luxora_cues);
        Ok(build_snapshot(&data))
    }

    pub fn resolve_live_luxora_cue(&self) -> Option<LuxoraCue> {
        let data = self.inner.read().ok()?;
        resolve_cue_for_live_data(&data)
    }

    pub fn resolve_slide_luxora_cue(&self) -> Option<LuxoraCue> {
        let data = self.inner.read().ok()?;
        resolve_slide_only_cue_data(&data)
    }

    pub fn is_media_luxora_synced(&self, media_id: &str) -> bool {
        let Ok(data) = self.inner.read() else { return false };
        if !data.luxora_config.enabled || data.luxora_config.paused || !data.luxora_config.sync_drama_timecode {
            return false;
        }
        let meta = data.audio_meta.get(media_id);
        if let Some(ov) = meta.and_then(|m| m.luxora_sync_override) {
            return ov;
        }
        if meta.map(|m| m.luxora_timeline_sync).unwrap_or(false) {
            return true;
        }
        has_load_showfile_cue_for_media(&data, media_id)
    }
}

#[cfg(test)]
mod tests {
    use crate::luxora::models::{LuxoraConfig, LuxoraCue, LuxoraCueAction};
    use crate::state::AppState;

    #[test]
    fn resolves_luxora_cue_with_slide_schedule_item_priority() {
        let state = AppState::default();
        let snap = state.snapshot().unwrap();
        let item_id = snap.schedule[0].item_id.clone();
        let sch_id = snap.schedule[0].entry_id.clone();
        let slide_id = snap.library.iter().find(|i| i.id == item_id).unwrap().slides[0].id.clone();

        state.go_live(Some(item_id.clone()), Some(0)).unwrap();
        assert!(state.resolve_live_luxora_cue().is_none());

        state.update_luxora_config(LuxoraConfig {
            enabled: true,
            host: "192.168.1.50".into(),
            ..LuxoraConfig::default()
        }).unwrap();

        let item_cue = LuxoraCue { action: LuxoraCueAction::TriggerScene, scene_id: Some("s-item".into()), ..LuxoraCue::default() };
        state.set_luxora_cue(format!("item:{item_id}"), Some(item_cue)).unwrap();
        assert_eq!(state.resolve_live_luxora_cue().unwrap().scene_id.as_deref(), Some("s-item"));

        let sch_cue = LuxoraCue { action: LuxoraCueAction::TriggerScene, scene_id: Some("s-sch".into()), ..LuxoraCue::default() };
        state.set_luxora_cue(format!("sch:{sch_id}"), Some(sch_cue)).unwrap();
        assert_eq!(state.resolve_live_luxora_cue().unwrap().scene_id.as_deref(), Some("s-sch"));

        let slide_cue = LuxoraCue { action: LuxoraCueAction::TriggerScene, scene_id: Some("s-slide".into()), ..LuxoraCue::default() };
        state.set_luxora_cue(format!("slide:{item_id}:{slide_id}"), Some(slide_cue)).unwrap();
        assert_eq!(state.resolve_live_luxora_cue().unwrap().scene_id.as_deref(), Some("s-slide"));

        state.update_luxora_config(LuxoraConfig {
            enabled: true,
            paused: true,
            host: "192.168.1.50".into(),
            ..LuxoraConfig::default()
        }).unwrap();
        assert!(state.resolve_live_luxora_cue().is_none());
    }

    #[test]
    fn resolves_song_section_cues_by_canonical_bait_and_fallback() {
        let state = AppState::default();
        let (item_id, item_snapshot) = {
            let mut data = state.inner.write().unwrap();
            let idx = data.library.iter().position(|i| i.slides.len() >= 2).unwrap();
            data.library[idx].slides[0].label = "Verse 2".into();
            data.library[idx].slides[1].label = "Reff / Chorus".into();
            (data.library[idx].id.clone(), data.library[idx].clone())
        };
        let _ = item_snapshot;

        state.update_luxora_config(LuxoraConfig {
            enabled: true,
            host: "192.168.1.50".into(),
            ..LuxoraConfig::default()
        }).unwrap();
        let def_cue = LuxoraCue { action: LuxoraCueAction::TriggerScene, scene_id: Some("s-def".into()), ..LuxoraCue::default() };
        let verse_cue = LuxoraCue { action: LuxoraCueAction::TriggerScene, scene_id: Some("s-verse".into()), ..LuxoraCue::default() };
        let chorus_cue = LuxoraCue { action: LuxoraCueAction::TriggerScene, scene_id: Some("s-chorus".into()), ..LuxoraCue::default() };

        state.set_luxora_cue(format!("item:{item_id}"), Some(def_cue)).unwrap();
        state.set_luxora_cue(format!("sec:{item_id}:verse"), Some(verse_cue)).unwrap();
        state.set_luxora_cue(format!("sec:{item_id}:chorus"), Some(chorus_cue)).unwrap();

        state.go_live(Some(item_id.clone()), Some(0)).unwrap();
        assert_eq!(state.resolve_slide_luxora_cue().unwrap().scene_id.as_deref(), Some("s-verse"));

        state.step_live(1).unwrap();
        assert_eq!(state.resolve_slide_luxora_cue().unwrap().scene_id.as_deref(), Some("s-chorus"));

        // Clear chorus cue -> should fallback cleanly to song default
        state.set_luxora_cue(format!("sec:{item_id}:chorus"), None).unwrap();
        assert_eq!(state.resolve_slide_luxora_cue().unwrap().scene_id.as_deref(), Some("s-def"));
    }

    #[test]
    fn auto_arms_video_drama_sync_for_load_showfile_unless_overridden() {
        use crate::state::models::{AudioTrackMeta, MediaAsset, MediaKind};
        let state = AppState::default();
        state.update_luxora_config(LuxoraConfig { enabled: true, host: "192.168.1.50".into(), ..Default::default() }).unwrap();
        let (vid_id, item_id) = ("m-drama".to_string(), "clip-m-drama".to_string());
        {
            let mut d = state.inner.write().unwrap();
            d.media.push(MediaAsset { id: vid_id.clone(), name: "Drama.mp4".into(), path: "/tmp/Drama.mp4".into(), kind: MediaKind::ClipVideo, mime: "video/mp4".into(), managed_copy: false, file_exists: true, has_thumbnail: false, is_favorite: false, collections: vec![], content_hash: None });
        }
        state.project_media_clip(vid_id.clone(), "preview".into(), None).unwrap();
        assert!(!state.is_media_luxora_synced(&vid_id));
        state.set_luxora_cue(format!("item:{item_id}"), Some(LuxoraCue { action: LuxoraCueAction::TriggerScene, scene_id: Some("s1".into()), ..Default::default() })).unwrap();
        assert!(!state.is_media_luxora_synced(&vid_id));
        state.set_luxora_cue(format!("item:{item_id}"), Some(LuxoraCue { action: LuxoraCueAction::LoadShowfile, show_filename: Some("drama.json".into()), ..Default::default() })).unwrap();
        assert!(state.is_media_luxora_synced(&vid_id));
        state.set_audio_track_meta(vid_id.clone(), AudioTrackMeta { luxora_timeline_sync: false, luxora_sync_override: Some(false), ..Default::default() }).unwrap();
        assert!(!state.is_media_luxora_synced(&vid_id));
    }
}
