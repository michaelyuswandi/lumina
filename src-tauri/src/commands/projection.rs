use tauri::{AppHandle, State};

use crate::state::{
    ActionMacro, AppState, BundleExportReport, BundleImportReport, LiveProjectionUpdate,
    OverrideMode, ProjectionSnapshot, SlideTheme,
};

use super::{emit_live_update, emit_snapshot};

#[tauri::command]
pub fn get_snapshot(state: State<'_, AppState>) -> Result<ProjectionSnapshot, String> {
    state.snapshot()
}

#[tauri::command]
pub fn select_preview_item(
    app: AppHandle,
    state: State<'_, AppState>,
    item_id: String,
    slide_index: usize,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.select_preview_item_live(item_id, slide_index)?;
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub async fn go_live(
    app: AppHandle,
    state: State<'_, AppState>,
    item_id: Option<String>,
    slide_index: Option<usize>,
    seek_seconds: Option<f64>,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.go_live_live_at(item_id, slide_index, seek_seconds)?;
    if let Some(al) = tauri::Manager::try_state::<crate::auto_lyrics::AutoLyricsHub>(&app) {
        al.notify_manual_override();
    }
    let live = crate::commands::display::ensure_output_open_if_auto_live(&app, &state, live);
    crate::commands::luxora::trigger_for_go_live(&app, &state);
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub fn step_live_slide(
    app: AppHandle,
    state: State<'_, AppState>,
    delta: isize,
    wrap: Option<bool>,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.step_live_wrapped_live(delta, wrap.unwrap_or(false))?;
    if let Some(al) = tauri::Manager::try_state::<crate::auto_lyrics::AutoLyricsHub>(&app) {
        al.notify_manual_override();
    }
    crate::commands::luxora::trigger_for_slide_step(&app, &state);
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub async fn set_override_mode(
    app: AppHandle,
    state: State<'_, AppState>,
    mode: OverrideMode,
) -> Result<LiveProjectionUpdate, String> {
    let mut live = state.set_override_live(mode)?;
    if mode == OverrideMode::Live {
        live = crate::commands::display::ensure_output_open_if_auto_live(&app, &state, live);
    }
    crate::commands::luxora::trigger_for_override(&app, &state, mode);
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub async fn set_text_cleared(
    app: AppHandle,
    state: State<'_, AppState>,
    cleared: bool,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.set_text_cleared_live(cleared)?;
    crate::commands::luxora::trigger_for_override(&app, &state, live.override_mode);
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub fn update_theme(
    app: AppHandle,
    state: State<'_, AppState>,
    theme: SlideTheme,
    persist: Option<bool>,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.update_theme_live(theme, persist.unwrap_or(true))?;
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub fn add_to_schedule(
    app: AppHandle,
    state: State<'_, AppState>,
    item_id: String,
    index: Option<usize>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.add_to_schedule_at(item_id, index)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn reorder_schedule(
    app: AppHandle,
    state: State<'_, AppState>,
    entry_id: String,
    target_index: usize,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.reorder_schedule(entry_id, target_index)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn remove_from_schedule(
    app: AppHandle,
    state: State<'_, AppState>,
    entry_id: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.remove_from_schedule(entry_id)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn move_schedule_item(
    app: AppHandle,
    state: State<'_, AppState>,
    entry_id: String,
    delta: isize,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.move_schedule_item(entry_id, delta)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn jump_live_section(
    app: AppHandle,
    state: State<'_, AppState>,
    prefix: String,
) -> Result<LiveProjectionUpdate, String> {
    let live = state.jump_live_section_live(&prefix)?;
    if let Some(al) = tauri::Manager::try_state::<crate::auto_lyrics::AutoLyricsHub>(&app) {
        al.notify_manual_override();
    }
    crate::commands::luxora::trigger_for_slide_step(&app, &state);
    emit_live_update(&app, &live)?;
    Ok(live)
}

#[tauri::command]
pub fn clear_schedule(
    app: AppHandle,
    state: State<'_, AppState>,
    keep_sections: Option<bool>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.clear_schedule_mode(keep_sections.unwrap_or(false))?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn save_schedule_file(state: State<'_, AppState>, file_path: String) -> Result<(), String> {
    state.save_schedule_to_file(&file_path)
}

#[tauri::command]
pub fn load_schedule_file(
    app: AppHandle,
    state: State<'_, AppState>,
    file_path: String,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.load_schedule_from_file(&file_path)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn export_service_bundle(
    state: State<'_, AppState>,
    file_path: String,
) -> Result<BundleExportReport, String> {
    state.export_service_bundle(&file_path)
}

#[tauri::command]
pub fn import_service_bundle(
    app: AppHandle,
    state: State<'_, AppState>,
    file_path: String,
) -> Result<BundleImportReport, String> {
    let report = state.import_service_bundle(&file_path)?;
    emit_snapshot(&app, &report.snapshot)?;
    Ok(report)
}

#[tauri::command]
pub fn add_schedule_section(
    app: AppHandle,
    state: State<'_, AppState>,
    title: String,
    color: Option<String>,
    index: Option<usize>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.add_schedule_section(title, color, index)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn update_schedule_section(
    app: AppHandle,
    state: State<'_, AppState>,
    entry_id: String,
    title: String,
    color: Option<String>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.update_schedule_section(entry_id, title, color)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn execute_action_macro(
    app: AppHandle,
    state: State<'_, AppState>,
    macro_id: String,
) -> Result<ProjectionSnapshot, String> {
    let (mut snap, luxora_cues) = state.execute_action_macro_with_luxora(&macro_id)?;
    if snap.override_mode == OverrideMode::Live {
        snap = crate::commands::display::ensure_output_open_if_auto(&app, &state, snap);
    } else if snap.override_mode == OverrideMode::Blackout && luxora_cues.is_empty() {
        crate::commands::luxora::trigger_for_override(&app, &state, OverrideMode::Blackout);
    }
    crate::commands::luxora::trigger_macro_cues(&app, &state, luxora_cues);
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn save_action_macros(
    app: AppHandle,
    state: State<'_, AppState>,
    macros: Vec<ActionMacro>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.save_action_macros(macros)?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}

#[tauri::command]
pub fn reset_action_macros(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ProjectionSnapshot, String> {
    let snap = state.reset_action_macros()?;
    emit_snapshot(&app, &snap)?;
    Ok(snap)
}
