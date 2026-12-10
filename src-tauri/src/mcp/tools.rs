use serde_json::{json, Value};
use tauri::{AppHandle, Manager};

use crate::commands::broadcast_snapshot;
use crate::display::list_displays;
use crate::state::models::{PresentationItem, Slide};
use crate::state::AppState;

use super::{notify_activity, tools_extra};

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
            let snap = state.snapshot()?;
            let q = str_arg(args, "query").unwrap_or("").to_lowercase();
            let kind_f = str_arg(args, "kind").map(str::to_lowercase);
            let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(40).min(150) as usize;
            let matched_ids = if !q.is_empty() { state.search_songs(&q).ok() } else { None };
            let items: Vec<Value> = snap
                .library
                .iter()
                .filter(|i| kind_f.as_deref().map(|k| i.kind.to_lowercase() == k).unwrap_or(true))
                .filter(|i| {
                    if q.is_empty() {
                        true
                    } else if let Some(ref ids) = matched_ids {
                        ids.contains(&i.id) || i.title.to_lowercase().contains(&q)
                    } else {
                        i.title.to_lowercase().contains(&q) || i.author.to_lowercase().contains(&q)
                    }
                })
                .take(limit)
                .map(|i| json!({
                    "id": i.id, "title": i.title, "author": i.author,
                    "kind": i.kind, "slideCount": i.slides.len(), "templateId": i.template_id
                }))
                .collect();
            Ok(json!({ "count": items.len(), "items": items }))
        }
        "get_song" => {
            let id = req_str(args, "itemId")?;
            let snap = state.snapshot()?;
            let item = snap
                .library
                .iter()
                .find(|i| i.id == id)
                .ok_or_else(|| format!("Item not found: {id}"))?;
            serde_json::to_value(item).map_err(|e| e.to_string())
        }
        "upsert_song" => {
            let title = req_str(args, "title")?.to_string();
            let lyrics = req_str(args, "lyrics")?.to_string();
            let id = str_arg(args, "id").map(String::from);
            let author = str_arg(args, "author").unwrap_or("").to_string();
            let tpl = str_arg(args, "templateId").map(String::from);
            let bg_preset = str_arg(args, "backgroundPreset").map(String::from);
            let mut snap = state.upsert_song_full(
                id, title.clone(), author, lyrics, None, tpl, None, None, bg_preset, false,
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
            let raw_slides = args
                .get("slides")
                .and_then(Value::as_array)
                .ok_or_else(|| "Missing required array: slides".to_string())?;
            let slides: Vec<Slide> = raw_slides
                .iter()
                .enumerate()
                .map(|(i, s)| Slide {
                    id: format!("s-{}", i + 1),
                    label: s.get("label").and_then(Value::as_str).unwrap_or(&format!("S{}", i + 1)).to_string(),
                    lines: s.get("lines").and_then(Value::as_str).unwrap_or("").to_string(),
                    ..Default::default()
                })
                .collect();
            let item = PresentationItem {
                id: str_arg(args, "id").unwrap_or("").to_string(),
                title: title.clone(),
                kind: "presentation".into(),
                author: "AI Assistant".into(),
                background_preset: str_arg(args, "backgroundPreset").unwrap_or("obsidian-gold").into(),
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
        "get_schedule" => {
            let snap = state.snapshot()?;
            let entries: Vec<Value> = snap
                .schedule
                .iter()
                .enumerate()
                .map(|(i, e)| {
                    if let Some(ref hdr) = e.section_header {
                        json!({ "index": i, "entryId": e.entry_id, "type": "section", "title": hdr, "color": e.section_color })
                    } else {
                        let item = e.inline_item.as_ref().or_else(|| snap.library.iter().find(|it| it.id == e.item_id));
                        json!({
                            "index": i, "entryId": e.entry_id, "type": "item", "itemId": e.item_id,
                            "title": item.map(|x| x.title.as_str()).unwrap_or("(unknown)"),
                            "kind": item.map(|x| x.kind.as_str()).unwrap_or("")
                        })
                    }
                })
                .collect();
            Ok(json!({
                "entries": entries,
                "liveItemId": snap.live.item.as_ref().map(|i| &i.id),
                "overrideMode": snap.override_mode
            }))
        }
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
        "list_templates" => {
            let snap = state.snapshot()?;
            let list: Vec<Value> = snap.templates.iter().map(|t| json!({
                "id": t.id, "name": t.name, "fontFamily": t.font_family, "fontSizePx": t.font_size_px,
                "active": t.id == snap.active_template_id
            })).collect();
            Ok(json!({ "templates": list }))
        }
        "apply_template" => {
            let item_id = req_str(args, "itemId")?.to_string();
            let tpl_id = str_arg(args, "templateId").map(String::from);
            let snap = state.apply_template_to_item(tpl_id, item_id)?;
            broadcast_snapshot(app, &snap);
            Ok(json!({ "ok": true }))
        }
        "list_media" => {
            let snap = state.snapshot()?;
            let kind_f = str_arg(args, "kind").map(str::to_lowercase);
            let list: Vec<Value> = snap.media.iter()
                .filter(|m| kind_f.as_deref().map(|k| format!("{:?}", m.kind).to_lowercase() == k).unwrap_or(true))
                .map(|m| json!({ "id": m.id, "name": m.name, "kind": m.kind, "mime": m.mime }))
                .collect();
            Ok(json!({ "count": list.len(), "media": list }))
        }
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
        "control_live" => tools_extra::handle_control_live(app, &state, args, allow_live_control),
        _ => Err(format!("Unknown MCP tool: {name}")),
    }
}
