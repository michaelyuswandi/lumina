use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::ephemeral_ops::find_any_item;
use super::models::{
    ActivePropState, AudioDeckState, AudioPlaylist, AudioTrackMeta, HtmlNavState, LiveTarget,
    MediaAsset, OutputPlacement, OutputScreen, OverrideMode, PresentationItem,
    PresentationTemplate, ProjectionSnapshot, PropItem, RemoteConfig, RemoteSessionInfo,
    SlideTheme, StageControlState, TransitionConfig, VideoTransport, WebServerStatus,
};
use super::projection::{AppState, EngineData};

/// Lightweight live projection payload emitted on frequent operator actions
/// (slide step, Go Live, preview select, overrides, video/audio transport, stage alerts/timer)
/// without cloning or serializing the full song library, media catalog, or schedule.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveProjectionUpdate {
    pub active_template_id: String,
    #[serde(default)]
    pub active_template: Option<PresentationTemplate>,
    pub preview_item_id: Option<String>,
    pub preview_slide_index: usize,
    pub live: LiveTarget,
    pub global_bg_media_id: Option<String>,
    #[serde(default)]
    pub global_bg_preset: Option<String>,
    pub logo_media_id: Option<String>,
    pub theme: SlideTheme,
    pub video_transport: VideoTransport,
    pub audio_deck: AudioDeckState,
    pub override_mode: OverrideMode,
    #[serde(default)]
    pub text_cleared: bool,
    pub output_open: bool,
    pub stage_open: bool,
    pub output_placement: OutputPlacement,
    pub selected_display_name: Option<String>,
    pub selected_stage_display_name: Option<String>,
    pub stage_placement: OutputPlacement,
    pub stage_control: StageControlState,
    pub screens: Vec<OutputScreen>,
    pub web_server: WebServerStatus,
    pub copy_media_on_import: bool,
    pub auto_open_output_on_live: bool,
    pub blackout_mutes_audio: bool,
    pub audio_fade_ms: u32,
    #[serde(default)]
    pub override_fade_ms: u32,
    #[serde(default)]
    pub clear_text_fade_ms: u32,
    pub remote_locked: bool,
    pub referenced_media: Vec<MediaAsset>,
    #[serde(default)]
    pub transitions: TransitionConfig,
    #[serde(default)]
    pub audio_playlists: Vec<AudioPlaylist>,
    #[serde(default)]
    pub audio_meta: HashMap<String, AudioTrackMeta>,
    #[serde(default)]
    pub props: Vec<PropItem>,
    #[serde(default)]
    pub active_props: Vec<ActivePropState>,
    #[serde(default)]
    pub html_nav: HtmlNavState,
}

pub(super) fn collect_referenced_media(data: &EngineData) -> Vec<MediaAsset> {
    let mut ids: HashSet<&str> = HashSet::new();
    if let Some(id) = data.global_bg_media_id.as_deref() { ids.insert(id); }
    if let Some(id) = data.logo_media_id.as_deref() { ids.insert(id); }
    if let Some(id) = data.audio_deck.track_id.as_deref() { ids.insert(id); }
    for id in &data.audio_deck.queue { ids.insert(id.as_str()); }
    if let Some(item) = &data.live_frozen_item {
        if let Some(id) = item.background_media_id.as_deref() { ids.insert(id); }
        if let Some(id) = item.clip_media_id.as_deref() { ids.insert(id); }
        if let Some(id) = item.audio_media_id.as_deref() { ids.insert(id); }
        for slide in &item.slides {
            if let Some(id) = slide.background_media_id.as_deref() { ids.insert(id); }
            for el in &slide.elements {
                if let Some(id) = el.media_id.as_deref() { ids.insert(id); }
                if let Some(id) = el.live_input_media_id.as_deref() { ids.insert(id); }
            }
        }
        if let Some(tpl_id) = item.template_id.as_deref() {
            if let Some(tpl) = data.templates.iter().find(|t| t.id == tpl_id) {
                if let Some(id) = tpl.background_media_id.as_deref() { ids.insert(id); }
            }
        }
    }
    if let Some(tpl) = data.templates.iter().find(|t| t.id == data.active_template_id) {
        if let Some(id) = tpl.background_media_id.as_deref() { ids.insert(id); }
    }
    for act in &data.active_props {
        if let Some(prop) = data.props.iter().find(|p| p.id == act.prop_id) {
            for el in &prop.elements {
                if let Some(id) = el.media_id.as_deref() { ids.insert(id); }
                if let Some(id) = el.live_input_media_id.as_deref() { ids.insert(id); }
            }
        }
    }
    if ids.is_empty() {
        return Vec::new();
    }
    data.media
        .iter()
        .filter(|m| ids.contains(m.id.as_str()))
        .cloned()
        .collect()
}

pub(super) fn build_live_update(data: &EngineData) -> LiveProjectionUpdate {
    let active_template = data
        .templates
        .iter()
        .find(|t| t.id == data.active_template_id)
        .cloned();
    LiveProjectionUpdate {
        active_template_id: data.active_template_id.clone(),
        active_template,
        preview_item_id: data.preview_item_id.clone(),
        preview_slide_index: data.preview_slide_index,
        live: LiveTarget {
            item: data.live_frozen_item.clone(),
            slide_index: data.live_slide_index,
            reveal_step: data.live_reveal_step,
        },
        global_bg_media_id: data.global_bg_media_id.clone(),
        global_bg_preset: data.global_bg_preset.clone(),
        logo_media_id: data.logo_media_id.clone(),
        theme: data.theme.clone(),
        video_transport: data.video_transport.clone(),
        audio_deck: data.audio_deck.clone(),
        override_mode: data.override_mode, text_cleared: data.text_cleared,
        output_open: data.output_open,
        stage_open: data.stage_open,
        output_placement: data.output_placement,
        selected_display_name: data.selected_display_name.clone(),
        selected_stage_display_name: data.selected_stage_display_name.clone(),
        stage_placement: data.stage_placement,
        stage_control: data.stage_control.clone(),
        screens: data.screens.clone(),
        web_server: data.web_server.clone(),
        copy_media_on_import: data.copy_media_on_import,
        auto_open_output_on_live: data.auto_open_output_on_live,
        blackout_mutes_audio: data.blackout_mutes_audio,
        audio_fade_ms: data.audio_fade_ms,
        override_fade_ms: data.override_fade_ms,
        clear_text_fade_ms: data.clear_text_fade_ms,
        remote_locked: data.remote_config.live_locked,
        referenced_media: collect_referenced_media(data),
        transitions: data.transitions.clone(),
        audio_playlists: data.audio_playlists.clone(),
        audio_meta: data.audio_meta.clone(),
        props: data.props.clone(),
        active_props: data.active_props.clone(),
        html_nav: data.html_nav.clone(),
    }
}

/// Lean snapshot tailored for external Web/OBS/Android TV output clients:
/// includes only schedule-referenced library items and actively referenced media assets
/// instead of cloning thousands of songs.
pub(super) fn build_output_snapshot(data: &EngineData) -> ProjectionSnapshot {
    let needed_item_ids: HashSet<&str> = data
        .schedule
        .iter()
        .filter(|e| e.inline_item.is_none())
        .map(|e| e.item_id.as_str())
        .collect();
    let lean_library: Vec<PresentationItem> = if needed_item_ids.is_empty() {
        Vec::new()
    } else {
        data.library
            .iter()
            .filter(|i| needed_item_ids.contains(i.id.as_str()))
            .cloned()
            .collect()
    };

    ProjectionSnapshot {
        library: lean_library,
        media: collect_referenced_media(data),
        templates: data.templates.clone(),
        collections: Vec::new(),
        media_collections: Vec::new(),
        active_template_id: data.active_template_id.clone(),
        schedule: data.schedule.clone(),
        preview_item_id: data.preview_item_id.clone(),
        preview_slide_index: data.preview_slide_index,
        live: LiveTarget {
            item: data.live_frozen_item.clone(),
            slide_index: data.live_slide_index,
            reveal_step: data.live_reveal_step,
        },
        global_bg_media_id: data.global_bg_media_id.clone(),
        global_bg_preset: data.global_bg_preset.clone(),
        logo_media_id: data.logo_media_id.clone(),
        theme: data.theme.clone(),
        video_transport: data.video_transport.clone(),
        audio_deck: data.audio_deck.clone(),
        override_mode: data.override_mode, text_cleared: data.text_cleared,
        output_open: data.output_open,
        stage_open: data.stage_open,
        output_placement: data.output_placement,
        selected_display_name: data.selected_display_name.clone(),
        selected_stage_display_name: data.selected_stage_display_name.clone(),
        stage_placement: data.stage_placement,
        stage_control: data.stage_control.clone(),
        screens: data.screens.clone(),
        web_server: data.web_server.clone(),
        media_port: data.media_port,
        copy_media_on_import: data.copy_media_on_import,
        auto_open_output_on_live: data.auto_open_output_on_live,
        blackout_mutes_audio: data.blackout_mutes_audio,
        audio_fade_ms: data.audio_fade_ms,
        override_fade_ms: data.override_fade_ms,
        clear_text_fade_ms: data.clear_text_fade_ms,
        db_error: data.db_error.clone(),
        remote_config: RemoteConfig {
            enabled: data.remote_config.enabled,
            live_locked: data.remote_config.live_locked,
            clicker_pin: String::new(), assistant_pin: String::new(), full_pin: String::new(),
            allow_props_control: data.remote_config.allow_props_control,
        },
        remote_sessions: Vec::<RemoteSessionInfo>::new(),
        action_macros: data.action_macros.clone(), transitions: data.transitions.clone(),
        audio_playlists: data.audio_playlists.clone(), audio_meta: data.audio_meta.clone(),
        props: data.props.clone(), active_props: data.active_props.clone(),
        luxora_config: Default::default(), luxora_cues: Default::default(),
        custom_backgrounds: Vec::new(),
        html_nav: data.html_nav.clone(),
        media_tags: HashMap::new(),
        song_tags: HashMap::new(),
    }
}

impl AppState {
    pub fn live_update(&self) -> Result<LiveProjectionUpdate, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        Ok(build_live_update(&data))
    }

    pub fn output_snapshot(&self) -> Result<ProjectionSnapshot, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        Ok(build_output_snapshot(&data))
    }

    pub fn select_preview_item_live(
        &self,
        item_id: String,
        slide_index: usize,
    ) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let max_idx = find_any_item(&data, &item_id)
            .ok_or_else(|| format!("Unknown item id: {item_id}"))?
            .slides
            .len()
            .saturating_sub(1);
        data.preview_item_id = Some(item_id);
        data.preview_slide_index = slide_index.min(max_idx);
        Ok(build_live_update(&data))
    }

    pub fn go_live_live(&self, item_id: Option<String>, slide_index: Option<usize>) -> Result<LiveProjectionUpdate, String> {
        self.go_live_live_at(item_id, slide_index, None)
    }

    pub fn go_live_live_at(&self, item_id: Option<String>, slide_index: Option<usize>, seek_seconds: Option<f64>) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        super::go_live_ops::apply_go_live(&mut data, item_id, slide_index, seek_seconds)?;
        Ok(build_live_update(&data))
    }

    pub fn step_live_wrapped_live(&self, delta: isize, wrap: bool) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        super::go_live_ops::apply_step_live(&mut data, delta, wrap);
        Ok(build_live_update(&data))
    }

    pub fn set_override_live(&self, mode: OverrideMode) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        super::go_live_ops::apply_set_override(&mut data, mode);
        Ok(build_live_update(&data))
    }

    pub fn set_text_cleared_live(&self, cleared: bool) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        super::go_live_ops::apply_set_text_cleared(&mut data, cleared);
        Ok(build_live_update(&data))
    }

    pub fn jump_live_section_live(&self, prefix: &str) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        super::go_live_ops::apply_jump_live_section(&mut data, prefix);
        Ok(build_live_update(&data))
    }
}
