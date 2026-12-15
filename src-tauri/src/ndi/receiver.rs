use serde::{Deserialize, Serialize};
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::media::stream_bridge::{pump_mjpeg_frames, SharedJpegSlot};

use super::ffi::NdiRuntime;
use super::recv_ffi::NdiRecvSymbols;
use super::video_pump::find_ffmpeg;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NdiSourceInfo {
    pub name: String,
    pub url: String,
}

pub fn list_ndi_sources(rt: &NdiRuntime) -> Result<Vec<NdiSourceInfo>, String> {
    let syms = NdiRecvSymbols::load(rt)?;
    let list = syms.find_sources(1200)?;
    Ok(list.into_iter().map(|(name, url)| NdiSourceInfo { name, url }).collect())
}

pub fn parse_stream_quality(raw: &str) -> (&str, u32, u8, u8) {
    let (base, query) = match raw.split_once('?') {
        Some((b, q)) => (b, Some(q)),
        None => (raw, None),
    };
    let (mut w, mut fps, mut q) = (1280u32, 30u8, 4u8);
    if let Some(qs) = query {
        for pair in qs.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                match k {
                    "w" => if let Ok(n) = v.parse::<u32>() { w = n.clamp(640, 1920); },
                    "fps" => if let Ok(n) = v.parse::<u8>() { fps = n.clamp(15, 60); },
                    "q" => if let Ok(n) = v.parse::<u8>() { q = n.clamp(2, 10); },
                    _ => {}
                }
            }
        }
    }
    (base, w, fps, q)
}

pub fn run_ndi_receiver_mjpeg(
    rt: Arc<NdiRuntime>,
    source_name_with_query: &str,
    slot: SharedJpegSlot,
    last_viewed: Arc<AtomicU64>,
    stop: Arc<AtomicBool>,
) {
    let (source_name, out_w, out_fps, out_q) = parse_stream_quality(source_name_with_query);
    let Ok(syms) = NdiRecvSymbols::load(&rt) else { return };
    let Ok(recv) = syms.create_receiver(source_name) else { return };
    let Some(ffmpeg) = find_ffmpeg() else { return };

    let mut enc: Option<(i32, i32, Child, std::process::ChildStdin, thread::JoinHandle<()>)> = None;

    while !stop.load(Ordering::SeqCst) {
        if now_ms().saturating_sub(last_viewed.load(Ordering::Relaxed)) > 10_000 {
            stop.store(true, Ordering::SeqCst);
            break;
        }
        let Some(vf) = recv.capture_video(250) else {
            thread::sleep(Duration::from_millis(10));
            continue;
        };

        let (w, h) = (vf.xres, vf.yres);
        let need_new = enc.as_ref().map(|(ew, eh, ..)| *ew != w || *eh != h).unwrap_or(true);
        if need_new {
            if let Some((_, _, mut c, stdin, jh)) = enc.take() {
                drop(stdin);
                let _ = c.kill();
                let _ = c.wait();
                let _ = jh.join();
            }
            enc = spawn_bgra_to_mjpeg(&ffmpeg, w, h, out_w, out_fps, out_q, &slot, &last_viewed, &stop);
        }

        if let Some((_, _, _, ref mut stdin, _)) = enc {
            let row_bytes = (w as usize) * 4;
            let stride = vf.line_stride_in_bytes.max(row_bytes as i32) as usize;
            let total = stride.saturating_mul(h as usize);
            let slice = unsafe { std::slice::from_raw_parts(vf.p_data, total) };
            let mut ok = true;
            if stride == row_bytes {
                ok = stdin.write_all(slice).is_ok();
            } else {
                for row in 0..(h as usize) {
                    let start = row * stride;
                    if stdin.write_all(&slice[start..start + row_bytes]).is_err() {
                        ok = false;
                        break;
                    }
                }
            }
            if !ok {
                if let Some((_, _, mut c, s, jh)) = enc.take() {
                    drop(s);
                    let _ = c.kill();
                    let _ = c.wait();
                    let _ = jh.join();
                }
            }
        }
        recv.free_video(&vf);
    }

    if let Some((_, _, mut c, s, jh)) = enc.take() {
        drop(s);
        let _ = c.kill();
        let _ = c.wait();
        let _ = jh.join();
    }
    stop.store(true, Ordering::SeqCst);
}

#[allow(clippy::too_many_arguments)]
fn spawn_bgra_to_mjpeg(
    ffmpeg: &str,
    w: i32,
    h: i32,
    out_w: u32,
    out_fps: u8,
    out_q: u8,
    slot: &SharedJpegSlot,
    last_viewed: &Arc<AtomicU64>,
    stop: &Arc<AtomicBool>,
) -> Option<(i32, i32, Child, std::process::ChildStdin, thread::JoinHandle<()>)> {
    let mut cmd = Command::new(ffmpeg);
    super::hide_console_window(&mut cmd);
    let scale = format!("scale={out_w}:-2");
    let fps_s = out_fps.to_string();
    let q_s = out_q.to_string();
    let mut child = cmd
        .args([
            "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "bgra",
            "-s", &format!("{w}x{h}"), "-i", "pipe:0",
            "-vf", &scale, "-r", &fps_s, "-f", "image2pipe", "-vcodec", "mjpeg", "-q:v", &q_s, "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let stdin = child.stdin.take()?;
    let stdout = child.stdout.take()?;
    let slot_c = Arc::clone(slot);
    let viewed_c = Arc::clone(last_viewed);
    let stop_c = Arc::clone(stop);
    let jh = thread::spawn(move || pump_mjpeg_frames(stdout, &slot_c, &viewed_c, &stop_c));
    Some((w, h, child, stdin, jh))
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stream_quality_params_with_clamping() {
        assert_eq!(parse_stream_quality("Camera 1"), ("Camera 1", 1280, 30, 4));
        assert_eq!(parse_stream_quality("Camera 1?w=1920&fps=60&q=3"), ("Camera 1", 1920, 60, 3));
        assert_eq!(parse_stream_quality("rtsp://x?w=9999&fps=120&q=1"), ("rtsp://x", 1920, 60, 2));
    }
}
