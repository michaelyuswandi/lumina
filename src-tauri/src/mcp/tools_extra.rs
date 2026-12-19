use std::sync::mpsc;
use std::time::Duration;

use serde_json::{json, Value};
use tauri::{AppHandle, Manager};

use crate::commands::{broadcast_live_update, broadcast_snapshot};
use crate::state::models::{
    ObsBgMode, OutputPlacement, OutputScreen, OverrideMode, ScreenRole, ScreenTransport,
};
use crate::state::presentation_models::{ElementKind, SlideElement};
use crate::state::prop_models::{PropItem, PropOverridePolicy, PropRouting};
use crate::state::theme_models::HorizontalAlign;
use crate::state::{AppState, LiveProjectionUpdate, ProjectionSnapshot};
use crate::web::WebServerHub;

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
        keystone: None,
        keystone_grid: false,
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
    state.mcp_list_props()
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
            show_on_stage: args.get("showOnStage").and_then(Value::as_bool).unwrap_or(false),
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

fn run_on_main_sync<T: Send + 'static>(
    app: &AppHandle,
    work: impl FnOnce(&AppHandle) -> T + Send + 'static,
) -> Result<T, String> {
    let (tx, rx) = mpsc::sync_channel(1);
    let app_c = app.clone();
    app.run_on_main_thread(move || {
        let _ = tx.send(work(&app_c));
    })
    .map_err(|e| format!("Failed dispatching to main thread: {e}"))?;
    rx.recv_timeout(Duration::from_secs(4))
        .map_err(|_| "Timed out waiting for main thread window update".to_string())
}

fn sync_auto_output_live(app: &AppHandle, live: LiveProjectionUpdate) -> LiveProjectionUpdate {
    if !live.auto_open_output_on_live || live.output_open {
        return live;
    }
    let fallback = live.clone();
    run_on_main_sync(app, move |app_m| {
        let st = app_m.state::<AppState>();
        crate::commands::display::ensure_output_open_if_auto_live(app_m, &st, live)
    })
    .unwrap_or(fallback)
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
            let live = sync_auto_output_live(app, state.go_live_live(item_id, slide_idx)?);
            crate::commands::luxora::trigger_for_go_live(app, state);
            broadcast_live_update(app, &live);
            notify_activity(app, "MCP: Go Live");
            Ok(json!({ "ok": true, "overrideMode": live.override_mode, "outputOpen": live.output_open }))
        }
        "step_slide" => {
            let delta = args.get("delta").and_then(Value::as_i64).unwrap_or(1) as isize;
            let live = state.step_live_wrapped_live(delta, false)?;
            crate::commands::luxora::trigger_for_slide_step(app, state);
            broadcast_live_update(app, &live);
            Ok(json!({ "ok": true, "slideIndex": live.live.slide_index }))
        }
        "jump_section" => {
            let prefix = req_str(args, "prefix")?;
            let live = state.jump_live_section_live(prefix)?;
            crate::commands::luxora::trigger_for_slide_step(app, state);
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
            let mut live = state.set_override_live(mode)?;
            if mode == OverrideMode::Live {
                live = sync_auto_output_live(app, live);
            }
            crate::commands::luxora::trigger_for_override(app, state, mode);
            broadcast_live_update(app, &live);
            Ok(json!({ "ok": true, "overrideMode": live.override_mode, "outputOpen": live.output_open }))
        }
        "toggle_output" => {
            let cur_open = state.mcp_get_live_status()?.get("outputOpen").and_then(Value::as_bool).unwrap_or(false);
            let open = args.get("open").and_then(Value::as_bool).unwrap_or(!cur_open);
            let display_id = str_arg(args, "displayId").map(String::from);
            let snap: ProjectionSnapshot = run_on_main_sync(app, move |app_m| {
                let st = app_m.state::<AppState>();
                let hub = app_m.state::<WebServerHub>();
                let (maybe_screen, mut snap) = st.update_legacy_role_display(ScreenRole::Main, Some(open), display_id, None)?;
                if let Some(screen) = maybe_screen {
                    snap = crate::commands::screens::apply_screen_runtime(app_m, &st, &hub, &screen)?;
                }
                Ok::<_, String>(snap)
            })??;
            broadcast_snapshot(app, &snap);
            notify_activity(app, if snap.output_open { "MCP: Output opened" } else { "MCP: Output closed (Unlive)" });
            Ok(json!({ "ok": true, "outputOpen": snap.output_open }))
        }
        other => Err(format!("Unsupported live action: {other}")),
    }
}
