use tauri::{AppHandle, State};

use crate::state::prop_models::{PropItem, PropRouting};
use crate::state::{AppState, ProjectionSnapshot};

#[tauri::command]
pub fn upsert_prop(
    app: AppHandle,
    state: State<AppState>,
    prop: PropItem,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.upsert_prop(prop)?;
    super::emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn delete_prop(
    app: AppHandle,
    state: State<AppState>,
    prop_id: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.delete_prop(&prop_id)?;
    super::emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn delete_props_many(
    app: AppHandle,
    state: State<AppState>,
    prop_ids: Vec<String>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.delete_props_many(prop_ids)?;
    super::emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn duplicate_prop(
    app: AppHandle,
    state: State<AppState>,
    prop_id: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.duplicate_prop(&prop_id)?;
    super::emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn toggle_prop(
    app: AppHandle,
    state: State<AppState>,
    prop_id: String,
    active: Option<bool>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.toggle_prop(&prop_id, active)?;
    super::emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn clear_all_props(
    app: AppHandle,
    state: State<AppState>,
    group_filter: Option<String>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.clear_all_props(group_filter)?;
    super::emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn update_prop_routing(
    app: AppHandle,
    state: State<AppState>,
    prop_id: String,
    routing: PropRouting,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.update_prop_routing(&prop_id, routing)?;
    super::emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn reorder_props(
    app: AppHandle,
    state: State<AppState>,
    ordered_ids: Vec<String>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.reorder_props(ordered_ids)?;
    super::emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn set_schedule_prop_cues(
    app: AppHandle,
    state: State<AppState>,
    entry_id: String,
    cues: Vec<crate::state::models::SchedulePropCue>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_schedule_prop_cues(entry_id, cues)?;
    super::emit_snapshot(&app, &snap)?;
    Ok(snap)
}
