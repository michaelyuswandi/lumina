use tauri::ipc::{InvokeBody, Request};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::state::models::CustomBackground;
use crate::state::{AppState, LiveProjectionUpdate, MediaKind, ProjectionSnapshot};

use super::{emit_live_update, emit_snapshot};

#[tauri::command]
pub async fn import_media_files(
    app: AppHandle,
    paths: Vec<String>,
    kind: Option<MediaKind>,
) -> Result<ProjectionSnapshot, String> {
    let app_for_task = app.clone();
    let snap = tauri::async_runtime::spawn_blocking(move || {
        app_for_task.state::<AppState>().import_media_paths(paths, kind)
    })
    .await
    .map_err(|e| format!("Import task failed: {e}"))??;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn add_live_input(app: AppHandle, state: State<'_, AppState>, hub: State<'_, crate::web::WebServerHub>, name: String, path: String, mime: String) -> Result<ProjectionSnapshot, String> {
    let snap = state.add_live_input(name, path, mime)?;
    hub.sync_for_state(&app, &state);
    let snap = state.snapshot().unwrap_or(snap);
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub async fn project_media_clip(app: AppHandle, state: State<'_, AppState>, media_id: String, target: String, index: Option<usize>) -> Result<ProjectionSnapshot, String> {
    let is_live = target == "live";
    let mut snap = state.project_media_clip(media_id, target, index)?;
    if is_live {
        snap = crate::commands::display::ensure_output_open_if_auto(&app, &state, snap);
        crate::commands::luxora::trigger_for_go_live(&app, &state);
    }
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn toggle_media_favorite(
    app: AppHandle,
    state: State<'_, AppState>,
    media_id: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.toggle_media_favorite(media_id)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn set_media_collections(
    app: AppHandle,
    state: State<'_, AppState>,
    media_id: String,
    collections: Vec<String>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_media_collections(media_id, collections)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn create_media_collection(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.create_media_collection(name)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn delete_media_collection(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.delete_media_collection(name)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn save_media_thumbnail(
    app: AppHandle,
    state: State<'_, AppState>,
    req: Request<'_>,
) -> Result<(), String> {
    let media_id = req
        .headers()
        .get("x-media-id")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| "Missing x-media-id header".to_string())?
        .to_string();
    let InvokeBody::Raw(bytes) = req.body() else {
        return Err("Expected raw JPEG binary payload".into());
    };
    state.save_media_thumbnail(&media_id, bytes)?;
    let _ = app.emit("media:thumbnail-ready", &media_id);
    Ok(())
}

#[tauri::command]
pub fn create_image_deck(
    app: AppHandle,
    state: State<'_, AppState>,
    title: String,
    media_ids: Vec<String>,
    add_to_schedule: Option<bool>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.create_image_deck(title, media_ids, add_to_schedule.unwrap_or(true))?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn remove_media(
    app: AppHandle,
    state: State<'_, AppState>,
    media_id: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.remove_media(media_id)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn remove_media_many(app: AppHandle, state: State<'_, AppState>, media_ids: Vec<String>) -> Result<ProjectionSnapshot, String> {
    let snap = state.remove_media_many(media_ids)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn set_background_media(
    app: AppHandle,
    state: State<'_, AppState>,
    media_id: Option<String>,
    item_id: Option<String>,
    slide_index: Option<usize>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_background_media(media_id, item_id, slide_index)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn set_background_preset(app: AppHandle, state: State<'_, AppState>, preset: Option<String>, item_id: Option<String>, slide_index: Option<usize>) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_background_preset(preset, item_id, slide_index)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn upsert_custom_background(app: AppHandle, state: State<'_, AppState>, background: CustomBackground) -> Result<ProjectionSnapshot, String> {
    let snap = state.upsert_custom_background(background)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn delete_custom_background(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<ProjectionSnapshot, String> {
    let snap = state.delete_custom_background(id)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn delete_custom_backgrounds_many(app: AppHandle, state: State<'_, AppState>, ids: Vec<String>) -> Result<ProjectionSnapshot, String> {
    let snap = state.delete_custom_backgrounds_many(ids)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn control_video(
    app: AppHandle,
    state: State<'_, AppState>,
    playing: Option<bool>,
    looping: Option<bool>,
    muted: Option<bool>,
    volume: Option<f32>,
    seek_seconds: Option<f64>,
    playback_rate: Option<f32>,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.update_video_transport_live(
        playing,
        looping,
        muted,
        volume,
        seek_seconds,
        playback_rate,
    )?;
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub fn report_video_progress(
    app: AppHandle,
    state: State<'_, AppState>,
    position_seconds: f64,
    duration_seconds: f64,
) -> Result<(), String> {
    if let Some(live) = state.report_video_progress_live(position_seconds, duration_seconds)? {
        emit_live_update(&app, &live)?;
    }
    Ok(())
}

#[tauri::command]
pub fn control_audio(
    app: AppHandle,
    state: State<'_, AppState>,
    track_id: Option<Option<String>>,
    playing: Option<bool>,
    looping: Option<bool>,
    volume: Option<f32>,
    trigger_fade_out: Option<bool>,
    seek_seconds: Option<f64>,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.update_audio_deck_live(
        track_id,
        playing,
        looping,
        volume,
        trigger_fade_out.unwrap_or(false),
        seek_seconds,
    )?;
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub fn set_logo_media(
    app: AppHandle,
    state: State<'_, AppState>,
    path: Option<String>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_logo_media_path(path)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn manage_audio_queue(
    app: AppHandle,
    state: State<'_, AppState>,
    action: String,
    media_id: Option<String>,
    index: Option<usize>,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.manage_audio_queue_live(action, media_id, index)?;
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub fn add_audio_files_to_deck(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
    auto_play: Option<bool>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.add_audio_files_to_deck(paths, auto_play.unwrap_or(true))?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn set_item_audio(
    app: AppHandle,
    state: State<'_, AppState>,
    item_id: String,
    audio_media_id: Option<String>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.set_item_audio(item_id, audio_media_id)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}
