pub mod ai;
pub mod ai_agent;
mod ai_agent_context;
mod ai_agent_labels;
mod ai_agent_stream;
pub mod audio;
pub mod auto_lyrics;
mod auto_lyrics_support;
pub mod bg_index;
pub mod bible;
pub mod capture;
pub mod display;
pub mod ephemeral;
pub mod fonts;
pub mod html;
pub mod luxora;
pub mod mcp;
pub mod media;
pub mod presentation;
pub mod presentation_export;
pub mod projection;
pub mod props;
pub mod schedule_library;
pub mod schedule_search;
pub mod screens;
pub mod settings;
pub mod song;
pub mod template;

use tauri::{AppHandle, Emitter, Manager};

use crate::ndi::NdiHub;
use crate::state::{AppState, LiveProjectionUpdate, ProjectionSnapshot};
use crate::web::WebServerHub;

fn sync_ndi(app: &AppHandle) {
    if let (Some(ndi), Some(state)) = (app.try_state::<NdiHub>(), app.try_state::<AppState>()) {
        ndi.sync_for_state(&state);
    }
}

fn sync_browser_out(app: &AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        crate::web::browser_out::sync_browser_output(app, &state);
    }
}

pub fn broadcast_snapshot(app: &AppHandle, snap: &ProjectionSnapshot) {
    let _ = app.emit("projection:updated", snap);
    if let (Some(hub), Some(state)) = (app.try_state::<WebServerHub>(), app.try_state::<AppState>()) {
        if let Ok(lean) = state.output_snapshot() {
            hub.broadcast_snapshot(&lean);
        }
    }
    sync_ndi(app);
    sync_browser_out(app);
}

pub fn emit_snapshot(app: &AppHandle, snap: &ProjectionSnapshot) -> Result<(), String> {
    app.emit("projection:updated", snap).map_err(|e| e.to_string())?;
    if let (Some(hub), Some(state)) = (app.try_state::<WebServerHub>(), app.try_state::<AppState>()) {
        if let Ok(lean) = state.output_snapshot() {
            hub.broadcast_snapshot(&lean);
        }
    }
    sync_ndi(app);
    sync_browser_out(app);
    Ok(())
}

pub fn broadcast_live_update(app: &AppHandle, live: &LiveProjectionUpdate) {
    let _ = app.emit("projection:live-updated", live);
    if let Some(hub) = app.try_state::<WebServerHub>() {
        hub.broadcast_live(live);
    }
    sync_ndi(app);
    sync_browser_out(app);
}

pub fn emit_live_update(app: &AppHandle, live: &LiveProjectionUpdate) -> Result<(), String> {
    app.emit("projection:live-updated", live).map_err(|e| e.to_string())?;
    if let Some(hub) = app.try_state::<WebServerHub>() {
        hub.broadcast_live(live);
    }
    sync_ndi(app);
    sync_browser_out(app);
    Ok(())
}
