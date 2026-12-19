use serde_json::{json, Value};
use tauri::AppHandle;

use crate::commands::broadcast_snapshot;
use crate::state::index_models::WorshipTempo;
use crate::state::models::{ElementKind, HorizontalAlign, SlideElement};
use crate::state::prop_models::{PropItem, PropRouting};
use crate::state::AppState;

use super::notify_activity;
use super::tools::{req_str, str_arg};
use super::tools_fx::parse_opt_transition;

pub fn parse_slide_elements(val: Option<&Value>) -> Result<Vec<SlideElement>, String> {
    let Some(arr) = val.and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::with_capacity(arr.len());
    for (idx, raw) in arr.iter().enumerate() {
        let mut obj = raw
            .as_object()
            .cloned()
            .ok_or_else(|| format!("Slide element #{idx} must be an object"))?;
        obj.entry("id").or_insert_with(|| json!(format!("el-{}", idx + 1)));
        obj.entry("xPct").or_insert_with(|| json!(10.0));
        obj.entry("yPct").or_insert_with(|| json!(15.0));
        obj.entry("wPct").or_insert_with(|| json!(80.0));
        obj.entry("hPct").or_insert_with(|| json!(20.0));
        let mut el: SlideElement = serde_json::from_value(Value::Object(obj))
            .map_err(|e| format!("Invalid SlideElement #{idx}: {e}"))?;
        if el.kind == ElementKind::Shape && matches!(el.shape_kind.as_str(), "line" | "lineArrow" | "cornerFrame") {
            if el.stroke_color.is_none() {
                el.stroke_color = Some("#f8fafc".into());
            }
            if el.stroke_width_px <= 0.0 {
                el.stroke_width_px = 4.0;
            }
        }
        out.push(el);
    }
    Ok(out)
}

fn build_preset_elements(kind: &str, args: &Value) -> Result<Vec<SlideElement>, String> {
    let headline = str_arg(args, "headline").unwrap_or("").to_string();
    let subtitle = str_arg(args, "subtitle").unwrap_or("").to_string();
    match kind {
        "lowerThird" => {
            let mut els = vec![
                SlideElement {
                    id: "lt-bg".into(), kind: ElementKind::Shape,
                    x_pct: 4.0, y_pct: 77.0, w_pct: 46.0, h_pct: 15.0,
                    shape_kind: "rounded".into(), border_radius_px: 10,
                    fill_color: "rgba(15, 23, 42, 0.86)".into(),
                    stroke_color: Some("rgba(255, 255, 255, 0.2)".into()),
                    stroke_width_px: 1.5, backdrop_blur_px: Some(10.0), z_index: 1,
                    ..SlideElement::default()
                },
                SlideElement {
                    id: "lt-head".into(), kind: ElementKind::Text,
                    x_pct: 6.0, y_pct: 78.5, w_pct: 42.0, h_pct: 7.0,
                    text: if headline.is_empty() { "Speaker".into() } else { headline },
                    font_size_px: 30, font_weight: 700, color: "#ffffff".into(),
                    align: HorizontalAlign::Left, padding_px: 2, z_index: 2,
                    ..SlideElement::default()
                },
            ];
            if !subtitle.is_empty() {
                els.push(SlideElement {
                    id: "lt-sub".into(), kind: ElementKind::Text,
                    x_pct: 6.0, y_pct: 85.0, w_pct: 42.0, h_pct: 5.5,
                    text: subtitle, font_size_px: 20, font_weight: 500, color: "#93c5fd".into(),
                    align: HorizontalAlign::Left, padding_px: 2, z_index: 3,
                    ..SlideElement::default()
                });
            }
            Ok(els)
        }
        "timer" => Ok(vec![SlideElement {
            id: "tm-1".into(), kind: ElementKind::Timer,
            x_pct: 70.0, y_pct: 5.0, w_pct: 25.0, h_pct: 12.0,
            text: headline, font_size_px: 44, font_weight: 700, color: "#ffffff".into(),
            bg_color: Some("rgba(15, 23, 42, 0.78)".into()), border_radius_px: 10, padding_px: 8,
            timer_mode: Some(str_arg(args, "timerMode").unwrap_or("countdown").into()),
            timer_duration_sec: Some(args.get("timerDurationSec").and_then(Value::as_u64).unwrap_or(300) as u32),
            timer_target_hhmm: str_arg(args, "timerTargetHhmm").map(String::from),
            timer_format: Some("mm:ss".into()), z_index: 2,
            ..SlideElement::default()
        }]),
        "qr" => {
            let qr_val = req_str(args, "qrValue")?.to_string();
            Ok(vec![SlideElement {
                id: "qr-1".into(), kind: ElementKind::QrCode,
                x_pct: 77.0, y_pct: 62.0, w_pct: 18.0, h_pct: 30.0,
                qr_value: Some(qr_val),
                qr_caption: (!headline.is_empty()).then_some(headline),
                qr_fg_color: Some("#0f172a".into()), qr_bg_color: Some("#ffffff".into()),
                border_radius_px: 10, padding_px: 10, z_index: 2,
                ..SlideElement::default()
            }])
        }
        "logo" => Ok(vec![SlideElement {
            id: "logo-1".into(),
            kind: if str_arg(args, "mediaId").is_some() { ElementKind::Image } else { ElementKind::Text },
            x_pct: 80.0, y_pct: 4.5, w_pct: 16.0, h_pct: 8.5,
            media_id: str_arg(args, "mediaId").map(String::from),
            text: if headline.is_empty() { "CHURCH".into() } else { headline },
            font_size_px: 20, font_weight: 700, color: "#ffffff".into(),
            bg_color: Some("rgba(15, 23, 42, 0.72)".into()), border_radius_px: 12, padding_px: 6,
            z_index: 2, ..SlideElement::default()
        }]),
        other => Err(format!("Unsupported presetKind: {other}")),
    }
}

pub(super) fn handle_upsert_prop(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let snap = state.snapshot()?;
    let existing = str_arg(args, "id")
        .and_then(|id| snap.props.iter().find(|p| p.id == id).cloned());
    let name = str_arg(args, "name")
        .map(String::from)
        .or_else(|| existing.as_ref().map(|p| p.name.clone()))
        .ok_or_else(|| "Missing required parameter: name".to_string())?;

    let custom_els = parse_slide_elements(args.get("elements"))?;
    let elements = if !custom_els.is_empty() {
        custom_els
    } else if let Some(pk) = str_arg(args, "presetKind") {
        build_preset_elements(pk, args)?
    } else if let Some(ref ex) = existing {
        ex.elements.clone()
    } else {
        build_preset_elements("lowerThird", args)?
    };

    let enter_tx = parse_opt_transition(args.get("enterTransition"))?.flatten()
        .or_else(|| existing.as_ref().map(|p| p.enter_transition.clone()))
        .unwrap_or_default();
    let exit_tx = match parse_opt_transition(args.get("exitTransition"))? {
        Some(v) => v,
        None => existing.as_ref().and_then(|p| p.exit_transition.clone()),
    };

    let prop = PropItem {
        id: existing.as_ref().map(|p| p.id.clone()).unwrap_or_else(|| str_arg(args, "id").unwrap_or("").to_string()),
        name: name.clone(),
        category: str_arg(args, "category").map(String::from)
            .or_else(|| existing.as_ref().map(|p| p.category.clone()))
            .unwrap_or_else(|| "Custom".into()),
        elements,
        enter_transition: enter_tx,
        exit_transition: exit_tx,
        auto_clear_sec: args.get("autoClearSec").map(|v| v.as_u64().map(|n| n as u32))
            .unwrap_or_else(|| existing.as_ref().and_then(|p| p.auto_clear_sec)),
        mutex_group: args.get("mutexGroup").map(|v| v.as_str().map(String::from))
            .unwrap_or_else(|| existing.as_ref().and_then(|p| p.mutex_group.clone())),
        z_order: existing.as_ref().map(|p| p.z_order).unwrap_or(20),
        routing: PropRouting {
            show_on_projector: args.get("showOnProjector").and_then(Value::as_bool)
                .unwrap_or_else(|| existing.as_ref().map(|p| p.routing.show_on_projector).unwrap_or(true)),
            show_on_stream: args.get("showOnStream").and_then(Value::as_bool)
                .unwrap_or_else(|| existing.as_ref().map(|p| p.routing.show_on_stream).unwrap_or(true)),
            show_on_stage: args.get("showOnStage").and_then(Value::as_bool)
                .unwrap_or_else(|| existing.as_ref().map(|p| p.routing.show_on_stage).unwrap_or(false)),
            screen_ids: existing.as_ref().map(|p| p.routing.screen_ids.clone()).unwrap_or_default(),
        },
        override_policy: existing.map(|p| p.override_policy).unwrap_or_default(),
        hotkey: None,
        updated_at_ms: 0,
    };
    let next = state.upsert_prop(prop)?;
    let saved_id = next.props.iter().rfind(|p| p.name == name).map(|p| p.id.clone()).unwrap_or_default();
    broadcast_snapshot(app, &next);
    notify_activity(app, format!("MCP: Saved prop \"{name}\""));
    Ok(json!({ "ok": true, "propId": saved_id, "name": name }))
}

pub(super) fn handle_control_prop(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
    allow_live_control: bool,
) -> Result<Value, String> {
    if !allow_live_control {
        return Err("Prop live control is disabled. Enable 'Allow AI to control Live Output' in Settings → MCP.".into());
    }
    let action = req_str(args, "action")?;
    let snap = match action {
        "show" => state.toggle_prop(req_str(args, "propId")?, Some(true))?,
        "hide" => state.toggle_prop(req_str(args, "propId")?, Some(false))?,
        "toggle" => state.toggle_prop(req_str(args, "propId")?, None)?,
        "clear_all" => state.clear_all_props(str_arg(args, "groupFilter").map(String::from))?,
        "delete" => state.delete_prop(req_str(args, "propId")?)?,
        other => return Err(format!("Unsupported control_prop action: {other}")),
    };
    broadcast_snapshot(app, &snap);
    notify_activity(app, format!("MCP: Prop {action}"));
    Ok(json!({ "ok": true, "activeProps": snap.active_props.len() }))
}

pub(super) fn handle_manage_library(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let action = req_str(args, "action")?;
    let snap = match action {
        "duplicate" => state.duplicate_song(req_str(args, "itemId")?.to_string())?,
        "delete" => state.delete_song(req_str(args, "itemId")?.to_string())?,
        "favorite" => state.toggle_favorite(req_str(args, "itemId")?.to_string())?,
        "set_collections" => {
            let id = req_str(args, "itemId")?.to_string();
            let cols: Vec<String> = args.get("collections").and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect())
                .unwrap_or_default();
            state.set_item_collections(id, cols)?
        }
        "create_collection" => state.create_collection(req_str(args, "collectionName")?.to_string())?,
        "delete_collection" => state.delete_collection(req_str(args, "collectionName")?.to_string())?,
        "set_tempo" => {
            let id = req_str(args, "itemId")?.to_string();
            let tempo = match req_str(args, "tempo")? {
                "slow" => WorshipTempo::Slow,
                "medium" => WorshipTempo::Medium,
                "fast" => WorshipTempo::Fast,
                other => return Err(format!("Invalid tempo: {other}")),
            };
            state.set_song_tempo(id, tempo)?
        }
        other => return Err(format!("Unsupported manage_library action: {other}")),
    };
    broadcast_snapshot(app, &snap);
    notify_activity(app, format!("MCP: Library {action}"));
    Ok(json!({ "ok": true, "libraryCount": snap.library.len(), "collections": snap.collections }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_slide_elements_applies_geometry_defaults() {
        let els = parse_slide_elements(Some(&json!([
            { "kind": "timer", "timerMode": "countdown", "timerDurationSec": 300 },
            { "kind": "qrCode", "qrValue": "https://church.org", "xPct": 70.0 }
        ])))
        .unwrap();
        assert_eq!(els.len(), 2);
        assert_eq!(els[0].id, "el-1");
        assert_eq!(els[0].kind, ElementKind::Timer);
        assert_eq!(els[0].timer_duration_sec, Some(300));
        assert_eq!(els[1].x_pct, 70.0);
        assert_eq!(els[1].qr_value.as_deref(), Some("https://church.org"));
    }

    #[test]
    fn parse_slide_elements_supports_fase1_to_3_fields() {
        let els = parse_slide_elements(Some(&json!([
            {
                "kind": "shape", "shapeKind": "cross", "text": "Kasih", "strokeDash": "dashed",
                "flipX": true, "groupId": "grp-1"
            },
            {
                "kind": "shape", "shapeKind": "cornerFrame"
            },
            {
                "kind": "image", "mediaId": "m-1", "cropInsetPct": [10.0, 5.0, 10.0, 5.0], "flipY": true
            }
        ])))
        .unwrap();
        assert_eq!(els[0].shape_kind, "cross");
        assert_eq!(els[0].text, "Kasih");
        assert_eq!(els[0].stroke_dash.as_deref(), Some("dashed"));
        assert!(els[0].flip_x);
        assert_eq!(els[0].group_id.as_deref(), Some("grp-1"));
        assert_eq!(els[1].stroke_color.as_deref(), Some("#f8fafc"));
        assert_eq!(els[2].crop_inset_pct, Some([10.0, 5.0, 10.0, 5.0]));
        assert!(els[2].flip_y);
    }

    #[test]
    fn build_preset_elements_supports_timer_and_qr() {
        let timer = build_preset_elements("timer", &json!({ "headline": "Mulai", "timerDurationSec": 600 })).unwrap();
        assert_eq!(timer[0].kind, ElementKind::Timer);
        assert_eq!(timer[0].timer_duration_sec, Some(600));

        let qr = build_preset_elements("qr", &json!({ "qrValue": "https://example.org", "headline": "Daftar" })).unwrap();
        assert_eq!(qr[0].kind, ElementKind::QrCode);
        assert_eq!(qr[0].qr_caption.as_deref(), Some("Daftar"));
    }
}
