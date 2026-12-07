use tauri::{AppHandle, State};

use crate::bible::books::{BibleBookInfo, BibleStatus, BibleVerse};
use crate::state::{AppState, ProjectionSnapshot};

use super::emit_snapshot;

#[tauri::command]
pub fn get_bible_status(state: State<'_, AppState>) -> Result<BibleStatus, String> {
    state.bible_status()
}

#[tauri::command]
pub fn list_bible_books(
    state: State<'_, AppState>,
    version: Option<String>,
) -> Result<Vec<BibleBookInfo>, String> {
    state.list_bible_books(version)
}

#[tauri::command]
pub fn search_bible(
    state: State<'_, AppState>,
    query: String,
    version: Option<String>,
    book: Option<String>,
    chapter: Option<u32>,
    verse_start: Option<u32>,
    verse_end: Option<u32>,
) -> Result<Vec<BibleVerse>, String> {
    state.search_bible(query, version, book, chapter, verse_start, verse_end)
}

#[tauri::command]
pub fn import_bible_file(
    state: State<'_, AppState>,
    path: String,
    version: String,
) -> Result<BibleStatus, String> {
    state.import_bible_file(path, version)
}

#[tauri::command]
pub async fn project_bible_verses(
    app: AppHandle,
    state: State<'_, AppState>,
    verses: Vec<BibleVerse>,
    action: String,
    index: Option<usize>,
) -> Result<ProjectionSnapshot, String> {
    let is_live = action == "live";
    let mut snap = state.project_bible_verses(verses, action, index)?;
    if is_live {
        snap = crate::commands::display::ensure_output_open_if_auto(&app, &state, snap);
    }
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}
