use tauri::AppHandle;

use crate::auto_lyrics::engine::spawn_engine;
use crate::auto_lyrics::installer::{
    ai_root_dir, detect_engine_binary, list_model_statuses, model_path,
};
use crate::auto_lyrics::{
    AutoLyricsConfig, AutoLyricsHub, AutoLyricsStatus, AUTO_LYRICS_CONFIG_KV_KEY,
};
use crate::state::AppState;

pub fn load_auto_lyrics_config(state: &AppState) -> AutoLyricsConfig {
    state
        .load_kv(AUTO_LYRICS_CONFIG_KV_KEY)
        .and_then(|raw| serde_json::from_str::<AutoLyricsConfig>(&raw).ok())
        .unwrap_or_default()
}

pub fn save_auto_lyrics_config(state: &AppState, cfg: &AutoLyricsConfig) -> Result<(), String> {
    let raw = serde_json::to_string(cfg).map_err(|e| e.to_string())?;
    state.save_kv(AUTO_LYRICS_CONFIG_KV_KEY, &raw);
    Ok(())
}

pub fn build_status(app: &AppHandle, state: &AppState, hub: &AutoLyricsHub) -> AutoLyricsStatus {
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

pub fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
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

pub fn ensure_engine_ready(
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
