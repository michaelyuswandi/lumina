use serde_json::Value;

use crate::state::models::{PresentationItem, Slide};

use super::helpers::{abbreviate_label, make_song_item, strip_bom};

/// Parse a FreeShow `.show` or `.json` file.
/// Supports both `[id, { showObj }]` tuple format and `{ name, slides, layouts, ... }` object format.
pub fn parse_freeshow(raw: &str, fallback_title: &str, seq: usize) -> Result<PresentationItem, String> {
    let val: Value = serde_json::from_str(strip_bom(raw))
        .map_err(|e| format!("Invalid FreeShow JSON: {e}"))?;

    let show_obj = if let Some(arr) = val.as_array() {
        arr.get(1)
            .and_then(Value::as_object)
            .ok_or_else(|| "Unexpected FreeShow array structure".to_string())?
    } else if let Some(obj) = val.as_object() {
        obj
    } else {
        return Err("Unsupported FreeShow JSON root".into());
    };

    let title = show_obj
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_title);

    let meta = show_obj.get("meta").and_then(Value::as_object);
    let author = meta
        .and_then(|m| m.get("author").or_else(|| m.get("artist")).or_else(|| m.get("composer")))
        .and_then(Value::as_str)
        .unwrap_or("FreeShow");
    let ccli = meta
        .and_then(|m| m.get("CCLI").or_else(|| m.get("ccli")))
        .and_then(Value::as_str)
        .unwrap_or("");

    let slides_map = show_obj
        .get("slides")
        .and_then(Value::as_object)
        .ok_or_else(|| "FreeShow file missing 'slides' object".to_string())?;

    // Resolve ordered slide IDs from active layout when present
    let ordered_ids = collect_layout_slide_ids(show_obj, slides_map);

    let mut slides: Vec<Slide> = Vec::new();
    for sid in ordered_ids {
        let Some(sval) = slides_map.get(&sid) else { continue };
        let text = extract_slide_text(sval);
        if text.trim().is_empty() {
            continue;
        }
        let group_raw = sval
            .get("group")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let idx = slides.len() + 1;
        let label = group_raw
            .map(abbreviate_label)
            .unwrap_or_else(|| format!("S{idx}"));
        let group_color = sval
            .get("color")
            .and_then(Value::as_str)
            .map(String::from);
        let notes = sval
            .get("notes")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();

        slides.push(Slide {
            id: format!("fs-s-{idx}"),
            label,
            lines: text,
            notes,
            group_label: group_raw.map(String::from),
            group_color,
            ..Default::default()
        });
    }

    if slides.is_empty() {
        return Err("No text slides found in FreeShow file".into());
    }
    if !ccli.is_empty() {
        if let Some(first) = slides.first_mut() {
            if first.notes.is_empty() {
                first.notes = format!("CCLI #{ccli}");
            }
        }
    }

    Ok(make_song_item("fs", title, author, slides, seq))
}

fn collect_layout_slide_ids(
    show_obj: &serde_json::Map<String, Value>,
    slides_map: &serde_json::Map<String, Value>,
) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(layouts) = show_obj.get("layouts").and_then(Value::as_object) {
        let active_id = show_obj
            .get("settings")
            .and_then(|s| s.get("activeLayout"))
            .and_then(Value::as_str);
        let layout = active_id
            .and_then(|id| layouts.get(id))
            .or_else(|| layouts.values().next());
        if let Some(layout_slides) = layout.and_then(|l| l.get("slides")).and_then(Value::as_array) {
            for entry in layout_slides {
                if entry.get("disabled").and_then(Value::as_bool) == Some(true) {
                    continue;
                }
                if let Some(id) = entry.get("id").and_then(Value::as_str) {
                    out.push(id.to_string());
                    // Include children slides belonging to this group
                    if let Some(children) = slides_map
                        .get(id)
                        .and_then(|s| s.get("children"))
                        .and_then(Value::as_array)
                    {
                        for child in children {
                            if let Some(cid) = child.as_str() {
                                out.push(cid.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    if out.is_empty() {
        out.extend(slides_map.keys().cloned());
    }
    out
}

fn extract_slide_text(slide: &Value) -> String {
    let Some(items) = slide.get("items").and_then(Value::as_array) else {
        return String::new();
    };
    let mut lines_out: Vec<String> = Vec::new();
    for item in items {
        let Some(lines) = item.get("lines").and_then(Value::as_array) else { continue };
        for line in lines {
            let Some(texts) = line.get("text").and_then(Value::as_array) else { continue };
            let mut row = String::new();
            for seg in texts {
                if let Some(v) = seg.get("value").and_then(Value::as_str) {
                    row.push_str(v);
                }
            }
            let trimmed = row.trim();
            if !trimmed.is_empty() {
                lines_out.push(trimmed.to_string());
            }
        }
    }
    lines_out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_freeshow_tuple_and_layout_order() {
        let json = r#"["show123", {
            "name": "Way Maker",
            "meta": { "author": "Sinach", "CCLI": "7115744" },
            "settings": { "activeLayout": "default" },
            "slides": {
                "s1": { "group": "Verse 1", "items": [{ "lines": [{ "text": [{ "value": "You are here" }] }] }] },
                "s2": { "group": "Chorus", "items": [{ "lines": [{ "text": [{ "value": "Way maker, miracle worker" }] }] }] }
            },
            "layouts": {
                "default": { "slides": [{ "id": "s1" }, { "id": "s2" }, { "id": "s2" }] }
            }
        }]"#;
        let item = parse_freeshow(json, "fallback", 1).unwrap();
        assert_eq!(item.title, "Way Maker");
        assert_eq!(item.author, "Sinach");
        assert_eq!(item.slides.len(), 3);
        assert_eq!(item.slides[0].label, "V1");
        assert_eq!(item.slides[1].label, "C");
        assert_eq!(item.slides[2].lines, "Way maker, miracle worker");
    }
}
