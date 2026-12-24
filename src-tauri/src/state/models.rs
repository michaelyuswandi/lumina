use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub use crate::luxora::models::{LuxoraConfig, LuxoraCue};
pub use super::audio_models::{AudioEndMode, AudioPlaylist, AudioTrackMeta};
pub use super::index_models::{MediaIndexTag, SongIndexTag};
pub use super::transport_models::{AudioDeckState, StageControlState, VideoTransport};
pub use super::macro_models::ActionMacro;
pub use super::remote_models::{RemoteConfig, RemoteSessionInfo};
pub use super::screen_models::{
    default_screens, sanitize_keystone, KeystoneCorners, ObsBgMode, OutputScreen, ScreenRole,
    ScreenTransport, WebServerStatus,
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

fn default_audio_fade_ms() -> u32 { 1400 }
fn default_override_fade_ms() -> u32 { 600 }
fn default_clear_text_fade_ms() -> u32 { 300 }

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
    #[serde(default)]
    pub text_cleared: bool,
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
    #[serde(default = "default_override_fade_ms")]
    pub override_fade_ms: u32,
    #[serde(default = "default_clear_text_fade_ms")]
    pub clear_text_fade_ms: u32,
    pub selected_stage_display_name: Option<String>,
    pub stage_placement: OutputPlacement,
    pub stage_control: StageControlState,
    #[serde(default)]
    pub screens: Vec<OutputScreen>,
    #[serde(default)]
    pub web_server: WebServerStatus,
    #[serde(default)]
    pub media_port: u16,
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
    #[serde(default)]
    pub media_tags: HashMap<String, MediaIndexTag>,
    #[serde(default)]
    pub song_tags: HashMap<String, SongIndexTag>,
}
