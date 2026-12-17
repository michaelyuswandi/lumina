use serde_json::{json, Value};
use tauri::AppHandle;

use crate::commands::broadcast_snapshot;
use crate::state::fx_ops::{merge_template, MotionFxUpdate};
use crate::state::models::{HorizontalAlign, PresentationTemplate, TextAlignMode, TransitionSpec};
use crate::state::theme_models::{
    SlideTransitionType, TextExitStyle, TextFinishStyle, TextIdleMotion, TextRenderMode,
};
use crate::state::AppState;

use super::notify_activity;
use super::tools::{req_str, str_arg};

fn default_template() -> PresentationTemplate {
    PresentationTemplate {
        id: String::new(),
        name: "AI Generated Template".into(),
        font_family: "geometric".into(),
        font_size_px: 56,
        font_weight: 700,
        text_color: "#ffffff".into(),
        uppercase: false,
        line_height: 1.25,
        horizontal_align: HorizontalAlign::Center,
        text_align: TextAlignMode::Center,
        outline_px: 0.0,
        outline_color: "#000000".into(),
        shadow_strength: 0.8,
        scrim_opacity: 0.42,
        safe_margin_pct: 8,
        lower_third_bg: false,
        background_media_id: None,
        background_preset: "slate-amber".into(),
        render_mode: TextRenderMode::Kinetic,
        transition_type: SlideTransitionType::Fade,
        text_finish: TextFinishStyle::Solid,
        glow_strength: 0.35,
        depth_3d_px: 8.0,
        perspective_tilt: 0.25,
        particle_amount: 0.45,
        video_reactive: true,
        blend_mode: "normal".into(),
        transition_ms: 380,
        line_stagger_ms: 45,
        exit_style: TextExitStyle::SoftFade,
        exit_ms: 320,
        idle_motion: TextIdleMotion::None,
        bg_blur_px: None,
        bg_playback_rate: None,
        bg_transition_ms: None,
    }
}

pub fn parse_opt_transition(val: Option<&Value>) -> Result<Option<Option<TransitionSpec>>, String> {
    let Some(v) = val else { return Ok(None) };
    if v.is_null() {
        return Ok(Some(None));
    }
    let spec: TransitionSpec =
        serde_json::from_value(v.clone()).map_err(|e| format!("Invalid transition spec: {e}"))?;
    Ok(Some(Some(spec)))
}

pub(super) fn handle_get_fx_catalog() -> Value {
    let mut base = json!({
        "renderModes": ["flat", "kinetic", "stage3d"],
        "textFinishes": ["solid", "glow", "depth3d", "reflectiveGlass", "gradient"],
        "blendModes": ["normal", "screen", "soft-light"],
        "foregroundBlendModes": ["alpha", "screen", "lighten"],
        "slideTransitions": [
            "fade", "blurRise", "cinemaTracking", "staggerLines", "zoomDepth", "slideUp",
            "sweepWipe", "cut", "autoSection", "letterCascade", "kineticSplit", "chorusEcho",
            "accentFrame", "wordRise", "wordBlur", "softTypewriter", "horizonSplit"
        ],
        "exitStyles": ["softFade", "blurOut", "driftUp", "driftDown", "zoomOut", "cut"],
        "idleMotions": ["none", "breathe", "float"],
        "stageTransitions": ["cut", "fade", "crossfade", "zoom", "push", "wipe", "door", "blurFade", "ripple"],
        "directions": ["left", "right", "up", "down", "topLeft", "topRight", "bottomLeft", "bottomRight"],
        "backgroundPresets": ["slate-amber", "deep-ocean", "charcoal-emerald", "obsidian-gold", "pure-black"],
        "elementKinds": ["text", "shape", "image", "video", "qrCode", "timer", "liveInput", "programPreview"],
        "elementEntrances": ["none", "fadeIn", "riseUp", "slideLeft", "slideRight", "zoomIn", "blurReveal", "typeReveal"],
        "elementEmphasis": ["none", "pulse", "float", "subtleZoom", "shimmer"],
        "boxShadows": ["none", "soft", "medium", "dramatic"],
        "strokeDashStyles": ["solid", "dashed", "dotted"],
        "shapeKindsByCategory": {
            "basic": ["rounded", "rect", "pill", "circle", "triangle", "diamond", "pentagon", "hexagon", "octagon"],
            "arrows": ["line", "lineArrow", "arrowRight", "arrowLeft", "arrowUp", "arrowDown", "doubleArrow"],
            "badges": ["badge", "star", "burst", "parallelogram", "speechBubble", "ring"],
            "church": ["cross", "heart", "sparkle", "shield", "banner", "cornerFrame"]
        },
        "shapeKinds": [
            "rounded", "rect", "pill", "circle", "triangle", "diamond", "pentagon", "hexagon", "octagon",
            "line", "lineArrow", "arrowRight", "arrowLeft", "arrowUp", "arrowDown", "doubleArrow",
            "badge", "star", "burst", "parallelogram", "speechBubble", "ring",
            "cross", "heart", "sparkle", "shield", "banner", "cornerFrame"
        ],
        "slideElementFields": {
            "geometry": "xPct, yPct, wPct, hPct (0..100), rotationDeg, flipX, flipY, zIndex, opacity, groupId",
            "shape": "shapeKind (28 shapes above), fillColor, fillGradient (CSS linear-gradient), strokeColor, strokeWidthPx, strokeDash (solid|dashed|dotted), borderRadiusPx, backdropBlurPx, boxShadow, plus optional text/fontSizePx/fontWeight/color inside non-line shapes",
            "image": "mediaId, fit (contain|cover|fill), borderRadiusPx, cropInsetPct ([top, right, bottom, left] 0..45%), imgBrightness, imgContrast, imgSaturate, imgBlurPx"
        },
        "tempos": ["slow", "medium", "fast"],
        "propPresetKinds": ["lowerThird", "timer", "qr", "logo"]
    });
    if let (Some(dst), Some(src)) = (base.as_object_mut(), super::shader_catalog::shader_catalog_fields().as_object()) {
        for (k, v) in src {
            dst.insert(k.clone(), v.clone());
        }
    }
    base
}

pub(super) fn handle_upsert_template(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let snap = state.snapshot()?;
    let existing_id = str_arg(args, "id");
    let base = match existing_id {
        Some(id) => snap
            .templates
            .iter()
            .find(|t| t.id == id)
            .cloned()
            .ok_or_else(|| format!("Template not found: {id}"))?,
        None => default_template(),
    };
    let tpl = merge_template(&base, args)?;
    let before_ids: Vec<String> = snap.templates.iter().map(|t| t.id.clone()).collect();
    let mut next = state.upsert_template(tpl.clone())?;
    let resolved_id = if !tpl.id.trim().is_empty() {
        tpl.id.clone()
    } else {
        next.templates
            .iter()
            .find(|t| !before_ids.contains(&t.id))
            .map(|t| t.id.clone())
            .unwrap_or_default()
    };
    let apply_active = args
        .get("applyToActive")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if apply_active && !resolved_id.is_empty() {
        next = state.set_active_template(resolved_id.clone())?;
    }
    broadcast_snapshot(app, &next);
    notify_activity(app, format!("MCP: Saved template \"{}\"", tpl.name));
    Ok(json!({
        "ok": true,
        "templateId": resolved_id,
        "name": tpl.name,
        "active": next.active_template_id == resolved_id
    }))
}

pub(super) fn handle_set_motion_fx(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let item_id = req_str(args, "itemId")?.to_string();
    let slide_index = args
        .get("slideIndex")
        .and_then(Value::as_u64)
        .map(|n| n as usize);
    let clear_style = args
        .get("clearStyle")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let style_patch = args.get("styleOverride").filter(|v| !v.is_null()).cloned();
    let background_preset = str_arg(args, "backgroundPreset").map(String::from);
    let item_transition = parse_opt_transition(args.get("transition"))?;
    let slide_transition_in = parse_opt_transition(args.get("transitionIn"))?;
    let slide_transition_out = parse_opt_transition(args.get("transitionOut"))?;
    let foreground_media_id = args
        .get("foregroundMediaId")
        .and_then(Value::as_str)
        .map(String::from);
    let foreground_blend_mode = args
        .get("foregroundBlendMode")
        .and_then(Value::as_str)
        .map(String::from);
    let foreground_loop = args.get("foregroundLoop").and_then(Value::as_bool);

    let snap = state.apply_motion_fx(MotionFxUpdate {
        item_id: item_id.clone(),
        slide_index,
        clear_style,
        style_patch,
        background_preset,
        item_transition,
        slide_transition_in,
        slide_transition_out,
        foreground_media_id,
        foreground_blend_mode,
        foreground_loop,
    })?;

    broadcast_snapshot(app, &snap);
    notify_activity(app, format!("MCP: Updated motion/FX on \"{item_id}\""));
    Ok(json!({
        "ok": true,
        "itemId": item_id,
        "slideIndex": slide_index
    }))
}
