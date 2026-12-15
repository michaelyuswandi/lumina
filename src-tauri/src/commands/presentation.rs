use tauri::{AppHandle, State};

use crate::state::{
    AppState, PresentationItem, ProjectionSnapshot, TransitionConfig, TransitionSpec,
};

use super::emit_snapshot;

#[tauri::command]
pub async fn upsert_presentation_deck(
    app: AppHandle,
    state: State<'_, AppState>,
    item: PresentationItem,
    add_to_schedule: bool,
    apply_to_live: bool,
) -> Result<ProjectionSnapshot, String> {
    let mut snap = state.upsert_presentation_deck(item, add_to_schedule, apply_to_live)?;
    if apply_to_live {
        snap = crate::commands::display::ensure_output_open_if_auto(&app, &state, snap);
    }
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn update_deck_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    item_id: String,
    send_to_stream: Option<bool>,
    loop_enabled: Option<bool>,
    loop_interval_sec: Option<u32>,
    transition: Option<Option<TransitionSpec>>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.update_deck_settings(
        item_id,
        send_to_stream,
        loop_enabled,
        loop_interval_sec,
        transition,
    )?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn toggle_slide_stream(
    app: AppHandle,
    state: State<'_, AppState>,
    item_id: String,
    slide_index: usize,
    send_to_stream: Option<bool>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.toggle_slide_stream(item_id, slide_index, send_to_stream)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn set_slide_transitions(
    app: AppHandle,
    state: State<'_, AppState>,
    item_id: String,
    slide_index: usize,
    transition_in: Option<Option<TransitionSpec>>,
    transition_out: Option<Option<TransitionSpec>>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_slide_transitions(item_id, slide_index, transition_in, transition_out)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn update_transitions_config(
    app: AppHandle,
    state: State<'_, AppState>,
    config: TransitionConfig,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.update_transitions_config(config)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn create_presentation_from_media(
    app: AppHandle,
    state: State<'_, AppState>,
    title: String,
    media_ids: Vec<String>,
    add_to_schedule: bool,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.create_presentation_from_media(title, media_ids, add_to_schedule)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn save_pdf_deck_to_library(
    app: AppHandle,
    state: State<'_, AppState>,
    deck_id: String,
    title: String,
    slide_media_ids: Vec<String>,
    add_to_schedule: bool,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.save_pdf_deck_to_library(deck_id, title, slide_media_ids, add_to_schedule)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn import_pptx_deck(
    app: AppHandle,
    state: State<'_, AppState>,
    file_path: String,
    add_to_schedule: bool,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.import_pptx_deck(file_path, add_to_schedule)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub async fn import_keynote_deck(
    app: AppHandle,
    file_path: String,
    add_to_schedule: bool,
) -> Result<ProjectionSnapshot, String> {
    use tauri::Manager;
    let app_for_task = app.clone();
    let snap = tauri::async_runtime::spawn_blocking(move || {
        app_for_task
            .state::<AppState>()
            .import_keynote_deck(file_path, add_to_schedule)
    })
    .await
    .map_err(|e| format!("Keynote import task failed: {e}"))??;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn import_deck_media_files(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
    add_to_schedule: bool,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.import_deck_media_files(paths, add_to_schedule)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub async fn import_motion_lyric_pack(
    app: AppHandle,
    title: String,
    paths: Vec<String>,
    blend_mode: String,
    auto_transcode_alpha: bool,
    add_to_schedule: bool,
) -> Result<ProjectionSnapshot, String> {
    use tauri::Manager;
    let app_for_task = app.clone();
    let snap = tauri::async_runtime::spawn_blocking(move || {
        app_for_task.state::<AppState>().import_motion_lyric_pack(
            title,
            paths,
            blend_mode,
            auto_transcode_alpha,
            add_to_schedule,
        )
    })
    .await
    .map_err(|e| format!("Motion lyric import task failed: {e}"))??;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn update_slide_foreground(
    app: AppHandle,
    state: State<'_, AppState>,
    item_id: String,
    slide_index: usize,
    foreground_media_id: Option<String>,
    foreground_blend_mode: Option<String>,
    foreground_loop: Option<bool>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.update_slide_foreground(
        item_id,
        slide_index,
        foreground_media_id,
        foreground_blend_mode,
        foreground_loop,
    )?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}
