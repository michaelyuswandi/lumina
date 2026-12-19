use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Condvar, Mutex, RwLock};

use crate::db::Database;

use super::ephemeral_ops::{find_any_item, prune_orphaned_ephemeral};
use super::hydrate::hydrate_from_db;
use super::macro_models::ActionMacro;
use super::models::{
    ActivePropState, AudioDeckState, AudioPlaylist, AudioTrackMeta, CustomBackground, HtmlNavState,
    LiveTarget, LuxoraConfig, LuxoraCue, MediaAsset, MediaIndexTag, OutputPlacement, OutputScreen,
    OverrideMode, PresentationItem, PresentationTemplate, ProjectionSnapshot, PropItem, RemoteConfig,
    ScheduleEntry, SlideTheme, SongIndexTag, StageControlState, TransitionConfig, VideoTransport,
    WebServerStatus,
};
use super::remote_models::RemoteSession;

#[derive(Debug)]
pub(super) struct EngineData {
    pub library: Vec<PresentationItem>,
    pub media: Vec<MediaAsset>,
    pub templates: Vec<PresentationTemplate>,
    pub collections: Vec<String>,
    pub media_collections: Vec<String>,
    pub active_template_id: String,
    pub schedule: Vec<ScheduleEntry>,
    pub preview_item_id: Option<String>,
    pub preview_slide_index: usize,
    pub live_item_id: Option<String>,
    pub live_frozen_item: Option<PresentationItem>,
    pub live_slide_index: usize,
    pub live_reveal_step: usize,
    pub global_bg_media_id: Option<String>,
    pub global_bg_preset: Option<String>,
    pub logo_media_id: Option<String>,
    pub theme: SlideTheme,
    pub video_transport: VideoTransport,
    pub audio_deck: AudioDeckState,
    pub override_mode: OverrideMode,
    pub output_open: bool,
    pub stage_open: bool,
    pub output_placement: OutputPlacement,
    pub selected_display_name: Option<String>,
    pub selected_stage_display_name: Option<String>,
    pub stage_placement: OutputPlacement,
    pub stage_control: StageControlState,
    pub screens: Vec<OutputScreen>,
    pub web_port: u16,
    pub web_server: WebServerStatus,
    pub media_port: u16,
    pub copy_media_on_import: bool,
    pub auto_open_output_on_live: bool,
    pub blackout_mutes_audio: bool,
    pub audio_fade_ms: u32,
    pub override_fade_ms: u32,
    pub clear_text_fade_ms: u32,
    pub db_error: Option<String>,
    pub remote_config: RemoteConfig,
    pub remote_sessions: Vec<RemoteSession>,
    pub remote_failed_attempts: u32,
    pub remote_lockout_until_ms: u64,
    pub action_macros: Vec<ActionMacro>,
    pub transitions: TransitionConfig,
    pub audio_playlists: Vec<AudioPlaylist>,
    pub audio_meta: HashMap<String, AudioTrackMeta>,
    pub props: Vec<PropItem>, pub active_props: Vec<ActivePropState>,
    pub luxora_config: LuxoraConfig, pub luxora_cues: HashMap<String, LuxoraCue>,
    pub custom_backgrounds: Vec<CustomBackground>,
    pub html_nav: HtmlNavState,
    pub media_tags: HashMap<String, MediaIndexTag>,
    pub song_tags: HashMap<String, SongIndexTag>,
    pub next_seq: u64,
}

pub struct AppState {
    pub(super) inner: RwLock<EngineData>,
    pub(super) db: Option<Database>,
    pub(super) media_dir: Option<PathBuf>,
    pub(super) thumbs_dir: Option<PathBuf>,
    pub(super) ephemeral_dir: Option<PathBuf>,
    pub(super) deck_media_dir: Option<PathBuf>,
    pub(super) prop_wake: (Mutex<()>, Condvar),
}

impl Default for AppState {
    fn default() -> Self { Self::new(None) }
}

impl AppState {
    pub fn new(db: Option<Database>) -> Self {
        let media_dir = db.as_ref().and_then(|d| d.db_path().parent().map(|p| p.join("media")));
        Self::new_with_media_dir(db, media_dir)
    }

    pub fn new_with_media_dir(db: Option<Database>, media_dir: Option<PathBuf>) -> Self {
        let base_dir = media_dir.as_deref().and_then(|d| d.parent());
        let thumbs_dir = base_dir.map(|p| p.join("thumbnails"));
        let ephemeral_dir = base_dir.map(|p| p.join("ephemeral"));
        let deck_media_dir = base_dir.map(|p| p.join("deck_media"));
        let mut h = hydrate_from_db(db.as_ref());
        prune_orphaned_ephemeral(ephemeral_dir.as_deref(), &h.schedule);
        if let Some(tdir) = &thumbs_dir {
            for m in &mut h.media {
                m.has_thumbnail = crate::media::storage::thumbnail_path(tdir, &m.id).is_file();
            }
        }
        let mut next_seq = 100u64;
        for id in h
            .schedule
            .iter()
            .map(|s| &s.entry_id)
            .chain(h.schedule.iter().filter_map(|s| s.inline_item.as_ref().map(|i| &i.id)))
            .chain(h.items.iter().map(|i| &i.id))
            .chain(h.media.iter().map(|m| &m.id))
            .chain(h.templates.iter().map(|t| &t.id))
            .chain(h.audio_playlists.iter().map(|p| &p.id))
            .chain(h.props.iter().map(|p| &p.id))
        {
            if let Some(n) = id.rsplit('-').next().and_then(|p| p.parse::<u64>().ok()) {
                next_seq = next_seq.max(n);
            }
        }
        let mut seen = std::collections::HashSet::new();
        let mut repaired = false;
        for entry in &mut h.schedule {
            if !seen.insert(entry.entry_id.clone()) {
                next_seq += 1;
                entry.entry_id = format!("sch-{next_seq}");
                repaired = true;
            }
        }
        if repaired {
            if let Some(d) = &db {
                let _ = d.save_schedule(&h.schedule);
            }
        }
        let first_entry = h.schedule.iter().find(|s| s.section_header.is_none());
        let first_id = first_entry.map(|s| s.item_id.clone());
        let first_live = first_entry.and_then(|s| s.inline_item.clone().or_else(|| h.items.iter().find(|i| i.id == s.item_id).cloned()));
        Self {
            inner: RwLock::new(EngineData {
                library: h.items,
                media: h.media,
                templates: h.templates,
                collections: h.collections,
                media_collections: h.media_collections,
                active_template_id: h.active_template_id,
                schedule: h.schedule,
                preview_item_id: first_id.clone(),
                preview_slide_index: 0,
                live_item_id: first_id,
                live_frozen_item: first_live,
                live_slide_index: 0,
                live_reveal_step: 0,
                global_bg_media_id: h.global_bg,
                global_bg_preset: h.global_bg_preset,
                logo_media_id: h.logo_bg,
                theme: h.theme,
                video_transport: VideoTransport::default(), audio_deck: h.audio_deck,
                override_mode: OverrideMode::Live, output_open: false, stage_open: false,
                output_placement: h.placement, selected_display_name: None, selected_stage_display_name: None,
                stage_placement: h.stage_placement, stage_control: StageControlState::default(),
                screens: h.screens, web_port: h.web_port,
                web_server: WebServerStatus { port: h.web_port, ..WebServerStatus::default() },
                media_port: 0,
                copy_media_on_import: h.copy_media_on_import, auto_open_output_on_live: h.auto_open_output_on_live,
                blackout_mutes_audio: h.blackout_mutes_audio, audio_fade_ms: h.audio_fade_ms, override_fade_ms: h.override_fade_ms, clear_text_fade_ms: h.clear_text_fade_ms, db_error: None,
                remote_config: h.remote_config, remote_sessions: Vec::new(), remote_failed_attempts: 0,
                remote_lockout_until_ms: 0, action_macros: h.action_macros, transitions: h.transitions,
                audio_playlists: h.audio_playlists, audio_meta: h.audio_meta, props: h.props,
                active_props: Vec::new(), luxora_config: h.luxora_config, luxora_cues: h.luxora_cues,
                custom_backgrounds: h.custom_backgrounds, html_nav: HtmlNavState::default(),
                media_tags: h.media_tags, song_tags: h.song_tags, next_seq,
            }),
            db,
            media_dir, thumbs_dir, ephemeral_dir, deck_media_dir,
            prop_wake: (Mutex::new(()), Condvar::new()),
        }
    }

    pub fn set_db_error(&self, err: Option<String>) {
        if let Ok(mut data) = self.inner.write() { data.db_error = err; }
    }

    pub fn set_media_port(&self, port: u16) {
        if let Ok(mut data) = self.inner.write() { data.media_port = port; }
    }

    pub fn load_kv(&self, key: &str) -> Option<String> {
        self.db.as_ref().and_then(|d| d.load_kv(key).ok().flatten())
    }

    pub fn save_kv(&self, key: &str, val: &str) {
        if let Some(d) = &self.db {
            let _ = d.save_kv(key, val);
        }
    }

    pub fn deck_media_file(&self, sub: &str) -> Option<PathBuf> {
        let base = self.deck_media_dir.as_deref()?;
        super::ephemeral_ops::ephemeral_file_path(base, sub)
    }

    pub fn thumbnail_file(&self, media_id: &str) -> Option<PathBuf> {
        let dir = self.thumbs_dir.as_deref()?;
        let p = crate::media::storage::thumbnail_path(dir, media_id);
        if p.is_file() { Some(p) } else { None }
    }

    pub fn snapshot(&self) -> Result<ProjectionSnapshot, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        Ok(build_snapshot(&data))
    }

    pub fn find_media(&self, id: &str) -> Result<Option<MediaAsset>, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        Ok(data.media.iter().find(|m| m.id == id).cloned())
    }

    pub fn select_preview_item(&self, item_id: String, slide_index: usize) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let max_idx = find_any_item(&data, &item_id)
            .ok_or_else(|| format!("Unknown item id: {item_id}"))?
            .slides
            .len()
            .saturating_sub(1);
        data.preview_item_id = Some(item_id);
        data.preview_slide_index = slide_index.min(max_idx);
        Ok(build_snapshot(&data))
    }

    #[cfg(test)]
    pub fn go_live(&self, item_id: Option<String>, slide_index: Option<usize>) -> Result<ProjectionSnapshot, String> {
        self.go_live_at(item_id, slide_index, None)
    }

    #[cfg(test)]
    pub fn go_live_at(
        &self,
        item_id: Option<String>,
        slide_index: Option<usize>,
        seek_seconds: Option<f64>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        super::go_live_ops::apply_go_live(&mut data, item_id, slide_index, seek_seconds)?;
        Ok(build_snapshot(&data))
    }

    #[cfg(test)]
    pub fn step_live(&self, delta: isize) -> Result<ProjectionSnapshot, String> {
        self.step_live_wrapped(delta, false)
    }

    pub fn step_live_wrapped(&self, delta: isize, wrap: bool) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        super::go_live_ops::apply_step_live(&mut data, delta, wrap);
        Ok(build_snapshot(&data))
    }

    pub fn set_override(&self, mode: OverrideMode) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.override_mode = mode;
        if mode == OverrideMode::Blackout {
            data.video_transport.playing = false;
            if data.blackout_mutes_audio {
                data.audio_deck.playing = false;
            }
        }
        Ok(build_snapshot(&data))
    }
}

pub(super) fn build_snapshot(data: &EngineData) -> ProjectionSnapshot {
    ProjectionSnapshot {
        library: data.library.clone(), media: data.media.clone(), templates: data.templates.clone(),
        collections: data.collections.clone(), media_collections: data.media_collections.clone(),
        active_template_id: data.active_template_id.clone(), schedule: data.schedule.clone(),
        preview_item_id: data.preview_item_id.clone(), preview_slide_index: data.preview_slide_index,
        live: LiveTarget { item: data.live_frozen_item.clone(), slide_index: data.live_slide_index, reveal_step: data.live_reveal_step },
        global_bg_media_id: data.global_bg_media_id.clone(), global_bg_preset: data.global_bg_preset.clone(),
        logo_media_id: data.logo_media_id.clone(), theme: data.theme.clone(),
        video_transport: data.video_transport.clone(), audio_deck: data.audio_deck.clone(),
        override_mode: data.override_mode, output_open: data.output_open, stage_open: data.stage_open,
        output_placement: data.output_placement, selected_display_name: data.selected_display_name.clone(),
        selected_stage_display_name: data.selected_stage_display_name.clone(), stage_placement: data.stage_placement,
        stage_control: data.stage_control.clone(), screens: data.screens.clone(), web_server: data.web_server.clone(), media_port: data.media_port,
        copy_media_on_import: data.copy_media_on_import, auto_open_output_on_live: data.auto_open_output_on_live,
        blackout_mutes_audio: data.blackout_mutes_audio, audio_fade_ms: data.audio_fade_ms, override_fade_ms: data.override_fade_ms, clear_text_fade_ms: data.clear_text_fade_ms, db_error: data.db_error.clone(),
        remote_config: data.remote_config.clone(), remote_sessions: data.remote_sessions.iter().map(|s| s.info.clone()).collect(),
        action_macros: data.action_macros.clone(), transitions: data.transitions.clone(),
        audio_playlists: data.audio_playlists.clone(), audio_meta: data.audio_meta.clone(),
        props: data.props.clone(), active_props: data.active_props.clone(),
        luxora_config: data.luxora_config.clone(), luxora_cues: data.luxora_cues.clone(),
        custom_backgrounds: data.custom_backgrounds.clone(), html_nav: data.html_nav.clone(),
        media_tags: data.media_tags.clone(), song_tags: data.song_tags.clone(),
    }
}
