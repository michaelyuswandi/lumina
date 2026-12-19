use tauri::{AppHandle, State};

use crate::commands::emit_snapshot;
use crate::state::song_search::{ScheduleListMatchLine, SongMatchCandidate};
use crate::state::{AppState, ProjectionSnapshot};

#[tauri::command]
pub fn smart_search_items(
    state: State<'_, AppState>,
    query: String,
    limit: Option<usize>,
    scope: Option<String>,
) -> Result<Vec<SongMatchCandidate>, String> {
    state.smart_search_items(&query, limit.unwrap_or(14), scope.as_deref().unwrap_or("all"))
}

#[tauri::command]
pub fn match_schedule_list(
    state: State<'_, AppState>,
    raw_text: String,
    limit_per_line: Option<usize>,
) -> Result<Vec<ScheduleListMatchLine>, String> {
    state.match_schedule_list(&raw_text, limit_per_line.unwrap_or(5))
}

#[tauri::command]
pub fn add_many_to_schedule(
    app: AppHandle,
    state: State<'_, AppState>,
    item_ids: Vec<String>,
    index: Option<usize>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.add_many_to_schedule(item_ids, index)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}
