use std::time::{SystemTime, UNIX_EPOCH};

use super::macro_models::{default_action_macros, ActionMacro, MacroStep};
use super::models::{LuxoraCue, OverrideMode, ProjectionSnapshot};
use super::projection::{build_snapshot, AppState};

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

impl AppState {
    #[cfg(test)]
    pub fn execute_action_macro(&self, macro_id: &str) -> Result<ProjectionSnapshot, String> {
        self.execute_action_macro_with_luxora(macro_id).map(|(snap, _)| snap)
    }

    pub fn execute_action_macro_with_luxora(
        &self,
        macro_id: &str,
    ) -> Result<(ProjectionSnapshot, Vec<LuxoraCue>), String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let mac = data
            .action_macros
            .iter()
            .find(|m| m.id == macro_id)
            .cloned()
            .ok_or_else(|| format!("Unknown action pad: {macro_id}"))?;
        let mut luxora_cues = Vec::new();

        for step in mac.steps {
            match step {
                MacroStep::SetOverride { mode } => {
                    data.override_mode = mode;
                    if mode == OverrideMode::Blackout {
                        data.video_transport.playing = false;
                        if data.blackout_mutes_audio {
                            data.audio_deck.playing = false;
                        }
                    }
                }
                MacroStep::Audio { action, media_id } => match action.as_str() {
                    "play" => {
                        if let Some(id) = media_id.filter(|s| !s.is_empty()) {
                            if data.media.iter().any(|m| m.id == id) {
                                data.audio_deck.track_id = Some(id);
                                data.audio_deck.playing = true;
                            }
                        } else if data.audio_deck.track_id.is_some() {
                            data.audio_deck.playing = true;
                        } else if let Some(first) = data.audio_deck.queue.first().cloned() {
                            data.audio_deck.track_id = Some(first);
                            data.audio_deck.queue_index = 0;
                            data.audio_deck.playing = true;
                        }
                    }
                    "pause" | "stop" => {
                        data.audio_deck.playing = false;
                    }
                    "fadeOut" => {
                        if data.audio_deck.playing {
                            data.audio_deck.fade_out_nonce += 1;
                            data.audio_deck.playing = false;
                        }
                    }
                    _ => {}
                },
                MacroStep::SetTemplate { template_id } => {
                    if data.templates.iter().any(|t| t.id == template_id) {
                        data.active_template_id = template_id.clone();
                        if let Some(db) = &self.db {
                            let _ = db.save_kv("active_template_id", &template_id);
                        }
                    }
                }
                MacroStep::StageTimer { action, duration_sec } => {
                    if let Some(dur) = duration_sec {
                        data.stage_control.timer_duration_sec = dur;
                        if action == "reset" || !data.stage_control.timer_running {
                            data.stage_control.timer_remaining_sec = dur;
                        }
                    }
                    match action.as_str() {
                        "start" => {
                            let rem = if data.stage_control.timer_remaining_sec > 0 {
                                data.stage_control.timer_remaining_sec
                            } else {
                                data.stage_control.timer_duration_sec
                            };
                            data.stage_control.timer_remaining_sec = rem;
                            data.stage_control.timer_running = rem > 0;
                            data.stage_control.timer_target_epoch_ms = if rem > 0 {
                                Some(now_ms().saturating_add(u64::from(rem) * 1000))
                            } else {
                                None
                            };
                        }
                        "pause" => {
                            if data.stage_control.timer_running {
                                let rem = data
                                    .stage_control
                                    .timer_target_epoch_ms
                                    .map(|tgt| tgt.saturating_sub(now_ms()) / 1000)
                                    .unwrap_or(0) as u32;
                                data.stage_control.timer_remaining_sec = rem;
                                data.stage_control.timer_running = false;
                                data.stage_control.timer_target_epoch_ms = None;
                            }
                        }
                        "reset" => {
                            data.stage_control.timer_running = false;
                            data.stage_control.timer_target_epoch_ms = None;
                            data.stage_control.timer_remaining_sec = data.stage_control.timer_duration_sec;
                        }
                        _ => {}
                    }
                }
                MacroStep::StageAlert { active, text } => {
                    if let Some(t) = text {
                        data.stage_control.alert_text = t;
                    }
                    data.stage_control.alert_active = active;
                }
                MacroStep::PreviewSection { section_title, auto_live } => {
                    let needle = section_title.trim().to_ascii_lowercase();
                    if !needle.is_empty() {
                        let start_idx = data.schedule.iter().position(|e| {
                            e.section_header
                                .as_deref()
                                .map(|h| h.to_ascii_lowercase().contains(&needle))
                                .unwrap_or(false)
                        });
                        let target_entry = start_idx.and_then(|idx| {
                            data.schedule[idx + 1..]
                                .iter()
                                .find(|e| e.section_header.is_none())
                        });
                        if let Some(entry) = target_entry {
                            let item_id = entry.item_id.clone();
                            let found = entry
                                .inline_item
                                .clone()
                                .or_else(|| data.library.iter().find(|i| i.id == item_id).cloned());
                            if let Some(item) = found {
                                data.preview_item_id = Some(item_id.clone());
                                data.preview_slide_index = 0;
                                if auto_live {
                                    data.live_item_id = Some(item_id);
                                    data.live_frozen_item = Some(item);
                                    data.live_slide_index = 0;
                                    data.override_mode = OverrideMode::Live;
                                }
                            }
                        }
                    }
                }
                MacroStep::SetProp { prop_id, active } => {
                    let _ = super::prop_ops::apply_toggle_prop(
                        &mut data,
                        &prop_id,
                        Some(active),
                        now_ms(),
                    );
                }
                MacroStep::ClearAllProps { group_filter } => {
                    super::prop_ops::apply_clear_all_props(&mut data, group_filter.as_deref());
                }
                MacroStep::LuxoraCue { cue } => {
                    luxora_cues.push(cue);
                }
                MacroStep::Video { action } => match action.as_str() {
                    "play" => data.video_transport.playing = true,
                    "pause" | "stop" => data.video_transport.playing = false,
                    "toggleMute" => data.video_transport.muted = !data.video_transport.muted,
                    _ => {}
                },
                MacroStep::GoLiveItem { item_id } => {
                    let found = data
                        .schedule
                        .iter()
                        .find(|e| e.item_id == item_id)
                        .and_then(|e| e.inline_item.clone())
                        .or_else(|| data.library.iter().find(|i| i.id == item_id).cloned());
                    if let Some(item) = found {
                        data.preview_item_id = Some(item_id.clone());
                        data.preview_slide_index = 0;
                        data.live_item_id = Some(item_id);
                        data.live_frozen_item = Some(item);
                        data.live_slide_index = 0;
                        data.live_reveal_step = 0;
                        data.override_mode = OverrideMode::Live;
                    }
                }
            }
        }
        Ok((build_snapshot(&data), luxora_cues))
    }

    pub fn save_action_macros(&self, mut macros: Vec<ActionMacro>) -> Result<ProjectionSnapshot, String> {
        macros.truncate(12);
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.action_macros = macros.clone();
        if let Some(db) = &self.db {
            let raw = serde_json::to_string(&macros).map_err(|e| e.to_string())?;
            let _ = db.save_kv("action_macros", &raw);
        }
        Ok(build_snapshot(&data))
    }

    pub fn reset_action_macros(&self) -> Result<ProjectionSnapshot, String> {
        self.save_action_macros(default_action_macros())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn execute_default_macros_updates_state() {
        let state = AppState::default();
        let snap = state.execute_action_macro("mac-preservice").unwrap();
        assert_eq!(snap.override_mode, OverrideMode::Logo);
        assert!(snap.stage_control.timer_running);
        assert_eq!(snap.stage_control.timer_duration_sec, 600);

        let snap2 = state.execute_action_macro("mac-worship").unwrap();
        assert_eq!(snap2.override_mode, OverrideMode::Live);
        assert!(!snap2.stage_control.timer_running);
        assert!(!snap2.stage_control.alert_active);
    }

    #[test]
    fn preview_section_macro_jumps_to_first_item_after_header() {
        let state = AppState::default();
        let lib_id = state.snapshot().unwrap().library[0].id.clone();
        state.clear_schedule().unwrap();
        state.add_schedule_section("WORSHIP".into(), Some("#3b82f6".into()), None).unwrap();
        let snap = state.add_to_schedule(lib_id.clone()).unwrap();
        assert_eq!(snap.schedule.len(), 2);

        let mac = ActionMacro {
            id: "mac-jump".into(),
            name: "Jump Worship".into(),
            color: "#3b82f6".into(),
            icon: "⚡".into(),
            steps: vec![MacroStep::PreviewSection { section_title: "worship".into(), auto_live: false }],
        };
        state.save_action_macros(vec![mac]).unwrap();
        let out = state.execute_action_macro("mac-jump").unwrap();
        assert_eq!(out.preview_item_id.as_deref(), Some(lib_id.as_str()));
    }

    #[test]
    fn video_and_go_live_item_macros_work() {
        let state = AppState::default();
        let lib_id = state.snapshot().unwrap().library[0].id.clone();
        let mac = ActionMacro {
            id: "mac-vid".into(),
            name: "Video + Go Live".into(),
            color: "#2563eb".into(),
            icon: "video".into(),
            steps: vec![
                MacroStep::GoLiveItem { item_id: lib_id.clone() },
                MacroStep::Video { action: "play".into() },
                MacroStep::Video { action: "toggleMute".into() },
            ],
        };
        state.save_action_macros(vec![mac]).unwrap();
        let out = state.execute_action_macro("mac-vid").unwrap();
        assert_eq!(out.live.item.as_ref().map(|i| i.id.as_str()), Some(lib_id.as_str()));
        assert_eq!(out.override_mode, OverrideMode::Live);
        assert!(out.video_transport.playing);
        assert!(out.video_transport.muted);
    }
}
