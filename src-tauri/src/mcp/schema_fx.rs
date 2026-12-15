use serde_json::{json, Value};

fn fx_tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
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

pub fn fx_tool_definitions() -> Vec<Value> {
    vec![
        fx_tool(
            "get_fx_catalog",
            "Return compact catalog of valid renderModes, textFinishes, kinetic slideTransitions, exitStyles, idleMotions, stageTransitions, blendModes, and shaderPresets. Call once when generating templates or FX.",
            json!({}),
            &[],
        ),
        fx_tool(
            "upsert_template",
            "Create or update a visual/motion template (font, colors, shader/bg preset, renderMode, textFinish, glow, depth3d, kinetic transitionType, lineStaggerMs, exitStyle, idleMotion). Merges fields when id is provided.",
            json!({
                "id": { "type": "string", "description": "Existing template ID to update; omit to create new." },
                "name": { "type": "string", "description": "Template name." },
                "fontFamily": { "type": "string", "description": "system, geometric, serif, display, condensed, or custom font name." },
                "fontSizePx": { "type": "integer" },
                "fontWeight": { "type": "integer" },
                "textColor": { "type": "string", "description": "Hex color (e.g. #ffffff)." },
                "uppercase": { "type": "boolean" },
                "lineHeight": { "type": "number" },
                "horizontalAlign": { "type": "string", "enum": ["left", "center", "right"] },
                "textAlign": { "type": "string", "enum": ["center", "lowerThird", "top"] },
                "outlinePx": { "type": "number" },
                "outlineColor": { "type": "string" },
                "shadowStrength": { "type": "number" },
                "scrimOpacity": { "type": "number" },
                "safeMarginPct": { "type": "integer" },
                "lowerThirdBg": { "type": "boolean" },
                "backgroundMediaId": { "type": ["string", "null"] },
                "backgroundPreset": { "type": "string", "description": "Preset or 'shader:<engineId>' (see get_fx_catalog)." },
                "renderMode": { "type": "string", "enum": ["flat", "kinetic", "stage3d"] },
                "transitionType": { "type": "string", "description": "Kinetic text transition (see get_fx_catalog)." },
                "transitionMs": { "type": "integer" },
                "lineStaggerMs": { "type": "integer" },
                "exitStyle": { "type": "string", "enum": ["softFade", "blurOut", "driftUp", "driftDown", "zoomOut", "cut"] },
                "exitMs": { "type": "integer" },
                "idleMotion": { "type": "string", "enum": ["none", "breathe", "float"] },
                "textFinish": { "type": "string", "enum": ["solid", "glow", "depth3d", "reflectiveGlass", "gradient"] },
                "glowStrength": { "type": "number" },
                "depth3dPx": { "type": "number" },
                "perspectiveTilt": { "type": "number" },
                "particleAmount": { "type": "number" },
                "videoReactive": { "type": "boolean" },
                "blendMode": { "type": "string", "enum": ["normal", "screen", "soft-light"] },
                "bgBlurPx": { "type": ["integer", "null"] },
                "bgPlaybackRate": { "type": ["number", "null"] },
                "bgTransitionMs": { "type": ["integer", "null"] },
                "applyToActive": { "type": "boolean", "description": "If true, sets this template as the active default." }
            }),
            &[],
        ),
        fx_tool(
            "set_motion_fx",
            "Set Render/Motion FX, styleOverride, shader backgroundPreset, stage transitions, and foreground motion video on an item or specific slide in one call.",
            json!({
                "itemId": { "type": "string", "description": "Target song or presentation ID." },
                "slideIndex": { "type": "integer", "description": "Optional 0-based slide index. Omit to apply styleOverride to item and foreground/transitions across all slides." },
                "clearStyle": { "type": "boolean", "description": "If true, clears existing styleOverride." },
                "styleOverride": { "type": "object", "description": "Partial style/motion override (renderMode, textFinish, glowStrength, depth3dPx, transitionType, transitionMs, lineStaggerMs, exitStyle, idleMotion, fontFamily, textColor, blendMode, etc.)." },
                "backgroundPreset": { "type": "string", "description": "Optional preset or 'shader:<engineId>'." },
                "transition": { "type": "object", "description": "Item-level stage transition { kind, durationMs, direction }." },
                "transitionIn": { "type": ["object", "null"], "description": "Slide enter transition { kind, durationMs, direction } (null to clear)." },
                "transitionOut": { "type": ["object", "null"], "description": "Slide exit transition { kind, durationMs, direction } (null to clear)." },
                "foregroundMediaId": { "type": "string", "description": "Motion overlay video media ID from list_media (empty string clears)." },
                "foregroundBlendMode": { "type": "string", "enum": ["alpha", "screen", "lighten"] },
                "foregroundLoop": { "type": "boolean" }
            }),
            &["itemId"],
        ),
    ]
}
