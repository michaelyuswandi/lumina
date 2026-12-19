use tauri::{AppHandle, State};

use crate::state::{
    AppState, EwScanReport, ImportConflictMode, ImportResult, ProjectionSnapshot, StorageStats,
};

use super::emit_snapshot;

#[tauri::command]
pub fn scan_ew_folder(
    state: State<'_, AppState>,
    folder_path: String,
) -> Result<EwScanReport, String> {
    state.scan_ew_folder(&folder_path)
}

#[tauri::command]
pub fn import_ew_folder(
    app: AppHandle,
    state: State<'_, AppState>,
    folder_path: String,
    mode: ImportConflictMode,
) -> Result<ImportResult, String> {
    let res = state.import_ew_with_mode(&folder_path, mode)?;
    emit_snapshot(&app, &res.snapshot)?;
    Ok(res)
}

#[tauri::command]
pub fn scan_openlp_db(
    state: State<'_, AppState>,
    db_path: String,
) -> Result<EwScanReport, String> {
    state.scan_openlp_db(&db_path)
}

#[tauri::command]
pub fn import_openlp_db(
    app: AppHandle,
    state: State<'_, AppState>,
    db_path: String,
    mode: ImportConflictMode,
) -> Result<ImportResult, String> {
    let res = state.import_openlp_with_mode(&db_path, mode)?;
    emit_snapshot(&app, &res.snapshot)?;
    Ok(res)
}

#[tauri::command]
pub fn import_song_files(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
    mode: ImportConflictMode,
) -> Result<ImportResult, String> {
    let res = state.import_song_files_with_mode(paths, mode)?;
    emit_snapshot(&app, &res.snapshot)?;
    Ok(res)
}

#[tauri::command]
pub fn import_txt_files(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
    mode: ImportConflictMode,
) -> Result<ImportResult, String> {
    let res = state.import_txt_with_mode(paths, mode)?;
    emit_snapshot(&app, &res.snapshot)?;
    Ok(res)
}

#[tauri::command]
pub fn get_storage_stats(state: State<'_, AppState>) -> Result<StorageStats, String> {
    state.storage_stats()
}

#[tauri::command]
pub fn backup_database(state: State<'_, AppState>, dest_path: String) -> Result<(), String> {
    state.backup_database(&dest_path)
}

#[tauri::command]
pub fn export_full_backup(
    state: State<'_, AppState>,
    dest_path: String,
) -> Result<crate::state::backup_ops::FullBackupReport, String> {
    state.export_full_backup(&dest_path)
}

#[tauri::command]
pub fn auto_backup_before_update(state: State<'_, AppState>) -> Result<String, String> {
    state.auto_backup_before_update()
}

#[tauri::command]
pub fn restore_database(
    app: AppHandle,
    state: State<'_, AppState>,
    src_path: String,
) -> Result<crate::state::backup_ops::RestoreDbReport, String> {
    let rep = state.restore_database(&src_path)?;
    emit_snapshot(&app, &rep.snapshot)?;
    Ok(rep)
}

#[tauri::command]
pub fn clear_sample_songs(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.clear_sample_songs()?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn clear_all_songs(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.clear_all_songs()?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn set_copy_media_on_import(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_copy_media_on_import(enabled)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsolidateResult {
    pub copied: usize,
    pub snapshot: ProjectionSnapshot,
}

#[tauri::command]
pub fn consolidate_external_media(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ConsolidateResult, String> {
    let (copied, snapshot) = state.consolidate_external_media()?;
    emit_snapshot(&app, &snapshot)?;
    Ok(ConsolidateResult { copied, snapshot })
}
