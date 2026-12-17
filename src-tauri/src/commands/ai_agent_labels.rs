use serde_json::Value;

use crate::state::AppState;

fn short_fallback_id(id: &str) -> String {
    let trimmed = id.trim();
    if trimmed.chars().count() <= 18 {
        return trimmed.to_string();
    }
    let tail: String = trimmed.chars().rev().take(6).collect::<Vec<_>>().into_iter().rev().collect();
    if let Some(prefix) = trimmed.split('-').next().filter(|p| !p.is_empty() && p.len() <= 6) {
        format!("{prefix}…{tail}")
    } else {
        format!("…{tail}")
    }
}

fn resolve_target(state: &AppState, id: &str) -> String {
    state
        .resolve_entity_label(id)
        .map(|t| format!("\"{t}\""))
        .unwrap_or_else(|| short_fallback_id(id))
}

fn arg_target(state: &AppState, args: &Value) -> Option<String> {
    if let Some(t) = args.get("title").and_then(Value::as_str).filter(|s| !s.trim().is_empty()) {
        return Some(format!("\"{t}\""));
    }
    if let Some(n) = args.get("name").and_then(Value::as_str).filter(|s| !s.trim().is_empty()) {
        return Some(format!("\"{n}\""));
    }
    for key in ["itemId", "propId", "templateId", "mediaId", "macroId", "id", "applyToItemId"] {
        if let Some(id) = args.get(key).and_then(Value::as_str).filter(|s| !s.trim().is_empty()) {
            return Some(resolve_target(state, id));
        }
    }
    None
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

pub fn summarize_tool_call_with_state(state: &AppState, tool: &str, args: &Value) -> (String, String) {
    let target = arg_target(state, args);
    let q = args.get("query").and_then(Value::as_str).filter(|s| !s.trim().is_empty());
    let reference = args.get("reference").and_then(Value::as_str).filter(|s| !s.trim().is_empty());
    let act = args.get("action").and_then(Value::as_str).unwrap_or("");

    let short = match tool {
        "get_song" => format!("Membaca lirik: {}", target.unwrap_or_else(|| "lagu".into())),
        "list_songs" => q.map(|s| format!("Mencari lagu: \"{s}\"")).unwrap_or_else(|| "Melihat daftar lagu".into()),
        "upsert_song" => format!("Menyimpan lirik: {}", target.unwrap_or_else(|| "lagu".into())),
        "get_fx_catalog" => "Membaca katalog efek & shader".into(),
        "list_custom_backgrounds" => "Mengecek background tersimpan".into(),
        "save_custom_background" => {
            let bg = target.unwrap_or_else(|| "baru".into());
            if let Some(item_id) = args.get("applyToItemId").and_then(Value::as_str) {
                format!("Membuat & pasang background {bg} ke {}", resolve_target(state, item_id))
            } else {
                format!("Membuat motion background: {bg}")
            }
        }
        "delete_custom_background" => format!("Menghapus background: {}", target.unwrap_or_else(|| "custom".into())),
        "list_media" => "Mengecek media library".into(),
        "list_templates" => "Melihat daftar template".into(),
        "upsert_template" => format!("Menyimpan template: {}", target.unwrap_or_else(|| "baru".into())),
        "set_motion_fx" => {
            let base = target.unwrap_or_else(|| "slide".into());
            if let Some(idx) = args.get("slideIndex").and_then(Value::as_u64) {
                format!("Mengatur efek {base} (Slide {})", idx + 1)
            } else {
                format!("Mengatur efek & motion: {base}")
            }
        }
        "select_preview" => {
            let base = target.unwrap_or_else(|| "item".into());
            if let Some(idx) = args.get("slideIndex").and_then(Value::as_u64) {
                format!("Membuka preview: {base} (Slide {})", idx + 1)
            } else {
                format!("Membuka preview: {base}")
            }
        }
        "get_schedule" => "Melihat jadwal ibadah".into(),
        "manage_schedule" => match act {
            "add" => format!("Menambah ke jadwal: {}", target.unwrap_or_else(|| "item".into())),
            "remove" => "Menghapus item dari jadwal".into(),
            "move" | "reorder" => "Mengatur urutan jadwal".into(),
            "add_section" => format!("Menambah bagian jadwal: {}", target.unwrap_or_else(|| "section".into())),
            "clear" => "Mengosongkan jadwal".into(),
            _ => format!("Mengatur jadwal ({act})"),
        },
        "build_schedule_from_list" => "Menyusun jadwal ibadah otomatis".into(),
        "auto_match_backgrounds" => "Mencocokkan background lagu otomatis".into(),
        "search_bible" => reference.or(q).map(|s| format!("Mencari ayat: \"{s}\"")).unwrap_or_else(|| "Mencari Alkitab".into()),
        "project_bible" => reference.map(|s| format!("Menyiapkan ayat: {s}")).unwrap_or_else(|| "Menyiapkan ayat Alkitab".into()),
        "upsert_presentation" => format!("Menyimpan presentasi: {}", target.unwrap_or_else(|| "deck".into())),
        "list_props" => "Melihat daftar overlay props".into(),
        "upsert_prop" => format!("Membuat overlay prop: {}", target.unwrap_or_else(|| "prop".into())),
        "control_prop" => format!("Mengatur overlay prop ({act}): {}", target.unwrap_or_else(|| "prop".into())),
        "get_live_status" => "Mengecek status layar Live".into(),
        "control_live" => format!("Mengontrol layar Live ({act})"),
        "control_stage" => "Mengatur Stage Monitor".into(),
        "control_audio" => "Mengontrol Audio Deck".into(),
        "control_video" => "Mengontrol Video Player".into(),
        "list_screens" => "Melihat konfigurasi layar".into(),
        "configure_screen" => "Mengatur konfigurasi layar".into(),
        "list_macros" => "Melihat daftar Action Macro".into(),
        "execute_macro" => format!("Menjalankan macro: {}", target.unwrap_or_else(|| "macro".into())),
        "get_luxora_status" => "Mengecek status pencahayaan Luxora".into(),
        "trigger_luxora_cue" => "Mengaktifkan cue pencahayaan Luxora".into(),
        "manage_library" => format!("Mengelola library ({act}): {}", target.unwrap_or_else(|| "item".into())),
        _ => target.map(|t| format!("{tool}: {t}")).unwrap_or_else(|| tool.to_string()),
    };

    let detail = serde_json::to_string(args).unwrap_or_else(|_| "{}".into());
    (short, truncate_str(&detail, 260))
}

pub fn format_approval_detail_with_state(state: &AppState, tool: &str, args: &Value) -> String {
    match tool {
        "control_live" => {
            let act = args["action"].as_str().unwrap_or("live");
            let mut parts = vec![format!("aksi={act}")];
            if let Some(id) = args["itemId"].as_str() { parts.push(format!("lagu/item={}", resolve_target(state, id))); }
            if let Some(idx) = args["slideIndex"].as_u64() { parts.push(format!("slide={}", idx + 1)); }
            if let Some(m) = args["mode"].as_str() { parts.push(format!("mode={m}")); }
            if let Some(open) = args["open"].as_bool() { parts.push(format!("buka={open}")); }
            parts.join(", ")
        }
        "control_prop" => {
            let act = args["action"].as_str().unwrap_or("prop");
            let target = args["propId"].as_str().map(|id| resolve_target(state, id)).unwrap_or_else(|| "semua".into());
            format!("aksi={act}, target={target}")
        }
        "manage_library" => {
            let act = args["action"].as_str().unwrap_or("manage");
            let target = args["itemId"].as_str().map(|id| resolve_target(state, id))
                .or_else(|| args["collectionName"].as_str().map(String::from))
                .unwrap_or_else(|| "-".into());
            format!("aksi={act}, target={target}")
        }
        "build_schedule_from_list" => "clearExisting=true (akan mengganti jadwal saat ini)".into(),
        "control_stage" => {
            let mut parts = Vec::new();
            if let Some(txt) = args["alertText"].as_str() { parts.push(format!("alert=\"{txt}\"")); }
            if let Some(act) = args["alertActive"].as_bool() { parts.push(format!("alertActive={act}")); }
            if let Some(sec) = args["timerDurationSec"].as_u64() { parts.push(format!("timer={sec}s")); }
            if let Some(ta) = args["timerAction"].as_str() { parts.push(format!("timerAction={ta}")); }
            parts.join(", ")
        }
        "control_audio" => {
            let mut parts = Vec::new();
            if let Some(q) = args["queueAction"].as_str() { parts.push(format!("queue={q}")); }
            if let Some(p) = args["playing"].as_bool() { parts.push(format!("playing={p}")); }
            if let Some(f) = args["fadeOut"].as_bool() { if f { parts.push("fadeOut=true".into()); } }
            if let Some(v) = args["volume"].as_f64() { parts.push(format!("vol={:.0}%", v * 100.0)); }
            if parts.is_empty() { truncate_str(&args.to_string(), 200) } else { parts.join(", ") }
        }
        "trigger_luxora_cue" => {
            let act = args["action"].as_str().unwrap_or("cue");
            let target = args["sceneLabel"].as_str().or_else(|| args["sceneId"].as_str()).or_else(|| args["atmosphere"].as_str()).unwrap_or("-");
            format!("aksi={act}, target={target}")
        }
        "execute_macro" => format!("macro={}", args["macroId"].as_str().map(|id| resolve_target(state, id)).unwrap_or_else(|| "-".into())),
        _ => truncate_str(&args.to_string(), 220),
    }
}

pub fn compact_result_summary_with_state(state: &AppState, tool: &str, val: &Value) -> Option<String> {
    let raw_id = val.get("id").or_else(|| val.get("itemId")).or_else(|| val.get("propId")).and_then(Value::as_str);
    let title = val.get("title").or_else(|| val.get("name")).and_then(Value::as_str);
    if let Some(id) = raw_id {
        let label = title.map(|t| format!("\"{t}\"")).unwrap_or_else(|| resolve_target(state, id));
        return Some(format!("{tool}: {label}"));
    }
    if let Some(cnt) = val.get("count").or_else(|| val.get("matchedCount")).or_else(|| val.get("updated")).and_then(Value::as_u64) {
        return Some(format!("{tool}: {cnt} item"));
    }
    if val.get("ok").and_then(Value::as_bool) == Some(true) {
        return Some(format!("{tool}: berhasil"));
    }
    None
}
