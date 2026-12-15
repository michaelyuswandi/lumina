use tauri::{AppHandle, Manager, State};

use crate::display::{list_displays, DisplayInfo};
use crate::state::{AppState, LiveProjectionUpdate, OutputPlacement, ProjectionSnapshot, ScreenRole};
use crate::web::WebServerHub;

use super::{emit_live_update, emit_snapshot};
use super::screens::apply_screen_runtime;

#[tauri::command]
pub fn get_displays(app: AppHandle) -> Result<Vec<DisplayInfo>, String> {
    list_displays(&app)
}

#[tauri::command]
pub async fn toggle_output_window(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
    open: bool,
    display_id: Option<String>,
) -> Result<ProjectionSnapshot, String> {
    let (maybe_screen, mut snap) =
        state.update_legacy_role_display(ScreenRole::Main, Some(open), display_id, None)?;
    if let Some(screen) = maybe_screen {
        snap = apply_screen_runtime(&app, &state, &hub, &screen)?;
    }
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub async fn toggle_stage_window(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
    open: bool,
    display_id: Option<String>,
) -> Result<ProjectionSnapshot, String> {
    let (maybe_screen, mut snap) =
        state.update_legacy_role_display(ScreenRole::Singer, Some(open), display_id, None)?;
    if let Some(screen) = maybe_screen {
        snap = apply_screen_runtime(&app, &state, &hub, &screen)?;
    }
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub async fn set_stage_display(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
    display_id: String,
) -> Result<ProjectionSnapshot, String> {
    let (maybe_screen, mut snap) =
        state.update_legacy_role_display(ScreenRole::Singer, None, Some(display_id), None)?;
    if let Some(screen) = maybe_screen {
        snap = apply_screen_runtime(&app, &state, &hub, &screen)?;
    }
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub async fn set_stage_placement(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
    placement: OutputPlacement,
) -> Result<ProjectionSnapshot, String> {
    let _ = state.set_stage_placement(placement)?;
    let (maybe_screen, mut snap) =
        state.update_legacy_role_display(ScreenRole::Singer, None, None, Some(placement))?;
    if let Some(screen) = maybe_screen {
        snap = apply_screen_runtime(&app, &state, &hub, &screen)?;
    }
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn update_stage_control(
    app: AppHandle,
    state: State<'_, AppState>,
    alert_text: Option<String>,
    alert_active: Option<bool>,
    timer_duration_sec: Option<u32>,
    timer_action: Option<String>,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.update_stage_control_live(
        alert_text,
        alert_active,
        timer_duration_sec,
        timer_action,
    )?;
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub async fn set_output_display(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
    display_id: String,
) -> Result<ProjectionSnapshot, String> {
    let (maybe_screen, mut snap) =
        state.update_legacy_role_display(ScreenRole::Main, None, Some(display_id), None)?;
    if let Some(screen) = maybe_screen {
        snap = apply_screen_runtime(&app, &state, &hub, &screen)?;
    }
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

pub(crate) fn ensure_output_open_if_auto(
    app: &AppHandle,
    state: &AppState,
    snap: ProjectionSnapshot,
) -> ProjectionSnapshot {
    if snap.auto_open_output_on_live && !snap.output_open {
        if let (Ok((Some(screen), _)), Some(hub)) = (
            state.update_legacy_role_display(ScreenRole::Main, Some(true), None, None),
            app.try_state::<WebServerHub>(),
        ) {
            if let Ok(updated) = apply_screen_runtime(app, state, &hub, &screen) {
                return updated;
            }
        }
    }
    snap
}

pub(crate) fn ensure_output_open_if_auto_live(
    app: &AppHandle,
    state: &AppState,
    live: LiveProjectionUpdate,
) -> LiveProjectionUpdate {
    if live.auto_open_output_on_live && !live.output_open {
        if let (Ok((Some(screen), _)), Some(hub)) = (
            state.update_legacy_role_display(ScreenRole::Main, Some(true), None, None),
            app.try_state::<WebServerHub>(),
        ) {
            if apply_screen_runtime(app, state, &hub, &screen).is_ok() {
                if let Ok(updated) = state.live_update() {
                    return updated;
                }
            }
        }
    }
    live
}

#[tauri::command]
pub async fn set_output_placement(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
    placement: OutputPlacement,
) -> Result<ProjectionSnapshot, String> {
    let _ = state.set_output_placement(placement)?;
    let (maybe_screen, mut snap) =
        state.update_legacy_role_display(ScreenRole::Main, None, None, Some(placement))?;
    if let Some(screen) = maybe_screen {
        snap = apply_screen_runtime(&app, &state, &hub, &screen)?;
    }
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn set_auto_open_output_on_live(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_auto_open_output_on_live(enabled)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}
