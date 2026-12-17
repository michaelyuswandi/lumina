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
            if let Ok(item) = state.mcp_get_item(pid) {
                let bg_info = if let Some(mid) = item.background_media_id.as_deref() {
                    format!("mediaBg:{mid}")
                } else {
                    format!("bg:{}", item.background_preset)
                };
                lines.push(format!(
                    "- Active Preview: \"{ptitle}\" (itemId: `{pid}`, slideIndex: {pidx}, slides: {}, {bg_info})",
                    item.slides.len()
                ));
                let slide_notes: Vec<String> = item
                    .slides
                    .iter()
                    .take(8)
                    .enumerate()
                    .map(|(i, s)| {
                        let first = s.lines.lines().next().unwrap_or("").trim();
                        format!("{}:[{}] \"{}\"", i + 1, s.label, truncate_str(first, 32))
                    })
                    .collect();
                if !slide_notes.is_empty() {
                    lines.push(format!("  Preview Slides: {}", slide_notes.join(" | ")));
                }
            } else {
                lines.push(format!(
                    "- Active Preview: \"{ptitle}\" (itemId: `{pid}`, slideIndex: {pidx})"
                ));
            }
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
        let bg_assets: Vec<String> = media["media"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|m| matches!(m["kind"].as_str(), Some("bgVideo" | "bgImage")))
            .take(8)
            .map(|m| format!("{} (`{}`/{})", m["name"].as_str().unwrap_or(""), m["id"].as_str().unwrap_or(""), m["kind"].as_str().unwrap_or("")))
            .collect();
        if bg_assets.is_empty() {
            lines.push(format!("- Media Library: {count} asset(s)"));
        } else {
            lines.push(format!("- Media Library ({count} total, sample BGs): {}", bg_assets.join(", ")));
        }
    }

    if let Ok(snap) = state.snapshot() {
        if !snap.custom_backgrounds.is_empty() {
            let bgs: Vec<String> = snap
                .custom_backgrounds
                .iter()
                .take(12)
                .map(|b| {
                    let eng = b.preset.strip_prefix("shader:").unwrap_or(&b.preset).split('?').next().unwrap_or("");
                    format!("\"{}\" (`{}`, {}/{eng})", b.name, b.id, b.category)
                })
                .collect();
            lines.push(format!("- Saved Custom Backgrounds ({}): {}", snap.custom_backgrounds.len(), bgs.join(", ")));
        }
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
        CURRENT APP STATE (live snapshot at turn start — use these IDs directly without redundant reads):\n\
        {context_block}\n\n\
        AGENTIC WORKFLOW:\n\
        1) MINIMIZE READS: Use the snapshot above first. Do NOT call `list_custom_backgrounds`, `list_media`, or `get_song` if the snapshot already gives what you need, and NEVER re-call `get_song` to verify after `upsert_song` or `set_motion_fx` returns `ok: true`. Only call `get_fx_catalog` if you need exact engine IDs/descriptions. If a request is genuinely ambiguous, ask 1 concise question.\n\
        2) PLAN: For multi-step requests (3+ actions), call `set_task_plan` once with 2-5 short Indonesian tasks and update on completion.\n\
        3) LYRICS & PRESENTATION: Use `[V1]`, `[PC]`, `[C]`, `[B]` headers separated by blank lines in `upsert_song`. For schedule building use `build_schedule_from_list` + `auto_match_backgrounds`. For `upsert_presentation`, use structured `SlideElement[]` layouts and consistent backgrounds.\n\
        4) MOTION BACKGROUND CURATION (IMPORTANT):\n\
           - First check if an existing Saved Custom Background or `bgVideo` in Media Library already fits the song's mood & tempo; reuse it via `set_motion_fx` if it fits.\n\
           - If creating a new motion background, call `get_fx_catalog` (check `recommendedByMood` and `[slow/upbeat]` tags) then call `save_custom_background` ONCE with `applyToItemId`, `textColor`, and `scrimOpacity` (it automatically applies them to the song).\n\
           - Match mood strictly:\n\
             * Slow/Solemn/Silent Worship (e.g. Di Malam Sunyi Bergema, Malam Kudus, doa/salib): use serene engines (`sacredNightSky`, `angelicVeil`, `celestialCathedral`, `candlelightGlow`, `candleSanctuary`, `bethlehemStar`, `paintedHill`, `livingWater`, `aurora`), slow speed (`0.35`–`0.52`), deep dark `c1` (`#030714`–`#12080a`), muted `c2`, `dim: 0.14–0.24`, `blur: 2–4`, `scrimOpacity: 0.25–0.38`. NEVER pick chaotic/party engines (`festiveConfetti`, `christmasTreeTiles`, `christmasOrnaments`, `neonFrames`) for silent/solemn songs.\n\
             * Upbeat Praise / Joyful Celebration (e.g. Hai Mari Berhimpun, Sungai Sukacita): use energetic engines (`royalJubilee`, `triumphBurst`, `gloriaStarburst`, `goldSparkle`, `lightRings`), `speed: 0.72–0.92`, `dim: 0.12–0.18`, `blur: 1–3`, `scrimOpacity: 0.22–0.32`.\n\
           - Pair `set_motion_fx` cleanly: for slow worship use `renderMode: \"kinetic\"`, `transitionType: \"wordBlur\"` or `\"blurRise\"`, `textFinish: \"glow\"`, `exitStyle: \"blurOut\"`, `idleMotion: \"none\"` or subtle `\"float\"`; for upbeat praise use `\"wordRise\"` or `\"kineticSplit\"`.\n\
        5) SAFETY: Live control is currently {}. Never disturb live output unless explicitly asked.\n\
        6) CONCISE SUMMARY: Confirm exact song/item titles and changes in natural Indonesian (or user's language) without dumping raw hash IDs.",
        if allow_live { "ENABLED (sensitive actions require operator approval)" } else { "DISABLED (Prep Only)" }
    )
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
        "control_live" | "control_stage" | "control_audio" | "control_video" | "trigger_luxora_cue" | "execute_macro" | "delete_custom_background" => true,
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
            | "list_props" | "get_fx_catalog" | "list_custom_backgrounds" | "list_macros"
            | "get_luxora_status" | "select_preview" | "control_live" | "control_stage"
            | "control_audio" | "control_video" | "trigger_luxora_cue" | "execute_macro"
    )
}

pub fn build_context_note(hints: &[String]) -> Option<String> {
    if hints.is_empty() { return None; }
    Some(format!("[Agent tool memory: {}]", hints.join("; ")))
}
