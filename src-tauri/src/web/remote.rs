use serde::Deserialize;
use std::io::{BufReader, Read};
use std::net::TcpStream;
use tauri::{AppHandle, Manager};

use super::http::write_simple;
use crate::bible::books::BibleVerse;
use crate::commands::{broadcast_live_update, broadcast_snapshot};
use crate::state::{AppState, OverrideMode, RemoteRole};

const MAX_JSON_BODY: usize = 512 * 1024;

pub fn read_body_limited<R: Read>(reader: &mut BufReader<R>, content_len: usize) -> Result<Vec<u8>, ()> {
    if content_len > MAX_JSON_BODY {
        return Err(());
    }
    let mut buf = vec![0u8; content_len];
    reader.read_exact(&mut buf).map_err(|_| ())?;
    Ok(buf)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthReq {
    pin: String,
    device_name: Option<String>,
}

pub fn handle_auth(stream: &mut TcpStream, app: &AppHandle, body: &[u8]) {
    let Some(state) = app.try_state::<AppState>() else {
        write_simple(stream, 500, "text/plain", b"State unavailable");
        return;
    };
    let Ok(req) = serde_json::from_slice::<AuthReq>(body) else {
        write_simple(stream, 400, "text/plain", b"Invalid auth payload");
        return;
    };
    match state.authenticate_remote(&req.pin, req.device_name.as_deref().unwrap_or("Remote")) {
        Ok((token, session)) => {
            if let Ok(snap) = state.snapshot() {
                broadcast_snapshot(app, &snap);
            }
            let resp = serde_json::json!({ "token": token, "session": session });
            let bytes = serde_json::to_vec(&resp).unwrap_or_default();
            write_simple(stream, 200, "application/json; charset=utf-8", &bytes);
        }
        Err(msg) => write_simple(stream, 403, "application/json; charset=utf-8", format!("{{\"error\":{}}}", serde_json::to_string(&msg).unwrap_or_default()).as_bytes()),
    }
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum RemoteAction {
    StepSlide { delta: isize, wrap: Option<bool> },
    GoLive { #[serde(rename = "itemId")] item_id: Option<String>, #[serde(rename = "slideIndex")] slide_index: Option<usize> },
    SetOverride { mode: OverrideMode },
    ControlVideo {
        playing: Option<bool>,
        looping: Option<bool>,
        muted: Option<bool>,
        volume: Option<f32>,
        #[serde(rename = "seekSeconds")]
        seek_seconds: Option<f64>,
        #[serde(rename = "seekDelta")]
        seek_delta: Option<f64>,
        #[serde(rename = "playbackRate")]
        playback_rate: Option<f32>,
    },
    ControlHtml {
        action: String,
        #[serde(rename = "slideIndex")]
        slide_index: Option<usize>,
    },
    ControlAudio {
        playing: Option<bool>,
        #[serde(rename = "triggerFadeOut")]
        trigger_fade_out: Option<bool>,
        volume: Option<f32>,
        action: Option<String>,
        index: Option<usize>,
        #[serde(rename = "playlistId")]
        playlist_id: Option<String>,
    },
    AddToSchedule { #[serde(rename = "itemId")] item_id: String, index: Option<usize> },
    ProjectMediaSchedule { #[serde(rename = "mediaId")] media_id: String, index: Option<usize> },
    ProjectMediaLive { #[serde(rename = "mediaId")] media_id: String },
    AddScheduleSection { title: String, color: Option<String>, index: Option<usize> },
    MoveSchedule { #[serde(rename = "entryId")] entry_id: String, delta: isize },
    RemoveSchedule { #[serde(rename = "entryId")] entry_id: String },
    ClearSchedule { #[serde(default, rename = "keepSections")] keep_sections: bool },
    ProjectBibleSchedule { verses: Vec<BibleVerse>, index: Option<usize> },
    ProjectBibleLive { verses: Vec<BibleVerse> },
    StageAlert { #[serde(rename = "alertText")] alert_text: Option<String>, #[serde(rename = "alertActive")] alert_active: Option<bool> },
    StageTimer { #[serde(rename = "timerAction")] timer_action: Option<String>, #[serde(rename = "timerDurationSec")] timer_duration_sec: Option<u32> },
    BeginPdfDeck,
    CommitPdfDeck { #[serde(rename = "deckId")] deck_id: String, title: String, #[serde(rename = "slideMediaIds")] slide_media_ids: Vec<String>, index: Option<usize> },
    ExecuteMacro { #[serde(rename = "macroId")] macro_id: String },
    ToggleProp { #[serde(rename = "propId")] prop_id: String, active: Option<bool> },
    ClearAllProps { #[serde(rename = "groupFilter")] group_filter: Option<String> },
}

pub fn handle_action(stream: &mut TcpStream, app: &AppHandle, auth_token: Option<&str>, body: &[u8]) {
    let Some(state) = app.try_state::<AppState>() else {
        write_simple(stream, 500, "text/plain", b"State unavailable");
        return;
    };
    let Some((role, live_locked, _)) = auth_token.and_then(|t| state.validate_remote_token(t)) else {
        write_simple(stream, 401, "text/plain", b"Unauthorized");
        return;
    };
    let Ok(act) = serde_json::from_slice::<RemoteAction>(body) else {
        write_simple(stream, 400, "text/plain", b"Invalid action payload");
        return;
    };

    let res: Result<Vec<u8>, (u16, String)> = match act {
        RemoteAction::StepSlide { delta, wrap } => {
            if role == RemoteRole::Assistant || live_locked {
                Err((403, if live_locked { "Live controls are locked by operator".into() } else { "Assistant role cannot control live slides".into() }))
            } else {
                state.step_live_wrapped_live(delta.clamp(-1, 1), wrap.unwrap_or(false))
                    .map(|u| { crate::commands::luxora::trigger_for_slide_step(app, &state); broadcast_live_update(app, &u); b"{\"ok\":true}".to_vec() })
                    .map_err(|e| (400, e))
            }
        }
        RemoteAction::GoLive { item_id, slide_index } => {
            let same_live_slide = role == RemoteRole::Clicker
                && item_id.as_deref().map(|id| state.is_live_item_id(id)).unwrap_or(true);
            if (role != RemoteRole::Full && !same_live_slide) || live_locked {
                Err((403, if live_locked { "Live controls are locked by operator".into() } else { "Requires Full Remote role".into() }))
            } else {
                state.go_live_live(item_id, slide_index)
                    .map(|u| { crate::commands::luxora::trigger_for_go_live(app, &state); broadcast_live_update(app, &u); b"{\"ok\":true}".to_vec() })
                    .map_err(|e| (400, e))
            }
        }
        RemoteAction::SetOverride { mode } => {
            if role != RemoteRole::Full || live_locked {
                Err((403, if live_locked { "Live controls are locked by operator".into() } else { "Requires Full Remote role".into() }))
            } else {
                state.set_override_live(mode)
                    .map(|u| { crate::commands::luxora::trigger_for_override(app, &state, mode); broadcast_live_update(app, &u); b"{\"ok\":true}".to_vec() })
                    .map_err(|e| (400, e))
            }
        }
        RemoteAction::ControlVideo { playing, looping, muted, volume, seek_seconds, seek_delta, playback_rate } => {
            if role != RemoteRole::Full || live_locked {
                Err((403, "Live video control not permitted".into()))
            } else {
                state.apply_video_control_live(playing, looping, muted, volume, seek_seconds, seek_delta, playback_rate)
                    .map(|u| { broadcast_live_update(app, &u); b"{\"ok\":true}".to_vec() })
                    .map_err(|e| (400, e))
            }
        }
        RemoteAction::ControlHtml { action, slide_index } => {
            if role == RemoteRole::Assistant || live_locked {
                Err((403, if live_locked { "Live controls are locked by operator".into() } else { "Assistant role cannot control live HTML".into() }))
            } else {
                state.control_live_html_live(action, slide_index, None, None, None, None, None)
                    .map(|u| { broadcast_live_update(app, &u); b"{\"ok\":true}".to_vec() })
                    .map_err(|e| (400, e))
            }
        }
        RemoteAction::ControlAudio { playing, trigger_fade_out, volume, action, index, playlist_id } => {
            if role != RemoteRole::Full || live_locked {
                Err((403, "Live audio control not permitted".into()))
            } else if let Some(pid) = playlist_id {
                state.load_audio_playlist(pid, playing.unwrap_or(true))
                    .map(|s| { broadcast_snapshot(app, &s); b"{\"ok\":true}".to_vec() })
                    .map_err(|e| (400, e))
            } else if let Some(act_name) = action {
                state.manage_audio_queue_live(act_name, None, index)
                    .map(|u| { broadcast_live_update(app, &u); b"{\"ok\":true}".to_vec() })
                    .map_err(|e| (400, e))
            } else {
                state.update_audio_deck_live(None, playing, None, volume, trigger_fade_out.unwrap_or(false), None)
                    .map(|u| { broadcast_live_update(app, &u); b"{\"ok\":true}".to_vec() })
                    .map_err(|e| (400, e))
            }
        }
        RemoteAction::AddToSchedule { item_id, index } => {
            if role == RemoteRole::Clicker { Err((403, "Clicker cannot edit schedule".into())) }
            else { state.add_to_schedule_at(item_id, index).map(|s| { broadcast_snapshot(app, &s); b"{\"ok\":true}".to_vec() }).map_err(|e| (400, e)) }
        }
        RemoteAction::ProjectMediaSchedule { media_id, index } => {
            if role == RemoteRole::Clicker { Err((403, "Clicker cannot edit schedule".into())) }
            else { state.project_media_clip(media_id, "schedule".into(), index).map(|s| { broadcast_snapshot(app, &s); b"{\"ok\":true}".to_vec() }).map_err(|e| (400, e)) }
        }
        RemoteAction::ProjectMediaLive { media_id } => {
            if role != RemoteRole::Full || live_locked { Err((403, if live_locked { "Live controls are locked by operator".into() } else { "Requires Full Remote role".into() })) }
            else { state.project_media_clip(media_id, "live".into(), None).map(|s| { crate::commands::luxora::trigger_for_go_live(app, &state); broadcast_snapshot(app, &s); b"{\"ok\":true}".to_vec() }).map_err(|e| (400, e)) }
        }
        RemoteAction::AddScheduleSection { title, color, index } => {
            if role == RemoteRole::Clicker { Err((403, "Clicker cannot edit schedule".into())) }
            else { state.add_schedule_section(title, color, index).map(|s| { broadcast_snapshot(app, &s); b"{\"ok\":true}".to_vec() }).map_err(|e| (400, e)) }
        }
        RemoteAction::MoveSchedule { entry_id, delta } => {
            if role == RemoteRole::Clicker { Err((403, "Clicker cannot edit schedule".into())) }
            else { state.move_schedule_item(entry_id, delta).map(|s| { broadcast_snapshot(app, &s); b"{\"ok\":true}".to_vec() }).map_err(|e| (400, e)) }
        }
        RemoteAction::RemoveSchedule { entry_id } => {
            if role == RemoteRole::Clicker { Err((403, "Clicker cannot edit schedule".into())) }
            else if state.find_schedule_entry_item_id(&entry_id).map(|id| state.is_live_item_id(&id)).unwrap_or(false) { Err((409, "Cannot remove the item that is currently Live".into())) }
            else { state.remove_from_schedule(entry_id).map(|s| { broadcast_snapshot(app, &s); b"{\"ok\":true}".to_vec() }).map_err(|e| (400, e)) }
        }
        RemoteAction::ClearSchedule { keep_sections } => {
            if role != RemoteRole::Full || live_locked { Err((403, if live_locked { "Live controls are locked by operator".into() } else { "Requires Full Remote role".into() })) }
            else { state.clear_schedule_mode(keep_sections).map(|s| { broadcast_snapshot(app, &s); b"{\"ok\":true}".to_vec() }).map_err(|e| (400, e)) }
        }
        RemoteAction::ProjectBibleSchedule { verses, index } => {
            if role == RemoteRole::Clicker { Err((403, "Clicker cannot edit schedule".into())) }
            else { state.project_bible_verses(verses, "schedule".into(), index).map(|s| { broadcast_snapshot(app, &s); b"{\"ok\":true}".to_vec() }).map_err(|e| (400, e)) }
        }
        RemoteAction::ProjectBibleLive { verses } => {
            if role != RemoteRole::Full || live_locked {
                Err((403, if live_locked { "Live controls are locked by operator".into() } else { "Requires Full Remote role".into() }))
            } else {
                state.project_bible_verses(verses, "live".into(), None)
                    .map(|s| { crate::commands::luxora::trigger_for_go_live(app, &state); broadcast_snapshot(app, &s); b"{\"ok\":true}".to_vec() })
                    .map_err(|e| (400, e))
            }
        }
        RemoteAction::StageAlert { alert_text, alert_active } => {
            if role == RemoteRole::Clicker { Err((403, "Clicker cannot send alerts".into())) }
            else { state.update_stage_control_live(alert_text, alert_active, None, None).map(|u| { broadcast_live_update(app, &u); b"{\"ok\":true}".to_vec() }).map_err(|e| (400, e)) }
        }
        RemoteAction::StageTimer { timer_action, timer_duration_sec } => {
            if role != RemoteRole::Full || live_locked { Err((403, "Timer control not permitted".into())) }
            else { state.update_stage_control_live(None, None, timer_duration_sec, timer_action).map(|u| { broadcast_live_update(app, &u); b"{\"ok\":true}".to_vec() }).map_err(|e| (400, e)) }
        }
        RemoteAction::BeginPdfDeck => {
            if role == RemoteRole::Clicker { Err((403, "Clicker cannot upload".into())) }
            else { state.begin_ephemeral_deck().map(|deck_id| serde_json::to_vec(&serde_json::json!({ "deckId": deck_id })).unwrap_or_default()).map_err(|e| (400, e)) }
        }
        RemoteAction::CommitPdfDeck { deck_id, title, slide_media_ids, index } => {
            if role == RemoteRole::Clicker { Err((403, "Clicker cannot upload".into())) }
            else { state.commit_ephemeral_deck(deck_id, title, slide_media_ids, index).map(|s| { broadcast_snapshot(app, &s); b"{\"ok\":true}".to_vec() }).map_err(|e| (400, e)) }
        }
        RemoteAction::ExecuteMacro { macro_id } => {
            if role != RemoteRole::Full || live_locked { Err((403, "Requires Full Remote role".into())) }
            else {
                state.execute_action_macro_with_luxora(&macro_id)
                    .map(|(s, cues)| { crate::commands::luxora::trigger_macro_cues(app, &state, cues); broadcast_snapshot(app, &s); b"{\"ok\":true}".to_vec() })
                    .map_err(|e| (400, e))
            }
        }
        RemoteAction::ToggleProp { prop_id, active } => {
            let cfg = state.remote_config();
            if role == RemoteRole::Clicker || live_locked || !cfg.allow_props_control {
                Err((403, if live_locked { "Live controls are locked by operator".into() } else { "Props control not permitted for this remote".into() }))
            } else {
                state.toggle_prop(&prop_id, active)
                    .map(|s| { broadcast_snapshot(app, &s); b"{\"ok\":true}".to_vec() })
                    .map_err(|e| (400, e))
            }
        }
        RemoteAction::ClearAllProps { group_filter } => {
            let cfg = state.remote_config();
            if role == RemoteRole::Clicker || live_locked || !cfg.allow_props_control {
                Err((403, if live_locked { "Live controls are locked by operator".into() } else { "Props control not permitted for this remote".into() }))
            } else {
                state.clear_all_props(group_filter)
                    .map(|s| { broadcast_snapshot(app, &s); b"{\"ok\":true}".to_vec() })
                    .map_err(|e| (400, e))
            }
        }
    };

    match res {
        Ok(bytes) => write_simple(stream, 200, "application/json; charset=utf-8", &bytes),
        Err((code, msg)) => write_simple(stream, code, "application/json; charset=utf-8", format!("{{\"error\":{}}}", serde_json::to_string(&msg).unwrap_or_default()).as_bytes()),
    }
}

pub(crate) fn percent_decode(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
        } else if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
            out.push(bytes[i]);
            i += 1;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).to_string()
}
