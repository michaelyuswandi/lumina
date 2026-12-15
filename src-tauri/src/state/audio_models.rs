use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AudioEndMode {
    #[default]
    Next,
    Loop,
    Stop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AudioChannelMode {
    #[default]
    Stereo,
    Mono,
    LeftOnly,
    RightOnly,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioCueMarker {
    pub id: String,
    pub time_sec: f64,
    pub label: String,
    pub color: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioTrackMeta {
    #[serde(default)]
    pub duration_sec: Option<f64>,
    #[serde(default)]
    pub trim_start_sec: Option<f64>,
    #[serde(default)]
    pub trim_end_sec: Option<f64>,
    #[serde(default)]
    pub fade_in_ms: Option<u32>,
    #[serde(default)]
    pub fade_out_ms: Option<u32>,
    #[serde(default)]
    pub cue_markers: Vec<AudioCueMarker>,
    #[serde(default)]
    pub channel_mode: AudioChannelMode,
    #[serde(default)]
    pub gain_l: Option<f32>,
    #[serde(default)]
    pub gain_r: Option<f32>,
    #[serde(default)]
    pub playback_rate: Option<f32>,
    #[serde(default)]
    pub scale_mode: Option<String>,
    #[serde(default)]
    pub rotate_deg: Option<f32>,
    #[serde(default)]
    pub flip_h: Option<bool>,
    #[serde(default)]
    pub flip_v: Option<bool>,
    #[serde(default)]
    pub align_x: Option<String>,
    #[serde(default)]
    pub align_y: Option<String>,
    #[serde(default)]
    pub crop_top: Option<f32>,
    #[serde(default)]
    pub crop_right: Option<f32>,
    #[serde(default)]
    pub crop_bottom: Option<f32>,
    #[serde(default)]
    pub crop_left: Option<f32>,
    #[serde(default)]
    pub overlay_color: Option<String>,
    #[serde(default)]
    pub overlay_opacity: Option<f32>,
    #[serde(default)]
    pub luxora_timeline_sync: bool,
    #[serde(default)]
    pub luxora_sync_override: Option<bool>,
    #[serde(default)]
    pub auto_gain_db: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioPlaylist {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub track_ids: Vec<String>,
    #[serde(default)]
    pub fade_ms: Option<u32>,
}
