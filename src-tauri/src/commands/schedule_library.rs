use tauri::{AppHandle, State};

use crate::state::schedule_library_ops::{ActiveScheduleMeta, ScheduleLibraryState, ScheduleLoadResult};
use crate::state::AppState;

use super::emit_snapshot;

#[tauri::command]
pub fn get_schedule_library(state: State<'_, AppState>) -> Result<ScheduleLibraryState, String> {
    state.get_schedule_library()
}

#[tauri::command]
pub fn set_active_schedule_file_path(
    state: State<'_, AppState>,
    file_path: Option<String>,
) -> Result<ActiveScheduleMeta, String> {
    state.set_active_schedule_file_path(file_path)
}

#[tauri::command]
pub fn save_schedule_to_library(
    state: State<'_, AppState>,
    id: Option<String>,
    name: String,
) -> Result<ScheduleLibraryState, String> {
    state.save_schedule_to_library(id, name)
}

#[tauri::command]
pub fn load_saved_schedule(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<ScheduleLoadResult, String> {
    let res = state.load_saved_schedule(&id)?;
    emit_snapshot(&app, &res.snapshot)?;
    Ok(res)
}

#[tauri::command]
pub fn rename_saved_schedule(
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<ScheduleLibraryState, String> {
    state.rename_saved_schedule(&id, name)
}

#[tauri::command]
pub fn duplicate_saved_schedule(
    state: State<'_, AppState>,
    id: String,
) -> Result<ScheduleLibraryState, String> {
    state.duplicate_saved_schedule(&id)
}

#[tauri::command]
pub fn delete_saved_schedule(
    state: State<'_, AppState>,
    id: String,
) -> Result<ScheduleLibraryState, String> {
    state.delete_saved_schedule(&id)
}

#[tauri::command]
pub fn new_blank_schedule(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ScheduleLoadResult, String> {
    let res = state.new_blank_schedule()?;
    emit_snapshot(&app, &res.snapshot)?;
    Ok(res)
}
