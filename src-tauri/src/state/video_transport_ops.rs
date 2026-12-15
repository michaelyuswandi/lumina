use super::live_snapshot::{build_live_update, LiveProjectionUpdate};
use super::models::VideoTransport;
use super::projection::AppState;

pub(super) fn estimate_video_pos(vt: &VideoTransport, now_ms: u64) -> f64 {
    let base = if vt.position_updated_ms > 0 {
        vt.position_seconds
    } else {
        vt.seek_seconds
    };
    if !vt.playing || vt.position_updated_ms == 0 {
        return base.max(0.0);
    }
    let elapsed_sec = now_ms.saturating_sub(vt.position_updated_ms) as f64 / 1000.0;
    let advanced = base + elapsed_sec * f64::from(vt.playback_rate.max(0.25));
    if vt.duration_seconds > 0.1 {
        advanced.clamp(0.0, vt.duration_seconds)
    } else {
        advanced.max(0.0)
    }
}

impl AppState {
    pub fn update_video_transport_live(
        &self,
        playing: Option<bool>,
        looping: Option<bool>,
        muted: Option<bool>,
        volume: Option<f32>,
        seek_seconds: Option<f64>,
        playback_rate: Option<f32>,
    ) -> Result<LiveProjectionUpdate, String> {
        self.apply_video_control_live(playing, looping, muted, volume, seek_seconds, None, playback_rate)
    }

    pub fn apply_video_control_live(
        &self,
        playing: Option<bool>,
        looping: Option<bool>,
        muted: Option<bool>,
        volume: Option<f32>,
        seek_seconds: Option<f64>,
        seek_delta: Option<f64>,
        playback_rate: Option<f32>,
    ) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let now = super::prop_ops::now_epoch_ms();
        let est = estimate_video_pos(&data.video_transport, now);
        if playing.is_some() {
            data.video_transport.position_seconds = est;
            data.video_transport.position_updated_ms = now;
        }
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
        let target_seek = if let Some(secs) = seek_seconds.filter(|s| s.is_finite()) {
            Some(secs.max(0.0))
        } else if let Some(delta) = seek_delta.filter(|d| d.is_finite()) {
            let max_d = if data.video_transport.duration_seconds > 0.1 {
                data.video_transport.duration_seconds
            } else {
                f64::MAX
            };
            Some((est + delta).clamp(0.0, max_d))
        } else {
            None
        };
        if let Some(secs) = target_seek {
            data.video_transport.seek_seconds = secs;
            data.video_transport.position_seconds = secs;
            data.video_transport.position_updated_ms = now;
            data.video_transport.seek_nonce += 1;
        }
        Ok(build_live_update(&data))
    }

    pub fn report_video_progress_live(
        &self,
        position_seconds: f64,
        duration_seconds: f64,
    ) -> Result<Option<LiveProjectionUpdate>, String> {
        if !position_seconds.is_finite() {
            return Ok(None);
        }
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let now = super::prop_ops::now_epoch_ms();
        let pos = position_seconds.max(0.0);
        let dur = if duration_seconds.is_finite() && duration_seconds > 0.0 {
            duration_seconds
        } else {
            data.video_transport.duration_seconds
        };
        let dur_changed = (dur - data.video_transport.duration_seconds).abs() > 0.5;
        let pos_changed = (pos - data.video_transport.position_seconds).abs() >= 1.2;
        let stale = now.saturating_sub(data.video_transport.position_updated_ms) >= 1400;
        if !dur_changed && !pos_changed && !stale {
            return Ok(None);
        }
        data.video_transport.position_seconds = pos;
        data.video_transport.duration_seconds = dur;
        data.video_transport.position_updated_ms = now;
        Ok(Some(build_live_update(&data)))
    }
}
