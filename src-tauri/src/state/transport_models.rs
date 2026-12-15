use serde::{Deserialize, Serialize};

use super::audio_models::AudioEndMode;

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
    #[serde(default)]
    pub position_seconds: f64,
    #[serde(default)]
    pub duration_seconds: f64,
    #[serde(default)]
    pub position_updated_ms: u64,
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
            position_seconds: 0.0,
            duration_seconds: 0.0,
            position_updated_ms: 0,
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

fn default_true() -> bool {
    true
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
