use serde_json::Value;

use super::models::{
    PresentationTemplate, ProjectionSnapshot, Slide, SongStyleOverride, TransitionSpec,
};
use super::projection::AppState;

pub struct MotionFxUpdate {
    pub item_id: String,
    pub slide_index: Option<usize>,
    pub clear_style: bool,
    pub style_patch: Option<Value>,
    pub background_preset: Option<String>,
    pub item_transition: Option<Option<TransitionSpec>>,
    pub slide_transition_in: Option<Option<TransitionSpec>>,
    pub slide_transition_out: Option<Option<TransitionSpec>>,
    pub foreground_media_id: Option<String>,
    pub foreground_blend_mode: Option<String>,
    pub foreground_loop: Option<bool>,
}

/// Merges a partial camelCase JSON object onto an optional `SongStyleOverride`.
pub fn merge_style_override(
    existing: Option<SongStyleOverride>,
    patch: &Value,
) -> Result<SongStyleOverride, String> {
    let mut obj = match existing {
        Some(cur) => serde_json::to_value(cur).map_err(|e| e.to_string())?,
        None => serde_json::json!({}),
    };
    let dst = obj
        .as_object_mut()
        .ok_or_else(|| "Invalid base styleOverride".to_string())?;
    let src = patch
        .as_object()
        .ok_or_else(|| "styleOverride must be an object".to_string())?;
    for (k, v) in src {
        dst.insert(k.clone(), v.clone());
    }
    serde_json::from_value::<SongStyleOverride>(obj)
        .map_err(|e| format!("Invalid styleOverride field: {e}"))
}

/// Merges a partial camelCase JSON object onto an existing `PresentationTemplate`.
pub fn merge_template(
    base: &PresentationTemplate,
    patch: &Value,
) -> Result<PresentationTemplate, String> {
    let mut obj = serde_json::to_value(base).map_err(|e| e.to_string())?;
    let dst = obj
        .as_object_mut()
        .ok_or_else(|| "Invalid base template".to_string())?;
    let src = patch
        .as_object()
        .ok_or_else(|| "Template payload must be an object".to_string())?;
    for (k, v) in src {
        if matches!(k.as_str(), "applyToActive") {
            continue;
        }
        dst.insert(k.clone(), v.clone());
    }
    serde_json::from_value::<PresentationTemplate>(obj)
        .map_err(|e| format!("Invalid template field: {e}"))
}

fn apply_slide_fx(slide: &mut Slide, opts: &MotionFxUpdate) -> Result<(), String> {
    if let Some(ref tx) = opts.slide_transition_in {
        slide.transition_in = tx.clone();
    }
    if let Some(ref tx) = opts.slide_transition_out {
        slide.transition_out = tx.clone();
    }
    if let Some(ref mid) = opts.foreground_media_id {
        slide.foreground_media_id = if mid.trim().is_empty() {
            None
        } else {
            Some(mid.trim().to_string())
        };
    }
    if let Some(ref bm) = opts.foreground_blend_mode {
        slide.foreground_blend_mode = match bm.trim() {
            "alpha" | "screen" | "lighten" => Some(bm.trim().to_string()),
            "" => None,
            other => return Err(format!("Unsupported foregroundBlendMode: {other}")),
        };
    }
    if let Some(lp) = opts.foreground_loop {
        slide.foreground_loop = Some(lp);
    }
    Ok(())
}

impl AppState {
    pub fn apply_motion_fx(&self, opts: MotionFxUpdate) -> Result<ProjectionSnapshot, String> {
        let mut data = self
            .inner
            .write()
            .map_err(|_| "State lock poisoned".to_string())?;

        let pos = data
            .library
            .iter()
            .position(|i| i.id == opts.item_id)
            .ok_or_else(|| format!("Unknown item id: {}", opts.item_id))?;

        let mut item = data.library[pos].clone();

        let bg_preset = opts
            .background_preset
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        if opts.slide_index.is_none() {
            if let Some(ref preset) = bg_preset {
                item.background_preset = preset.clone();
                item.background_media_id = None;
            }
        }
        if let Some(ref tx) = opts.item_transition {
            item.transition = tx.clone();
        }

        if let Some(idx) = opts.slide_index {
            let slide = item
                .slides
                .get_mut(idx)
                .ok_or_else(|| format!("Slide index out of range: {idx}"))?;
            if let Some(ref preset) = bg_preset {
                slide.background_preset = Some(preset.clone());
                slide.background_media_id = None;
                slide.background_color = None;
            }
            if opts.clear_style {
                slide.style_override = None;
            } else if let Some(ref patch) = opts.style_patch {
                slide.style_override =
                    Some(merge_style_override(slide.style_override.clone(), patch)?);
            }
            apply_slide_fx(slide, &opts)?;
        } else {
            if opts.clear_style {
                item.style_override = None;
            } else if let Some(ref patch) = opts.style_patch {
                item.style_override =
                    Some(merge_style_override(item.style_override.clone(), patch)?);
            }
            for slide in &mut item.slides {
                apply_slide_fx(slide, &opts)?;
            }
        }

        data.library[pos] = item.clone();
        let mut updated_sched = false;
        for entry in &mut data.schedule {
            if entry.inline_item.as_ref().map(|i| i.id.as_str()) == Some(opts.item_id.as_str()) {
                entry.inline_item = Some(item.clone());
                updated_sched = true;
            }
        }
        if let Some(db) = &self.db {
            let _ = db.save_item(&item);
            if updated_sched {
                let _ = db.save_schedule(&data.schedule);
            }
        }

        Ok(super::projection::build_snapshot(&data))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::state::theme_models::{SlideTransitionType, TextFinishStyle};
    use crate::state::transition_models::MotionTransitionKind;

    #[test]
    fn merge_style_override_preserves_existing_fields() {
        let base = Some(SongStyleOverride {
            font_size_px: Some(60),
            text_finish: Some(TextFinishStyle::Glow),
            ..Default::default()
        });
        let merged = merge_style_override(
            base,
            &json!({ "glowStrength": 0.75, "lineStaggerMs": 40, "transitionType": "blurRise" }),
        )
        .unwrap();
        assert_eq!(merged.font_size_px, Some(60));
        assert_eq!(merged.text_finish, Some(TextFinishStyle::Glow));
        assert_eq!(merged.glow_strength, Some(0.75));
        assert_eq!(merged.line_stagger_ms, Some(40));
        assert_eq!(merged.transition_type, Some(SlideTransitionType::BlurRise));
    }

    #[test]
    fn apply_motion_fx_updates_item_and_slides_safely() {
        let state = AppState::default();
        let snap0 = state.snapshot().unwrap();
        let target_id = snap0.library[0].id.clone();

        let snap1 = state
            .apply_motion_fx(MotionFxUpdate {
                item_id: target_id.clone(),
                slide_index: None,
                clear_style: false,
                style_patch: Some(json!({ "textFinish": "depth3d", "depth3dPx": 12.0 })),
                background_preset: Some("shader:rays".into()),
                item_transition: None,
                slide_transition_in: Some(Some(TransitionSpec {
                    kind: MotionTransitionKind::BlurFade,
                    duration_ms: 420,
                    ..Default::default()
                })),
                slide_transition_out: None,
                foreground_media_id: Some("fg-video-1".into()),
                foreground_blend_mode: Some("screen".into()),
                foreground_loop: Some(true),
            })
            .unwrap();

        let updated = snap1.library.iter().find(|i| i.id == target_id).unwrap();
        assert_eq!(updated.background_preset, "shader:rays");
        assert_eq!(updated.style_override.as_ref().unwrap().depth_3d_px, Some(12.0));
        assert!(!updated.slides.is_empty());
        for slide in &updated.slides {
            assert_eq!(slide.foreground_media_id.as_deref(), Some("fg-video-1"));
            assert_eq!(slide.foreground_blend_mode.as_deref(), Some("screen"));
            assert_eq!(slide.foreground_loop, Some(true));
            assert_eq!(slide.transition_in.as_ref().unwrap().kind, MotionTransitionKind::BlurFade);
        }
    }

    #[test]
    fn apply_motion_fx_clears_media_bg_and_supports_slide_bg() {
        let state = AppState::default();
        let snap0 = state.snapshot().unwrap();
        let target_id = snap0.library[0].id.clone();
        state.set_background_media(Some("bg-old".into()), Some(target_id.clone()), None).unwrap();

        let snap1 = state
            .apply_motion_fx(MotionFxUpdate {
                item_id: target_id.clone(),
                slide_index: None,
                clear_style: false,
                style_patch: None,
                background_preset: Some("shader:sacredNightSky".into()),
                item_transition: None,
                slide_transition_in: None,
                slide_transition_out: None,
                foreground_media_id: None,
                foreground_blend_mode: None,
                foreground_loop: None,
            })
            .unwrap();
        let item1 = snap1.library.iter().find(|i| i.id == target_id).unwrap();
        assert_eq!(item1.background_media_id, None);
        assert_eq!(item1.background_preset, "shader:sacredNightSky");

        let snap2 = state
            .apply_motion_fx(MotionFxUpdate {
                item_id: target_id.clone(),
                slide_index: Some(0),
                clear_style: false,
                style_patch: None,
                background_preset: Some("shader:angelicVeil".into()),
                item_transition: None,
                slide_transition_in: None,
                slide_transition_out: None,
                foreground_media_id: None,
                foreground_blend_mode: None,
                foreground_loop: None,
            })
            .unwrap();
        let item2 = snap2.library.iter().find(|i| i.id == target_id).unwrap();
        assert_eq!(item2.background_preset, "shader:sacredNightSky");
        assert_eq!(item2.slides[0].background_preset.as_deref(), Some("shader:angelicVeil"));
    }
}
