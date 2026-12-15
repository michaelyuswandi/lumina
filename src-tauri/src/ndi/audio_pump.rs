use std::ffi::{c_char, c_int, c_void};
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use super::ffi::{load_sym, NdiRuntime};
use super::video_pump::hide_console_window;

const NDI_TIMECODE_SYNTHESIZE: i64 = i64::MAX;
const SAMPLE_RATE: i32 = 48_000;
const CHANNELS: usize = 2;
const CHUNK_SAMPLES: usize = 1024; // ~21.3ms per audio frame at 48 kHz

#[repr(C)]
struct NdiAudioFrameV2 {
    sample_rate: c_int,
    no_channels: c_int,
    no_samples: c_int,
    timecode: i64,
    p_data: *mut f32,
    channel_stride_in_bytes: c_int,
    p_metadata: *const c_char,
    timestamp: i64,
}

type FnSendAudioV2 = unsafe extern "C" fn(*mut c_void, *const NdiAudioFrameV2);

#[derive(Debug, Clone, PartialEq)]
pub struct AudioPumpSpec {
    pub path: String,
    pub seek_seconds: f64,
    pub seek_nonce: u64,
    pub looping: bool,
    pub volume_pct: u8,
    pub muted: bool,
}

pub struct AudioPump {
    pub spec: AudioPumpSpec,
    stop: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
    handle: Option<JoinHandle<()>>,
}

pub fn load_send_audio_fn(rt: &NdiRuntime) -> Option<usize> {
    let sym = unsafe { load_sym(rt.raw_handle(), "NDIlib_send_send_audio_v2") };
    if sym.is_null() { None } else { Some(sym as usize) }
}

pub fn interleaved_to_planar_stereo(
    interleaved_le: &[u8],
    gain: f32,
    planar_out: &mut Vec<f32>,
) -> usize {
    let frames = interleaved_le.len() / (CHANNELS * 4);
    planar_out.resize(frames * CHANNELS, 0.0);
    for i in 0..frames {
        let base = i * 8;
        let l = f32::from_le_bytes([
            interleaved_le[base],
            interleaved_le[base + 1],
            interleaved_le[base + 2],
            interleaved_le[base + 3],
        ]) * gain;
        let r = f32::from_le_bytes([
            interleaved_le[base + 4],
            interleaved_le[base + 5],
            interleaved_le[base + 6],
            interleaved_le[base + 7],
        ]) * gain;
        planar_out[i] = l.clamp(-1.0, 1.0);
        planar_out[frames + i] = r.clamp(-1.0, 1.0);
    }
    frames
}

impl AudioPump {
    pub fn start(
        ffmpeg_bin: &str,
        spec: AudioPumpSpec,
        sender_ptr: usize,
        send_audio_fn: usize,
    ) -> Result<Self, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let child_arc: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));

        let mut cmd = Command::new(ffmpeg_bin);
        hide_console_window(&mut cmd);
        cmd.arg("-loglevel").arg("error");
        if spec.looping {
            cmd.arg("-stream_loop").arg("-1");
        }
        if spec.seek_seconds > 0.05 {
            cmd.arg("-ss").arg(format!("{:.3}", spec.seek_seconds));
        }
        cmd.arg("-re")
            .arg("-i")
            .arg(&spec.path)
            .args(["-vn", "-ar", "48000", "-ac", "2", "-f", "f32le", "pipe:1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());

        let mut spawned = cmd.spawn().map_err(|e| format!("Failed starting audio ffmpeg: {e}"))?;
        let mut stdout = spawned
            .stdout
            .take()
            .ok_or_else(|| "Failed capturing audio ffmpeg stdout".to_string())?;
        if let Ok(mut g) = child_arc.lock() {
            *g = Some(spawned);
        }

        let stop_c = Arc::clone(&stop);
        let child_c = Arc::clone(&child_arc);
        let gain = if spec.muted { 0.0 } else { (spec.volume_pct as f32 / 100.0).clamp(0.0, 1.0) };

        let handle = thread::spawn(move || {
            let chunk_bytes = CHUNK_SAMPLES * CHANNELS * 4;
            let mut raw = vec![0u8; chunk_bytes];
            let mut planar = vec![0.0f32; CHUNK_SAMPLES * CHANNELS];
            let send_fn: FnSendAudioV2 = unsafe { std::mem::transmute(send_audio_fn) };
            let inst_ptr = sender_ptr as *mut c_void;

            while !stop_c.load(Ordering::SeqCst) {
                if stdout.read_exact(&mut raw).is_err() {
                    break;
                }
                let frames = interleaved_to_planar_stereo(&raw, gain, &mut planar);
                if frames == 0 || inst_ptr.is_null() {
                    continue;
                }
                let af = NdiAudioFrameV2 {
                    sample_rate: SAMPLE_RATE,
                    no_channels: CHANNELS as c_int,
                    no_samples: frames as c_int,
                    timecode: NDI_TIMECODE_SYNTHESIZE,
                    p_data: planar.as_mut_ptr(),
                    channel_stride_in_bytes: (frames * 4) as c_int,
                    p_metadata: ptr::null(),
                    timestamp: 0,
                };
                unsafe { send_fn(inst_ptr, &af) };
            }

            if let Ok(mut g) = child_c.lock() {
                if let Some(mut c) = g.take() {
                    let _ = c.kill();
                    let _ = c.wait();
                }
            }
        });

        Ok(Self {
            spec,
            stop,
            child: child_arc,
            handle: Some(handle),
        })
    }
}

impl Drop for AudioPump {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Ok(mut g) = self.child.lock() {
            if let Some(mut c) = g.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
        }
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_interleaved_f32le_to_planar_with_gain() {
        let mut raw = Vec::new();
        for s in [0.5f32, -0.5, 1.0, -1.0] {
            raw.extend_from_slice(&s.to_le_bytes());
        }
        let mut planar = Vec::new();
        let frames = interleaved_to_planar_stereo(&raw, 0.5, &mut planar);
        assert_eq!(frames, 2);
        assert_eq!(planar, vec![0.25, 0.5, -0.25, -0.5]);
    }
}
