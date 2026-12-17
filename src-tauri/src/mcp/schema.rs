use serde_json::{json, Value};

fn tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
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

pub fn tool_definitions(allow_live_control: bool) -> Vec<Value> {
    let mut defs = vec![
        tool(
            "list_songs",
            "List or search songs and library items in Lumina. Returns item IDs, titles, authors, kind, and slide counts.",
            json!({
                "query": { "type": "string", "description": "Optional search text (title, author, or lyrics)." },
                "kind": { "type": "string", "description": "Optional filter: song, scripture, presentation, video, image." },
                "limit": { "type": "integer", "description": "Max items to return (default 40, max 150)." }
            }),
            &[],
        ),
        tool(
            "get_song",
            "Read full slide lyrics and metadata for a specific song or presentation item by ID.",
            json!({ "itemId": { "type": "string", "description": "The item ID from list_songs or get_schedule." } }),
            &["itemId"],
        ),
        tool(
            "upsert_song",
            "Create a new worship song or update an existing one safely (never interrupts live output). Use section headers like [V1], [PC], [C], [B] in lyrics.",
            json!({
                "id": { "type": "string", "description": "Optional existing song ID to update; omit to create new." },
                "title": { "type": "string", "description": "Song title." },
                "author": { "type": "string", "description": "Song author/artist (optional)." },
                "lyrics": { "type": "string", "description": "Song lyrics with section tags like [V1], [C], [B] separated by blank lines." },
                "templateId": { "type": "string", "description": "Optional template ID from list_templates." },
                "backgroundPreset": { "type": "string", "description": "Optional preset or 'shader:<engineId>'." },
                "styleOverride": { "type": "object", "description": "Optional partial SongStyleOverride (renderMode, textFinish, glowStrength, depth3dPx, transitionType, lineStaggerMs, etc.)." },
                "addToSchedule": { "type": "boolean", "description": "If true, also appends the song to the current service schedule." }
            }),
            &["title", "lyrics"],
        ),
        tool(
            "upsert_presentation",
            "Create or update a presentation / announcement / sermon deck from structured slides. Supports rich SlideElement[] layouts (28 shapes, text inside shapes, dashed/dotted strokes, flipX/flipY, groupId, image cropInsetPct), 56 GPU shaders / Background Studio presets, and applyBackgroundToAllSlides.",
            json!({
                "id": { "type": "string", "description": "Optional existing presentation ID to update." },
                "title": { "type": "string", "description": "Deck title (e.g. Warta Jemaat, Khotbah Minggu)." },
                "slides": {
                    "type": "array",
                    "description": "Ordered slides with label, text lines, and optional rich elements.",
                    "items": {
                        "type": "object",
                        "properties": {
                            "label": { "type": "string" },
                            "lines": { "type": "string" },
                            "elements": { "type": "array", "description": "Optional SlideElement[] (text, shape, image, video, qrCode, timer, liveInput). Shape supports 28 shapeKind values (call get_fx_catalog), text inside shape, fillGradient, strokeColor, strokeWidthPx, strokeDash ('solid'|'dashed'|'dotted'), backdropBlurPx, boxShadow. All elements support xPct/yPct/wPct/hPct, rotationDeg, flipX, flipY, groupId. Images support cropInsetPct [top,right,bottom,left]." },
                            "durationSec": { "type": ["integer", "null"], "description": "Auto-advance duration in seconds." },
                            "sendToStream": { "type": ["boolean", "null"] },
                            "backgroundMediaId": { "type": ["string", "null"], "description": "Optional mediaId from list_media." },
                            "backgroundPreset": { "type": "string", "description": "Preset or 'shader:<engineId>?...' (including Background Studio presets)." },
                            "backgroundColor": { "type": "string" },
                            "scrimOpacity": { "type": "number", "description": "Dark scrim overlay 0.0..0.85." },
                            "transitionIn": { "type": "object" },
                            "transitionOut": { "type": "object" },
                            "styleOverride": { "type": "object" },
                            "foregroundMediaId": { "type": "string" },
                            "foregroundBlendMode": { "type": "string", "enum": ["alpha", "screen", "lighten"] },
                            "foregroundLoop": { "type": "boolean" }
                        },
                        "required": []
                    }
                },
                "templateId": { "type": "string" },
                "backgroundPreset": { "type": "string", "description": "Deck-level preset or 'shader:<engineId>?...'." },
                "backgroundMediaId": { "type": ["string", "null"], "description": "Optional deck-level background mediaId." },
                "applyBackgroundToAllSlides": { "type": "boolean", "description": "If true, applies deck/first-slide backgroundPreset, backgroundMediaId, backgroundColor, and scrimOpacity to every slide." },
                "styleOverride": { "type": "object", "description": "Optional item-level render/motion styleOverride." },
                "transition": { "type": "object", "description": "Optional default stage transition { kind, durationMs, direction }." },
                "sendToStream": { "type": "boolean" },
                "loopEnabled": { "type": "boolean" },
                "loopIntervalSec": { "type": "integer" },
                "addToSchedule": { "type": "boolean", "description": "If true, adds the deck to the current service schedule." }
            }),
            &["title", "slides"],
        ),
        tool(
            "search_bible",
            "Search the local Bible database by reference (e.g. 'Yoh 3:16-18', 'Mazmur 23:1-6') or keyword.",
            json!({
                "query": { "type": "string", "description": "Scripture reference or search keywords." },
                "version": { "type": "string", "description": "Optional Bible version (e.g. 'TB')." }
            }),
            &["query"],
        ),
        tool(
            "add_bible_to_schedule",
            "Look up Bible verses by reference (e.g. 'Yohanes 3:16-18') and add them directly to the service schedule.",
            json!({
                "reference": { "type": "string", "description": "Scripture reference like 'Yoh 3:16-18' or 'Mazmur 23:1-6'." },
                "version": { "type": "string", "description": "Optional Bible version (default TB)." },
                "index": { "type": "integer", "description": "Optional 0-based position in schedule." }
            }),
            &["reference"],
        ),
        tool(
            "get_schedule",
            "Read the current service schedule entries, section headers, and active preview/live summary.",
            json!({}),
            &[],
        ),
        tool(
            "get_live_status",
            "Read compact live output state: outputOpen, stageOpen, overrideMode, preview item/slide, active live item/slide, active props, audio deck, and screens.",
            json!({}),
            &[],
        ),
        tool(
            "add_schedule_section",
            "Insert a colored section divider into the service schedule (e.g. 'Praise & Worship', 'Firman Tuhan').",
            json!({
                "title": { "type": "string", "description": "Section header label." },
                "color": { "type": "string", "description": "Optional hex color (default #3b82f6)." },
                "index": { "type": "integer", "description": "Optional 0-based insert position." }
            }),
            &["title"],
        ),
        tool(
            "add_to_schedule",
            "Add an existing library item (song, deck, media) to the service schedule.",
            json!({
                "itemId": { "type": "string", "description": "Library item ID." },
                "index": { "type": "integer", "description": "Optional 0-based insert position." }
            }),
            &["itemId"],
        ),
        tool(
            "reorder_schedule",
            "Move a schedule entry to a new 0-based index.",
            json!({
                "entryId": { "type": "string", "description": "Schedule entryId from get_schedule." },
                "targetIndex": { "type": "integer", "description": "New 0-based position." }
            }),
            &["entryId", "targetIndex"],
        ),
        tool(
            "remove_from_schedule",
            "Remove an entry or section from the service schedule.",
            json!({ "entryId": { "type": "string", "description": "Schedule entryId to remove." } }),
            &["entryId"],
        ),
        tool(
            "list_templates",
            "List visual slide templates / looks available in Lumina.",
            json!({}),
            &[],
        ),
        tool(
            "apply_template",
            "Apply a visual template to a song or item.",
            json!({
                "itemId": { "type": "string", "description": "Target item ID." },
                "templateId": { "type": "string", "description": "Template ID from list_templates (omit or empty to clear)." }
            }),
            &["itemId"],
        ),
        tool(
            "list_media",
            "List media assets (videos, images, audio) in Lumina's media library.",
            json!({
                "kind": { "type": "string", "description": "Optional filter: bgVideo, clipVideo, bgImage, audio, logo." }
            }),
            &[],
        ),
        tool(
            "set_item_background",
            "Assign a background media asset to a specific song/item, or globally if itemId is omitted.",
            json!({
                "mediaId": { "type": "string", "description": "Media asset ID from list_media (empty string to clear)." },
                "itemId": { "type": "string", "description": "Optional target item ID; omit to set global background." }
            }),
            &[],
        ),
        tool(
            "list_screens",
            "List all configured output screens (Main Audience, Singer Stage, Backstage, OBS) and connected physical displays.",
            json!({}),
            &[],
        ),
        tool(
            "upsert_screen",
            "Create or update an output screen profile (Audience, Singer Stage, Backstage, or OBS stream).",
            json!({
                "id": { "type": "string", "description": "Existing screen ID to update, or omit to create a new screen." },
                "name": { "type": "string", "description": "Display name for the screen." },
                "role": { "type": "string", "description": "main, singer, backstage, or obs." },
                "transport": { "type": "string", "description": "display, web, or ndi." },
                "placement": { "type": "string", "description": "auto, fullscreen, or windowed." },
                "displayId": { "type": "string", "description": "Optional physical display ID from list_screens." },
                "fontScalePct": { "type": "integer", "description": "Optional font scale 60..160 (default 100)." },
                "obsBgMode": { "type": "string", "description": "For OBS: transparent, chromaGreen, chromaBlue, or solidBlack." },
                "obsLowerThird": { "type": "boolean", "description": "For OBS: render lyrics as lower-third." }
            }),
            &["name"],
        ),
        tool(
            "list_props",
            "List overlay props (lower-thirds, countdowns, logo bugs, QR codes).",
            json!({}),
            &[],
        ),
    ];

    defs.extend(super::schema_fx::fx_tool_definitions());
    defs.extend(super::schema_pkg2::pkg2_tool_definitions(allow_live_control));
    defs.extend(super::schema_show::show_tool_definitions(allow_live_control));

    if allow_live_control {
        defs.push(tool(
            "control_live",
            "Control active live output (requires 'Allow AI to control Live Output' enabled in Settings).",
            json!({
                "action": { "type": "string", "enum": ["go_live", "step_slide", "jump_section", "set_override", "toggle_output"], "description": "Live action to execute." },
                "itemId": { "type": "string", "description": "For go_live: target item ID." },
                "slideIndex": { "type": "integer", "description": "For go_live: 0-based slide index." },
                "delta": { "type": "integer", "description": "For step_slide: +1 or -1." },
                "prefix": { "type": "string", "description": "For jump_section: section prefix (e.g. 'V', 'C', 'B', 'PC')." },
                "mode": { "type": "string", "enum": ["live", "clearText", "logo", "blackout"], "description": "For set_override." },
                "open": { "type": "boolean", "description": "For toggle_output: true to open 2nd screen, false to unlive/close; omit to toggle." },
                "displayId": { "type": "string", "description": "Optional target display ID for toggle_output." }
            }),
            &["action"],
        ));
    }

    defs
}

pub fn tool_counts(allow_live_control: bool) -> (usize, usize) {
    let all = tool_definitions(allow_live_control);
    let live = if allow_live_control {
        all.iter()
            .filter(|t| {
                matches!(
                    t.get("name").and_then(Value::as_str),
                    Some(
                        "control_live"
                            | "control_prop"
                            | "control_stage"
                            | "control_audio"
                            | "control_video"
                            | "trigger_luxora_cue"
                            | "execute_macro"
                    )
                )
            })
            .count()
    } else {
        0
    };
    (all.len().saturating_sub(live), live)
}
