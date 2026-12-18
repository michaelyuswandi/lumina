use tauri::{AppHandle, State};

use crate::state::models::Slide;
use crate::state::{AppState, ProjectionSnapshot, SongStyleOverride};

use super::emit_snapshot;

#[tauri::command]
pub fn upsert_song(
    app: AppHandle,
    state: State<'_, AppState>,
    id: Option<String>,
    title: String,
    author: String,
    raw_lyrics: String,
    slides: Option<Vec<Slide>>,
    template_id: Option<String>,
    style_override: Option<SongStyleOverride>,
    background_media_id: Option<Option<String>>,
    background_preset: Option<String>,
    apply_to_live: Option<bool>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.upsert_song_full(
        id,
        title,
        author,
        raw_lyrics,
        slides,
        template_id,
        style_override,
        background_media_id,
        background_preset,
        apply_to_live.unwrap_or(false),
    )?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn duplicate_song(
    app: AppHandle,
    state: State<'_, AppState>,
    item_id: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.duplicate_song(item_id)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn search_songs(state: State<'_, AppState>, query: String) -> Result<Vec<String>, String> {
    state.search_songs(&query)
}

#[tauri::command]
pub fn delete_song(
    app: AppHandle,
    state: State<'_, AppState>,
    item_id: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.delete_song(item_id)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn delete_songs_many(
    app: AppHandle,
    state: State<'_, AppState>,
    item_ids: Vec<String>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.delete_songs_many(item_ids)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}
