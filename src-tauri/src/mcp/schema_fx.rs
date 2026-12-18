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
                "textAlign": { "type": "string", "enum": ["center", "lower", "top"] },
                "outlinePx": { "type": "number" },
                "outlineColor": { "type": "string" },
                "shadowStrength": { "type": "number" },
                "scrimOpacity": { "type": "number" },
                "safeMarginPct": { "type": "integer" },
                "lowerThirdBg": { "type": "boolean" },
                "backgroundMediaId": { "type": ["string", "null"] },
                "backgroundPreset": { "type": "string", "description": "Preset or custom GPU shader 'shader:<engineId>?c1=HEX&c2=HEX&ac=HEX&spd=0.5&int=0.85&scl=1.0&ang=0&bl=0&dim=0.1&v=0&sym=cross' (see get_fx_catalog for all 56 engines and params)." },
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
                "backgroundPreset": { "type": "string", "description": "Optional preset or parameterized GPU shader 'shader:<engineId>?c1=...&c2=...&ac=...&spd=...&sym=...' (see get_fx_catalog)." },
                "transition": { "type": "object", "description": "Item-level stage transition { kind, durationMs, direction }." },
                "transitionIn": { "type": ["object", "null"], "description": "Slide enter transition { kind, durationMs, direction } (null to clear)." },
                "transitionOut": { "type": ["object", "null"], "description": "Slide exit transition { kind, durationMs, direction } (null to clear)." },
                "foregroundMediaId": { "type": "string", "description": "Motion overlay video media ID from list_media (empty string clears)." },
                "foregroundBlendMode": { "type": "string", "enum": ["alpha", "screen", "lighten"] },
                "foregroundLoop": { "type": "boolean" }
            }),
            &["itemId"],
        ),
        fx_tool(
            "list_custom_backgrounds",
            "List all saved custom GPU motion backgrounds in Lumina's Background Studio.",
            json!({}),
            &[],
        ),
        fx_tool(
            "save_custom_background",
            "Design and save a custom GPU motion background to Background Studio with full creative control (engine, 3-color palette, speed, glow, scale, angle, blur, vignette, variant, symbol, audio beat sync). Optionally apply it directly to a song or global background.",
            json!({
                "id": { "type": "string", "description": "Existing custom background ID to update; omit to create new." },
                "name": { "type": "string", "description": "Descriptive name (e.g. 'Midnight Cathedral Gold', 'Calvary Crimson')." },
                "engine": { "type": "string", "description": "One of the 56 GPU shader engines from get_fx_catalog (e.g. celestialCathedral, angelicVeil, fluted, iridescence, paintedHill, gloriaStarburst, livingWater, stainedGlass, etc.)." },
                "c1": { "type": "string", "description": "Base dark hex color (e.g. '#070b18')." },
                "c2": { "type": "string", "description": "Midtone hex color (e.g. '#162a54')." },
                "ac": { "type": "string", "description": "Accent/highlight hex color (e.g. '#fbbf24')." },
                "speed": { "type": "number", "description": "Motion speed 0.1..2.0 (slow worship: 0.35-0.55, upbeat praise: 0.75-1.2)." },
                "intensity": { "type": "number", "description": "Glow/effect intensity 0.15..1.4." },
                "scale": { "type": "number", "description": "Pattern scale 0.5..2.2." },
                "angle": { "type": "number", "description": "Rotation angle 0..360 degrees." },
                "blur": { "type": "integer", "description": "Soft blur 0..16 px for lyrics readability." },
                "dim": { "type": "number", "description": "Vignette darken 0..0.8." },
                "brightness": { "type": "number", "description": "Brightness 0.4..1.8 (default 1.05)." },
                "contrast": { "type": "number", "description": "Contrast 0.6..1.6 (default 1.05)." },
                "saturation": { "type": "number", "description": "Saturation 0..1.8 (default 1.1)." },
                "variant": { "type": "integer", "description": "Engine visual variant: 0, 1, or 2." },
                "symbol": { "type": "string", "enum": ["none", "cross", "three", "arch", "star", "dove", "crown"], "description": "Optional symbol overlay (for symbolEngines: paintedHill, doorway, shatteredSun, eclipse, bethlehemStar)." },
                "audioReactive": { "type": "boolean", "description": "Enable audio beat-reactive pulse." },
                "imageId": { "type": "string", "description": "Media asset ID (only when engine is 'livingImage')." },
                "imageMotion": { "type": "string", "enum": ["none", "snow", "goldDust", "bokeh", "godRays", "embers", "starlight", "angelicRays", "candleGold"], "description": "Overlay motion for livingImage." },
                "preset": { "type": "string", "description": "Optional raw 'shader:...' string if bypassing structured fields." },
                "category": { "type": "string", "enum": ["scenic", "christmas", "light", "particles", "atmosphere", "glass", "geometric", "cosmic"], "description": "Optional category (auto-inferred from engine if omitted)." },
                "textColor": { "type": "string", "description": "Recommended lyrics hex color (e.g. '#ffffff' or '#fef3c7')." },
                "scrimOpacity": { "type": "number", "description": "Recommended lyrics scrim opacity 0..0.8." },
                "favorite": { "type": "boolean" },
                "applyToItemId": { "type": "string", "description": "Optional song/item ID to immediately apply this background to." },
                "applyGlobal": { "type": "boolean", "description": "If true, immediately set this background as global background." }
            }),
            &["name"],
        ),
        fx_tool(
            "delete_custom_background",
            "Delete a saved custom background from Background Studio by ID.",
            json!({
                "id": { "type": "string", "description": "Custom background ID from list_custom_backgrounds." }
            }),
            &["id"],
        ),
    ]
}
