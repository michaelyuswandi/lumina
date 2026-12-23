use tauri::{AppHandle, Emitter, Manager, State};

use crate::auto_lyrics::engine::{spawn_engine, transcribe_wav_bytes};
use crate::auto_lyrics::installer::{
    ai_root_dir, delete_engine, delete_model, detect_engine_binary, download_engine,
    download_model, list_model_statuses, model_path,
};
use crate::auto_lyrics::matcher::{
    build_song_prompt, clean_whisper_hallucinations, evaluate_transcript, SlideCandidate,
};
use crate::auto_lyrics::{
    AutoLyricsConfig, AutoLyricsHub, AutoLyricsMode, AutoLyricsStatus, MatchDecision,
    TranscribeTestResult, AUTO_LYRICS_CONFIG_KV_KEY,
};
use crate::state::AppState;

use super::emit_live_update;

pub fn load_auto_lyrics_config(state: &AppState) -> AutoLyricsConfig {
    state
        .load_kv(AUTO_LYRICS_CONFIG_KV_KEY)
        .and_then(|raw| serde_json::from_str::<AutoLyricsConfig>(&raw).ok())
        .unwrap_or_default()
}

fn save_auto_lyrics_config(state: &AppState, cfg: &AutoLyricsConfig) -> Result<(), String> {
    let raw = serde_json::to_string(cfg).map_err(|e| e.to_string())?;
    state.save_kv(AUTO_LYRICS_CONFIG_KV_KEY, &raw);
    Ok(())
}

fn build_status(app: &AppHandle, state: &AppState, hub: &AutoLyricsHub) -> AutoLyricsStatus {
    let cfg = load_auto_lyrics_config(state);
    let (engine_path, engine_kind, engine_source) = detect_engine_binary(app, &cfg.custom_engine_path);
    let (engine_running, server_port, _) = hub.engine_info();
    let models = list_model_statuses(app);
    let active_model_installed = models
        .iter()
        .find(|m| m.id == cfg.model_id)
        .map(|m| m.installed)
        .unwrap_or(false);
    let active_download = hub.active_download.lock().ok().and_then(|g| g.clone());
    let last_error = hub.last_error.lock().ok().and_then(|g| g.clone());
    let ai_dir = ai_root_dir(app)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();

    AutoLyricsStatus {
        beta_label: "BETA".to_string(),
        config: cfg,
        engine_installed: engine_path.is_some(),
        engine_path: engine_path.map(|p| p.to_string_lossy().into_owned()),
        engine_kind,
        engine_source,
        engine_running,
        server_port,
        active_model_installed,
        models,
        active_download,
        last_error,
        ai_dir,
    }
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    const TABLE: [i8; 128] = [
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 62, -1, -1, -1, 63,
        52, 53, 54, 55, 56, 57, 58, 59, 60, 61, -1, -1, -1, -2, -1, -1,
        -1,  0,  1,  2,  3,  4,  5,  6,  7,  8,  9, 10, 11, 12, 13, 14,
        15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, -1, -1, -1, -1, -1,
        -1, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40,
        41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, -1, -1, -1, -1, -1,
    ];
    let mut out = Vec::with_capacity((input.len() * 3) / 4);
    let mut buf = 0u32;
    let mut bits = 0u8;
    for byte in input.bytes() {
        if byte == b'=' || byte == b'\n' || byte == b'\r' || byte == b' ' {
            continue;
        }
        if byte >= 128 {
            return Err("Payload audio base64 tidak valid.".to_string());
        }
        let val = TABLE[byte as usize];
        if val < 0 {
            return Err("Karakter base64 tidak valid.".to_string());
        }
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Ok(out)
}

fn ensure_engine_ready(
    app: &AppHandle,
    cfg: &AutoLyricsConfig,
    hub: &AutoLyricsHub,
) -> Result<(String, std::path::PathBuf, std::path::PathBuf, Option<u16>), String> {
    let (engine_path_opt, engine_kind, _) = detect_engine_binary(app, &cfg.custom_engine_path);
    let engine_path = engine_path_opt.ok_or_else(|| {
        "Engine whisper.cpp belum terpasang. Unduh atau pilih binary di Settings > Auto Lyrics (BETA).".to_string()
    })?;
    let mpath = model_path(app, &cfg.model_id)?;
    if !mpath.is_file() {
        return Err(format!(
            "Model '{}' belum diunduh. Silakan unduh model di Settings > Auto Lyrics (BETA).",
            cfg.model_id
        ));
    }

    {
        let mut guard = hub.engine.lock().map_err(|_| "Lock engine gagal.".to_string())?;
        if let Some(proc) = guard.as_mut() {
            if proc.is_alive() && proc.model_path == mpath && proc.engine_path == engine_path {
                return Ok((proc.kind.clone(), proc.engine_path.clone(), proc.model_path.clone(), proc.port));
            }
            proc.stop();
            *guard = None;
        }
    }

    let proc = spawn_engine(
        engine_path.clone(),
        engine_kind.clone(),
        mpath.clone(),
        &cfg.language,
        &cfg.compute_mode,
    )?;
    let port = proc.port;
    let kind = proc.kind.clone();
    if let Ok(mut guard) = hub.engine.lock() {
        *guard = Some(proc);
    }
    hub.set_error(None);
    Ok((kind, engine_path, mpath, port))
}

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
