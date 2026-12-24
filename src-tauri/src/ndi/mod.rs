mod audio_pump;
mod compositor;
mod ffi;
mod receiver;
pub(crate) mod recv_ffi;
mod sender;
mod video_pump;

pub use ffi::NdiRuntime;
pub use receiver::{list_ndi_sources, parse_stream_quality, run_ndi_receiver_mjpeg, NdiSourceInfo};
pub(crate) use sender::FrameSlot;
pub use video_pump::{find_ffmpeg, hide_console_window};

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use crate::state::{AppState, OverrideMode, ScreenRole, ScreenTransport};

use self::audio_pump::{load_send_audio_fn, AudioPump, AudioPumpSpec};
use self::sender::{spawn_sender_thread, ActiveNdiSender};
use self::video_pump::{VideoPump, VideoPumpSpec};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NdiStatus {
    pub available: bool,
    pub runtime_path: Option<String>,
    pub ffmpeg_available: bool,
    pub active_senders: usize,
    pub error: Option<String>,
}

struct HubInner {
    runtime: Option<Arc<NdiRuntime>>,
    audio_fn: Option<usize>,
    runtime_error: Option<String>,
    ffmpeg_bin: Option<String>,
    senders: HashMap<String, ActiveNdiSender>,
}

pub struct NdiHub {
    inner: Mutex<HubInner>,
}

impl Default for NdiHub {
    fn default() -> Self {
        Self::new()
    }
}

impl NdiHub {
    pub fn new() -> Self {
        let (runtime, audio_fn, runtime_error) = match NdiRuntime::load() {
            Ok(rt) => {
                let af = load_send_audio_fn(&rt);
                (Some(Arc::new(rt)), af, None)
            }
            Err(e) => (None, None, Some(e)),
        };
        Self {
            inner: Mutex::new(HubInner {
                runtime,
                audio_fn,
                runtime_error,
                ffmpeg_bin: find_ffmpeg(),
                senders: HashMap::new(),
            }),
        }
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
        if let Ok(mut slot) = sender.overlay_slot.lock() {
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

        g.senders.retain(|id, _| wanted.iter().any(|s| &s.id == id));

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
        let audio_fn = g.audio_fn;

        for scr in wanted {
            let stream_name = scr
                .ndi_stream_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("Lumina - {}", scr.name));
            let fps = scr.ndi_fps.clamp(15, 60);

            let needs_recreate = g
                .senders
                .get(&scr.id)
                .map(|s| s.stream_name != stream_name || s.fps != fps)
                .unwrap_or(true);

            if needs_recreate {
                g.senders.remove(&scr.id);
                match spawn_sender_thread(Arc::clone(&rt), stream_name, fps) {
                    Ok(active) => {
                        g.senders.insert(scr.id.clone(), active);
                        g.runtime_error = None;
                    }
                    Err(e) => {
                        eprintln!("[ndi] {e}");
                        g.runtime_error = Some(e);
                    }
                }
            }

            let Some(sender) = g.senders.get_mut(&scr.id) else {
                continue;
            };

            let allow_media = scr.role == ScreenRole::Main || scr.obs_show_media;
            let mode = if scr.follow_overrides { live.override_mode } else { OverrideMode::Live };
            let want_video = allow_media
                && matches!(mode, OverrideMode::Live | OverrideMode::ClearText)
                && live.video_transport.playing
                && active_video_path.is_some();

            if want_video {
                if let (Some(ff), Some(vpath)) = (ffmpeg_bin.as_deref(), active_video_path.as_ref()) {
                    let vspec = VideoPumpSpec {
                        path: vpath.clone(),
                        seek_seconds: live.video_transport.seek_seconds,
                        seek_nonce: live.video_transport.seek_nonce,
                        looping: live.video_transport.looping,
                        fps,
                        width: 1920,
                        height: 1080,
                    };
                    if sender.video_pump.as_ref().map(|p| p.spec == vspec) != Some(true) {
                        sender.video_pump = None;
                        if let Ok(pump) = VideoPump::start(ff, vspec, Arc::clone(&sender.video_slot)) {
                            sender.video_pump = Some(pump);
                        }
                    }
                    sender.video_active.store(sender.video_pump.is_some(), Ordering::SeqCst);

                    if let Some(afn) = audio_fn {
                        let aspec = AudioPumpSpec {
                            path: vpath.clone(),
                            seek_seconds: live.video_transport.seek_seconds,
                            seek_nonce: live.video_transport.seek_nonce,
                            looping: live.video_transport.looping,
                            volume_pct: (live.video_transport.volume * 100.0).round().clamp(0.0, 100.0) as u8,
                            muted: live.video_transport.muted,
                        };
                        if sender.audio_pump.as_ref().map(|p| p.spec == aspec) != Some(true) {
                            sender.audio_pump = None;
                            if !aspec.muted {
                                if let Ok(ap) = AudioPump::start(ff, aspec, sender.sender_ptr, afn) {
                                    sender.audio_pump = Some(ap);
                                }
                            }
                        }
                    }
                }
            } else {
                sender.audio_pump = None;
                sender.video_pump = None;
                sender.video_active.store(false, Ordering::SeqCst);
            }
        }
    }
}
