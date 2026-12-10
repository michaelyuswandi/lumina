use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub use crate::luxora::models::{LuxoraConfig, LuxoraCue};
pub use super::audio_models::{AudioEndMode, AudioPlaylist, AudioTrackMeta};
pub use super::macro_models::ActionMacro;
pub use super::remote_models::{RemoteConfig, RemoteSessionInfo};
pub use super::screen_models::{
    default_screens, ObsBgMode, OutputScreen, ScreenRole, ScreenTransport, WebServerStatus,
};
pub use super::presentation_models::{
    DeckMeta, ElementAnimKind, ElementKind, ElementMotion, PresentationItem, Slide, SlideElement,
    SlideVideoSettings,
};
pub use super::html_models::HtmlNavState;
pub use super::prop_models::{ActivePropState, PropItem};
pub use super::theme_models::{
    HorizontalAlign, PresentationTemplate, SlideTheme, SongStyleOverride, TextAlignMode,
};
pub use super::transition_models::{TransitionConfig, TransitionSpec};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OverrideMode {
    Live,
    ClearText,
    Logo,
    Blackout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OutputPlacement {
    Auto,
    Windowed,
    Fullscreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaKind {
    BgVideo,
    BgImage,
    ClipVideo,
    Audio,
    Logo,
    LiveInput,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaAsset {
    pub id: String,
    pub name: String,
    pub kind: MediaKind,
    pub path: String,
    pub mime: String,
    #[serde(default)]
    pub is_favorite: bool,
    #[serde(default)]
    pub collections: Vec<String>,
    #[serde(default)]
    pub managed_copy: bool,
    #[serde(default)]
    pub content_hash: Option<String>,
    #[serde(default = "default_true")]
    pub file_exists: bool,
    #[serde(default)]
    pub has_thumbnail: bool,
}

fn default_true() -> bool {
    true
}

fn default_audio_fade_ms() -> u32 {
    1400
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomBackground {
    pub id: String,
    pub name: String,
    pub category: String,
    pub preset: String,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub text_color: Option<String>,
    #[serde(default)]
    pub scrim_opacity: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchedulePropCue {
    pub prop_id: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleEntry {
    pub entry_id: String,
    pub item_id: String,
    #[serde(default)]
    pub inline_item: Option<PresentationItem>,
    #[serde(default)]
    pub section_header: Option<String>,
    #[serde(default)]
    pub section_color: Option<String>,
    #[serde(default)]
    pub on_live_prop_actions: Vec<SchedulePropCue>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveTarget {
    pub item: Option<PresentationItem>,
    pub slide_index: usize,
    #[serde(default)]
    pub reveal_step: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoTransport {
    pub playing: bool,
    pub looping: bool,
    pub muted: bool,
    pub volume: f32,
    pub playback_rate: f32,
    pub seek_nonce: u64,
    pub seek_seconds: f64,
}

impl Default for VideoTransport {
    fn default() -> Self {
        Self {
            playing: false,
            looping: false,
            muted: false,
            volume: 1.0,
            playback_rate: 1.0,
            seek_nonce: 0,
            seek_seconds: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDeckState {
    pub track_id: Option<String>,
    pub playing: bool,
    pub looping: bool,
    pub volume: f32,
    pub fade_out_nonce: u64,
    pub seek_nonce: u64,
    pub seek_seconds: f64,
    #[serde(default)]
    pub queue: Vec<String>,
    #[serde(default)]
    pub queue_index: usize,
    #[serde(default = "default_true")]
    pub repeat_all: bool,
    #[serde(default)]
    pub end_mode: AudioEndMode,
    #[serde(default)]
    pub crossfade_ms: u32,
    #[serde(default)]
    pub active_playlist_id: Option<String>,
}

impl Default for AudioDeckState {
    fn default() -> Self {
        Self {
            track_id: None,
            playing: false,
            looping: false,
            volume: 0.85,
            fade_out_nonce: 0,
            seek_nonce: 0,
            seek_seconds: 0.0,
            queue: Vec::new(),
            queue_index: 0,
            repeat_all: true,
            end_mode: AudioEndMode::Next,
            crossfade_ms: 0,
            active_playlist_id: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ImportConflictMode {
    SkipExisting,
    OverwriteExisting,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EwScanReport {
    pub folder_path: String,
    pub total_found: usize,
    pub new_count: usize,
    pub existing_count: usize,
    pub sample_titles: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub added: usize,
    pub updated: usize,
    pub skipped: usize,
    pub snapshot: ProjectionSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageStats {
    pub db_path: String,
    pub db_size_bytes: u64,
    pub media_dir: String,
    pub media_size_bytes: u64,
    pub external_media_count: usize,
    pub song_count: usize,
    pub video_clip_count: usize,
    pub media_count: usize,
    pub sample_count: usize,
    #[serde(default)]
    pub ephemeral_size_bytes: u64,
    #[serde(default)]
    pub ephemeral_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectionSnapshot {
    pub library: Vec<PresentationItem>,
    pub media: Vec<MediaAsset>,
    pub templates: Vec<PresentationTemplate>,
    pub collections: Vec<String>,
    pub media_collections: Vec<String>,
    pub active_template_id: String,
    pub schedule: Vec<ScheduleEntry>,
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
    pub output_open: bool,
    pub stage_open: bool,
    pub output_placement: OutputPlacement,
    pub selected_display_name: Option<String>,
    pub copy_media_on_import: bool,
    pub auto_open_output_on_live: bool,
    #[serde(default)]
    pub blackout_mutes_audio: bool,
    #[serde(default = "default_audio_fade_ms")]
    pub audio_fade_ms: u32,
    pub selected_stage_display_name: Option<String>,
    pub stage_placement: OutputPlacement,
    pub stage_control: StageControlState,
    #[serde(default)]
    pub screens: Vec<OutputScreen>,
    #[serde(default)]
    pub web_server: WebServerStatus,
    #[serde(default)]
    pub db_error: Option<String>,
    #[serde(default)]
    pub remote_config: RemoteConfig,
    #[serde(default)]
    pub remote_sessions: Vec<RemoteSessionInfo>,
    #[serde(default)]
    pub action_macros: Vec<ActionMacro>,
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
    pub luxora_config: LuxoraConfig,
    #[serde(default)]
    pub luxora_cues: HashMap<String, LuxoraCue>,
    #[serde(default)]
    pub custom_backgrounds: Vec<CustomBackground>,
    #[serde(default)]
    pub html_nav: HtmlNavState,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StageControlState {
    pub alert_text: String,
    pub alert_active: bool,
    pub timer_running: bool,
    pub timer_duration_sec: u32,
    pub timer_target_epoch_ms: Option<u64>,
    pub timer_remaining_sec: u32,
}
