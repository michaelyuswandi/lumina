use std::sync::{Arc, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use super::http_client::{http_get_json, http_post_json, http_post_json_timeout};
use super::models::{
    LuxoraChaserSummary, LuxoraConfig, LuxoraCue, LuxoraCueAction, LuxoraSceneSummary,
    LuxoraShowfileSummary, LuxoraStatus, LuxoraTimelineCueSummary,
};

pub(super) fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub(super) fn auth_with_pin(cfg: &mut LuxoraConfig) -> Result<String, String> {
    let payload = json!({ "pin": cfg.pin });
    let (code, val, _) = http_post_json(&cfg.host, cfg.port, "/api/remote/auth", None, &payload)?;
    if code == 200 && val.get("ok").and_then(Value::as_bool) == Some(true) {
        if let Some(tok) = val.get("token").and_then(Value::as_str) {
            cfg.token = Some(tok.to_string());
            return Ok(tok.to_string());
        }
    }
    let err = val.get("error").and_then(Value::as_str).unwrap_or("Autentikasi PIN gagal");
    Err(err.to_string())
}

fn unwrap_rpc(code: u16, val: Value, ms: u32) -> Result<(Value, u32), String> {
    if code == 401 {
        return Err("PIN / token Luxora diperlukan atau salah".into());
    }
    if code >= 400 {
        return Err(format!("Luxora HTTP {code}"));
    }
    if val.get("ok").and_then(Value::as_bool) == Some(true) {
        return Ok((val.get("data").cloned().unwrap_or(Value::Null), ms));
    }
    let err = val.get("error").and_then(Value::as_str).unwrap_or("RPC error");
    Err(err.to_string())
}

pub(super) fn call_rpc(cfg: &mut LuxoraConfig, cmd: &str, args: Value) -> Result<(Value, u32), String> {
    call_rpc_with_timeout(cfg, cmd, args, Duration::from_millis(750))
}

pub(super) fn call_rpc_with_timeout(
    cfg: &mut LuxoraConfig,
    cmd: &str,
    args: Value,
    io_timeout: Duration,
) -> Result<(Value, u32), String> {
    if cfg.token.as_deref().unwrap_or("").is_empty() && !cfg.pin.trim().is_empty() {
        let _ = auth_with_pin(cfg);
    }
    let body = json!({ "cmd": cmd, "args": args });
    let (code, val, ms) = http_post_json_timeout(&cfg.host, cfg.port, "/api/rpc", cfg.token.as_deref(), &body, io_timeout)?;
    if code == 401 && !cfg.pin.trim().is_empty() {
        let tok = auth_with_pin(cfg)?;
        let (code2, val2, ms2) = http_post_json_timeout(&cfg.host, cfg.port, "/api/rpc", Some(&tok), &body, io_timeout)?;
        return unwrap_rpc(code2, val2, ms2);
    }
    unwrap_rpc(code, val, ms)
}

pub(super) fn execute_cue(cfg: &mut LuxoraConfig, cue: &LuxoraCue) -> Result<u32, String> {
    let mut timeout = Duration::from_millis(750);
    let (cmd, args) = match cue.action {
        LuxoraCueAction::TriggerScene => {
            let sid = cue.scene_id.as_deref().filter(|s| !s.is_empty()).ok_or("Scene Luxora kosong")?;
            ("trigger_scene", json!({ "sceneId": sid, "fadeSec": cue.fade_sec }))
        }
        LuxoraCueAction::ReleaseToStandby => ("release_scene_to_standby", json!({ "fadeSec": cue.fade_sec })),
        LuxoraCueAction::SetDramaAtmosphere => {
            ("set_drama_atmosphere", json!({ "atmosphere": cue.atmosphere.as_deref().unwrap_or("normal"), "bpm": cue.bpm }))
        }
        LuxoraCueAction::ControlChaser => {
            let cid = cue.chaser_id.as_deref().filter(|s| !s.is_empty());
            ("control_chaser", json!({ "action": if cid.is_some() { "start" } else { "stop" }, "chaserId": cid, "bpm": cue.bpm }))
        }
        LuxoraCueAction::SetWaveFx => {
            let fx = cue.wave_fx.as_deref().unwrap_or("none");
            ("set_wave_fx", json!({ "config": { "fx_type": fx, "bpm": cue.bpm.unwrap_or(90.0), "size": 0.35, "phase_spread_deg": 180.0, "target_group": "all" } }))
        }
        LuxoraCueAction::LoadShowfile => {
            let fname = cue.show_filename.as_deref().filter(|s| !s.is_empty()).ok_or("Nama showfile Luxora kosong")?;
            timeout = Duration::from_millis(3000);
            ("load_showfile_from_disk", json!({ "filename": fname }))
        }
    };
    let (_, ms) = call_rpc_with_timeout(cfg, cmd, args, timeout)?;
    Ok(ms)
}

fn parse_scenes(pb: &Value) -> Vec<LuxoraSceneSummary> {
    pb.get("scenes")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|s| {
                    Some(LuxoraSceneSummary {
                        id: s.get("id")?.as_str()?.to_string(),
                        code: s.get("code").and_then(Value::as_str).unwrap_or("").to_string(),
                        name: s.get("name")?.as_str()?.to_string(),
                        category: s.get("category").and_then(Value::as_str).unwrap_or("").to_string(),
                        accent_hex: s.get("accent_hex").and_then(Value::as_str).unwrap_or("#3b82f6").to_string(),
                        fade_in_sec: s.get("fade_in_sec").and_then(Value::as_f64).unwrap_or(1.0) as f32,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn parse_chasers(pb: &Value) -> Vec<LuxoraChaserSummary> {
    pb.get("chasers")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|c| {
                    Some(LuxoraChaserSummary {
                        id: c.get("id")?.as_str()?.to_string(),
                        name: c.get("name")?.as_str()?.to_string(),
                        bpm: c.get("bpm").and_then(Value::as_f64).unwrap_or(120.0) as f32,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn parse_showfiles(val: &Value) -> Vec<LuxoraShowfileSummary> {
    val.as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    let filename = item.get("filename")?.as_str()?.to_string();
                    let summary = item.get("summary");
                    let name = summary
                        .and_then(|s| s.get("name"))
                        .and_then(Value::as_str)
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or(&filename)
                        .to_string();
                    let scene_count = summary
                        .and_then(|s| s.get("scene_count"))
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as usize;
                    Some(LuxoraShowfileSummary { filename, name, scene_count })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn parse_timeline_cues(tl: &Value) -> Vec<LuxoraTimelineCueSummary> {
    tl.get("timeline")
        .and_then(|t| t.get("cues"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|c| {
                    Some(LuxoraTimelineCueSummary {
                        id: c.get("id")?.as_str()?.to_string(),
                        time_sec: c.get("time_sec").and_then(Value::as_f64).unwrap_or(0.0) as f32,
                        code: c.get("code").and_then(Value::as_str).unwrap_or("").to_string(),
                        label: c.get("label").and_then(Value::as_str).unwrap_or("").to_string(),
                        scene_id: c.get("scene_id").and_then(Value::as_str).unwrap_or("").to_string(),
                        cue_note: c.get("cue_note").and_then(Value::as_str).unwrap_or("").to_string(),
                        fade_override_sec: c.get("fade_override_sec").and_then(Value::as_f64).map(|x| x as f32),
                        drama_atmosphere: c.get("drama_atmosphere").and_then(Value::as_str).map(str::to_string),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn refresh_status_and_catalog(
    cfg: &mut LuxoraConfig,
    status_lock: &Arc<RwLock<LuxoraStatus>>,
    fetch_catalog: bool,
) {
    if !cfg.enabled || cfg.host.trim().is_empty() {
        if let Ok(mut st) = status_lock.write() {
            *st = LuxoraStatus { enabled: cfg.enabled, paused: cfg.paused, ..LuxoraStatus::default() };
        }
        return;
    }

    let (connected, latency_ms, active_cue_code, next_cue_code, playhead_sec, st_tl_name, st_sync_src, last_err) =
        match http_get_json(&cfg.host, cfg.port, "/api/status") {
            Ok((200, v, ms)) => (
                true,
                Some(ms),
                v.get("active_cue_code").and_then(Value::as_str).map(str::to_string),
                v.get("next_cue_code").and_then(Value::as_str).map(str::to_string),
                v.get("playhead_sec").and_then(Value::as_f64).map(|x| x as f32),
                v.get("timeline_name").and_then(Value::as_str).map(str::to_string),
                v.get("sync_source").and_then(Value::as_str).map(str::to_string),
                None,
            ),
            Ok((c, _, _)) => (false, None, None, None, None, None, None, Some(format!("HTTP {c}"))),
            Err(e) => (false, None, None, None, None, None, None, Some(e)),
        };

    let prev_tl_name = status_lock.read().ok().and_then(|s| s.timeline_name.clone());
    let need_cat = fetch_catalog || (connected && st_tl_name.is_some() && st_tl_name != prev_tl_name);

    let (pin_required, read_only_mode, bridge_locked) = match http_get_json(&cfg.host, cfg.port, "/api/remote/info") {
        Ok((200, v, _)) => (
            v.get("pinRequired").and_then(Value::as_bool).unwrap_or(true),
            v.get("readOnlyMode").and_then(Value::as_bool).unwrap_or(false),
            v.get("bridgeLocked").and_then(Value::as_bool).unwrap_or(false),
        ),
        _ => (true, false, false),
    };

    let (mut auth_ok, mut active_scene_id, mut active_scene_name) = (false, None, None);
    let (mut scenes, mut chasers, mut showfiles, mut timeline_cues) = (None, None, None, None);
    let (mut timeline_name, mut timeline_sync_source, mut rpc_err) = (st_tl_name, st_sync_src, last_err);

    if connected && need_cat {
        match call_rpc(cfg, "get_playback_snapshot", json!({})) {
            Ok((pb, _)) => {
                auth_ok = true;
                active_scene_id = pb.get("active_scene_id").and_then(Value::as_str).map(str::to_string);
                let parsed_scenes = parse_scenes(&pb);
                if let Some(ref sid) = active_scene_id {
                    active_scene_name = parsed_scenes.iter().find(|s| &s.id == sid).map(|s| format!("{} {}", s.code, s.name).trim().to_string());
                }
                scenes = Some(parsed_scenes);
                chasers = Some(parse_chasers(&pb));
            }
            Err(e) => rpc_err = Some(e),
        }
        if auth_ok {
            if let Ok((tl, _)) = call_rpc(cfg, "get_timeline_snapshot", json!({})) {
                timeline_name = tl.get("timeline").and_then(|t| t.get("name")).and_then(Value::as_str).map(str::to_string).or(timeline_name);
                timeline_sync_source = tl.get("sync_source").and_then(Value::as_str).map(str::to_string).or(timeline_sync_source);
                timeline_cues = Some(parse_timeline_cues(&tl));
            }
            if let Ok((sf, _)) = call_rpc(cfg, "list_local_showfiles", json!({})) {
                showfiles = Some(parse_showfiles(&sf));
            }
        }
    }

    if let Ok(mut st) = status_lock.write() {
        st.enabled = cfg.enabled;
        st.paused = cfg.paused;
        st.connected = connected;
        st.pin_required = pin_required;
        st.read_only_mode = read_only_mode;
        st.bridge_locked = bridge_locked;
        st.latency_ms = latency_ms;
        st.active_cue_code = active_cue_code;
        st.next_cue_code = next_cue_code;
        st.playhead_sec = playhead_sec;
        st.last_error = rpc_err;
        if timeline_name.is_some() { st.timeline_name = timeline_name; }
        if timeline_sync_source.is_some() { st.timeline_sync_source = timeline_sync_source; }
        if need_cat {
            st.auth_ok = auth_ok;
            st.active_scene_id = active_scene_id;
            st.active_scene_name = active_scene_name;
            if let Some(s) = scenes { st.scenes = s; }
            if let Some(c) = chasers { st.chasers = c; }
            if let Some(sf) = showfiles { st.showfiles = sf; }
            if let Some(tc) = timeline_cues { st.timeline_cues = tc; }
        }
    }
}
