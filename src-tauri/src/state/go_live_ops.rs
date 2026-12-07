use super::ephemeral_ops::find_any_item;
use super::models::OverrideMode;
use super::projection::EngineData;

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
        data.override_mode = OverrideMode::Live;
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
            data.video_transport.seek_nonce += 1;
        }
        if let Some(aid) = item.audio_media_id.as_deref() {
            super::transport_ops::trigger_linked_audio(data, aid);
        }
        super::prop_ops::apply_schedule_prop_cues(data);
    }
    Ok(())
}
