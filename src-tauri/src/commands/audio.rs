use std::path::Path;
use tauri::ipc::Response;
use tauri::{AppHandle, State};

use crate::state::audio_models::{AudioEndMode, AudioTrackMeta};
use crate::state::{AppState, LiveProjectionUpdate, MediaKind, ProjectionSnapshot};

use super::{emit_live_update, emit_snapshot};

const MAX_WAVEFORM_BYTES: u64 = 100 * 1024 * 1024;

#[tauri::command]
pub fn read_audio_bytes(state: State<'_, AppState>, media_id: String) -> Result<Response, String> {
    let asset = state
        .find_media(&media_id)?
        .ok_or_else(|| format!("Unknown media id: {media_id}"))?;
    if !matches!(
        asset.kind,
        MediaKind::Audio | MediaKind::BgVideo | MediaKind::ClipVideo
    ) && !asset.mime.starts_with("audio/")
        && !asset.mime.starts_with("video/")
    {
        return Err("Only audio or video assets are supported".into());
    }
    let p = Path::new(&asset.path);
    let meta = std::fs::metadata(p).map_err(|e| format!("Cannot read media: {e}"))?;
    if meta.len() > MAX_WAVEFORM_BYTES {
        return Err("Media exceeds 100 MB waveform limit".into());
    }
    let bytes = std::fs::read(p).map_err(|e| format!("Failed reading media: {e}"))?;
    Ok(Response::new(bytes))
}

#[tauri::command]
pub fn reorder_audio_queue(
    app: AppHandle,
    state: State<'_, AppState>,
    from_index: usize,
    to_index: usize,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.reorder_audio_queue_live(from_index, to_index)?;
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub fn shuffle_audio_queue(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.shuffle_audio_queue_live()?;
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub fn set_audio_deck_prefs(
    app: AppHandle,
    state: State<'_, AppState>,
    end_mode: Option<AudioEndMode>,
    crossfade_ms: Option<u32>,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.set_audio_deck_prefs_live(end_mode, crossfade_ms)?;
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub fn save_audio_playlist(
    app: AppHandle,
    state: State<'_, AppState>,
    id: Option<String>,
    name: String,
    track_ids: Vec<String>,
    fade_ms: Option<u32>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.save_audio_playlist(id, name, track_ids, fade_ms)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn load_audio_playlist(
    app: AppHandle,
    state: State<'_, AppState>,
    playlist_id: String,
    auto_play: Option<bool>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.load_audio_playlist(playlist_id, auto_play.unwrap_or(false))?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn delete_audio_playlist(
    app: AppHandle,
    state: State<'_, AppState>,
    playlist_id: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.delete_audio_playlist(playlist_id)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn set_audio_track_meta(
    app: AppHandle,
    state: State<'_, AppState>,
    media_id: String,
    meta: AudioTrackMeta,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.set_audio_track_meta(media_id, meta)?;
    emit_live_update(&app, &live)?;
    Ok(live)
}
