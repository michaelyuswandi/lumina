use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::audio_pump::AudioPump;
use super::compositor::{blend_overlay_onto_video, has_visible_pixels};
use super::ffi::NdiRuntime;
use super::video_pump::VideoPump;

pub(crate) struct FrameSlot {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub revision: u64,
}

impl FrameSlot {
    pub(crate) fn empty() -> Self {
        Self { width: 1920, height: 1080, rgba: vec![0u8; 1920 * 1080 * 4], revision: 1 }
    }
}

pub(crate) struct ActiveNdiSender {
    pub stream_name: String,
    pub fps: u8,
    pub sender_ptr: usize,
    pub stop: Arc<AtomicBool>,
    pub video_active: Arc<AtomicBool>,
    pub video_slot: Arc<Mutex<FrameSlot>>,
    pub overlay_slot: Arc<Mutex<FrameSlot>>,
    pub video_pump: Option<VideoPump>,
    pub audio_pump: Option<AudioPump>,
    pub handle: Option<JoinHandle<()>>,
}

impl Drop for ActiveNdiSender {
    fn drop(&mut self) {
        // Stop pumps BEFORE stopping the sender thread that owns NdiSenderInstance.
        self.audio_pump = None;
        self.video_pump = None;
        self.video_active.store(false, Ordering::SeqCst);
        self.stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

pub(crate) fn spawn_sender_thread(
    rt: Arc<NdiRuntime>,
    stream_name: String,
    fps: u8,
) -> Result<ActiveNdiSender, String> {
    let instance = rt.create_sender(&stream_name)?;
    let sender_ptr = instance.raw_ptr();
    let stop = Arc::new(AtomicBool::new(false));
    let video_active = Arc::new(AtomicBool::new(false));
    let video_slot = Arc::new(Mutex::new(FrameSlot::empty()));
    let overlay_slot = Arc::new(Mutex::new(FrameSlot::empty()));
    let (stop_c, va_c, vs_c, os_c) = (
        Arc::clone(&stop),
        Arc::clone(&video_active),
        Arc::clone(&video_slot),
        Arc::clone(&overlay_slot),
    );

    let handle = thread::spawn(move || {
        let (mut last_vrev, mut last_orev) = (0u64, 0u64);
        let mut last_sent = Instant::now() - Duration::from_secs(2);
        let mut v_buf = vec![0u8; 1920 * 1080 * 4];
        let mut o_buf = vec![0u8; 1920 * 1080 * 4];
        let mut comp_buf = vec![0u8; 1920 * 1080 * 4];
        let (mut vw, mut vh, mut ow, mut oh) = (1920u32, 1080u32, 1920u32, 1080u32);
        let mut o_visible = false;
        let frame_interval = Duration::from_millis((1000 / u64::from(fps.max(15))).max(16));

        while !stop_c.load(Ordering::SeqCst) {
            let mut changed = false;
            if let Ok(g) = os_c.lock() {
                if g.revision != last_orev {
                    ow = g.width;
                    oh = g.height;
                    o_buf.resize(g.rgba.len(), 0);
                    o_buf.copy_from_slice(&g.rgba);
                    o_visible = has_visible_pixels(&o_buf);
                    last_orev = g.revision;
                    changed = true;
                }
            }
            let use_video = va_c.load(Ordering::Relaxed);
            if use_video {
                if let Ok(g) = vs_c.lock() {
                    if g.revision != last_vrev {
                        vw = g.width;
                        vh = g.height;
                        v_buf.resize(g.rgba.len(), 0);
                        v_buf.copy_from_slice(&g.rgba);
                        last_vrev = g.revision;
                        changed = true;
                    }
                }
            }
            if changed || last_sent.elapsed() >= Duration::from_millis(500) {
                let _ = instance.connections();
                if use_video {
                    if o_visible && ow == vw && oh == vh {
                        blend_overlay_onto_video(&v_buf, &o_buf, &mut comp_buf);
                        instance.send_rgba(vw, vh, fps, &mut comp_buf);
                    } else {
                        instance.send_rgba(vw, vh, fps, &mut v_buf);
                    }
                } else {
                    instance.send_rgba(ow, oh, fps, &mut o_buf);
                }
                last_sent = Instant::now();
            }
            thread::sleep(if changed { frame_interval } else { Duration::from_millis(25) });
        }
    });

    Ok(ActiveNdiSender {
        stream_name,
        fps,
        sender_ptr,
        stop,
        video_active,
        video_slot,
        overlay_slot,
        video_pump: None,
        audio_pump: None,
        handle: Some(handle),
    })
}
