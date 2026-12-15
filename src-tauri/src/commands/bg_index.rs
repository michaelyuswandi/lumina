use tauri::{AppHandle, State};

use crate::state::{
    AppState, AutoMatchReport, MediaIndexTag, ProjectionSnapshot, SongIndexTag, WorshipTempo,
};

use super::emit_snapshot;

#[tauri::command]
pub fn save_media_index_tags(
    app: AppHandle,
    state: State<'_, AppState>,
    entries: Vec<(String, MediaIndexTag)>,
    apply_groups: bool,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.save_media_index_tags(entries, apply_groups)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn save_song_index_tags(
    app: AppHandle,
    state: State<'_, AppState>,
    entries: Vec<(String, SongIndexTag)>,
    apply_groups: bool,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.save_song_index_tags(entries, apply_groups)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn set_song_tempo(
    app: AppHandle,
    state: State<'_, AppState>,
    item_id: String,
    tempo: WorshipTempo,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_song_tempo(item_id, tempo)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn auto_match_schedule_backgrounds(
    app: AppHandle,
    state: State<'_, AppState>,
    overwrite_existing: bool,
    allow_shader_fallback: bool,
) -> Result<AutoMatchReport, String> {
    let report = state.auto_match_schedule_backgrounds(overwrite_existing, allow_shader_fallback)?;
    emit_snapshot(&app, &report.snapshot)?;
    Ok(report)
}
