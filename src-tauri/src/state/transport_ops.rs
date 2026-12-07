use super::audio_ops::persist_audio_deck;
use super::live_snapshot::{build_live_update, LiveProjectionUpdate};
use super::models::{AudioEndMode, MediaKind, ProjectionSnapshot, SlideTheme};
use super::projection::{build_snapshot, AppState, EngineData};

pub(super) fn trigger_linked_audio(data: &mut EngineData, aid: &str) {
    if !data.media.iter().any(|m| m.id == aid) {
        return;
    }
    if let Some(pos) = data.audio_deck.queue.iter().position(|q| q == aid) {
        data.audio_deck.queue_index = pos;
    } else {
        data.audio_deck.queue.push(aid.to_string());
        data.audio_deck.queue_index = data.audio_deck.queue.len() - 1;
    }
    data.audio_deck.track_id = Some(aid.to_string());
    data.audio_deck.playing = true;
    data.audio_deck.looping = false;
    data.audio_deck.seek_seconds = 0.0;
    data.audio_deck.seek_nonce += 1;
}

impl AppState {
    pub fn update_theme(&self, mut theme: SlideTheme) -> Result<ProjectionSnapshot, String> {
        theme.bg_blur_px = theme.bg_blur_px.min(16);
        theme.bg_playback_rate = theme.bg_playback_rate.clamp(0.25, 2.0);
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.theme = theme.clone();
        let active_id = data.active_template_id.clone();
        if let Some(tpl) = data.templates.iter_mut().find(|t| t.id == active_id) {
            tpl.font_family = theme.font_family.clone();
            tpl.font_size_px = theme.font_size_px;
            tpl.scrim_opacity = theme.scrim_opacity;
            tpl.shadow_strength = theme.shadow_strength;
            tpl.text_align = theme.text_align;
            tpl.safe_margin_pct = theme.safe_margin_pct;
            if let Some(db) = &self.db {
                let _ = db.save_template(tpl);
            }
        }
        if let Some(db) = &self.db {
            let _ = db.save_theme(&theme);
        }
        Ok(build_snapshot(&data))
    }

    pub fn update_video_transport_live(
        &self,
        playing: Option<bool>,
        looping: Option<bool>,
        muted: Option<bool>,
        volume: Option<f32>,
        seek_seconds: Option<f64>,
        playback_rate: Option<f32>,
    ) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(v) = playing {
            data.video_transport.playing = v;
        }
        if let Some(v) = looping {
            data.video_transport.looping = v;
        }
        if let Some(v) = muted {
            data.video_transport.muted = v;
        }
        if let Some(v) = volume {
            data.video_transport.volume = v.clamp(0.0, 1.0);
        }
        if let Some(rate) = playback_rate {
            data.video_transport.playback_rate = rate.clamp(0.25, 2.0);
        }
        if let Some(secs) = seek_seconds {
            data.video_transport.seek_seconds = secs.max(0.0);
            data.video_transport.seek_nonce += 1;
        }
        Ok(build_live_update(&data))
    }

    pub fn update_audio_deck_live(
        &self,
        track_id: Option<Option<String>>,
        playing: Option<bool>,
        looping: Option<bool>,
        volume: Option<f32>,
        trigger_fade_out: bool,
        seek_seconds: Option<f64>,
    ) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(t) = track_id {
            if let Some(ref id) = t {
                if let Some(pos) = data.audio_deck.queue.iter().position(|q| q == id) {
                    data.audio_deck.queue_index = pos;
                } else {
                    data.audio_deck.queue.push(id.clone());
                    data.audio_deck.queue_index = data.audio_deck.queue.len() - 1;
                }
            }
            data.audio_deck.track_id = t;
            data.audio_deck.seek_seconds = 0.0;
            data.audio_deck.seek_nonce += 1;
        }
        if let Some(v) = playing {
            data.audio_deck.playing = v;
        }
        if let Some(v) = looping {
            data.audio_deck.looping = v;
            data.audio_deck.end_mode = if v { AudioEndMode::Loop } else if data.audio_deck.end_mode == AudioEndMode::Loop { AudioEndMode::Next } else { data.audio_deck.end_mode };
        }
        if let Some(v) = volume {
            data.audio_deck.volume = v.clamp(0.0, 1.0);
        }
        if trigger_fade_out {
            data.audio_deck.fade_out_nonce += 1;
        }
        if let Some(secs) = seek_seconds {
            data.audio_deck.seek_seconds = secs.max(0.0);
            data.audio_deck.seek_nonce += 1;
        }
        persist_audio_deck(self.db.as_ref(), &data.audio_deck);
        Ok(build_live_update(&data))
    }

    pub fn manage_audio_queue_live(
        &self,
        action: String,
        media_id: Option<String>,
        index: Option<usize>,
    ) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let d = &mut data.audio_deck;
        match action.as_str() {
            "add" => {
                if let Some(id) = media_id {
                    if !d.queue.contains(&id) {
                        d.queue.push(id.clone());
                    }
                    if d.track_id.is_none() {
                        d.track_id = Some(id);
                        d.queue_index = d.queue.len().saturating_sub(1);
                        d.seek_seconds = 0.0;
                        d.seek_nonce += 1;
                    }
                }
            }
            "remove" => {
                if let Some(idx) = index {
                    if idx < d.queue.len() {
                        let removed = d.queue.remove(idx);
                        if d.queue.is_empty() {
                            d.track_id = None;
                            d.queue_index = 0;
                            d.playing = false;
                        } else {
                            if idx < d.queue_index || d.queue_index >= d.queue.len() {
                                d.queue_index = d.queue_index.saturating_sub(1).min(d.queue.len() - 1);
                            }
                            if d.track_id.as_deref() == Some(removed.as_str()) {
                                d.track_id = Some(d.queue[d.queue_index].clone());
                                d.seek_seconds = 0.0;
                                d.seek_nonce += 1;
                            }
                        }
                    }
                }
            }
            "clear" => {
                d.queue.clear();
                d.track_id = None;
                d.queue_index = 0;
                d.playing = false;
            }
            "next" => {
                if !d.queue.is_empty() {
                    if d.queue_index + 1 < d.queue.len() {
                        d.queue_index += 1;
                        d.track_id = Some(d.queue[d.queue_index].clone());
                        d.seek_seconds = 0.0;
                        d.seek_nonce += 1;
                    } else if d.repeat_all {
                        d.queue_index = 0;
                        d.track_id = Some(d.queue[0].clone());
                        d.seek_seconds = 0.0;
                        d.seek_nonce += 1;
                    } else {
                        d.playing = false;
                    }
                } else {
                    d.playing = false;
                }
            }
            "prev" => {
                if !d.queue.is_empty() {
                    if d.queue_index > 0 {
                        d.queue_index -= 1;
                    } else if d.repeat_all {
                        d.queue_index = d.queue.len() - 1;
                    }
                    d.track_id = Some(d.queue[d.queue_index].clone());
                    d.seek_seconds = 0.0;
                    d.seek_nonce += 1;
                }
            }
            "playIndex" => {
                if let Some(idx) = index {
                    if idx < d.queue.len() {
                        d.queue_index = idx;
                        d.track_id = Some(d.queue[idx].clone());
                        d.playing = true;
                        d.seek_seconds = 0.0;
                        d.seek_nonce += 1;
                    }
                }
            }
            "toggleRepeatAll" => {
                d.repeat_all = !d.repeat_all;
            }
            _ => {}
        }
        persist_audio_deck(self.db.as_ref(), d);
        Ok(build_live_update(&data))
    }

    pub fn add_audio_files_to_deck(
        &self,
        paths: Vec<String>,
        auto_play: bool,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let mut first_id: Option<String> = None;
        for raw_path in paths {
            let Some(asset) = super::media_ops::import_or_find_media(
                &mut data,
                self.media_dir.as_deref(),
                self.db.as_ref(),
                &raw_path,
                Some(MediaKind::Audio),
            )?
            else {
                continue;
            };
            if first_id.is_none() {
                first_id = Some(asset.id.clone());
            }
            if !data.audio_deck.queue.contains(&asset.id) {
                data.audio_deck.queue.push(asset.id);
            }
        }
        if let Some(aid) = first_id {
            let should_load =
                data.audio_deck.track_id.is_none() || (auto_play && !data.audio_deck.playing);
            if should_load {
                if let Some(pos) = data.audio_deck.queue.iter().position(|q| q == &aid) {
                    data.audio_deck.queue_index = pos;
                }
                data.audio_deck.track_id = Some(aid);
                data.audio_deck.seek_seconds = 0.0;
                data.audio_deck.seek_nonce += 1;
                data.audio_deck.playing = auto_play;
            }
        }
        persist_audio_deck(self.db.as_ref(), &data.audio_deck);
        Ok(build_snapshot(&data))
    }

    pub fn set_item_audio(
        &self,
        item_id: String,
        audio_media_id: Option<String>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(ref aid) = audio_media_id {
            if !data.media.iter().any(|m| &m.id == aid) {
                return Err(format!("Unknown audio media id: {aid}"));
            }
        }
        if let Some(item) = data.library.iter_mut().find(|i| i.id == item_id) {
            item.audio_media_id = audio_media_id.clone();
            if let Some(db) = &self.db {
                let _ = db.save_item(item);
            }
        }
        for entry in &mut data.schedule {
            if let Some(inline) = entry.inline_item.as_mut() {
                if inline.id == item_id {
                    inline.audio_media_id = audio_media_id.clone();
                }
            }
        }
        if let Some(db) = &self.db {
            let _ = db.save_schedule(&data.schedule);
        }
        Ok(build_snapshot(&data))
    }
}
