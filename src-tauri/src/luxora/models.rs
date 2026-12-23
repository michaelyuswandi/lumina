use serde::{Deserialize, Serialize};

fn default_port() -> u16 { 7878 }
fn default_true() -> bool { true }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LuxoraConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub paused: bool,
    #[serde(default)]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub pin: String,
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default = "default_true")]
    pub auto_trigger_items: bool,
    #[serde(default = "default_true")]
    pub auto_trigger_macros: bool,
    #[serde(default = "default_true")]
    pub sync_drama_timecode: bool,
    #[serde(default)]
    pub sync_blackout: bool,
    #[serde(default)]
    pub pinned_scene_ids: Vec<String>,
}

impl Default for LuxoraConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            paused: false,
            host: String::new(),
            port: default_port(),
            pin: String::new(),
            token: None,
            auto_trigger_items: true,
            auto_trigger_macros: true,
            sync_drama_timecode: true,
            sync_blackout: false,
            pinned_scene_ids: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LuxoraCueAction {
    #[default]
    TriggerScene,
    ReleaseToStandby,
    SetDramaAtmosphere,
    ControlChaser,
    SetWaveFx,
    LoadShowfile,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LuxoraCue {
    #[serde(default)]
    pub action: LuxoraCueAction,
    #[serde(default)]
    pub scene_id: Option<String>,
    #[serde(default)]
    pub scene_label: Option<String>,
    #[serde(default)]
    pub fade_sec: Option<f32>,
    #[serde(default)]
    pub chaser_id: Option<String>,
    #[serde(default)]
    pub atmosphere: Option<String>,
    #[serde(default)]
    pub wave_fx: Option<String>,
    #[serde(default)]
    pub bpm: Option<f32>,
    #[serde(default)]
    pub show_filename: Option<String>,
    #[serde(default)]
    pub show_name: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LuxoraSceneSummary {
    pub id: String,
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub accent_hex: String,
    #[serde(default)]
    pub fade_in_sec: f32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LuxoraChaserSummary {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub bpm: f32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LuxoraShowfileSummary {
    pub filename: String,
    pub name: String,
    #[serde(default)]
    pub scene_count: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LuxoraTimelineCueSummary {
    pub id: String,
    pub time_sec: f32,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub scene_id: String,
    #[serde(default)]
    pub cue_note: String,
    #[serde(default)]
    pub fade_override_sec: Option<f32>,
    #[serde(default)]
    pub drama_atmosphere: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LuxoraStatus {
    pub enabled: bool,
    pub paused: bool,
    pub connected: bool,
    pub auth_ok: bool,
    pub pin_required: bool,
    pub read_only_mode: bool,
    #[serde(default)]
    pub bridge_locked: bool,
    pub last_error: Option<String>,
    pub latency_ms: Option<u32>,
    pub active_scene_id: Option<String>,
    pub active_scene_name: Option<String>,
    pub active_cue_code: Option<String>,
    pub next_cue_code: Option<String>,
    pub playhead_sec: Option<f32>,
    pub timeline_name: Option<String>,
    pub timeline_sync_source: Option<String>,
    pub scenes: Vec<LuxoraSceneSummary>,
    pub chasers: Vec<LuxoraChaserSummary>,
    #[serde(default)]
    pub showfiles: Vec<LuxoraShowfileSummary>,
    #[serde(default)]
    pub timeline_cues: Vec<LuxoraTimelineCueSummary>,
    pub last_updated_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LuxoraTimecodeReport {
    pub playing: bool,
    pub pos_sec: f32,
    pub duration_sec: f32,
    pub filename: String,
    #[serde(default)]
    pub ensure_lan_sync: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LuxoraDiscoveredHost {
    pub host: String,
    pub port: u16,
    pub latency_ms: u32,
    pub is_local: bool,
    pub remote_enabled: bool,
    pub pin_required: bool,
    pub read_only_mode: bool,
    pub bridge_locked: bool,
    pub timeline_name: Option<String>,
    pub active_cue_code: Option<String>,
}
