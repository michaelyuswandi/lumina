use serde_json::{json, Value};
use tauri::AppHandle;

use crate::commands::broadcast_snapshot;
use crate::state::models::CustomBackground;
use crate::state::AppState;

use super::notify_activity;
use super::shader_catalog::{infer_category, SYMBOL_ENGINES, VALID_ENGINES, VALID_MOTIONS, VALID_SYMBOLS};
use super::tools::{req_str, str_arg};

fn norm_hex(raw: &str) -> Option<String> {
    let h = raw.trim().trim_start_matches('#');
    if h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(h.to_ascii_lowercase())
    } else {
        None
    }
}

fn build_shader_preset_from_args(args: &Value) -> Result<(String, String), String> {
    if let Some(raw) = str_arg(args, "preset") {
        let eng = raw.strip_prefix("shader:").unwrap_or(raw).split('?').next().unwrap_or("bokeh");
        return Ok((raw.to_string(), infer_category(eng).to_string()));
    }
    let engine = req_str(args, "engine")?;
    if !VALID_ENGINES.contains(&engine) {
        return Err(format!("Unknown shader engine: {engine}. Call get_fx_catalog for valid engines."));
    }
    let mut qs: Vec<String> = Vec::new();
    for (arg_k, param_k) in [("c1", "c1"), ("c2", "c2"), ("ac", "ac")] {
        if let Some(v) = str_arg(args, arg_k).and_then(norm_hex) {
            qs.push(format!("{param_k}={v}"));
        }
    }
    let push_f = |qs: &mut Vec<String>, arg_k: &str, param_k: &str, lo: f64, hi: f64| {
        if let Some(n) = args.get(arg_k).and_then(Value::as_f64) {
            qs.push(format!("{param_k}={:.2}", n.clamp(lo, hi)));
        }
    };
    let cat = infer_category(engine);
    if args.get("speed").is_none() {
        qs.push("spd=0.50".into());
    } else {
        push_f(&mut qs, "speed", "spd", 0.1, 2.5);
    }
    push_f(&mut qs, "intensity", "int", 0.1, 1.5);
    push_f(&mut qs, "scale", "scl", 0.4, 2.5);
    if let Some(ang) = args.get("angle").and_then(Value::as_f64) {
        qs.push(format!("ang={}", (ang.clamp(0.0, 360.0)).round() as i32));
    }
    if let Some(bl) = args.get("blur").and_then(Value::as_f64) {
        qs.push(format!("bl={}", (bl.clamp(0.0, 18.0)).round() as i32));
    } else if matches!(cat, "particles" | "geometric") || matches!(engine, "festiveConfetti" | "gloriaStarburst" | "triumphBurst") {
        qs.push("bl=2".into());
    }
    if args.get("dim").is_none() {
        qs.push("dim=0.14".into());
    } else {
        push_f(&mut qs, "dim", "dim", 0.0, 0.85);
    }
    push_f(&mut qs, "brightness", "br", 0.4, 1.8);
    push_f(&mut qs, "contrast", "ct", 0.6, 1.6);
    push_f(&mut qs, "saturation", "sat", 0.0, 1.8);
    if let Some(v) = args.get("variant").and_then(Value::as_u64) {
        qs.push(format!("v={}", v.min(2)));
    }
    if let Some(sym) = str_arg(args, "symbol") {
        if !VALID_SYMBOLS.contains(&sym) {
            return Err(format!("Invalid symbol '{sym}'. Valid: {}", VALID_SYMBOLS.join(", ")));
        }
        if sym != "none" && SYMBOL_ENGINES.contains(&engine) {
            qs.push(format!("sym={sym}"));
        }
    }
    if args.get("audioReactive").and_then(Value::as_bool) == Some(true) {
        qs.push("aud=1".into());
    }
    if let Some(img) = str_arg(args, "imageId") {
        qs.push(format!("img={img}"));
    }
    if let Some(mot) = str_arg(args, "imageMotion") {
        if VALID_MOTIONS.contains(&mot) {
            qs.push(format!("mot={mot}"));
        }
    }
    let preset = if qs.is_empty() {
        format!("shader:{engine}")
    } else {
        format!("shader:{engine}?{}", qs.join("&"))
    };
    Ok((preset, infer_category(engine).to_string()))
}

pub(super) fn handle_list_custom_backgrounds(state: &AppState) -> Result<Value, String> {
    let snap = state.snapshot()?;
    Ok(json!({
        "count": snap.custom_backgrounds.len(),
        "backgrounds": snap.custom_backgrounds
    }))
}

pub(super) fn handle_save_custom_background(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let name = req_str(args, "name")?.to_string();
    let (preset, inferred_cat) = build_shader_preset_from_args(args)?;
    let category = str_arg(args, "category").unwrap_or(&inferred_cat).to_string();
    let id = str_arg(args, "id").unwrap_or("").to_string();
    let favorite = args.get("favorite").and_then(Value::as_bool).unwrap_or(false);
    let text_color = str_arg(args, "textColor").map(String::from);
    let scrim_opacity = args
        .get("scrimOpacity")
        .and_then(Value::as_f64)
        .map(|v| v.clamp(0.0, 0.85) as f32);

    let bg = CustomBackground {
        id: id.clone(),
        name: name.clone(),
        category: category.clone(),
        preset: preset.clone(),
        favorite,
        text_color: text_color.clone(),
        scrim_opacity,
    };
    let mut snap = state.upsert_custom_background(bg)?;
    let saved_id = if !id.is_empty() {
        id
    } else {
        snap.custom_backgrounds.first().map(|b| b.id.clone()).unwrap_or_default()
    };

    let applied_item = str_arg(args, "applyToItemId").map(String::from);
    if let Some(item_id) = applied_item.clone() {
        snap = state.set_background_preset(Some(preset.clone()), Some(item_id.clone()), None)?;
        let mut style_patch = serde_json::Map::new();
        if let Some(ref tc) = text_color {
            style_patch.insert("textColor".into(), json!(tc));
        }
        if let Some(sc) = scrim_opacity {
            style_patch.insert("scrimOpacity".into(), json!(sc));
        }
        if !style_patch.is_empty() {
            snap = state.apply_motion_fx(crate::state::fx_ops::MotionFxUpdate {
                item_id, slide_index: None, clear_style: false,
                style_patch: Some(Value::Object(style_patch)),
                background_preset: None, item_transition: None, slide_transition_in: None,
                slide_transition_out: None, foreground_media_id: None, foreground_blend_mode: None,
                foreground_loop: None,
            })?;
        }
    }
    let apply_global = args.get("applyGlobal").and_then(Value::as_bool).unwrap_or(false);
    if apply_global {
        snap = state.set_background_preset(Some(preset.clone()), None, None)?;
    }
    broadcast_snapshot(app, &snap);
    notify_activity(app, format!("MCP: Saved custom background \"{name}\""));
    Ok(json!({
        "ok": true,
        "id": saved_id,
        "name": name,
        "category": category,
        "preset": preset,
        "appliedToItemId": applied_item,
        "appliedGlobal": apply_global
    }))
}

pub(super) fn handle_delete_custom_background(
    app: &AppHandle,
    state: &AppState,
    args: &Value,
) -> Result<Value, String> {
    let id = req_str(args, "id")?.to_string();
    let snap = state.delete_custom_background(id.clone())?;
    broadcast_snapshot(app, &snap);
    notify_activity(app, format!("MCP: Deleted custom background \"{id}\""));
    Ok(json!({ "ok": true, "deletedId": id }))
}
