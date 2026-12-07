mod ffi;
mod receiver;
mod recv_ffi;
mod video_pump;

pub use ffi::NdiRuntime;
pub use receiver::{list_ndi_sources, run_ndi_receiver_mjpeg, NdiSourceInfo};
pub use video_pump::{find_ffmpeg, hide_console_window};

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::state::{AppState, OverrideMode, ScreenRole, ScreenTransport};

use self::video_pump::VideoPumpSpec;
use self::video_pump::VideoPump;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NdiStatus {
    pub available: bool,
    pub runtime_path: Option<String>,
    pub ffmpeg_available: bool,
    pub active_senders: usize,
    pub error: Option<String>,
}

pub(crate) struct FrameSlot {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub revision: u64,
}

impl FrameSlot {
    fn empty() -> Self { Self { width: 1920, height: 1080, rgba: vec![0u8; 1920 * 1080 * 4], revision: 1 } }
}

struct ActiveNdiSender {
    stream_name: String, fps: u8, stop: Arc<AtomicBool>, slot: Arc<Mutex<FrameSlot>>,
    video_pump: Option<VideoPump>, handle: Option<JoinHandle<()>>,
}

impl Drop for ActiveNdiSender {
    fn drop(&mut self) {
        self.video_pump = None;
        self.stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.handle.take() { let _ = h.join(); }
    }
}

struct HubInner {
    runtime: Option<Arc<NdiRuntime>>, runtime_error: Option<String>,
    ffmpeg_bin: Option<String>, senders: HashMap<String, ActiveNdiSender>,
}

pub struct NdiHub { inner: Mutex<HubInner> }

impl Default for NdiHub { fn default() -> Self { Self::new() } }

impl NdiHub {
    pub fn new() -> Self {
        let (runtime, runtime_error) = match NdiRuntime::load() { Ok(rt) => (Some(Arc::new(rt)), None), Err(e) => (None, Some(e)) };
        Self { inner: Mutex::new(HubInner { runtime, runtime_error, ffmpeg_bin: find_ffmpeg(), senders: HashMap::new() }) }
    }

    pub fn status(&self) -> NdiStatus {
        let Ok(g) = self.inner.lock() else {
            return NdiStatus {
                available: false,
                runtime_path: None,
                ffmpeg_available: false,
                active_senders: 0,
                error: Some("NDI lock poisoned".into()),
            };
        };
        NdiStatus {
            available: g.runtime.is_some(),
            runtime_path: g.runtime.as_ref().map(|r| r.path.clone()),
            ffmpeg_available: g.ffmpeg_bin.is_some(),
            active_senders: g.senders.len(),
            error: g.runtime_error.clone(),
        }
    }

    pub fn runtime(&self) -> Option<Arc<NdiRuntime>> {
        self.inner.lock().ok().and_then(|g| g.runtime.clone())
    }

    pub fn push_rgba_frame(
        &self,
        screen_id: &str,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String> {
        let expected = (width as usize).saturating_mul(height as usize).saturating_mul(4);
        if width == 0 || height == 0 || rgba.len() != expected {
            return Err("Invalid RGBA frame dimensions".into());
        }
        let guard = self.inner.lock().map_err(|_| "NDI lock poisoned".to_string())?;
        let Some(sender) = guard.senders.get(screen_id) else {
            return Ok(());
        };
        if sender.video_pump.is_some() {
            return Ok(());
        }
        if let Ok(mut slot) = sender.slot.lock() {
            slot.width = width;
            slot.height = height;
            if slot.rgba.len() != expected {
                slot.rgba.resize(expected, 0);
            }
            slot.rgba.copy_from_slice(rgba);
            slot.revision = slot.revision.wrapping_add(1);
        }
        Ok(())
    }

    pub fn sync_for_state(&self, state: &AppState) {
        let Ok(live) = state.live_update() else { return };
        let Ok(mut g) = self.inner.lock() else { return };
        let Some(rt) = g.runtime.clone() else {
            g.senders.clear();
            return;
        };

        let wanted: Vec<_> = live
            .screens
            .iter()
            .filter(|s| s.enabled && s.transport == ScreenTransport::Ndi)
            .cloned()
            .collect();

        g.senders
            .retain(|id, _| wanted.iter().any(|s| &s.id == id));

        let active_video_path: Option<String> = live
            .live
            .item
            .as_ref()
            .filter(|i| i.kind == "video")
            .and_then(|i| i.clip_media_id.as_deref())
            .and_then(|mid| {
                live.referenced_media
                    .iter()
                    .find(|m| m.id == mid)
                    .map(|m| m.path.clone())
            });

        let ffmpeg_bin = g.ffmpeg_bin.clone();

        for scr in wanted {
            let stream_name = scr
                .ndi_stream_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("Lumina — {}", scr.name));
            let fps = scr.ndi_fps.clamp(15, 60);

            let needs_recreate = g
                .senders
                .get(&scr.id)
                .map(|s| s.stream_name != stream_name || s.fps != fps)
                .unwrap_or(true);

            if needs_recreate {
                g.senders.remove(&scr.id);
                if let Ok(active) = spawn_sender_thread(Arc::clone(&rt), stream_name, fps) {
                    g.senders.insert(scr.id.clone(), active);
                }
            }

            let Some(sender) = g.senders.get_mut(&scr.id) else {
                continue;
            };

            let allow_media = scr.role == ScreenRole::Main || scr.obs_show_media;
            let mode = if scr.follow_overrides {
                live.override_mode
            } else {
                OverrideMode::Live
            };
            let want_video = allow_media
                && mode == OverrideMode::Live
                && live.video_transport.playing
                && active_video_path.is_some();

            if want_video {
                if let (Some(ff), Some(vpath)) = (ffmpeg_bin.as_deref(), active_video_path.as_ref()) {
                    let spec = VideoPumpSpec {
                        path: vpath.clone(),
                        seek_seconds: live.video_transport.seek_seconds,
                        seek_nonce: live.video_transport.seek_nonce,
                        looping: live.video_transport.looping,
                        fps,
                        width: 1920,
                        height: 1080,
                    };
                    let same = sender
                        .video_pump
                        .as_ref()
                        .map(|p| p.spec == spec)
                        .unwrap_or(false);
                    if !same {
                        sender.video_pump = None;
                        if let Ok(pump) = VideoPump::start(ff, spec, Arc::clone(&sender.slot)) {
                            sender.video_pump = Some(pump);
                        }
                    }
                }
            } else if sender.video_pump.is_some() {
                sender.video_pump = None;
            }
        }
    }
}

fn spawn_sender_thread(
    rt: Arc<NdiRuntime>,
    stream_name: String,
    fps: u8,
) -> Result<ActiveNdiSender, String> {
    let instance = rt.create_sender(&stream_name)?;
    let stop = Arc::new(AtomicBool::new(false));
    let slot = Arc::new(Mutex::new(FrameSlot::empty()));
    let stop_c = Arc::clone(&stop);
    let slot_c = Arc::clone(&slot);

    let handle = thread::spawn(move || {
        let mut last_rev = 0u64;
        let mut last_sent = Instant::now() - Duration::from_secs(2);
        let mut local_buf = vec![0u8; 1920 * 1080 * 4];
        let mut w = 1920u32;
        let mut h = 1080u32;
        let frame_interval = Duration::from_millis((1000 / u64::from(fps.max(15))).max(16));

        while !stop_c.load(Ordering::SeqCst) {
            let mut changed = false;
            if let Ok(g) = slot_c.lock() {
                if g.revision != last_rev {
                    w = g.width;
                    h = g.height;
                    if local_buf.len() != g.rgba.len() {
                        local_buf.resize(g.rgba.len(), 0);
                    }
                    local_buf.copy_from_slice(&g.rgba);
                    last_rev = g.revision;
                    changed = true;
                }
            }
            let keepalive_due = last_sent.elapsed() >= Duration::from_millis(500);
            if changed || keepalive_due {
                let _ = instance.connections();
                instance.send_rgba(w, h, fps, &mut local_buf);
                last_sent = Instant::now();
            }
            thread::sleep(if changed { frame_interval } else { Duration::from_millis(25) });
        }
    });

    Ok(ActiveNdiSender {
        stream_name,
        fps,
        stop,
        slot,
        video_pump: None,
        handle: Some(handle),
    })
}
