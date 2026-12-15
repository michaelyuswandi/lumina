use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager};

use super::catalog::{auth_with_pin, call_rpc, execute_cue, now_ms, refresh_status_and_catalog};
use super::http_client::http_post_json;
use super::models::{LuxoraConfig, LuxoraCue, LuxoraCueAction, LuxoraStatus, LuxoraTimecodeReport};
use crate::state::AppState;

pub(super) enum WorkerMsg {
    SetConfig(LuxoraConfig),
    TriggerCue {
        cue: LuxoraCue,
        force: bool,
    },
    ResetLiveCue,
    WakeTimecode,
    RefreshCatalog,
    PairPin {
        pin: String,
        reply: mpsc::Sender<Result<String, String>>,
    },
}

fn emit_status(app: &AppHandle, status_lock: &Arc<RwLock<LuxoraStatus>>) {
    if let Ok(mut st) = status_lock.write() {
        st.last_updated_ms = now_ms();
        let _ = app.emit("luxora:status", st.clone());
    }
}

fn sync_token_if_changed(app: &AppHandle, prev_tok: &Option<String>, cfg: &LuxoraConfig) {
    if &cfg.token != prev_tok {
        if let Some(ref tok) = cfg.token {
            if let Some(st) = app.try_state::<AppState>() {
                let _ = st.set_luxora_token(cfg.pin.clone(), tok.clone());
            }
        }
    }
}

fn send_timecode(
    app: &AppHandle,
    cfg: &mut LuxoraConfig,
    status_lock: &Arc<RwLock<LuxoraStatus>>,
    tc: LuxoraTimecodeReport,
) {
    if !cfg.enabled || cfg.paused || !cfg.sync_drama_timecode || cfg.host.trim().is_empty() {
        return;
    }
    if tc.ensure_lan_sync && tc.playing {
        let need_switch = status_lock.read().ok().and_then(|s| s.timeline_sync_source.clone()).as_deref() != Some("lan_video_sync");
        let prev_tok = cfg.token.clone();
        if need_switch && call_rpc(cfg, "control_timeline_transport", json!({ "action": "arm", "syncSource": "lan_video_sync" })).is_ok() {
            sync_token_if_changed(app, &prev_tok, cfg);
            if let Ok(mut st) = status_lock.write() { st.timeline_sync_source = Some("lan_video_sync".into()); }
        }
    }
    let payload = json!({ "playing": tc.playing, "pos_sec": tc.pos_sec, "duration_sec": tc.duration_sec, "filename": tc.filename });
    if let Ok((200, v, ms)) = http_post_json(&cfg.host, cfg.port, "/api/sync", None, &payload) {
        let new_tl = v.get("timeline_name").and_then(Value::as_str).map(str::to_string);
        let new_src = v.get("sync_source").and_then(Value::as_str).map(str::to_string);
        let switched_show = {
            let mut st = status_lock.write().ok();
            let switched = st.as_ref().is_some_and(|s| new_tl.is_some() && new_tl != s.timeline_name);
            if let Some(ref mut s) = st {
                s.connected = true;
                s.latency_ms = Some(ms);
                s.last_error = None;
                s.active_cue_code = v.get("active_cue_code").and_then(Value::as_str).map(str::to_string);
                s.next_cue_code = v.get("next_cue_code").and_then(Value::as_str).map(str::to_string);
                s.playhead_sec = v.get("playhead_sec").and_then(Value::as_f64).map(|x| x as f32);
                if let Some(tl) = new_tl { s.timeline_name = Some(tl); }
                if let Some(src) = new_src { s.timeline_sync_source = Some(src); }
            }
            switched
        };
        if switched_show {
            let prev_tok = cfg.token.clone();
            refresh_status_and_catalog(cfg, status_lock, true);
            sync_token_if_changed(app, &prev_tok, cfg);
        }
        emit_status(app, status_lock);
    }
}

fn preserve_recent_cue_error(
    status_lock: &Arc<RwLock<LuxoraStatus>>,
    last_cue_error: &mut Option<(String, Instant)>,
) {
    let Some((ref err, at)) = *last_cue_error else { return };
    if at.elapsed() >= Duration::from_secs(12) {
        *last_cue_error = None;
        return;
    }
    if let Ok(mut st) = status_lock.write() {
        if st.last_error.is_none() {
            st.last_error = Some(err.clone());
        }
    }
}

pub(super) fn run_worker(
    app: AppHandle,
    rx: mpsc::Receiver<WorkerMsg>,
    status_lock: Arc<RwLock<LuxoraStatus>>,
    pending_tc: Arc<Mutex<Option<LuxoraTimecodeReport>>>,
    tc_notified: Arc<AtomicBool>,
    initial_cfg: LuxoraConfig,
) {
    let mut cfg = initial_cfg;
    let mut last_cue_sig: Option<(String, Instant)> = None;
    let mut last_live_sig: Option<String> = None;
    let mut last_cue_error: Option<(String, Instant)> = None;
    let mut last_poll = Instant::now() - Duration::from_secs(10);
    if cfg.enabled {
        let prev_tok = cfg.token.clone();
        refresh_status_and_catalog(&mut cfg, &status_lock, true);
        sync_token_if_changed(&app, &prev_tok, &cfg);
        emit_status(&app, &status_lock);
        last_poll = Instant::now();
    }

    loop {
        let msg = if cfg.enabled {
            rx.recv_timeout(Duration::from_millis(2500)).ok()
        } else {
            rx.recv().ok()
        };

        if let Some(m) = msg {
            let mut tc_requested = false;
            let mut batch = vec![m];
            while let Ok(extra) = rx.try_recv() {
                batch.push(extra);
            }

            // Process high-priority commands (Config, Pair, TriggerCue, Refresh) before timecode
            for item in batch {
                match item {
                    WorkerMsg::WakeTimecode => tc_requested = true,
                    WorkerMsg::SetConfig(next) => {
                        let fetch_cat = next.enabled;
                        cfg = next;
                        let prev_tok = cfg.token.clone();
                        refresh_status_and_catalog(&mut cfg, &status_lock, fetch_cat);
                        sync_token_if_changed(&app, &prev_tok, &cfg);
                        emit_status(&app, &status_lock);
                        last_poll = Instant::now();
                    }
                    WorkerMsg::RefreshCatalog => {
                        let prev_tok = cfg.token.clone();
                        refresh_status_and_catalog(&mut cfg, &status_lock, true);
                        sync_token_if_changed(&app, &prev_tok, &cfg);
                        emit_status(&app, &status_lock);
                        last_poll = Instant::now();
                    }
                    WorkerMsg::PairPin { pin, reply } => {
                        cfg.pin = pin;
                        let res = auth_with_pin(&mut cfg);
                        if res.is_ok() {
                            refresh_status_and_catalog(&mut cfg, &status_lock, true);
                        } else if let Err(ref e) = res {
                            if let Ok(mut st) = status_lock.write() {
                                st.auth_ok = false;
                                st.last_error = Some(e.clone());
                            }
                        }
                        emit_status(&app, &status_lock);
                        let _ = reply.send(res);
                    }
                    WorkerMsg::ResetLiveCue => {
                        last_live_sig = None;
                    }
                    WorkerMsg::TriggerCue { cue, force } => {
                        if !cfg.enabled || cfg.paused || cfg.host.trim().is_empty() {
                            continue;
                        }
                        let sig = serde_json::to_string(&cue).unwrap_or_default();
                        if !force && last_live_sig.as_deref() == Some(sig.as_str()) {
                            continue;
                        }
                        if let Some((ref prev, at)) = last_cue_sig {
                            if prev == &sig && at.elapsed() < Duration::from_millis(140) {
                                continue;
                            }
                        }
                        last_cue_sig = Some((sig.clone(), Instant::now()));
                        let prev_tok = cfg.token.clone();
                        match execute_cue(&mut cfg, &cue) {
                            Ok(ms) => {
                                last_live_sig = Some(sig);
                                last_cue_error = None;
                                sync_token_if_changed(&app, &prev_tok, &cfg);
                                if cue.action == LuxoraCueAction::LoadShowfile {
                                    refresh_status_and_catalog(&mut cfg, &status_lock, true);
                                    sync_token_if_changed(&app, &prev_tok, &cfg);
                                }
                                if let Ok(mut st) = status_lock.write() {
                                    st.connected = true;
                                    st.auth_ok = true;
                                    st.latency_ms = Some(ms);
                                    st.last_error = None;
                                    if cue.action == LuxoraCueAction::TriggerScene {
                                        st.active_scene_id = cue.scene_id.clone();
                                        st.active_scene_name = cue.scene_label.clone().or_else(|| {
                                            cue.scene_id.as_ref().and_then(|id| {
                                                st.scenes.iter().find(|s| &s.id == id).map(|s| format!("{} {}", s.code, s.name).trim().to_string())
                                            })
                                        });
                                    }
                                }
                            }
                            Err(e) => {
                                last_cue_error = Some((e.clone(), Instant::now()));
                                if let Ok(mut st) = status_lock.write() { st.last_error = Some(e); }
                            }
                        }
                        emit_status(&app, &status_lock);
                    }
                }
            }

            if tc_requested {
                tc_notified.store(false, Ordering::Release);
                if let Ok(mut slot) = pending_tc.lock() {
                    if let Some(tc) = slot.take() {
                        drop(slot);
                        send_timecode(&app, &mut cfg, &status_lock, tc);
                        preserve_recent_cue_error(&status_lock, &mut last_cue_error);
                        emit_status(&app, &status_lock);
                    }
                }
            }
        } else if cfg.enabled && last_poll.elapsed() >= Duration::from_secs(3) {
            let need_catalog = status_lock.read().map(|s| s.scenes.is_empty() || !s.auth_ok).unwrap_or(true);
            let prev_tok = cfg.token.clone();
            refresh_status_and_catalog(&mut cfg, &status_lock, need_catalog);
            preserve_recent_cue_error(&status_lock, &mut last_cue_error);
            sync_token_if_changed(&app, &prev_tok, &cfg);
            emit_status(&app, &status_lock);
            last_poll = Instant::now();
        }
    }
}
