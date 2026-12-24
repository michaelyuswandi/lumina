use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, Manager, State};

use crate::display::screen::{close_screen_window, open_or_update_screen_window};
use crate::ndi::{NdiHub, NdiStatus};
use crate::state::{
    AppState, KeystoneCorners, OutputScreen, ProjectionSnapshot, RemoteConfig, ScreenRole,
    ScreenTransport,
};
use crate::web::WebServerHub;

use super::emit_snapshot;

pub(crate) fn apply_screen_runtime(
    app: &AppHandle,
    state: &AppState,
    hub: &WebServerHub,
    screen: &OutputScreen,
) -> Result<ProjectionSnapshot, String> {
    let main_display = state
        .list_screens()?
        .into_iter()
        .find(|s| s.role == ScreenRole::Main)
        .and_then(|s| s.display_id);

    if screen.enabled && screen.transport == ScreenTransport::Display {
        let exclude = if screen.role == ScreenRole::Main {
            None
        } else {
            main_display.as_deref()
        };
        let chosen = open_or_update_screen_window(app, screen, exclude)?;
        let _ = state.set_screen_enabled(&screen.id, true, Some(chosen))?;
    } else {
        let _ = close_screen_window(app, &screen.id);
    }
    hub.sync_for_state(app, state);
    if let Some(ndi) = app.try_state::<NdiHub>() {
        ndi.sync_for_state(state);
    }
    state.snapshot()
}

#[tauri::command]
pub async fn toggle_screen(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
    screen_id: String,
    enabled: bool,
) -> Result<ProjectionSnapshot, String> {
    let mut screen = state
        .find_screen(&screen_id)?
        .ok_or_else(|| format!("Unknown screen id: {screen_id}"))?;
    screen.enabled = enabled;
    let _ = state.set_screen_enabled(&screen_id, enabled, None)?;
    let snap = apply_screen_runtime(&app, &state, &hub, &screen)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub async fn upsert_screen(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
    screen: OutputScreen,
) -> Result<ProjectionSnapshot, String> {
    let (saved, _) = state.upsert_screen(screen)?;
    let snap = apply_screen_runtime(&app, &state, &hub, &saved)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn calibrate_screen(
    app: AppHandle,
    state: State<'_, AppState>,
    screen_id: String,
    keystone: Option<KeystoneCorners>,
    keystone_grid: bool,
    persist: bool,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_screen_calibration(&screen_id, keystone, keystone_grid, persist)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn delete_screen(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
    screen_id: String,
) -> Result<ProjectionSnapshot, String> {
    let _ = close_screen_window(&app, &screen_id);
    let _ = state.delete_screen(&screen_id)?;
    hub.sync_for_state(&app, &state);
    if let Some(ndi) = app.try_state::<NdiHub>() {
        ndi.sync_for_state(&state);
    }
    let snap = state.snapshot()?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn set_web_port(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
    port: u16,
) -> Result<ProjectionSnapshot, String> {
    let _ = state.set_web_port(port)?;
    hub.sync_for_state(&app, &state);
    let snap = state.snapshot()?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn refresh_web_status(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
) -> Result<ProjectionSnapshot, String> {
    hub.sync_for_state(&app, &state);
    let snap = state.snapshot()?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn reset_screens(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
) -> Result<ProjectionSnapshot, String> {
    for scr in state.list_screens()? {
        let _ = close_screen_window(&app, &scr.id);
    }
    let _ = state.reset_screens_to_default()?;
    hub.sync_for_state(&app, &state);
    if let Some(ndi) = app.try_state::<NdiHub>() {
        ndi.sync_for_state(&state);
    }
    let snap = state.snapshot()?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn set_live_safety_prefs(
    app: AppHandle,
    state: State<'_, AppState>,
    blackout_mutes_audio: Option<bool>,
    audio_fade_ms: Option<u32>,
    override_fade_ms: Option<u32>,
    clear_text_fade_ms: Option<u32>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_live_safety_prefs(blackout_mutes_audio, audio_fade_ms, override_fade_ms, clear_text_fade_ms)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn get_ndi_status(ndi: State<'_, NdiHub>) -> NdiStatus {
    ndi.status()
}

#[tauri::command]
pub fn list_ndi_sources(ndi: State<'_, NdiHub>) -> Result<Vec<crate::ndi::NdiSourceInfo>, String> {
    let rt = ndi.runtime().ok_or_else(|| "NDI Runtime not available".to_string())?;
    crate::ndi::list_ndi_sources(&rt)
}

#[tauri::command]
pub fn ensure_live_server(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
) -> crate::state::WebServerStatus {
    hub.sync_for_state(&app, &state)
}

#[tauri::command]
pub fn push_ndi_frame(req: Request<'_>, ndi: State<'_, NdiHub>) -> Result<(), String> {
    let screen_id = req
        .headers()
        .get("x-screen-id")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| "Missing x-screen-id header".to_string())?
        .to_string();
    let width: u32 = req
        .headers()
        .get("x-width")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or(1920);
    let height: u32 = req
        .headers()
        .get("x-height")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok())
        .unwrap_or(1080);
    let InvokeBody::Raw(bytes) = req.body() else {
        return Err("Expected raw RGBA binary payload".into());
    };
    ndi.push_rgba_frame(&screen_id, width, height, bytes)
}

#[tauri::command]
pub fn update_remote_config(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
    config: RemoteConfig,
) -> Result<ProjectionSnapshot, String> {
    let _ = state.update_remote_config(config)?;
    hub.sync_for_state(&app, &state);
    let snap = state.snapshot()?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn kick_remote_session(
    app: AppHandle,
    state: State<'_, AppState>,
    session_id: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.kick_remote_session(&session_id)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn ensure_phone_cam_server(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
    phone_hub: State<'_, crate::web::phone_cam::PhoneCamHub>,
) -> crate::web::phone_cam::PhoneCamStatus {
    let ws = hub.ensure_started_forced(&app, &state);
    phone_hub.ensure_started(&app, ws.port, ws.lan_ips)
}

#[tauri::command]
pub fn get_phone_cam_status(
    phone_hub: State<'_, crate::web::phone_cam::PhoneCamHub>,
) -> crate::web::phone_cam::PhoneCamStatus {
    phone_hub.status()
}
