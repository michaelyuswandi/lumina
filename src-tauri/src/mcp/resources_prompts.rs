use serde_json::{json, Value};
use tauri::{AppHandle, Manager};

use crate::state::AppState;

use super::{notify_activity, tools_fx, tools_luxora, tools_show};

pub fn resource_definitions() -> Vec<Value> {
    vec![
        json!({
            "uri": "lumina://status",
            "name": "Live Status",
            "description": "Current live output, preview target, override mode, active props, audio deck, and output screens.",
            "mimeType": "application/json"
        }),
        json!({
            "uri": "lumina://schedule",
            "name": "Service Schedule",
            "description": "Ordered entries and section headers in the current service schedule.",
            "mimeType": "application/json"
        }),
        json!({
            "uri": "lumina://templates",
            "name": "Visual Templates",
            "description": "Available slide/motion templates and which template is currently active.",
            "mimeType": "application/json"
        }),
        json!({
            "uri": "lumina://fx-catalog",
            "name": "FX, Shape & Shader Catalog",
            "description": "Valid renderModes, textFinishes, kinetic/stage transitions, 56 GPU shader engines, 28 deck shapeKinds, strokeDashStyles, and SlideElement fields.",
            "mimeType": "application/json"
        }),
        json!({
            "uri": "lumina://macros",
            "name": "Action Pad Macros",
            "description": "Configured Action Pad macros with IDs, names, hotkeys, and step counts.",
            "mimeType": "application/json"
        }),
        json!({
            "uri": "lumina://luxora",
            "name": "Luxora Lighting Status",
            "description": "Luxora lighting bridge status (including bridgeLocked), scenes, chasers, showfiles, timelineCues, and assigned Lumina cue mappings.",
            "mimeType": "application/json"
        }),
    ]
}

pub fn read_resource(app: &AppHandle, uri: &str) -> Result<Value, (i64, String)> {
    let state = app
        .try_state::<AppState>()
        .ok_or_else(|| (-32603, "Lumina AppState unavailable".to_string()))?;

    let data: Value = match uri {
        "lumina://status" => state.mcp_get_live_status().map_err(|e| (-32603, e))?,
        "lumina://schedule" => state.mcp_get_schedule().map_err(|e| (-32603, e))?,
        "lumina://templates" => state.mcp_list_templates().map_err(|e| (-32603, e))?,
        "lumina://fx-catalog" => tools_fx::handle_get_fx_catalog(),
        "lumina://macros" => tools_show::handle_list_macros(&state).map_err(|e| (-32603, e))?,
        "lumina://luxora" => {
            let mut st = tools_luxora::handle_get_luxora_status(app, &state).map_err(|e| (-32603, e))?;
            if let Ok(cues) = tools_luxora::handle_list_luxora_cues(app, &state, &json!({})) {
                if let Some(obj) = st.as_object_mut() {
                    obj.insert("assignedCues".into(), cues.get("cues").cloned().unwrap_or_else(|| json!([])));
                }
            }
            st
        }
        other => return Err((-32602, format!("Unknown resource URI: {other}"))),
    };

    notify_activity(app, format!("MCP: Read resource {uri}"));
    let text = serde_json::to_string_pretty(&data).unwrap_or_else(|_| data.to_string());
    Ok(json!({
        "contents": [{
            "uri": uri,
            "mimeType": "application/json",
            "text": text
        }]
    }))
}

pub fn prompt_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "prepare_service",
            "description": "Susun jadwal ibadah lengkap di Lumina dari daftar lagu dan ayat Alkitab (termasuk section header dan auto-background).",
            "arguments": [
                { "name": "songs", "description": "Daftar judul lagu (dipisah baris baru atau koma).", "required": true },
                { "name": "scripture", "description": "Referensi ayat Alkitab opsional (mis. 'Yohanes 3:16-18').", "required": false },
                { "name": "clearExisting", "description": "Isi 'true' untuk mengganti jadwal lama, default 'false'.", "required": false }
            ]
        }),
        json!({
            "name": "create_announcements",
            "description": "Ubah teks warta jemaat / pengumuman mentah menjadi slide deck presentasi yang rapi dan siap tayang.",
            "arguments": [
                { "name": "notes", "description": "Teks pengumuman atau warta jemaat mentah.", "required": true },
                { "name": "title", "description": "Judul deck opsional (default: 'Warta Jemaat').", "required": false }
            ]
        }),
        json!({
            "name": "audit_schedule",
            "description": "Audit kesiapan jadwal ibadah saat ini (cek lagu tanpa background, template, atau slide kosong).",
            "arguments": []
        }),
        json!({
            "name": "design_worship_look",
            "description": "Rancang dan simpan template visual + motion/shader FX baru sesuai tema ibadah.",
            "arguments": [
                { "name": "theme", "description": "Tema atau nuansa ibadah (mis. 'Natal hangat emas', 'Praise energik modern').", "required": true },
                { "name": "applyActive", "description": "Isi 'true' agar langsung dijadikan template global aktif.", "required": false }
            ]
        }),
    ]
}

fn arg_str<'a>(args: &'a Value, key: &str) -> &'a str {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("")
}

pub fn get_prompt(name: &str, args: &Value) -> Result<Value, (i64, String)> {
    let (description, prompt_text) = match name {
        "prepare_service" => {
            let songs = arg_str(args, "songs");
            if songs.is_empty() {
                return Err((-32602, "Missing required prompt argument: songs".into()));
            }
            let scripture = arg_str(args, "scripture");
            let clear = arg_str(args, "clearExisting").eq_ignore_ascii_case("true");
            let scripture_step = if scripture.is_empty() {
                String::new()
            } else {
                format!(
                    "\n3. Tambahkan section 'Firman Tuhan' lalu masukkan ayat Alkitab '{scripture}' menggunakan `add_bible_to_schedule`."
                )
            };
            (
                "Susun jadwal ibadah lengkap di Lumina.",
                format!(
                    "Susun jadwal ibadah di Lumina berdasarkan daftar lagu berikut:\n{songs}\n\n\
                    Langkah:\n\
                    1. Gunakan `build_schedule_from_list` (clearExisting={clear}, autoMatchBackgrounds=true) dengan section 'Praise & Worship'.\n\
                    2. Jika ada judul lagu yang tidak ditemukan di library, laporkan daftar yang belum ketemu tanpa mengarang lirik.{scripture_step}\n\
                    4. Jangan ganggu layar Live Output. Ringkas hasil akhir jadwal yang terbentuk."
                ),
            )
        }
        "create_announcements" => {
            let notes = arg_str(args, "notes");
            if notes.is_empty() {
                return Err((-32602, "Missing required prompt argument: notes".into()));
            }
            let title = match arg_str(args, "title") {
                "" => "Warta Jemaat",
                t => t,
            };
            (
                "Buat slide deck Warta Jemaat / pengumuman.",
                format!(
                    "Ubah catatan pengumuman berikut menjadi presentation deck berjudul \"{title}\" di Lumina menggunakan `upsert_presentation` (addToSchedule=true):\n\n\
                    {notes}\n\n\
                    Aturan: buat 1 poin pengumuman per slide dengan label jelas dan layout visual rapi menggunakan `elements` (manfaatkan shape/badge/banner/cornerFrame dari `get_fx_catalog`, teks di dalam shape, serta background shader/Background Studio konsisten via `backgroundPreset` + `applyBackgroundToAllSlides=true`). Pastikan teks singkat mudah dibaca di proyektor (maks 3–4 baris per slide) dan jangan ganggu layar Live Output."
                ),
            )
        }
        "audit_schedule" => (
            "Audit kesiapan jadwal ibadah saat ini.",
            "Periksa jadwal ibadah saat ini menggunakan `get_schedule` dan `get_live_status` (atau resource `lumina://schedule` dan `lumina://status`).\n\
            Laporkan secara ringkas:\n\
            1. Total item & urutan section.\n\
            2. Item mana yang belum memiliki background (`hasBackground: false`).\n\
            3. Status Output/Stage/Audio serta saran perbaikan cepat sebelum ibadah dimulai (jangan mengubah apa pun dulu kecuali diminta)."
                .to_string(),
        ),
        "design_worship_look" => {
            let theme = arg_str(args, "theme");
            if theme.is_empty() {
                return Err((-32602, "Missing required prompt argument: theme".into()));
            }
            let apply_active = arg_str(args, "applyActive").eq_ignore_ascii_case("true");
            (
                "Buat template visual & motion FX sesuai tema ibadah.",
                format!(
                    "Rancang tampilan & motion background Lumina untuk tema: \"{theme}\".\n\
                    Langkah:\n\
                    1. Baca `get_fx_catalog` (atau resource `lumina://fx-catalog`) untuk memilih engine dari 56 GPU shaders (hindari mengulang default polos), parameter warna/kecepatan/variant/symbol, serta renderMode, textFinish, transitionType, dan exitStyle yang cocok.\n\
                    2. Simpan custom background unik ke Background Studio dengan `save_custom_background` (atur `c1`, `c2`, `ac`, `speed`, `intensity`, `variant`, dan `symbol` bila cocok).\n\
                    3. Simpan template baru dengan `upsert_template` (applyToActive={apply_active}) memakai `preset` hasil step 2 dengan kontras tinggi agar mudah dibaca jemaat.\n\
                    4. Jelaskan kombinasi font, warna, shader, dan transisi yang dipilih."
                ),
            )
        }
        other => return Err((-32602, format!("Unknown prompt: {other}"))),
    };

    Ok(json!({
        "description": description,
        "messages": [{
            "role": "user",
            "content": {
                "type": "text",
                "text": prompt_text
            }
        }]
    }))
}
