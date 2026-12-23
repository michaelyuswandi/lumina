use serde_json::{json, Value};

fn show_tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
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

pub fn show_tool_definitions(allow_live_control: bool) -> Vec<Value> {
    let mut defs = vec![
        show_tool(
            "select_preview",
            "Load a library/schedule item and optional slide onto the Preview Monitor without affecting Live Output.",
            json!({
                "itemId": { "type": "string", "description": "Target item ID from list_songs or get_schedule." },
                "slideIndex": { "type": "integer", "description": "Optional 0-based slide index (default 0)." }
            }),
            &["itemId"],
        ),
        show_tool(
            "update_theme",
            "Update Quick Display / global theme settings (fontSizePx, scrimOpacity, bgBlurPx, textAlign, bgFit, bgPlaybackRate, etc.). Only provided fields are changed.",
            json!({
                "fontSizePx": { "type": "integer", "description": "Font size in pixels (e.g. 34..84)." },
                "scrimOpacity": { "type": "number", "description": "Background dim/scrim opacity (0.0..0.85)." },
                "shadowStrength": { "type": "number", "description": "Text drop shadow opacity (0.0..1.0)." },
                "textAlign": { "type": "string", "enum": ["top", "center", "lower"], "description": "Vertical lyric alignment." },
                "fontFamily": { "type": "string", "description": "Font preset (system, geometric, serif, display, condensed) or system font name." },
                "transitionMs": { "type": "integer", "description": "Default transition duration in ms." },
                "safeMarginPct": { "type": "integer", "description": "Safe margin percentage." },
                "bgFit": { "type": "string", "enum": ["cover", "contain"], "description": "Motion background fit mode (cover=Fill, contain=Fit)." },
                "bgBlurPx": { "type": "integer", "description": "Background blur radius in pixels (0..16)." },
                "bgPlaybackRate": { "type": "number", "description": "Motion background video speed (0.25..2.0, e.g. 0.75, 1.0, 1.25)." }
            }),
            &[],
        ),
        show_tool(
            "set_item_audio",
            "Link or unlink an audio track from the Media Library to a song or presentation item.",
            json!({
                "itemId": { "type": "string", "description": "Target song/item ID." },
                "mediaId": { "type": ["string", "null"], "description": "Audio media ID from list_media (empty string or null to unlink)." }
            }),
            &["itemId"],
        ),
        show_tool(
            "list_macros",
            "List configured Action Pad macros (IDs, names, hotkeys, and step counts).",
            json!({}),
            &[],
        ),
        show_tool(
            "get_luxora_status",
            "Read Luxora lighting bridge status (including bridgeLocked), active scene, available scenes, chasers, showfiles, timelineCues, and assignedCueCount.",
            json!({}),
            &[],
        ),
        show_tool(
            "list_luxora_cues",
            "List all assigned Lumina Luxora lighting cues (item/schedule/section/slide mappings) and the active Luxora timeline cues.",
            json!({
                "itemId": { "type": "string", "description": "Optional item ID to filter assigned cues (matches item:, sec:, slide:, and schedule entries for that item)." }
            }),
            &[],
        ),
        show_tool(
            "set_luxora_cue",
            "Assign or clear a Luxora lighting cue using resolver key prefixes: 'item:<itemId>', 'sch:<entryId>', 'sec:<itemId>:<section>', or 'slide:<itemId>:<slideId>'.",
            json!({
                "key": {
                    "type": "string",
                    "description": "Cue key with required prefix. Priority: 'slide:<itemId>:<slideId>' > 'sec:<itemId>:<section>' (e.g. intro, verse, pre-chorus, chorus, bridge, outro, tag, instrumental, or normalized label) > 'sch:<entryId>' > 'item:<itemId>'."
                },
                "clear": { "type": "boolean", "description": "If true, removes the assigned Luxora cue for this key." },
                "cue": {
                    "type": "object",
                    "description": "LuxoraCue object: { action, sceneId, sceneLabel, fadeSec, chaserId, atmosphere, waveFx, bpm, showFilename, showName }."
                }
            }),
            &["key"],
        ),
    ];

    if allow_live_control {
        defs.push(show_tool(
            "control_stage",
            "Control the Stage Monitor: send/clear stage alerts for singers/speakers and start/pause/reset the stage countdown timer (requires Live Control enabled).",
            json!({
                "alertText": { "type": "string", "description": "Stage alert message text." },
                "alertActive": { "type": "boolean", "description": "Show (true) or hide (false) the stage alert banner." },
                "timerDurationSec": { "type": "integer", "description": "Countdown timer duration in seconds (e.g. 1800 for 30 min)." },
                "timerAction": { "type": "string", "enum": ["start", "pause", "reset"], "description": "Stage timer transport command." }
            }),
            &[],
        ));
        defs.push(show_tool(
            "control_audio",
            "Control the Audio Deck playback, volume, fade-out, seek, or audio queue (requires Live Control enabled).",
            json!({
                "trackId": { "type": ["string", "null"], "description": "Audio media ID to load (empty string or null to unload)." },
                "playing": { "type": "boolean", "description": "Play (true) or pause (false)." },
                "looping": { "type": "boolean", "description": "Loop current track." },
                "volume": { "type": "number", "description": "Volume 0.0..1.0." },
                "fadeOut": { "type": "boolean", "description": "Trigger smooth fade-out." },
                "seekSeconds": { "type": "number", "description": "Seek playback position in seconds." },
                "queueAction": {
                    "type": "string",
                    "enum": ["add", "remove", "clear", "next", "prev", "playIndex", "toggleRepeatAll"],
                    "description": "Optional audio queue operation."
                },
                "mediaId": { "type": "string", "description": "Audio media ID for queueAction='add'." },
                "index": { "type": "integer", "description": "0-based queue index for queueAction='remove' or 'playIndex'." }
            }),
            &[],
        ));
        defs.push(show_tool(
            "control_video",
            "Control live video clip playback (play/pause, loop, mute, volume, seek, playbackRate) (requires Live Control enabled).",
            json!({
                "playing": { "type": "boolean" },
                "looping": { "type": "boolean" },
                "muted": { "type": "boolean" },
                "volume": { "type": "number", "description": "Volume 0.0..1.0." },
                "seekSeconds": { "type": "number", "description": "Seek position in seconds." },
                "playbackRate": { "type": "number", "description": "Playback speed (e.g. 0.5..2.0)." }
            }),
            &[],
        ));
        defs.push(show_tool(
            "trigger_luxora_cue",
            "Trigger a live Luxora lighting cue immediately (requires Live Control enabled and Luxora sync enabled).",
            json!({
                "action": {
                    "type": "string",
                    "enum": ["triggerScene", "releaseToStandby", "setDramaAtmosphere", "controlChaser", "setWaveFx", "loadShowfile"],
                    "description": "Luxora cue action."
                },
                "sceneId": { "type": "string", "description": "Scene ID from get_luxora_status." },
                "sceneLabel": { "type": "string", "description": "Optional scene name/label." },
                "fadeSec": { "type": "number", "description": "Optional fade time in seconds." },
                "chaserId": { "type": "string", "description": "Chaser ID from get_luxora_status." },
                "atmosphere": { "type": "string", "description": "Drama atmosphere preset name." },
                "waveFx": { "type": "string", "description": "Wave FX preset name." },
                "bpm": { "type": "number", "description": "Optional BPM override." },
                "showFilename": { "type": "string", "description": "Showfile filename for loadShowfile." },
                "showName": { "type": "string", "description": "Optional showfile display name." }
            }),
            &["action"],
        ));
        defs.push(show_tool(
            "execute_macro",
            "Execute a saved Action Pad macro by ID (requires Live Control enabled). Call list_macros first to get macro IDs.",
            json!({
                "macroId": { "type": "string", "description": "Action Pad macro ID from list_macros." }
            }),
            &["macroId"],
        ));
    }

    defs
}
