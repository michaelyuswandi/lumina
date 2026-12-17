use serde_json::{json, Value};
use tauri::{AppHandle, Manager};

use crate::commands::{broadcast_live_update, broadcast_snapshot};
use crate::luxora::models::LuxoraCue;
use crate::luxora::LuxoraHub;
use crate::state::models::{OverrideMode, TextAlignMode};
use crate::state::theme_models::BgFitMode;
use crate::state::AppState;

use super::notify_activity;
use super::tools::{req_str, str_arg};

fn require_live(allow_live_control: bool) -> Result<(), String> {
    if allow_live_control {
        Ok(())
    } else {
        Err("Live control is disabled. Enable 'Allow AI to control Live Output' in Settings > AI Agents (MCP).".into())
    }
}

pub(super) fn handle_select_preview(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let item_id = req_str(args, "itemId")?.to_string();
    let slide_idx = args.get("slideIndex").and_then(Value::as_u64).unwrap_or(0) as usize;
    let live = state.select_preview_item_live(item_id.clone(), slide_idx)?;
    broadcast_live_update(app, &live);
    notify_activity(app, format!("MCP: Previewed \"{item_id}\" (slide {})", live.preview_slide_index + 1));
    Ok(json!({
        "ok": true,
        "previewItemId": live.preview_item_id,
        "previewSlideIndex": live.preview_slide_index
    }))
}

pub(super) fn handle_update_theme(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let mut theme = state.snapshot()?.theme;
    if let Some(v) = args.get("fontSizePx").and_then(Value::as_u64) {
        theme.font_size_px = (v as u32).clamp(20, 120);
    }
    if let Some(v) = args.get("scrimOpacity").and_then(Value::as_f64) {
        theme.scrim_opacity = (v as f32).clamp(0.0, 0.95);
    }
    if let Some(v) = args.get("shadowStrength").and_then(Value::as_f64) {
        theme.shadow_strength = (v as f32).clamp(0.0, 1.0);
    }
    if let Some(align) = str_arg(args, "textAlign") {
        theme.text_align = match align {
            "top" => TextAlignMode::Top,
            "lower" => TextAlignMode::Lower,
            "center" => TextAlignMode::Center,
            other => return Err(format!("Unsupported textAlign: {other} (use top, center, or lower)")),
        };
    }
    if let Some(ff) = str_arg(args, "fontFamily") {
        theme.font_family = ff.to_string();
    }
    if let Some(v) = args.get("transitionMs").and_then(Value::as_u64) {
        theme.transition_ms = (v as u32).min(3000);
    }
    if let Some(v) = args.get("safeMarginPct").and_then(Value::as_u64) {
        theme.safe_margin_pct = (v as u32).min(25);
    }
    if let Some(fit) = str_arg(args, "bgFit") {
        theme.bg_fit = match fit {
            "cover" => BgFitMode::Cover,
            "contain" => BgFitMode::Contain,
            other => return Err(format!("Unsupported bgFit: {other} (use cover or contain)")),
        };
    }
    if let Some(v) = args.get("bgBlurPx").and_then(Value::as_u64) {
        theme.bg_blur_px = (v as u32).min(16);
    }
    if let Some(v) = args.get("bgPlaybackRate").and_then(Value::as_f64) {
        theme.bg_playback_rate = (v as f32).clamp(0.25, 2.0);
    }
    let live = state.update_theme_live(theme, true)?;
    broadcast_live_update(app, &live);
    notify_activity(app, "MCP: Updated Quick Display theme");
    Ok(json!({ "ok": true, "theme": live.theme }))
}

pub(super) fn handle_set_item_audio(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let item_id = req_str(args, "itemId")?.to_string();
    let media_id = str_arg(args, "mediaId").map(String::from);
    let snap = state.set_item_audio(item_id.clone(), media_id.clone())?;
    broadcast_snapshot(app, &snap);
    notify_activity(app, format!("MCP: Updated linked audio on \"{item_id}\""));
    Ok(json!({ "ok": true, "itemId": item_id, "audioMediaId": media_id }))
}

pub(super) fn handle_list_macros(state: &AppState) -> Result<Value, String> {
    let snap = state.snapshot()?;
    let macros: Vec<Value> = snap
        .action_macros
        .iter()
        .map(|m| {
            json!({
                "id": m.id,
                "name": m.name,
                "color": m.color,
                "icon": m.icon,
                "stepCount": m.steps.len()
            })
        })
        .collect();
    Ok(json!({ "count": macros.len(), "macros": macros }))
}

pub(super) fn handle_get_luxora_status(app: &AppHandle, state: &AppState) -> Result<Value, String> {
    let Some(hub) = app.try_state::<LuxoraHub>() else {
        return Err("Luxora hub unavailable".into());
    };
    let cfg = state.luxora_config();
    if cfg.enabled {
        hub.ensure_started(app, cfg);
    }
    serde_json::to_value(hub.status()).map_err(|e| e.to_string())
}

pub(super) fn handle_set_luxora_cue(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let key = req_str(args, "key")?.to_string();
    let clear = args.get("clear").and_then(Value::as_bool).unwrap_or(false);
    let cue: Option<LuxoraCue> = if clear {
        None
    } else {
        let raw = args
            .get("cue")
            .filter(|v| !v.is_null())
            .ok_or_else(|| "Missing required object: cue (or set clear=true)".to_string())?;
        Some(serde_json::from_value::<LuxoraCue>(raw.clone()).map_err(|e| format!("Invalid Luxora cue: {e}"))?)
    };
    let snap = state.set_luxora_cue(key.clone(), cue.clone())?;
    broadcast_snapshot(app, &snap);
    notify_activity(app, format!("MCP: Updated Luxora cue for \"{key}\""));
    Ok(json!({ "ok": true, "key": key, "cleared": cue.is_none() }))
}

pub(super) fn handle_control_stage(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
    allow_live_control: bool,
) -> Result<Value, String> {
    require_live(allow_live_control)?;
    let alert_text = args.get("alertText").and_then(Value::as_str).map(String::from);
    let alert_active = args.get("alertActive").and_then(Value::as_bool);
    let timer_duration_sec = args.get("timerDurationSec").and_then(Value::as_u64).map(|n| n as u32);
    let timer_action = str_arg(args, "timerAction").map(String::from);
    let live = state.update_stage_control_live(
        alert_text,
        alert_active,
        timer_duration_sec,
        timer_action,
    )?;
    broadcast_live_update(app, &live);
    notify_activity(app, "MCP: Updated Stage Monitor control");
    Ok(json!({ "ok": true, "stageControl": live.stage_control }))
}

pub(super) fn handle_control_audio(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
    allow_live_control: bool,
) -> Result<Value, String> {
    require_live(allow_live_control)?;
    let mut last_live = None;
    if let Some(q_action) = str_arg(args, "queueAction") {
        let media_id = str_arg(args, "mediaId").map(String::from);
        let idx = args.get("index").and_then(Value::as_u64).map(|n| n as usize);
        last_live = Some(state.manage_audio_queue_live(q_action.to_string(), media_id, idx)?);
    }
    let has_deck_args = args.get("trackId").is_some()
        || args.get("playing").is_some()
        || args.get("looping").is_some()
        || args.get("volume").is_some()
        || args.get("fadeOut").is_some()
        || args.get("seekSeconds").is_some();
    if has_deck_args {
        let track_id = match args.get("trackId") {
            None => None,
            Some(Value::Null) => Some(None),
            Some(Value::String(s)) => {
                let t = s.trim();
                Some(if t.is_empty() { None } else { Some(t.to_string()) })
            }
            Some(_) => return Err("Invalid trackId: expected string or null".into()),
        };
        let playing = args.get("playing").and_then(Value::as_bool);
        let looping = args.get("looping").and_then(Value::as_bool);
        let volume = args.get("volume").and_then(Value::as_f64).map(|v| v as f32);
        let fade_out = args.get("fadeOut").and_then(Value::as_bool).unwrap_or(false);
        let seek_seconds = args.get("seekSeconds").and_then(Value::as_f64);
        last_live = Some(state.update_audio_deck_live(
            track_id, playing, looping, volume, fade_out, seek_seconds,
        )?);
    }
    let live = last_live.ok_or_else(|| "Provide at least one audio control or queueAction field".to_string())?;
    broadcast_live_update(app, &live);
    notify_activity(app, "MCP: Controlled Audio Deck");
    Ok(json!({ "ok": true, "audioDeck": live.audio_deck }))
}

pub(super) fn handle_control_video(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
    allow_live_control: bool,
) -> Result<Value, String> {
    require_live(allow_live_control)?;
    let playing = args.get("playing").and_then(Value::as_bool);
    let looping = args.get("looping").and_then(Value::as_bool);
    let muted = args.get("muted").and_then(Value::as_bool);
    let volume = args.get("volume").and_then(Value::as_f64).map(|v| v as f32);
    let seek_seconds = args.get("seekSeconds").and_then(Value::as_f64);
    let playback_rate = args.get("playbackRate").and_then(Value::as_f64).map(|v| v as f32);
    let live = state.update_video_transport_live(
        playing, looping, muted, volume, seek_seconds, playback_rate,
    )?;
    broadcast_live_update(app, &live);
    notify_activity(app, "MCP: Controlled Video transport");
    Ok(json!({ "ok": true, "videoTransport": live.video_transport }))
}

pub(super) fn handle_trigger_luxora_cue(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
    allow_live_control: bool,
) -> Result<Value, String> {
    require_live(allow_live_control)?;
    let Some(hub) = app.try_state::<LuxoraHub>() else {
        return Err("Luxora hub unavailable".into());
    };
    let cfg = state.luxora_config();
    if !cfg.enabled {
        return Err("Luxora sync is disabled in Settings".into());
    }
    let cue: LuxoraCue = serde_json::from_value(args.clone())
        .map_err(|e| format!("Invalid Luxora cue parameters: {e}"))?;
    hub.trigger_cue(app, &cfg, cue.clone());
    notify_activity(app, format!("MCP: Triggered Luxora cue ({:?})", cue.action));
    Ok(json!({ "ok": true, "cue": cue }))
}

pub(super) fn handle_execute_macro(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
    allow_live_control: bool,
) -> Result<Value, String> {
    require_live(allow_live_control)?;
    let macro_id = req_str(args, "macroId")?.to_string();
    let (snap, luxora_cues) = state.execute_action_macro_with_luxora(&macro_id)?;
    if snap.override_mode == OverrideMode::Blackout && luxora_cues.is_empty() {
        crate::commands::luxora::trigger_for_override(app, state, OverrideMode::Blackout);
    }
    crate::commands::luxora::trigger_macro_cues(app, state, luxora_cues);
    broadcast_snapshot(app, &snap);
    notify_activity(app, format!("MCP: Executed Action Pad macro \"{macro_id}\""));
    Ok(json!({ "ok": true, "macroId": macro_id, "overrideMode": snap.override_mode }))
}
