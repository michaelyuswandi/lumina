use std::path::Path;
use tauri::ipc::Response;
use tauri::{AppHandle, State};

use crate::state::{AppState, ProjectionSnapshot};

use super::emit_snapshot;

const MAX_PDF_BYTES: u64 = 150 * 1024 * 1024;

#[tauri::command]
pub fn read_pdf_bytes(path: String) -> Result<Response, String> {
    let p = Path::new(&path);
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    if ext != "pdf" {
        return Err("Only .pdf files are supported".into());
    }
    let meta = std::fs::metadata(p).map_err(|e| format!("Cannot read PDF: {e}"))?;
    if meta.len() > MAX_PDF_BYTES {
        return Err("PDF exceeds 150 MB limit".into());
    }
    let bytes = std::fs::read(p).map_err(|e| format!("Failed reading PDF: {e}"))?;
    Ok(Response::new(bytes))
}

#[tauri::command]
pub fn begin_ephemeral_deck(state: State<'_, AppState>) -> Result<String, String> {
    state.begin_ephemeral_deck()
}

#[tauri::command]
pub fn save_ephemeral_slide(
    state: State<'_, AppState>,
    deck_id: String,
    slide_index: usize,
    jpeg_bytes: Vec<u8>,
) -> Result<String, String> {
    state.save_ephemeral_slide(&deck_id, slide_index, &jpeg_bytes)
}

#[tauri::command]
pub fn commit_ephemeral_deck(
    app: AppHandle,
    state: State<'_, AppState>,
    deck_id: String,
    title: String,
    slide_media_ids: Vec<String>,
    index: Option<usize>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.commit_ephemeral_deck(deck_id, title, slide_media_ids, index)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn cancel_ephemeral_deck(state: State<'_, AppState>, deck_id: String) {
    state.cancel_ephemeral_deck(&deck_id);
}

#[tauri::command]
pub fn add_ephemeral_media_to_schedule(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
    kind: String,
    index: Option<usize>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.add_ephemeral_media_to_schedule(paths, kind, index)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn clear_ephemeral_cache(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.clear_ephemeral_cache()?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}
