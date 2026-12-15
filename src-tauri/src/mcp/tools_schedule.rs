use serde_json::{json, Value};
use tauri::AppHandle;

use crate::commands::broadcast_snapshot;
use crate::state::AppState;

use super::notify_activity;

pub(super) fn handle_build_schedule_from_list(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let clear_existing = args.get("clearExisting").and_then(Value::as_bool).unwrap_or(false);
    let auto_bg = args.get("autoMatchBackgrounds").and_then(Value::as_bool).unwrap_or(true);

    if clear_existing {
        let _ = state.clear_schedule_mode(false)?;
    }

    let mut raw_lines: Vec<String> = Vec::new();
    if let Some(arr) = args.get("lines").and_then(Value::as_array) {
        for entry in arr {
            if let Some(s) = entry.as_str() {
                let t = s.trim();
                if !t.is_empty() { raw_lines.push(t.to_string()); }
            } else if let Some(obj) = entry.as_object() {
                if let Some(sec) = obj.get("sectionHeader").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()) {
                    let color = obj.get("sectionColor").and_then(Value::as_str).map(String::from);
                    let _ = state.add_schedule_section(sec.to_string(), color, None)?;
                } else if let Some(title) = obj.get("title").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()) {
                    raw_lines.push(title.to_string());
                }
            }
        }
    } else if let Some(text) = args.get("rawText").and_then(Value::as_str) {
        for line in text.lines() {
            let t = line.trim();
            if !t.is_empty() { raw_lines.push(t.to_string()); }
        }
    }

    let mut matched_ids: Vec<String> = Vec::new();
    let mut matched_titles: Vec<Value> = Vec::new();
    let mut unmatched: Vec<String> = Vec::new();

    if !raw_lines.is_empty() {
        let joined = raw_lines.join("\n");
        let results = state.match_schedule_list(&joined, 3)?;
        for line in results {
            if let Some(best) = line.candidates.first().filter(|c| c.score >= 55) {
                matched_ids.push(best.item_id.clone());
                matched_titles.push(json!({
                    "query": line.raw_line,
                    "itemId": best.item_id,
                    "title": best.title,
                    "score": best.score,
                }));
            } else {
                unmatched.push(line.raw_line);
            }
        }
        if !matched_ids.is_empty() {
            let _ = state.add_many_to_schedule(matched_ids, None)?;
        }
    }

    let mut bg_summary = Value::Null;
    let snap = if auto_bg {
        let rep = state.auto_match_schedule_backgrounds(false, true)?;
        bg_summary = json!({
            "matchedVideos": rep.matched_videos,
            "matchedShaders": rep.matched_shaders,
            "skipped": rep.skipped,
        });
        rep.snapshot
    } else {
        state.snapshot()?
    };

    broadcast_snapshot(app, &snap);
    notify_activity(app, format!("MCP: Built schedule ({} matched)", matched_titles.len()));

    Ok(json!({
        "ok": true,
        "addedCount": matched_titles.len(),
        "matched": matched_titles,
        "unmatchedLines": unmatched,
        "autoBackgrounds": bg_summary,
        "scheduleLength": snap.schedule.len(),
    }))
}

pub(super) fn handle_auto_match_backgrounds(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let overwrite = args.get("overwriteExisting").and_then(Value::as_bool).unwrap_or(false);
    let shader_fallback = args.get("allowShaderFallback").and_then(Value::as_bool).unwrap_or(true);
    let rep = state.auto_match_schedule_backgrounds(overwrite, shader_fallback)?;
    broadcast_snapshot(app, &rep.snapshot);
    notify_activity(
        app,
        format!("MCP: Auto-matched {} videos, {} shaders", rep.matched_videos, rep.matched_shaders),
    );
    Ok(json!({
        "ok": true,
        "matchedVideos": rep.matched_videos,
        "matchedShaders": rep.matched_shaders,
        "skipped": rep.skipped,
    }))
}
