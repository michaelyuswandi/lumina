use super::ephemeral_ops::find_any_item;
use super::models::{OverrideMode, Slide};
use super::projection::EngineData;

pub(super) fn slide_max_reveal_step(slide: &Slide) -> usize {
    slide.elements.iter().map(|el| el.motion.reveal_step as usize).max().unwrap_or(0)
}

pub(super) fn apply_step_live(data: &mut EngineData, delta: isize, wrap: bool) {
    if super::html_ops::try_step_html_live(data, delta, wrap) {
        return;
    }
    let Some(item) = &data.live_frozen_item else { return };
    let len = item.slides.len();
    if len == 0 || delta == 0 {
        return;
    }
    let sync_preview = data.preview_item_id == data.live_item_id;
    let max_step = item
        .slides
        .get(data.live_slide_index)
        .map(slide_max_reveal_step)
        .unwrap_or(0);

    if delta == 1 && data.live_reveal_step < max_step {
        data.live_reveal_step += 1;
        if sync_preview {
            data.preview_slide_index = data.live_slide_index;
        }
        return;
    }
    if delta == -1 && data.live_reveal_step > 0 {
        data.live_reveal_step -= 1;
        if sync_preview {
            data.preview_slide_index = data.live_slide_index;
        }
        return;
    }

    let next_idx = if wrap {
        let mut cur = data.live_slide_index;
        let mut found = None;
        for _ in 0..len {
            let cand = (((cur as isize + delta) % len as isize + len as isize) % len as isize) as usize;
            cur = cand;
            if !item.slides.get(cand).map(|s| s.disabled).unwrap_or(false) {
                found = Some(cand);
                break;
            }
        }
        match found {
            Some(idx) => idx,
            None => return,
        }
    } else {
        let raw = data.live_slide_index as isize + delta;
        let found = if raw < 0 {
            (0..len).find(|&i| !item.slides[i].disabled)
        } else if raw >= len as isize {
            (0..len).rev().find(|&i| !item.slides[i].disabled)
        } else {
            let dir = delta.signum();
            let mut pos = raw;
            let mut hit = None;
            while pos >= 0 && pos < len as isize {
                let u = pos as usize;
                if !item.slides[u].disabled {
                    hit = Some(u);
                    break;
                }
                pos += dir;
            }
            hit
        };
        match found {
            Some(idx) => idx,
            None => return,
        }
    };

    if next_idx == data.live_slide_index {
        if delta < 0 {
            data.live_reveal_step = 0;
        }
        if sync_preview {
            data.preview_slide_index = data.live_slide_index;
        }
        return;
    }

    data.live_slide_index = next_idx;
    data.live_reveal_step = if delta == -1 {
        item.slides.get(next_idx).map(slide_max_reveal_step).unwrap_or(0)
    } else {
        0
    };
    if sync_preview {
        data.preview_slide_index = next_idx;
    }
}

pub(super) fn preserve_override_on_live_change(data: &mut EngineData) {
    if matches!(data.override_mode, OverrideMode::ClearText | OverrideMode::Logo) {
        return;
    }
    data.override_mode = if data.text_cleared {
        OverrideMode::ClearText
    } else {
        OverrideMode::Live
    };
}

pub(super) fn apply_set_override(data: &mut EngineData, mode: OverrideMode) {
    data.override_mode = mode;
    match mode {
        OverrideMode::Live => data.text_cleared = false,
        OverrideMode::ClearText => data.text_cleared = true,
        OverrideMode::Logo => {}
        OverrideMode::Blackout => {
            data.video_transport.playing = false;
            if data.blackout_mutes_audio {
                data.audio_deck.playing = false;
            }
        }
    }
}

pub(super) fn apply_set_text_cleared(data: &mut EngineData, cleared: bool) {
    data.text_cleared = cleared;
    if matches!(data.override_mode, OverrideMode::Live | OverrideMode::ClearText) {
        data.override_mode = if cleared {
            OverrideMode::ClearText
        } else {
            OverrideMode::Live
        };
    }
}

pub(super) fn apply_go_live(
    data: &mut EngineData,
    item_id: Option<String>,
    slide_index: Option<usize>,
    seek_seconds: Option<f64>,
) -> Result<(), String> {
    let target_id = item_id.or_else(|| data.preview_item_id.clone());
    if let Some(id) = target_id {
        let item = find_any_item(data, &id)
            .ok_or_else(|| format!("Unknown item id: {id}"))?
            .clone();
        let idx = slide_index.unwrap_or(data.preview_slide_index);
        let clamped = idx.min(item.slides.len().saturating_sub(1));
        data.live_item_id = Some(id.clone());
        data.live_frozen_item = Some(item.clone());
        data.live_slide_index = clamped;
        data.live_reveal_step = 0;
        data.preview_item_id = Some(id);
        data.preview_slide_index = clamped;
        preserve_override_on_live_change(data);
        if item.kind == "video" {
            let trim_start = item
                .clip_media_id
                .as_deref()
                .and_then(|mid| data.audio_meta.get(mid))
                .and_then(|m| m.trim_start_sec)
                .unwrap_or(0.0)
                .max(0.0);
            let start_sec = seek_seconds
                .filter(|s| s.is_finite() && *s >= 0.0)
                .map(|s| s.max(trim_start))
                .unwrap_or(trim_start);
            data.video_transport.playing = true;
            data.video_transport.seek_seconds = start_sec;
            data.video_transport.position_seconds = start_sec;
            data.video_transport.duration_seconds = 0.0;
            data.video_transport.position_updated_ms = super::prop_ops::now_epoch_ms();
            data.video_transport.seek_nonce += 1;
        }
        if let Some(aid) = item.audio_media_id.as_deref() {
            super::transport_ops::trigger_linked_audio(data, aid);
        }
        super::prop_ops::apply_schedule_prop_cues(data);
    }
    super::html_ops::sync_html_on_go_live(data);
    Ok(())
}

pub(super) fn apply_jump_live_section(data: &mut EngineData, prefix: &str) {
    let wanted = prefix.trim().to_ascii_uppercase();
    let Some(item) = &data.live_frozen_item else { return };
    let matches: Vec<usize> = item
        .slides
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.disabled && s.label.to_ascii_uppercase().starts_with(&wanted))
        .map(|(i, _)| i)
        .collect();
    let Some(&first) = matches.first() else { return };
    let idx = matches
        .iter()
        .position(|&i| i == data.live_slide_index)
        .map(|pos| matches[(pos + 1) % matches.len()])
        .unwrap_or(first);
    data.live_slide_index = idx;
    data.live_reveal_step = 0;
    if data.preview_item_id == data.live_item_id {
        data.preview_slide_index = idx;
    }
}

#[cfg(test)]
mod tests {
    use super::super::projection::AppState;

    #[test]
    fn verse3_returns_to_verse1_and_syncs_preview() {
        let state = AppState::default();
        let s3 = state.go_live_live(Some("song-besar-setiamu".into()), Some(2)).unwrap();
        assert_eq!((s3.live.slide_index, s3.preview_slide_index), (2, 2));

        let s2 = state.step_live_wrapped_live(-1, false).unwrap();
        assert_eq!((s2.live.slide_index, s2.preview_slide_index), (1, 1));

        let s1 = state.step_live_wrapped_live(-1, false).unwrap();
        assert_eq!((s1.live.slide_index, s1.preview_slide_index), (0, 0));

        let back_to_3 = state.go_live_live(Some("song-besar-setiamu".into()), Some(2)).unwrap();
        assert_eq!(back_to_3.live.slide_index, 2);
        let jump_v = state.jump_live_section_live("V").unwrap();
        assert_eq!((jump_v.live.slide_index, jump_v.preview_slide_index), (0, 0));
    }

    #[test]
    fn clear_text_and_logo_stay_sticky_across_slide_and_item_changes() {
        use super::super::models::OverrideMode;
        let state = AppState::default();

        // Turn Clear Text ON
        let ct = state.set_text_cleared_live(true).unwrap();
        assert_eq!(ct.override_mode, OverrideMode::ClearText);
        assert!(ct.text_cleared);

        // Moving slides with step_live keeps Clear Text ON
        let stepped = state.step_live_wrapped_live(1, false).unwrap();
        assert_eq!(stepped.override_mode, OverrideMode::ClearText);
        assert!(stepped.text_cleared);

        // Going Live to a NEW item keeps Clear Text ON
        let new_item = state.go_live_live(Some("song-goodness-of-god".into()), Some(1)).unwrap();
        assert_eq!(new_item.live.item.as_ref().unwrap().id, "song-goodness-of-god");
        assert_eq!(new_item.live.slide_index, 1);
        assert_eq!(new_item.override_mode, OverrideMode::ClearText);
        assert!(new_item.text_cleared);

        // Turning Logo ON while Clear Text is latched keeps text_cleared=true
        let logo = state.set_override_live(OverrideMode::Logo).unwrap();
        assert_eq!(logo.override_mode, OverrideMode::Logo);
        assert!(logo.text_cleared);

        // Switching slides/items behind Logo updates live target while keeping Logo ON
        let behind_logo = state.go_live_live(Some("song-besar-setiamu".into()), Some(2)).unwrap();
        assert_eq!(behind_logo.live.item.as_ref().unwrap().id, "song-besar-setiamu");
        assert_eq!(behind_logo.live.slide_index, 2);
        assert_eq!(behind_logo.override_mode, OverrideMode::Logo);
        assert!(behind_logo.text_cleared);

        // Toggling Clear Text OFF while Logo is ON clears the latch without killing Logo
        let unlatch_under_logo = state.set_text_cleared_live(false).unwrap();
        assert_eq!(unlatch_under_logo.override_mode, OverrideMode::Logo);
        assert!(!unlatch_under_logo.text_cleared);

        // Re-latch Clear Text, then exit Blackout via go_live -> restores ClearText
        state.set_text_cleared_live(true).unwrap();
        let black = state.set_override_live(OverrideMode::Blackout).unwrap();
        assert_eq!(black.override_mode, OverrideMode::Blackout);
        assert!(black.text_cleared);
        let after_black = state.go_live_live(Some("song-besar-setiamu".into()), Some(0)).unwrap();
        assert_eq!(after_black.override_mode, OverrideMode::ClearText);
        assert!(after_black.text_cleared);

        // Turning Clear Text OFF returns to Live
        let restored = state.set_text_cleared_live(false).unwrap();
        assert_eq!(restored.override_mode, OverrideMode::Live);
        assert!(!restored.text_cleared);
    }
}
