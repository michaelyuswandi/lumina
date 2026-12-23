use std::collections::HashMap;

use serde_json::{json, Value};
use tauri::{AppHandle, Manager};

use crate::commands::broadcast_snapshot;
use crate::luxora::models::LuxoraCue;
use crate::luxora::LuxoraHub;
use crate::state::models::PresentationItem;
use crate::state::AppState;

use super::notify_activity;
use super::tools::req_str;

fn require_live(allow_live_control: bool) -> Result<(), String> {
    if allow_live_control {
        Ok(())
    } else {
        Err("Live control is disabled. Enable 'Allow AI to control Live Output' in Settings > AI Agents (MCP).".into())
    }
}

fn describe_cue_key(
    key: &str,
    cue: &LuxoraCue,
    items_by_id: &HashMap<&str, &PresentationItem>,
    schedule_item_by_entry: &HashMap<&str, &str>,
) -> Value {
    if let Some(rest) = key.strip_prefix("slide:") {
        let mut parts = rest.splitn(2, ':');
        let item_id = parts.next().unwrap_or("");
        let slide_id = parts.next().unwrap_or("");
        let item = items_by_id.get(item_id).copied();
        let slide_label = item
            .and_then(|it| it.slides.iter().find(|s| s.id == slide_id))
            .map(|s| s.label.clone());
        return json!({
            "key": key,
            "scope": "slide",
            "itemId": item_id,
            "itemTitle": item.map(|i| i.title.as_str()),
            "slideId": slide_id,
            "slideLabel": slide_label,
            "cue": cue,
        });
    }
    if let Some(rest) = key.strip_prefix("sec:") {
        let mut parts = rest.splitn(2, ':');
        let item_id = parts.next().unwrap_or("");
        let section = parts.next().unwrap_or("");
        let item_title = items_by_id.get(item_id).map(|i| i.title.as_str());
        return json!({
            "key": key,
            "scope": "section",
            "itemId": item_id,
            "itemTitle": item_title,
            "section": section,
            "cue": cue,
        });
    }
    if let Some(entry_id) = key.strip_prefix("sch:") {
        let item_id = schedule_item_by_entry.get(entry_id).copied();
        let item_title = item_id.and_then(|id| items_by_id.get(id)).map(|i| i.title.as_str());
        return json!({
            "key": key,
            "scope": "schedule",
            "entryId": entry_id,
            "itemId": item_id,
            "itemTitle": item_title,
            "cue": cue,
        });
    }
    if let Some(item_id) = key.strip_prefix("item:") {
        let item_title = items_by_id.get(item_id).map(|i| i.title.as_str());
        return json!({
            "key": key,
            "scope": "item",
            "itemId": item_id,
            "itemTitle": item_title,
            "cue": cue,
        });
    }
    json!({
        "key": key,
        "scope": "raw",
        "cue": cue,
    })
}

pub(super) fn handle_get_luxora_status(app: &AppHandle, state: &AppState) -> Result<Value, String> {
    let Some(hub) = app.try_state::<LuxoraHub>() else {
        return Err("Luxora hub unavailable".into());
    };
    let cfg = state.luxora_config();
    if cfg.enabled {
        hub.ensure_started(app, cfg);
    }
    let mut val = serde_json::to_value(hub.status()).map_err(|e| e.to_string())?;
    if let Some(obj) = val.as_object_mut() {
        obj.insert("assignedCueCount".into(), json!(state.luxora_cues().len()));
    }
    Ok(val)
}

pub(super) fn handle_list_luxora_cues(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let filter_item_id = args
        .get("itemId")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let snap = state.snapshot()?;
    let items_by_id: HashMap<&str, &PresentationItem> =
        snap.library.iter().map(|i| (i.id.as_str(), i)).collect();
    let schedule_item_by_entry: HashMap<&str, &str> = snap
        .schedule
        .iter()
        .map(|e| (e.entry_id.as_str(), e.item_id.as_str()))
        .collect();

    let mut entries: Vec<Value> = snap
        .luxora_cues
        .iter()
        .filter(|(key, _)| {
            let Some(target) = filter_item_id else { return true };
            if key.starts_with(&format!("item:{target}")) && key.len() == 5 + target.len() {
                return true;
            }
            if key.starts_with(&format!("sec:{target}:")) || key.starts_with(&format!("slide:{target}:")) {
                return true;
            }
            if let Some(entry_id) = key.strip_prefix("sch:") {
                return schedule_item_by_entry.get(entry_id).copied() == Some(target);
            }
            false
        })
        .map(|(k, c)| describe_cue_key(k, c, &items_by_id, &schedule_item_by_entry))
        .collect();
    entries.sort_by(|a, b| {
        a.get("key")
            .and_then(Value::as_str)
            .cmp(&b.get("key").and_then(Value::as_str))
    });

    let cfg = state.luxora_config();
    let (connected, bridge_locked, timeline_name, timeline_cues) =
        if let Some(hub) = app.try_state::<LuxoraHub>() {
            if cfg.enabled {
                hub.ensure_started(app, cfg.clone());
            }
            let st = hub.status();
            (st.connected, st.bridge_locked, st.timeline_name, st.timeline_cues)
        } else {
            (false, false, None, Vec::new())
        };

    Ok(json!({
        "enabled": cfg.enabled,
        "connected": connected,
        "bridgeLocked": bridge_locked,
        "count": entries.len(),
        "cues": entries,
        "timelineName": timeline_name,
        "timelineCues": timeline_cues,
    }))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::luxora::models::LuxoraCueAction;
    use crate::state::models::Slide;

    #[test]
    fn describes_resolver_key_prefixes_and_raw_fallback() {
        let item = PresentationItem {
            id: "song-1".into(),
            title: "Amazing Grace".into(),
            slides: vec![Slide { id: "sl-1".into(), label: "Chorus 1".into(), ..Slide::default() }],
            ..PresentationItem::default()
        };
        let items = HashMap::from([("song-1", &item)]);
        let sch = HashMap::from([("entry-1", "song-1")]);
        let cue = LuxoraCue { action: LuxoraCueAction::TriggerScene, scene_id: Some("s1".into()), ..LuxoraCue::default() };

        assert_eq!(describe_cue_key("item:song-1", &cue, &items, &sch)["scope"], "item");
        assert_eq!(describe_cue_key("sec:song-1:chorus", &cue, &items, &sch)["section"], "chorus");
        let sl = describe_cue_key("slide:song-1:sl-1", &cue, &items, &sch);
        assert_eq!(sl["slideLabel"], "Chorus 1");
        assert_eq!(describe_cue_key("sch:entry-1", &cue, &items, &sch)["itemTitle"], "Amazing Grace");
        assert_eq!(describe_cue_key("legacy-key", &cue, &items, &sch)["scope"], "raw");
    }
}
