use tauri::{AppHandle, State};

use crate::state::{AppState, LiveProjectionUpdate, ProjectionSnapshot};
use crate::web::WebServerHub;

use super::{emit_live_update, emit_snapshot};

#[tauri::command]
pub fn create_html_slide_deck(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, WebServerHub>,
    name: String,
    source: String,
    add_to_schedule: Option<bool>,
    browser_window: Option<bool>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.create_html_slide_deck(
        name,
        source,
        add_to_schedule.unwrap_or(true),
        browser_window.unwrap_or(false),
    )?;
    hub.sync_for_state(&app, &state);
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn control_live_html(
    app: AppHandle,
    state: State<'_, AppState>,
    action: String,
    slide_index: Option<usize>,
    x_pct: Option<f32>,
    y_pct: Option<f32>,
    key: Option<String>,
    url: Option<String>,
    browser_window: Option<bool>,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.control_live_html_live(
        action,
        slide_index,
        x_pct,
        y_pct,
        key,
        url,
        browser_window,
    )?;
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub fn report_html_deck_meta(
    app: AppHandle,
    state: State<'_, AppState>,
    media_id: String,
    total_slides: usize,
    current_slide: usize,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.report_html_deck_meta_live(media_id, total_slides, current_slide)?;
    emit_live_update(&app, &live)?;
    Ok(live)
}
