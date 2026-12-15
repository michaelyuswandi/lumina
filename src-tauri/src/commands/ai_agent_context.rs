use serde_json::{json, Value};

use crate::state::AppState;

const MAX_SCHEDULE_LINES: usize = 25;
pub const MAX_TOOL_RESULT_CHARS: usize = 12_000;

pub fn build_live_context_block(state: &AppState) -> String {
    let mut lines: Vec<String> = Vec::new();
    if let Ok(st) = state.mcp_get_live_status() {
        let out_open = st["outputOpen"].as_bool().unwrap_or(false);
        let stage_open = st["stageOpen"].as_bool().unwrap_or(false);
        let mode = st["overrideMode"].as_str().unwrap_or("live");
        lines.push(format!(
            "- Output: {} | Stage: {} | OverrideMode: {}",
            if out_open { "ON" } else { "OFF" },
            if stage_open { "ON" } else { "OFF" },
            mode
        ));
        if let Some(pid) = st["previewItemId"].as_str() {
            let ptitle = st["previewTitle"].as_str().unwrap_or("(unknown)");
            let pidx = st["previewSlideIndex"].as_u64().unwrap_or(0);
            lines.push(format!(
                "- Active Preview: \"{ptitle}\" (itemId: `{pid}`, slideIndex: {pidx})"
            ));
        } else {
            lines.push("- Active Preview: none".into());
        }
        if let Some(live) = st.get("live").filter(|v| v.is_object()) {
            let lid = live["itemId"].as_str().unwrap_or("");
            let ltitle = live["title"].as_str().unwrap_or("");
            let lidx = live["slideIndex"].as_u64().unwrap_or(0);
            let lcnt = live["slideCount"].as_u64().unwrap_or(0);
            let llbl = live["slideLabel"].as_str().unwrap_or("");
            lines.push(format!(
                "- Active Live Target: \"{ltitle}\" (itemId: `{lid}`, slide {}/{lcnt} [{llbl}])",
                lidx + 1
            ));
        } else {
            lines.push("- Active Live Target: none".into());
        }
        let active_props = st["activePropsCount"].as_u64().unwrap_or(0);
        let audio_playing = st["audioPlaying"].as_bool().unwrap_or(false);
        lines.push(format!(
            "- Active Props: {active_props} | Audio Playing: {}",
            if audio_playing { "yes" } else { "no" }
        ));
    }

    if let Ok(tpls) = state.mcp_list_templates() {
        if let Some(arr) = tpls["templates"].as_array() {
            let active = arr
                .iter()
                .find(|t| t["active"].as_bool().unwrap_or(false))
                .map(|t| format!("{} (`{}`)", t["name"].as_str().unwrap_or(""), t["id"].as_str().unwrap_or("")))
                .unwrap_or_else(|| "default".into());
            lines.push(format!("- Templates: {} total | Active Template: {active}", arr.len()));
        }
    }

    if let Ok(media) = state.mcp_list_media(None) {
        let count = media["count"].as_u64().unwrap_or(0);
        lines.push(format!("- Media Library: {count} asset(s)"));
    }

    if let Ok(sch) = state.mcp_get_schedule() {
        if let Some(entries) = sch["entries"].as_array() {
            lines.push(format!("- Current Schedule ({} entries):", entries.len()));
            for e in entries.iter().take(MAX_SCHEDULE_LINES) {
                let idx = e["index"].as_u64().unwrap_or(0);
                let eid = e["entryId"].as_str().unwrap_or("");
                if e["type"].as_str() == Some("section") {
                    let t = e["title"].as_str().unwrap_or("");
                    lines.push(format!("  [{idx}] SECTION \"{t}\" (entryId: `{eid}`)"));
                } else {
                    let iid = e["itemId"].as_str().unwrap_or("");
                    let t = e["title"].as_str().unwrap_or("");
                    let k = e["kind"].as_str().unwrap_or("");
                    let bg = if e["hasBackground"].as_bool().unwrap_or(false) { "bg:ok" } else { "bg:none" };
                    lines.push(format!("  [{idx}] {k} \"{t}\" (itemId: `{iid}`, entryId: `{eid}`, {bg})"));
                }
            }
            if entries.len() > MAX_SCHEDULE_LINES {
                lines.push(format!("  ... (+{} more entries; call get_schedule for full list)", entries.len() - MAX_SCHEDULE_LINES));
            }
        }
    }

    lines.join("\n")
}

pub fn agent_system_prompt(allow_live: bool, context_block: &str) -> String {
    format!(
        "You are Lumina AI Agent, an autonomous church presentation assistant inside Lumina.\n\
        You control Lumina directly via the provided tools.\n\n\
        CURRENT APP STATE (live snapshot at turn start — use these IDs directly when the operator refers to \"this song\", \"current slide\", \"schedule\", etc.):\n\
        {context_block}\n\n\
        AGENTIC WORKFLOW:\n\
        1) INSPECT & RESOLVE: Use the snapshot above first. Only call read tools (`get_song`, `list_songs`, `list_media`, `list_templates`, `get_fx_catalog`) when you need details not shown above. If a user request is genuinely ambiguous (e.g., multiple matching songs or destructive intent without clear target), ask 1 concise clarifying question instead of guessing.\n\
        2) PLAN: For any multi-step request (2+ actions), call `set_task_plan` first with 2-6 clear tasks (`in_progress` on active task, `pending` on others) and update statuses (`done`/`failed`) as you progress.\n\
        3) NARRATE BRIEFLY: Before calling tools on non-trivial steps, you may include a 1-sentence note explaining what you're doing so the operator can follow your reasoning.\n\
        4) EXECUTE & SELF-CORRECT: If a tool returns an error or invalid-argument message, read the error, fix the parameters, and retry rather than giving up. For song lyrics use [V1], [PC], [C], [B] headers separated by blank lines. For whole-service schedule building prefer `build_schedule_from_list` and `auto_match_backgrounds`. Call `get_fx_catalog` before creating custom shaders/motion FX. Use `upsert_prop` for lower-thirds, timers, QR codes, and logos.\n\
        5) SAFETY: Live control is currently {}. Never disturb live output unless explicitly asked.\n\
        6) VERIFY & SUMMARIZE: After completing edits, confirm what actually changed (exact titles/counts) in a concise reply in the user's language (Indonesian or English).",
        if allow_live { "ENABLED (sensitive actions require operator approval)" } else { "DISABLED (Prep Only)" }
    )
}

pub fn summarize_tool_call(tool: &str, args: &Value) -> (String, String) {
    let short = if let Some(t) = args.get("title").and_then(Value::as_str) {
        format!("{tool}: {t}")
    } else if let Some(n) = args.get("name").and_then(Value::as_str) {
        format!("{tool}: {n}")
    } else if let Some(r) = args.get("reference").and_then(Value::as_str) {
        format!("{tool}: {r}")
    } else if let Some(q) = args.get("query").and_then(Value::as_str) {
        format!("{tool}: \"{q}\"")
    } else if let Some(a) = args.get("action").and_then(Value::as_str) {
        if let Some(id) = args.get("itemId").or_else(|| args.get("propId")).and_then(Value::as_str) {
            format!("{tool} ({a}: {id})")
        } else if let Some(m) = args.get("mode").and_then(Value::as_str) {
            format!("{tool} ({a}: {m})")
        } else {
            format!("{tool} ({a})")
        }
    } else if let Some(id) = args.get("itemId").and_then(Value::as_str) {
        format!("{tool}: {id}")
    } else {
        tool.to_string()
    };

    let detail = serde_json::to_string(args).unwrap_or_else(|_| "{}".into());
    let detail_trim = truncate_str(&detail, 260);
    (short, detail_trim)
}

pub fn format_approval_detail(tool: &str, args: &Value) -> String {
    match tool {
        "control_live" => {
            let act = args["action"].as_str().unwrap_or("live");
            let mut parts = vec![format!("action={act}")];
            if let Some(id) = args["itemId"].as_str() { parts.push(format!("item={id}")); }
            if let Some(idx) = args["slideIndex"].as_u64() { parts.push(format!("slide={}", idx + 1)); }
            if let Some(m) = args["mode"].as_str() { parts.push(format!("mode={m}")); }
            if let Some(open) = args["open"].as_bool() { parts.push(format!("open={open}")); }
            parts.join(", ")
        }
        "control_prop" => {
            let act = args["action"].as_str().unwrap_or("prop");
            let id = args["propId"].as_str().unwrap_or("all");
            format!("action={act}, target={id}")
        }
        "manage_library" => {
            let act = args["action"].as_str().unwrap_or("manage");
            let target = args["itemId"]
                .as_str()
                .or_else(|| args["collectionName"].as_str())
                .unwrap_or("-");
            format!("action={act}, target={target}")
        }
        "build_schedule_from_list" => "clearExisting=true (akan mengganti jadwal saat ini)".into(),
        _ => summarize_tool_call(tool, args).1,
    }
}

pub fn compact_result_summary(tool: &str, val: &Value) -> Option<String> {
    let id = val.get("id").or_else(|| val.get("itemId")).or_else(|| val.get("propId")).and_then(Value::as_str);
    let title = val.get("title").or_else(|| val.get("name")).and_then(Value::as_str);
    if let Some(id) = id {
        return Some(match title {
            Some(t) => format!("{tool} -> `{id}` (\"{t}\")"),
            None => format!("{tool} -> `{id}`"),
        });
    }
    if let Some(cnt) = val.get("count").or_else(|| val.get("matchedCount")).or_else(|| val.get("updated")).and_then(Value::as_u64) {
        return Some(format!("{tool} -> {cnt} item"));
    }
    if val.get("ok").and_then(Value::as_bool) == Some(true) {
        return Some(format!("{tool} -> ok"));
    }
    None
}

pub fn truncate_tool_output(raw: String, max_chars: usize) -> String {
    if raw.chars().count() <= max_chars {
        return raw;
    }
    let kept: String = raw.chars().take(max_chars).collect();
    let dropped = raw.chars().count().saturating_sub(max_chars);
    json!({
        "truncated": true,
        "droppedChars": dropped,
        "note": "Output truncated to protect context window. Refine query/limit if more details are needed.",
        "preview": kept
    })
    .to_string()
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars).collect();
        out.push('…');
        out
    }
}

pub fn plan_tool_definition() -> Value {
    json!({
        "type": "function",
        "function": {
            "name": "set_task_plan",
            "description": "Publish or update the live step-by-step task checklist shown to the user. Call this first for multi-step tasks and update statuses ('pending', 'in_progress', 'done', 'failed') as you progress.",
            "parameters": {
                "type": "object",
                "properties": {
                    "tasks": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "id": { "type": "string" },
                                "title": { "type": "string" },
                                "status": { "type": "string", "enum": ["pending", "in_progress", "done", "failed"] }
                            },
                            "required": ["id", "title", "status"]
                        }
                    }
                },
                "required": ["tasks"]
            }
        }
    })
}

pub fn requires_approval(tool: &str, args: &Value) -> bool {
    match tool {
        "control_live" => true,
        "control_prop" => matches!(args.get("action").and_then(Value::as_str), Some("show" | "toggle" | "clear_all" | "delete")),
        "manage_library" => matches!(args.get("action").and_then(Value::as_str), Some("delete" | "delete_collection")),
        "build_schedule_from_list" => args.get("clearExisting").and_then(Value::as_bool).unwrap_or(false),
        _ => false,
    }
}

pub fn is_mutating_tool(tool: &str) -> bool {
    !matches!(
        tool,
        "set_task_plan" | "list_songs" | "get_song" | "search_bible" | "get_schedule"
            | "get_live_status" | "list_templates" | "list_media" | "list_screens"
            | "list_props" | "get_fx_catalog" | "control_live"
    )
}

pub fn build_context_note(hints: &[String]) -> Option<String> {
    if hints.is_empty() { return None; }
    Some(format!("[Agent tool memory: {}]", hints.join("; ")))
}
