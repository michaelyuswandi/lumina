use serde::{Deserialize, Serialize};

use super::presentation_models::SlideElement;
use super::theme_models::SongStyleOverride;
use super::transition_models::TransitionSpec;

fn default_true() -> bool { true }
fn default_loop_sec() -> u32 { 8 }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlideVideoSettings {
    #[serde(default = "default_true")]
    pub loop_video: bool,
    #[serde(default)]
    pub start_sec: Option<f64>,
    #[serde(default)]
    pub end_sec: Option<f64>,
    #[serde(default)]
    pub playback_rate: Option<f32>,
    #[serde(default = "default_true")]
    pub muted: bool,
}

impl Default for SlideVideoSettings {
    fn default() -> Self {
        Self {
            loop_video: true,
            start_sec: None,
            end_sec: None,
            playback_rate: None,
            muted: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckMeta {
    #[serde(default = "default_true")]
    pub send_to_stream: bool,
    #[serde(default)]
    pub loop_enabled: bool,
    #[serde(default = "default_loop_sec")]
    pub loop_interval_sec: u32,
    #[serde(default)]
    pub transition: Option<TransitionSpec>,
}

impl Default for DeckMeta {
    fn default() -> Self {
        Self {
            send_to_stream: true,
            loop_enabled: false,
            loop_interval_sec: default_loop_sec(),
            transition: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Slide {
    pub id: String,
    pub label: String,
    pub lines: String,
    #[serde(default)]
    pub background_media_id: Option<String>,
    #[serde(default)]
    pub background_preset: Option<String>,
    #[serde(default)]
    pub background_color: Option<String>,
    #[serde(default)]
    pub scrim_opacity: Option<f32>,
    #[serde(default)]
    pub style_override: Option<SongStyleOverride>,
    #[serde(default)]
    pub send_to_stream: Option<bool>,
    #[serde(default)]
    pub elements: Vec<SlideElement>,
    #[serde(default)]
    pub transition_in: Option<TransitionSpec>,
    #[serde(default)]
    pub transition_out: Option<TransitionSpec>,
    #[serde(default)]
    pub video_settings: Option<SlideVideoSettings>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub duration_sec: Option<u32>,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub group_label: Option<String>,
    #[serde(default)]
    pub group_color: Option<String>,
    #[serde(default)]
    pub foreground_media_id: Option<String>,
    #[serde(default)]
    pub foreground_blend_mode: Option<String>,
    #[serde(default)]
    pub foreground_loop: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationItem {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub author: String,
    pub background_preset: String,
    pub background_media_id: Option<String>,
    pub clip_media_id: Option<String>,
    #[serde(default)]
    pub audio_media_id: Option<String>,
    #[serde(default)]
    pub template_id: Option<String>,
    #[serde(default)]
    pub style_override: Option<SongStyleOverride>,
    #[serde(default)]
    pub is_favorite: bool,
    #[serde(default)]
    pub collections: Vec<String>,
    pub slides: Vec<Slide>,
    #[serde(default = "default_true")]
    pub send_to_stream: bool,
    #[serde(default)]
    pub loop_enabled: bool,
    #[serde(default = "default_loop_sec")]
    pub loop_interval_sec: u32,
    #[serde(default)]
    pub transition: Option<TransitionSpec>,
}

impl Default for PresentationItem {
    fn default() -> Self {
        Self {
            id: String::new(), title: String::new(), kind: "presentation".into(),
            author: String::new(), background_preset: "slate-amber".into(),
            background_media_id: None, clip_media_id: None, audio_media_id: None,
            template_id: None, style_override: None, is_favorite: false,
            collections: Vec::new(), slides: Vec::new(), send_to_stream: true,
            loop_enabled: false, loop_interval_sec: 8, transition: None,
        }
    }
}
