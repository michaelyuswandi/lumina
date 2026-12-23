use serde_json::{json, Value};
use tauri::{AppHandle, Manager};

use crate::commands::broadcast_snapshot;
use crate::display::list_displays;
use crate::state::fx_ops::merge_style_override;
use crate::state::models::{PresentationItem, Slide, SongStyleOverride, TransitionSpec};
use crate::state::AppState;

use super::{notify_activity, tools_bg, tools_extra, tools_fx, tools_luxora, tools_pkg2, tools_schedule, tools_show};

pub(super) fn str_arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

pub(super) fn req_str<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    str_arg(args, key).ok_or_else(|| format!("Missing required parameter: {key}"))
}

pub fn dispatch_tool(
    app: &AppHandle,
    name: &str,
    args: &Value,
    allow_live_control: bool,
) -> Result<Value, String> {
    let state = app
        .try_state::<AppState>()
        .ok_or_else(|| "Lumina AppState unavailable".to_string())?;

    match name {
        "list_songs" => {
            let q = str_arg(args, "query").unwrap_or("");
            let kind_f = str_arg(args, "kind");
            let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(40).min(150) as usize;
            state.mcp_list_items(q, kind_f, limit)
        }
        "get_song" => {
            let id = req_str(args, "itemId")?;
            let item = state.mcp_get_item(id)?;
            serde_json::to_value(&item).map_err(|e| e.to_string())
        }
        "upsert_song" => {
            let title = req_str(args, "title")?.to_string();
            let lyrics = req_str(args, "lyrics")?.to_string();
            let id = str_arg(args, "id").map(String::from);
            let author = str_arg(args, "author").unwrap_or("").to_string();
            let existing = id.as_ref().and_then(|eid| state.mcp_get_item(eid).ok());
            let tpl = str_arg(args, "templateId").map(String::from)
                .or_else(|| existing.as_ref().and_then(|i| i.template_id.clone()));
            let bg_preset = str_arg(args, "backgroundPreset").map(String::from);
            let style_ov: Option<SongStyleOverride> = match args.get("styleOverride") {
                Some(v) if !v.is_null() => Some(merge_style_override(
                    existing.as_ref().and_then(|i| i.style_override.clone()), v,
                )?),
                _ => existing.and_then(|i| i.style_override),
            };
            let mut snap = state.upsert_song_full(
                id, title.clone(), author, lyrics, None, tpl, style_ov, None, bg_preset, false,
            )?;
            let created_id = snap.preview_item_id.clone().unwrap_or_default();
            if args.get("addToSchedule").and_then(Value::as_bool).unwrap_or(false) && !created_id.is_empty() {
                snap = state.add_to_schedule_at(created_id.clone(), None)?;
            }
            broadcast_snapshot(app, &snap);
            notify_activity(app, format!("MCP: Saved song \"{title}\""));
            Ok(json!({ "ok": true, "itemId": created_id, "title": title }))
        }
        "upsert_presentation" => {
            let title = req_str(args, "title")?.to_string();
            let raw_slides = args.get("slides").and_then(Value::as_array)
                .ok_or_else(|| "Missing required array: slides".to_string())?;
            let deck_bg_preset = str_arg(args, "backgroundPreset").map(String::from);
            let deck_bg_media = str_arg(args, "backgroundMediaId").map(String::from);
            let apply_bg_all = args.get("applyBackgroundToAllSlides").and_then(Value::as_bool).unwrap_or(false);
            let mut slides: Vec<Slide> = Vec::with_capacity(raw_slides.len());
            for (i, s) in raw_slides.iter().enumerate() {
                let style_ov = match s.get("styleOverride").filter(|v| !v.is_null()) {
                    Some(v) => Some(merge_style_override(None, v)?),
                    None => None,
                };
                slides.push(Slide {
                    id: format!("s-{}", i + 1),
                    label: s.get("label").and_then(Value::as_str).unwrap_or(&format!("S{}", i + 1)).to_string(),
                    lines: s.get("lines").and_then(Value::as_str).unwrap_or("").to_string(),
                    elements: tools_pkg2::parse_slide_elements(s.get("elements"))?,
                    duration_sec: s.get("durationSec").and_then(Value::as_u64).map(|n| n as u32),
                    send_to_stream: s.get("sendToStream").and_then(Value::as_bool),
                    background_media_id: s.get("backgroundMediaId").and_then(Value::as_str).map(String::from),
                    background_preset: s.get("backgroundPreset").and_then(Value::as_str).map(String::from),
                    background_color: s.get("backgroundColor").and_then(Value::as_str).map(String::from),
                    scrim_opacity: s.get("scrimOpacity").and_then(Value::as_f64).map(|v| v.clamp(0.0, 0.85) as f32),
                    style_override: style_ov,
                    transition_in: tools_fx::parse_opt_transition(s.get("transitionIn"))?.flatten(),
                    transition_out: tools_fx::parse_opt_transition(s.get("transitionOut"))?.flatten(),
                    foreground_media_id: s.get("foregroundMediaId").and_then(Value::as_str).map(String::from),
                    foreground_blend_mode: s.get("foregroundBlendMode").and_then(Value::as_str).map(String::from),
                    foreground_loop: s.get("foregroundLoop").and_then(Value::as_bool),
                    ..Default::default()
                });
            }
            if apply_bg_all && !slides.is_empty() {
                let first_media = slides[0].background_media_id.clone().or_else(|| deck_bg_media.clone());
                let first_preset = slides[0].background_preset.clone().or_else(|| deck_bg_preset.clone());
                let first_color = slides[0].background_color.clone();
                let first_scrim = slides[0].scrim_opacity;
                for sl in &mut slides {
                    sl.background_media_id = first_media.clone();
                    sl.background_preset = first_preset.clone();
                    sl.background_color = first_color.clone();
                    sl.scrim_opacity = first_scrim;
                }
            }
            let style_ov = match args.get("styleOverride").filter(|v| !v.is_null()) {
                Some(v) => Some(merge_style_override(None, v)?),
                None => None,
            };
            let item_tx: Option<TransitionSpec> = tools_fx::parse_opt_transition(args.get("transition"))?.flatten();
            let item = PresentationItem {
                id: str_arg(args, "id").unwrap_or("").to_string(),
                title: title.clone(),
                kind: "presentation".into(),
                author: "AI Assistant".into(),
                template_id: str_arg(args, "templateId").map(String::from),
                style_override: style_ov,
                background_media_id: deck_bg_media,
                background_preset: deck_bg_preset.unwrap_or_else(|| "obsidian-gold".into()),
                send_to_stream: args.get("sendToStream").and_then(Value::as_bool).unwrap_or(true),
                loop_enabled: args.get("loopEnabled").and_then(Value::as_bool).unwrap_or(false),
                loop_interval_sec: args.get("loopIntervalSec").and_then(Value::as_u64).unwrap_or(8) as u32,
                transition: item_tx,
                slides,
                ..Default::default()
            };
            let add_sch = args.get("addToSchedule").and_then(Value::as_bool).unwrap_or(false);
            let snap = state.upsert_presentation_deck(item, add_sch, false)?;
            let item_id = snap.preview_item_id.clone().unwrap_or_default();
            broadcast_snapshot(app, &snap);
            notify_activity(app, format!("MCP: Saved deck \"{title}\""));
            Ok(json!({ "ok": true, "itemId": item_id, "title": title }))
        }
        "search_bible" => {
            let q = req_str(args, "query")?.to_string();
            let ver = str_arg(args, "version").map(String::from);
            let verses = state.search_bible(q, ver, None, None, None, None)?;
            Ok(json!({ "count": verses.len(), "verses": verses }))
        }
        "add_bible_to_schedule" => {
            let reference = req_str(args, "reference")?.to_string();
            let ver = str_arg(args, "version").map(String::from).or_else(|| Some("TB".into()));
            let idx = args.get("index").and_then(Value::as_u64).map(|n| n as usize);
            let verses = state.search_bible(reference.clone(), ver, None, None, None, None)?;
            if verses.is_empty() {
                return Err(format!("No Bible verses found for: {reference}"));
            }
            let snap = state.project_bible_verses(verses, "schedule".into(), idx)?;
            broadcast_snapshot(app, &snap);
            notify_activity(app, format!("MCP: Added Bible \"{reference}\" to schedule"));
            Ok(json!({ "ok": true, "reference": reference, "scheduleLength": snap.schedule.len() }))
        }
        "get_schedule" => state.mcp_get_schedule(),
        "get_live_status" => state.mcp_get_live_status(),
        "add_schedule_section" => {
            let title = req_str(args, "title")?.to_string();
            let color = str_arg(args, "color").map(String::from);
            let idx = args.get("index").and_then(Value::as_u64).map(|n| n as usize);
            let snap = state.add_schedule_section(title.clone(), color, idx)?;
            broadcast_snapshot(app, &snap);
            notify_activity(app, format!("MCP: Added section \"{title}\""));
            Ok(json!({ "ok": true, "scheduleLength": snap.schedule.len() }))
        }
        "add_to_schedule" => {
            let item_id = req_str(args, "itemId")?.to_string();
            let idx = args.get("index").and_then(Value::as_u64).map(|n| n as usize);
            let snap = state.add_to_schedule_at(item_id.clone(), idx)?;
            broadcast_snapshot(app, &snap);
            notify_activity(app, format!("MCP: Added {item_id} to schedule"));
            Ok(json!({ "ok": true, "scheduleLength": snap.schedule.len() }))
        }
        "reorder_schedule" => {
            let entry_id = req_str(args, "entryId")?.to_string();
            let target = args.get("targetIndex").and_then(Value::as_u64).ok_or("Missing targetIndex")? as usize;
            let snap = state.reorder_schedule(entry_id, target)?;
            broadcast_snapshot(app, &snap);
            Ok(json!({ "ok": true, "scheduleLength": snap.schedule.len() }))
        }
        "remove_from_schedule" => {
            let entry_id = req_str(args, "entryId")?.to_string();
            let snap = state.remove_from_schedule(entry_id)?;
            broadcast_snapshot(app, &snap);
            Ok(json!({ "ok": true, "scheduleLength": snap.schedule.len() }))
        }
        "list_templates" => state.mcp_list_templates(),
        "apply_template" => {
            let item_id = req_str(args, "itemId")?.to_string();
            let tpl_id = str_arg(args, "templateId").map(String::from);
            let snap = state.apply_template_to_item(tpl_id, item_id)?;
            broadcast_snapshot(app, &snap);
            Ok(json!({ "ok": true }))
        }
        "list_media" => state.mcp_list_media(str_arg(args, "kind")),
        "set_item_background" => {
            let media_id = str_arg(args, "mediaId").map(String::from);
            let item_id = str_arg(args, "itemId").map(String::from);
            let snap = state.set_background_media(media_id, item_id, None)?;
            broadcast_snapshot(app, &snap);
            Ok(json!({ "ok": true }))
        }
        "list_screens" => {
            let screens = state.list_screens()?;
            let displays = list_displays(app).unwrap_or_default();
            Ok(json!({ "screens": screens, "displays": displays }))
        }
        "upsert_screen" => tools_extra::handle_upsert_screen(app, &state, args),
        "list_props" => tools_extra::handle_list_props(&state),
        "upsert_lower_third_prop" => tools_extra::handle_upsert_lower_third(app, &state, args),
        "get_fx_catalog" => Ok(tools_fx::handle_get_fx_catalog()),
        "upsert_template" => tools_fx::handle_upsert_template(app, &state, args),
        "set_motion_fx" => tools_fx::handle_set_motion_fx(app, &state, args),
        "list_custom_backgrounds" => tools_bg::handle_list_custom_backgrounds(&state),
        "save_custom_background" => tools_bg::handle_save_custom_background(app, &state, args),
        "delete_custom_background" => tools_bg::handle_delete_custom_background(app, &state, args),
        "upsert_prop" => tools_pkg2::handle_upsert_prop(app, &state, args),
        "control_prop" => tools_pkg2::handle_control_prop(app, &state, args, allow_live_control),
        "manage_library" => tools_pkg2::handle_manage_library(app, &state, args),
        "build_schedule_from_list" => tools_schedule::handle_build_schedule_from_list(app, &state, args),
        "auto_match_backgrounds" => tools_schedule::handle_auto_match_backgrounds(app, &state, args),
        "select_preview" => tools_show::handle_select_preview(app, &state, args),
        "update_theme" => tools_show::handle_update_theme(app, &state, args),
        "set_item_audio" => tools_show::handle_set_item_audio(app, &state, args),
        "list_macros" => tools_show::handle_list_macros(&state),
        "get_luxora_status" => tools_luxora::handle_get_luxora_status(app, &state),
        "list_luxora_cues" => tools_luxora::handle_list_luxora_cues(app, &state, args),
        "set_luxora_cue" => tools_luxora::handle_set_luxora_cue(app, &state, args),
        "control_stage" => tools_show::handle_control_stage(app, &state, args, allow_live_control),
        "control_audio" => tools_show::handle_control_audio(app, &state, args, allow_live_control),
        "control_video" => tools_show::handle_control_video(app, &state, args, allow_live_control),
        "trigger_luxora_cue" => tools_luxora::handle_trigger_luxora_cue(app, &state, args, allow_live_control),
        "execute_macro" => tools_show::handle_execute_macro(app, &state, args, allow_live_control),
        "control_live" => tools_extra::handle_control_live(app, &state, args, allow_live_control),
        _ => Err(format!("Unknown MCP tool: {name}")),
    }
}
