use tauri::{AppHandle, Emitter, Manager, State};

use crate::auto_lyrics::engine::transcribe_wav_bytes;
use crate::auto_lyrics::installer::{delete_engine, delete_model, download_engine, download_model};
use crate::auto_lyrics::matcher::{
    build_song_prompt, clean_whisper_hallucinations, evaluate_transcript, SlideCandidate,
};
use crate::auto_lyrics::{
    AutoLyricsConfig, AutoLyricsHub, AutoLyricsMode, AutoLyricsStatus, MatchDecision,
    TranscribeTestResult,
};
use crate::state::AppState;

use super::auto_lyrics_support::{
    build_status, decode_base64, ensure_engine_ready, save_auto_lyrics_config,
};
use super::emit_live_update;

pub use super::auto_lyrics_support::load_auto_lyrics_config;

#[tauri::command]
pub fn get_auto_lyrics_status(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, AutoLyricsHub>,
) -> AutoLyricsStatus {
    build_status(&app, &state, &hub)
}

#[tauri::command]
pub fn update_auto_lyrics_config(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, AutoLyricsHub>,
    mut config: AutoLyricsConfig,
) -> Result<AutoLyricsStatus, String> {
    let prev = load_auto_lyrics_config(&state);
    config.gate_threshold = config.gate_threshold.clamp(0.005, 0.35);
    config.highpass_hz = config.highpass_hz.clamp(40, 300);
    config.preemptive_ratio = config.preemptive_ratio.clamp(0.50, 0.90);
    config.next_threshold = config.next_threshold.clamp(0.45, 0.90);
    config.jump_threshold = config.jump_threshold.clamp(0.65, 0.96);
    config.cooldown_ms = config.cooldown_ms.clamp(600, 5000);
    config.custom_engine_path = config.custom_engine_path.trim().to_string();

    if !config.enabled || config.mode == AutoLyricsMode::Off {
        hub.stop_engine();
    } else if prev.model_id != config.model_id
        || prev.compute_mode != config.compute_mode
        || prev.custom_engine_path != config.custom_engine_path
    {
        hub.stop_engine();
    }

    save_auto_lyrics_config(&state, &config)?;
    Ok(build_status(&app, &state, &hub))
}

#[tauri::command]
pub async fn download_auto_lyrics_model(
    app: AppHandle,
    model_id: String,
) -> Result<AutoLyricsStatus, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let hub = app_clone.state::<AutoLyricsHub>();
        let state = app_clone.state::<AppState>();
        match download_model(&app_clone, &hub, &model_id) {
            Ok(_) => {
                hub.set_error(None);
                Ok(build_status(&app_clone, &state, &hub))
            }
            Err(e) => {
                hub.set_error(Some(e.clone()));
                Err(e)
            }
        }
    })
    .await
    .map_err(|e| format!("Task unduh model gagal: {e}"))?
}

#[tauri::command]
pub fn cancel_auto_lyrics_download(hub: State<'_, AutoLyricsHub>) {
    hub.cancel_download();
}

#[tauri::command]
pub fn delete_auto_lyrics_model(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, AutoLyricsHub>,
    model_id: String,
) -> Result<AutoLyricsStatus, String> {
    let cfg = load_auto_lyrics_config(&state);
    if cfg.model_id == model_id {
        hub.stop_engine();
    }
    delete_model(&app, &model_id)?;
    Ok(build_status(&app, &state, &hub))
}

#[tauri::command]
pub async fn download_auto_lyrics_engine(app: AppHandle) -> Result<AutoLyricsStatus, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let hub = app_clone.state::<AutoLyricsHub>();
        let state = app_clone.state::<AppState>();
        hub.stop_engine();
        match download_engine(&app_clone, &hub) {
            Ok(_) => {
                hub.set_error(None);
                Ok(build_status(&app_clone, &state, &hub))
            }
            Err(e) => {
                hub.set_error(Some(e.clone()));
                Err(e)
            }
        }
    })
    .await
    .map_err(|e| format!("Task unduh engine gagal: {e}"))?
}

#[tauri::command]
pub fn delete_auto_lyrics_engine(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, AutoLyricsHub>,
) -> Result<AutoLyricsStatus, String> {
    hub.stop_engine();
    delete_engine(&app)?;
    Ok(build_status(&app, &state, &hub))
}

#[tauri::command]
pub async fn start_auto_lyrics_engine(app: AppHandle) -> Result<AutoLyricsStatus, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let hub = app_clone.state::<AutoLyricsHub>();
        let state = app_clone.state::<AppState>();
        let cfg = load_auto_lyrics_config(&state);
        match ensure_engine_ready(&app_clone, &cfg, &hub) {
            Ok(_) => Ok(build_status(&app_clone, &state, &hub)),
            Err(e) => {
                hub.set_error(Some(e.clone()));
                Err(e)
            }
        }
    })
    .await
    .map_err(|e| format!("Task start engine gagal: {e}"))?
}

#[tauri::command]
pub fn stop_auto_lyrics_engine(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, AutoLyricsHub>,
) -> AutoLyricsStatus {
    hub.stop_engine();
    build_status(&app, &state, &hub)
}

#[tauri::command]
pub async fn auto_lyrics_transcribe_test(
    app: AppHandle,
    wav_base64: String,
    prompt: Option<String>,
) -> Result<TranscribeTestResult, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let hub = app_clone.state::<AutoLyricsHub>();
        let state = app_clone.state::<AppState>();
        let cfg = load_auto_lyrics_config(&state);
        let wav_bytes = decode_base64(&wav_base64)?;
        let (kind, engine_path, mpath, port) = ensure_engine_ready(&app_clone, &cfg, &hub)?;
        let (raw_text, latency_ms) = transcribe_wav_bytes(
            &kind,
            &engine_path,
            &mpath,
            port,
            &wav_bytes,
            &cfg.language,
            prompt.as_deref().unwrap_or(""),
            &cfg.compute_mode,
        )?;
        let cleaned_text = clean_whisper_hallucinations(&raw_text);
        Ok(TranscribeTestResult {
            raw_text,
            cleaned_text,
            latency_ms,
            engine_kind: kind,
        })
    })
    .await
    .map_err(|e| format!("Task tes transkrip gagal: {e}"))?
}

#[tauri::command]
pub async fn auto_lyrics_process_audio(
    app: AppHandle,
    wav_base64: String,
) -> Result<MatchDecision, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let hub = app_clone.state::<AutoLyricsHub>();
        let state = app_clone.state::<AppState>();
        let cfg = load_auto_lyrics_config(&state);
        if cfg.mode == AutoLyricsMode::Off {
            return Err("Auto Lyrics sedang dalam mode Off.".to_string());
        }

        let snap = state.snapshot()?;
        let live_item = snap.live.item.ok_or_else(|| "Belum ada lagu aktif di Live.".to_string())?;
        if live_item.slides.is_empty() {
            return Err("Item Live tidak memiliki slide lirik.".to_string());
        }
        let current_idx = snap.live.slide_index;
        let slides: Vec<SlideCandidate> = live_item
            .slides
            .iter()
            .enumerate()
            .map(|(i, s)| SlideCandidate {
                index: i,
                label: s.label.clone(),
                lines: s.lines.clone(),
            })
            .collect();
        let prompt = build_song_prompt(&slides);

        let wav_bytes = decode_base64(&wav_base64)?;
        let (kind, engine_path, mpath, port) = ensure_engine_ready(&app_clone, &cfg, &hub)?;
        let (raw_text, latency_ms) = transcribe_wav_bytes(
            &kind,
            &engine_path,
            &mpath,
            port,
            &wav_bytes,
            &cfg.language,
            &prompt,
            &cfg.compute_mode,
        )?;
        let cleaned = clean_whisper_hallucinations(&raw_text);

        let outcome = {
            let mut m = hub.matcher.lock().map_err(|_| "Lock matcher gagal.".to_string())?;
            evaluate_transcript(&cleaned, &slides, current_idx, &live_item.id, &cfg, &mut m)
        };

        let mut advanced = false;
        if cfg.mode == AutoLyricsMode::Auto && outcome.should_advance {
            if let Some(target_idx) = outcome.predicted_slide_index {
                if target_idx < live_item.slides.len() && target_idx != current_idx {
                    if let Ok(live) = state.go_live_live_at(Some(live_item.id.clone()), Some(target_idx), None) {
                        crate::commands::luxora::trigger_for_slide_step(&app_clone, &state);
                        let _ = emit_live_update(&app_clone, &live);
                        advanced = true;
                    }
                }
            }
        }

        let decision = MatchDecision {
            item_id: live_item.id,
            current_slide_index: current_idx,
            transcript: raw_text,
            cleaned_transcript: cleaned,
            predicted_slide_index: outcome.predicted_slide_index,
            confidence: outcome.confidence,
            reason: outcome.reason,
            should_advance: outcome.should_advance,
            advanced,
            latency_ms,
        };
        let _ = app_clone.emit("auto-lyrics:prediction", &decision);
        Ok(decision)
    })
    .await
    .map_err(|e| format!("Task proses auto-lirik gagal: {e}"))?
}

#[tauri::command]
pub fn auto_lyrics_notify_manual_override(hub: State<'_, AutoLyricsHub>) {
    hub.notify_manual_override();
}
