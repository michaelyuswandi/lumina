use serde_json::{json, Value};

fn pkg2_tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": {
            "type": "object",
            "properties": properties,
            "required": required
        }
    })
}

pub fn pkg2_tool_definitions(allow_live_control: bool) -> Vec<Value> {
    let mut defs = vec![
        pkg2_tool(
            "upsert_prop",
            "Create or update any overlay prop (Lower-Third, Countdown Timer, QR Code, Logo Bug, or custom SlideElement array). Use presetKind for quick creation or elements for full custom layout.",
            json!({
                "id": { "type": "string", "description": "Existing prop ID to update; omit to create new." },
                "name": { "type": "string", "description": "Prop name in operator panel." },
                "category": { "type": "string", "description": "e.g. Lower Third, Timer, QR, Branding." },
                "presetKind": { "type": "string", "enum": ["lowerThird", "timer", "qr", "logo"], "description": "Quick layout generator." },
                "headline": { "type": "string", "description": "Main text / timer label / QR caption." },
                "subtitle": { "type": "string", "description": "Second line for lowerThird." },
                "qrValue": { "type": "string", "description": "URL or text encoded in QR code." },
                "timerMode": { "type": "string", "enum": ["countdown", "countup", "clock", "targetTime"] },
                "timerDurationSec": { "type": "integer", "description": "Countdown seconds (default 300)." },
                "timerTargetHhmm": { "type": "string", "description": "Target HH:MM for targetTime mode." },
                "mediaId": { "type": "string", "description": "Image/logo mediaId for logo preset." },
                "elements": { "type": "array", "description": "Optional custom SlideElement objects (overrides presetKind)." },
                "autoClearSec": { "type": ["integer", "null"] },
                "mutexGroup": { "type": ["string", "null"] },
                "showOnProjector": { "type": "boolean" },
                "showOnStream": { "type": "boolean" },
                "showOnStage": { "type": "boolean" },
                "enterTransition": { "type": "object" },
                "exitTransition": { "type": ["object", "null"] }
            }),
            &["name"],
        ),
        pkg2_tool(
            "manage_library",
            "Organize songs & decks in one tool: duplicate, delete, toggle favorite, assign collections/folders, create/delete collection, or set worship tempo.",
            json!({
                "action": {
                    "type": "string",
                    "enum": ["duplicate", "delete", "favorite", "set_collections", "create_collection", "delete_collection", "set_tempo"]
                },
                "itemId": { "type": "string", "description": "Target item ID (required for item actions)." },
                "collections": { "type": "array", "items": { "type": "string" }, "description": "Folder names for set_collections." },
                "collectionName": { "type": "string", "description": "Folder name for create_collection / delete_collection." },
                "tempo": { "type": "string", "enum": ["slow", "medium", "fast"], "description": "Worship tempo for set_tempo." }
            }),
            &["action"],
        ),
        pkg2_tool(
            "build_schedule_from_list",
            "Match song titles or raw worship list in one call, add optional section headers + matched songs to the service schedule, and optionally auto-assign backgrounds. Returns matched items and any unmatched lines.",
            json!({
                "rawText": { "type": "string", "description": "Newline-separated list of song titles to match and add." },
                "lines": {
                    "type": "array",
                    "description": "Structured lines (string song titles or { sectionHeader, sectionColor } / { title }). Overrides rawText.",
                    "items": { "type": ["string", "object"] }
                },
                "clearExisting": { "type": "boolean", "description": "Clear existing schedule before adding (default false)." },
                "autoMatchBackgrounds": { "type": "boolean", "description": "Auto-assign video/shader backgrounds to schedule songs (default true)." }
            }),
            &[],
        ),
        pkg2_tool(
            "auto_match_backgrounds",
            "Automatically assign matching motion video backgrounds (with optional shader fallback) to songs in the current service schedule.",
            json!({
                "overwriteExisting": { "type": "boolean", "description": "Replace existing song backgrounds (default false)." },
                "allowShaderFallback": { "type": "boolean", "description": "Use GPU shader fallback if no video matches (default true)." }
            }),
            &[],
        ),
    ];

    if allow_live_control {
        defs.push(pkg2_tool(
            "control_prop",
            "Show, hide, toggle, clear, or delete overlay props on live output (requires Live Control enabled).",
            json!({
                "action": { "type": "string", "enum": ["show", "hide", "toggle", "clear_all", "delete"] },
                "propId": { "type": "string", "description": "Target prop ID (required except clear_all)." },
                "groupFilter": { "type": "string", "description": "Optional mutexGroup filter for clear_all." }
            }),
            &["action"],
        ));
    }

    defs
}
