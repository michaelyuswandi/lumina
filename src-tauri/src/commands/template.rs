use tauri::{AppHandle, State};

use crate::state::{AppState, PresentationTemplate, ProjectionSnapshot};

use super::emit_snapshot;

#[tauri::command]
pub fn upsert_template(
    app: AppHandle,
    state: State<'_, AppState>,
    template: PresentationTemplate,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.upsert_template(template)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn delete_template(
    app: AppHandle,
    state: State<'_, AppState>,
    template_id: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.delete_template(template_id)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn delete_templates_many(
    app: AppHandle,
    state: State<'_, AppState>,
    template_ids: Vec<String>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.delete_templates_many(template_ids)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn set_active_template(
    app: AppHandle,
    state: State<'_, AppState>,
    template_id: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_active_template(template_id)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn apply_template_to_item(
    app: AppHandle,
    state: State<'_, AppState>,
    template_id: Option<String>,
    item_id: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.apply_template_to_item(template_id, item_id)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn toggle_favorite(
    app: AppHandle,
    state: State<'_, AppState>,
    item_id: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.toggle_favorite(item_id)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn set_item_collections(
    app: AppHandle,
    state: State<'_, AppState>,
    item_id: String,
    collections: Vec<String>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_item_collections(item_id, collections)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn create_collection(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.create_collection(name)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn delete_collection(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.delete_collection(name)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}
