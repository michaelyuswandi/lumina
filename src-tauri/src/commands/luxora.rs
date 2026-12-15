use tauri::{AppHandle, Manager, State};

use crate::luxora::discovery;
use crate::luxora::models::{
    LuxoraConfig, LuxoraCue, LuxoraCueAction, LuxoraDiscoveredHost, LuxoraStatus,
    LuxoraTimecodeReport,
};
use crate::luxora::LuxoraHub;
use crate::state::{AppState, OverrideMode, ProjectionSnapshot};

use super::emit_snapshot;

pub(crate) fn trigger_for_go_live(app: &AppHandle, state: &AppState) {
    let Some(hub) = app.try_state::<LuxoraHub>() else { return };
    let cfg = state.luxora_config();
    if let Some(cue) = state.resolve_live_luxora_cue() {
        hub.trigger_cue(app, &cfg, cue);
    } else {
        hub.reset_live_cue();
    }
}

pub(crate) fn trigger_for_slide_step(app: &AppHandle, state: &AppState) {
    let Some(hub) = app.try_state::<LuxoraHub>() else { return };
    let cfg = state.luxora_config();
    if let Some(cue) = state.resolve_slide_luxora_cue() {
        hub.trigger_slide_cue(app, &cfg, cue);
    } else {
        hub.reset_live_cue();
    }
}

pub(crate) fn trigger_for_override(app: &AppHandle, state: &AppState, mode: OverrideMode) {
    let Some(hub) = app.try_state::<LuxoraHub>() else { return };
    let cfg = state.luxora_config();
    if !cfg.enabled || cfg.paused || !cfg.sync_blackout {
        return;
    }
    if mode == OverrideMode::Blackout {
        hub.trigger_cue(
            app,
            &cfg,
            LuxoraCue {
                action: LuxoraCueAction::ReleaseToStandby,
                fade_sec: Some(1.0),
                ..LuxoraCue::default()
            },
        );
    }
}

pub(crate) fn trigger_macro_cues(app: &AppHandle, state: &AppState, cues: Vec<LuxoraCue>) {
    if cues.is_empty() {
        return;
    }
    let Some(hub) = app.try_state::<LuxoraHub>() else { return };
    let cfg = state.luxora_config();
    if !cfg.enabled || cfg.paused || !cfg.auto_trigger_macros {
        return;
    }
    for cue in cues {
        hub.trigger_cue(app, &cfg, cue);
    }
}

#[tauri::command]
pub fn get_luxora_status(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, LuxoraHub>,
) -> Result<LuxoraStatus, String> {
    let cfg = state.luxora_config();
    if cfg.enabled {
        hub.ensure_started(&app, cfg);
    }
    Ok(hub.status())
}

#[tauri::command]
pub async fn discover_luxora_servers(
    state: State<'_, AppState>,
) -> Result<Vec<LuxoraDiscoveredHost>, String> {
    let cfg = state.luxora_config();
    tauri::async_runtime::spawn_blocking(move || {
        let host = (!cfg.host.trim().is_empty()).then_some(cfg.host);
        let port = (cfg.port >= 1024).then_some(cfg.port);
        discovery::discover_luxora_servers(host.as_deref(), port)
    })
    .await
    .map_err(|e| format!("Gagal memindai jaringan Luxora: {e}"))
}

#[tauri::command]
pub fn update_luxora_config(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, LuxoraHub>,
    config: LuxoraConfig,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.update_luxora_config(config.clone())?;
    hub.update_config(&app, snap.luxora_config.clone());
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn pair_luxora(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, LuxoraHub>,
    pin: String,
) -> Result<ProjectionSnapshot, String> {
    let mut cfg = state.luxora_config();
    cfg.pin = pin.clone();
    let token = hub.pair_pin(&app, &cfg, pin.clone())?;
    let snap = state.set_luxora_token(pin, token)?;
    hub.update_config(&app, snap.luxora_config.clone());
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn refresh_luxora_catalog(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, LuxoraHub>,
) -> Result<LuxoraStatus, String> {
    let cfg = state.luxora_config();
    hub.refresh_catalog(&app, &cfg);
    Ok(hub.status())
}

#[tauri::command]
pub fn trigger_luxora_cue(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, LuxoraHub>,
    cue: LuxoraCue,
) -> Result<(), String> {
    let cfg = state.luxora_config();
    if !cfg.enabled {
        return Err("Luxora sync sedang nonaktif di Settings".into());
    }
    hub.trigger_cue(&app, &cfg, cue);
    Ok(())
}

#[tauri::command]
pub fn set_luxora_cue(
    app: AppHandle,
    state: State<'_, AppState>,
    key: String,
    cue: Option<LuxoraCue>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_luxora_cue(key, cue)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn report_media_timecode(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, LuxoraHub>,
    media_id: String,
    playing: bool,
    pos_sec: f32,
    duration_sec: f32,
    filename: String,
    ensure_lan_sync: Option<bool>,
) -> Result<(), String> {
    if !state.is_media_luxora_synced(&media_id) {
        return Ok(());
    }
    let cfg = state.luxora_config();
    hub.report_timecode(
        &app,
        &cfg,
        LuxoraTimecodeReport {
            playing,
            pos_sec,
            duration_sec,
            filename,
            ensure_lan_sync: ensure_lan_sync.unwrap_or(false),
        },
    );
    Ok(())
}
