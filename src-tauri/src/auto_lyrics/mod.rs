mod archive;
mod catalog;
mod download;
pub mod engine;
pub mod installer;
pub mod matcher;
mod matcher_text;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use engine::EngineProcess;
use matcher::MatcherState;

pub const AUTO_LYRICS_CONFIG_KV_KEY: &str = "auto_lyrics_config";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AutoLyricsMode {
    Off,
    Copilot,
    Auto,
}

impl Default for AutoLyricsMode {
    fn default() -> Self {
        Self::Copilot
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoLyricsConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub mode: AutoLyricsMode,
    #[serde(default = "default_model_id")]
    pub model_id: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub device_id: String,
    #[serde(default = "default_channel_mode")]
    pub channel_mode: String,
    #[serde(default = "default_gate_threshold")]
    pub gate_threshold: f32,
    #[serde(default = "default_highpass_hz")]
    pub highpass_hz: u32,
    #[serde(default = "default_preemptive_ratio")]
    pub preemptive_ratio: f32,
    #[serde(default = "default_next_threshold")]
    pub next_threshold: f32,
    #[serde(default = "default_jump_threshold")]
    pub jump_threshold: f32,
    #[serde(default = "default_cooldown_ms")]
    pub cooldown_ms: u64,
    #[serde(default = "default_compute_mode")]
    pub compute_mode: String,
    #[serde(default)]
    pub custom_engine_path: String,
}

fn default_model_id() -> String {
    "small-q5_1".to_string()
}
fn default_language() -> String {
    "id".to_string()
}
fn default_channel_mode() -> String {
    "mix".to_string()
}
fn default_gate_threshold() -> f32 {
    0.035
}
fn default_highpass_hz() -> u32 {
    110
}
fn default_preemptive_ratio() -> f32 {
    0.70
}
fn default_next_threshold() -> f32 {
    0.65
}
fn default_jump_threshold() -> f32 {
    0.82
}
fn default_cooldown_ms() -> u64 {
    1800
}
fn default_compute_mode() -> String {
    "auto".to_string()
}

impl Default for AutoLyricsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: AutoLyricsMode::Copilot,
            model_id: default_model_id(),
            language: default_language(),
            device_id: String::new(),
            channel_mode: default_channel_mode(),
            gate_threshold: default_gate_threshold(),
            highpass_hz: default_highpass_hz(),
            preemptive_ratio: default_preemptive_ratio(),
            next_threshold: default_next_threshold(),
            jump_threshold: default_jump_threshold(),
            cooldown_ms: default_cooldown_ms(),
            compute_mode: default_compute_mode(),
            custom_engine_path: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WhisperModelStatus {
    pub id: String,
    pub name: String,
    pub filename: String,
    pub size_mb: u32,
    pub recommended: bool,
    pub description: String,
    pub hardware_hint: String,
    pub installed: bool,
    pub file_size_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub target_id: String,
    pub kind: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: f32,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoLyricsStatus {
    pub beta_label: String,
    pub config: AutoLyricsConfig,
    pub engine_installed: bool,
    pub engine_path: Option<String>,
    pub engine_kind: String,
    pub engine_source: String,
    pub engine_running: bool,
    pub server_port: Option<u16>,
    pub active_model_installed: bool,
    pub models: Vec<WhisperModelStatus>,
    pub active_download: Option<DownloadProgress>,
    pub last_error: Option<String>,
    pub ai_dir: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscribeTestResult {
    pub raw_text: String,
    pub cleaned_text: String,
    pub latency_ms: u64,
    pub engine_kind: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDecision {
    pub item_id: String,
    pub current_slide_index: usize,
    pub transcript: String,
    pub cleaned_transcript: String,
    pub predicted_slide_index: Option<usize>,
    pub confidence: f32,
    pub reason: String,
    pub should_advance: bool,
    pub advanced: bool,
    pub latency_ms: u64,
}

pub struct AutoLyricsHub {
    pub engine: Mutex<Option<EngineProcess>>,
    pub matcher: Mutex<MatcherState>,
    pub active_download: Mutex<Option<DownloadProgress>>,
    pub download_cancel: Arc<AtomicBool>,
    pub last_error: Mutex<Option<String>>,
}

impl AutoLyricsHub {
    pub fn new() -> Self {
        Self {
            engine: Mutex::new(None),
            matcher: Mutex::new(MatcherState::default()),
            active_download: Mutex::new(None),
            download_cancel: Arc::new(AtomicBool::new(false)),
            last_error: Mutex::new(None),
        }
    }

    pub fn set_error(&self, err: Option<String>) {
        if let Ok(mut guard) = self.last_error.lock() {
            *guard = err;
        }
    }

    pub fn set_download(&self, progress: Option<DownloadProgress>) {
        if let Ok(mut guard) = self.active_download.lock() {
            *guard = progress;
        }
    }

    pub fn cancel_download(&self) {
        self.download_cancel.store(true, Ordering::SeqCst);
    }

    pub fn notify_manual_override(&self) {
        if let Ok(mut m) = self.matcher.lock() {
            m.record_manual_override(2000);
        }
    }

    pub fn stop_engine(&self) {
        if let Ok(mut guard) = self.engine.lock() {
            if let Some(mut proc) = guard.take() {
                proc.stop();
            }
        }
    }

    pub fn engine_info(&self) -> (bool, Option<u16>, Option<PathBuf>) {
        if let Ok(mut guard) = self.engine.lock() {
            if let Some(proc) = guard.as_mut() {
                if proc.is_alive() {
                    return (true, proc.port, Some(proc.model_path.clone()));
                } else {
                    *guard = None;
                }
            }
        }
        (false, None, None)
    }
}

impl Drop for AutoLyricsHub {
    fn drop(&mut self) {
        self.stop_engine();
    }
}
