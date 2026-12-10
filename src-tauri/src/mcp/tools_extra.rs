use serde_json::{json, Value};
use tauri::AppHandle;

use crate::commands::{broadcast_live_update, broadcast_snapshot};
use crate::state::models::{
    ObsBgMode, OutputPlacement, OutputScreen, OverrideMode, ScreenRole, ScreenTransport,
};
use crate::state::presentation_models::{ElementKind, SlideElement};
use crate::state::prop_models::{PropItem, PropOverridePolicy, PropRouting};
use crate::state::theme_models::HorizontalAlign;
use crate::state::AppState;

use super::notify_activity;
use super::tools::{req_str, str_arg};

pub(super) fn handle_upsert_screen(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let name = req_str(args, "name")?.to_string();
    let existing = str_arg(args, "id").and_then(|id| state.find_screen(id).ok().flatten());
    let role = match str_arg(args, "role").map(str::to_lowercase).as_deref() {
        Some("singer") => ScreenRole::Singer,
        Some("backstage") => ScreenRole::Backstage,
        Some("obs") => ScreenRole::Obs,
        Some("main") => ScreenRole::Main,
        _ => existing.as_ref().map(|s| s.role).unwrap_or(ScreenRole::Main),
    };
    let transport = match str_arg(args, "transport").map(str::to_lowercase).as_deref() {
        Some("web") => ScreenTransport::Web,
        Some("ndi") => ScreenTransport::Ndi,
        Some("display") => ScreenTransport::Display,
        _ => existing.as_ref().map(|s| s.transport).unwrap_or(
            if matches!(role, ScreenRole::Obs | ScreenRole::Backstage) {
                ScreenTransport::Web
            } else {
                ScreenTransport::Display
            },
        ),
    };
    let placement = match str_arg(args, "placement").map(str::to_lowercase).as_deref() {
        Some("fullscreen") => OutputPlacement::Fullscreen,
        Some("windowed") => OutputPlacement::Windowed,
        Some("auto") => OutputPlacement::Auto,
        _ => existing.as_ref().map(|s| s.placement).unwrap_or(OutputPlacement::Auto),
    };
    let obs_bg_mode = match str_arg(args, "obsBgMode").map(str::to_lowercase).as_deref() {
        Some("chromagreen") => ObsBgMode::ChromaGreen,
        Some("chromablue") => ObsBgMode::ChromaBlue,
        Some("solidblack") => ObsBgMode::SolidBlack,
        Some("transparent") => ObsBgMode::Transparent,
        _ => existing.as_ref().map(|s| s.obs_bg_mode).unwrap_or(ObsBgMode::Transparent),
    };
    let mut scr = existing.unwrap_or_else(|| OutputScreen {
        id: String::new(),
        name: name.clone(),
        role,
        transport,
        enabled: false,
        display_id: None,
        placement,
        follow_overrides: matches!(role, ScreenRole::Main | ScreenRole::Obs),
        obs_bg_mode,
        obs_lower_third: role == ScreenRole::Obs,
        obs_show_media: role == ScreenRole::Obs,
        font_scale_pct: 100,
        layout: None,
        ndi_stream_name: None,
        ndi_fps: 30,
        canvas_width: None,
        canvas_height: None,
        slice_region: None,
        pack_mode: None,
        content_mode: None,
    });
    scr.name = name.clone();
    scr.role = role;
    scr.transport = transport;
    scr.placement = placement;
    scr.obs_bg_mode = obs_bg_mode;
    if let Some(d) = str_arg(args, "displayId") { scr.display_id = Some(d.to_string()); }
    if let Some(f) = args.get("fontScalePct").and_then(Value::as_u64) { scr.font_scale_pct = f as u16; }
    if let Some(lt) = args.get("obsLowerThird").and_then(Value::as_bool) { scr.obs_lower_third = lt; }
    let (saved, snap) = state.upsert_screen(scr)?;
    broadcast_snapshot(app, &snap);
    notify_activity(app, format!("MCP: Updated screen \"{name}\""));
    Ok(json!({ "ok": true, "screen": saved }))
}

pub(super) fn handle_list_props(state: &AppState) -> Result<Value, String> {
    let snap = state.snapshot()?;
    let list: Vec<Value> = snap
        .props
        .iter()
        .map(|p| json!({
            "id": p.id, "name": p.name, "category": p.category,
            "autoClearSec": p.auto_clear_sec, "routing": p.routing
        }))
        .collect();
    Ok(json!({ "props": list }))
}

pub(super) fn handle_upsert_lower_third(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let name = req_str(args, "name")?.to_string();
    let headline = req_str(args, "headline")?.to_string();
    let subtitle = str_arg(args, "subtitle").unwrap_or("").to_string();
    let mut elements = vec![
        SlideElement {
            id: "lt-bg".into(), kind: ElementKind::Shape, x_pct: 4.0, y_pct: 77.0, w_pct: 46.0, h_pct: 15.0,
            shape_kind: "rounded".into(), border_radius_px: 10, fill_color: "rgba(15, 23, 42, 0.86)".into(),
            stroke_color: Some("rgba(255, 255, 255, 0.2)".into()), stroke_width_px: 1.5, backdrop_blur_px: Some(10.0),
            z_index: 1, ..SlideElement::default()
        },
        SlideElement {
            id: "lt-head".into(), kind: ElementKind::Text, x_pct: 6.0, y_pct: 78.5, w_pct: 42.0, h_pct: 7.0,
            text: headline, font_size_px: 30, font_weight: 700, color: "#ffffff".into(),
            align: HorizontalAlign::Left, padding_px: 2, z_index: 2, ..SlideElement::default()
        },
    ];
    if !subtitle.is_empty() {
        elements.push(SlideElement {
            id: "lt-sub".into(), kind: ElementKind::Text, x_pct: 6.0, y_pct: 85.0, w_pct: 42.0, h_pct: 5.5,
            text: subtitle, font_size_px: 20, font_weight: 500, color: "#93c5fd".into(),
            align: HorizontalAlign::Left, padding_px: 2, z_index: 3, ..SlideElement::default()
        });
    }
    let prop = PropItem {
        id: str_arg(args, "id").unwrap_or("").to_string(),
        name: name.clone(),
        category: "Lower Third".into(),
        elements,
        enter_transition: Default::default(),
        exit_transition: None,
        auto_clear_sec: args.get("autoClearSec").and_then(Value::as_u64).map(|n| n as u32),
        mutex_group: Some("lower-third".into()),
        z_order: 25,
        routing: PropRouting {
            show_on_projector: args.get("showOnProjector").and_then(Value::as_bool).unwrap_or(true),
            show_on_stream: args.get("showOnStream").and_then(Value::as_bool).unwrap_or(true),
            screen_ids: Vec::new(),
        },
        override_policy: PropOverridePolicy::default(),
        hotkey: None,
        updated_at_ms: 0,
    };
    let snap = state.upsert_prop(prop)?;
    broadcast_snapshot(app, &snap);
    notify_activity(app, format!("MCP: Saved lower-third \"{name}\""));
    Ok(json!({ "ok": true, "name": name }))
}

pub(super) fn handle_control_live(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
    allow_live_control: bool,
) -> Result<Value, String> {
    if !allow_live_control {
        return Err("Live control is disabled. Enable 'Allow AI to control Live Output' in Settings > AI Agents (MCP).".into());
    }
    match req_str(args, "action")? {
        "go_live" => {
            let item_id = str_arg(args, "itemId").map(String::from);
            let slide_idx = args.get("slideIndex").and_then(Value::as_u64).map(|n| n as usize);
            let live = state.go_live_live(item_id, slide_idx)?;
            broadcast_live_update(app, &live);
            Ok(json!({ "ok": true, "overrideMode": live.override_mode }))
        }
        "step_slide" => {
            let delta = args.get("delta").and_then(Value::as_i64).unwrap_or(1) as isize;
            let live = state.step_live_wrapped_live(delta, false)?;
            broadcast_live_update(app, &live);
            Ok(json!({ "ok": true, "slideIndex": live.live.slide_index }))
        }
        "set_override" => {
            let mode = match req_str(args, "mode")? {
                "clearText" => OverrideMode::ClearText,
                "logo" => OverrideMode::Logo,
                "blackout" => OverrideMode::Blackout,
                _ => OverrideMode::Live,
            };
            let live = state.set_override_live(mode)?;
            broadcast_live_update(app, &live);
            Ok(json!({ "ok": true, "overrideMode": live.override_mode }))
        }
        other => Err(format!("Unsupported live action: {other}")),
    }
}
