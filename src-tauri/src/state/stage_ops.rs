use std::time::{SystemTime, UNIX_EPOCH};

use super::live_snapshot::{build_live_update, LiveProjectionUpdate};
use super::models::{OutputPlacement, ProjectionSnapshot, ScreenRole};
use super::projection::{build_snapshot, AppState};

fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl AppState {
    pub fn set_stage_placement(&self, placement: OutputPlacement) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.stage_placement = placement;
        if let Some(s) = data.screens.iter_mut().find(|s| s.role == ScreenRole::Singer) {
            s.placement = placement;
        }
        if let Some(db) = &self.db {
            if let Ok(raw) = serde_json::to_string(&placement) {
                let _ = db.save_kv("stage_placement", &raw);
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn update_stage_control_live(
        &self,
        alert_text: Option<String>,
        alert_active: Option<bool>,
        timer_duration_sec: Option<u32>,
        timer_action: Option<String>,
    ) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(txt) = alert_text {
            data.stage_control.alert_text = txt;
        }
        if let Some(active) = alert_active {
            data.stage_control.alert_active = active;
        }
        if let Some(dur) = timer_duration_sec {
            let clamped = dur.clamp(10, 36000);
            data.stage_control.timer_duration_sec = clamped;
            if !data.stage_control.timer_running {
                data.stage_control.timer_remaining_sec = clamped;
                data.stage_control.timer_target_epoch_ms = None;
            }
        }
        if let Some(action) = timer_action.as_deref() {
            let now = now_epoch_ms();
            match action {
                "start" => {
                    let rem = if data.stage_control.timer_remaining_sec > 0 {
                        data.stage_control.timer_remaining_sec
                    } else if data.stage_control.timer_duration_sec > 0 {
                        data.stage_control.timer_duration_sec
                    } else {
                        300
                    };
                    data.stage_control.timer_duration_sec = data.stage_control.timer_duration_sec.max(rem);
                    data.stage_control.timer_remaining_sec = rem;
                    data.stage_control.timer_target_epoch_ms = Some(now.saturating_add(u64::from(rem) * 1000));
                    data.stage_control.timer_running = true;
                }
                "pause" => {
                    if let Some(target) = data.stage_control.timer_target_epoch_ms {
                        let rem = target.saturating_sub(now) / 1000;
                        data.stage_control.timer_remaining_sec = rem as u32;
                    }
                    data.stage_control.timer_target_epoch_ms = None;
                    data.stage_control.timer_running = false;
                }
                "reset" => {
                    let dur = data.stage_control.timer_duration_sec;
                    data.stage_control.timer_remaining_sec = dur;
                    data.stage_control.timer_target_epoch_ms = None;
                    data.stage_control.timer_running = false;
                }
                _ => {}
            }
        }
        Ok(build_live_update(&data))
    }

    #[cfg(test)]
    pub fn update_stage_control(
        &self,
        alert_text: Option<String>,
        alert_active: Option<bool>,
        timer_duration_sec: Option<u32>,
        timer_action: Option<String>,
    ) -> Result<ProjectionSnapshot, String> {
        let _ = self.update_stage_control_live(alert_text, alert_active, timer_duration_sec, timer_action)?;
        self.snapshot()
    }
}
