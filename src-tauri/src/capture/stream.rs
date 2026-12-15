use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::media::stream_bridge::{pump_mjpeg_frames, SharedJpegSlot};
use crate::ndi::{find_ffmpeg, hide_console_window};

use super::{parse_capture_uri, run_capture_bgra, CaptureSpec};

struct PipeEncoder {
    child: Child,
    stdin: ChildStdin,
    width: u32,
    height: u32,
    reader: Option<thread::JoinHandle<()>>,
}

impl PipeEncoder {
    fn write_frame(&mut self, bytes: &[u8], w: u32, h: u32, stride: usize) -> bool {
        if w != self.width || h != self.height {
            return false;
        }
        let row_bytes = (w as usize) * 4;
        if stride == row_bytes && bytes.len() >= row_bytes * (h as usize) {
            return self.stdin.write_all(&bytes[..row_bytes * (h as usize)]).is_ok();
        }
        for row in 0..(h as usize) {
            let start = row * stride;
            let end = start + row_bytes;
            if end > bytes.len() || self.stdin.write_all(&bytes[start..end]).is_err() {
                return false;
            }
        }
        true
    }

    fn shutdown(mut self) {
        drop(self.stdin);
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(h) = self.reader.take() {
            let _ = h.join();
        }
    }
}

pub fn serve_capture_fmp4(stream: &mut TcpStream, ffmpeg: &str, source_uri: &str) {
    let Some(spec) = parse_capture_uri(source_uri) else {
        let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
        return;
    };
    let Ok(out_stream) = stream.try_clone() else {
        let _ = stream.write_all(b"HTTP/1.1 500 Internal Server Error\r\nConnection: close\r\n\r\n");
        return;
    };

    let stop = Arc::new(AtomicBool::new(false));
    let stop_c = Arc::clone(&stop);
    let ffmpeg_owned = ffmpeg.to_string();
    let spec_c = spec.clone();
    let out_holder = Arc::new(Mutex::new(Some(out_stream)));
    let out_cb = Arc::clone(&out_holder);
    let encoder: Arc<Mutex<Option<PipeEncoder>>> = Arc::new(Mutex::new(None));
    let enc_cb = Arc::clone(&encoder);

    let cb = Box::new(move |bytes: &[u8], w: u32, h: u32, stride: usize| -> bool {
        if stop_c.load(Ordering::Relaxed) {
            return false;
        }
        let Ok(mut guard) = enc_cb.lock() else { return false };
        if guard.is_none() {
            let Some(http_stream) = out_cb.lock().ok().and_then(|mut g| g.take()) else {
                return false;
            };
            match spawn_fmp4_encoder(&ffmpeg_owned, w, h, &spec_c, http_stream, Arc::clone(&stop_c)) {
                Some(enc) => *guard = Some(enc),
                None => return false,
            }
        }
        guard
            .as_mut()
            .map(|enc| enc.write_frame(bytes, w, h, stride))
            .unwrap_or(false)
    });

    if let Err(e) = run_capture_bgra(&spec, Arc::clone(&stop), cb) {
        eprintln!("[Lumina][Capture] fMP4 error: {e}");
    }
    if let Ok(mut g) = out_holder.lock() {
        if let Some(mut s) = g.take() {
            let _ = s.write_all(b"HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\n\r\n");
        }
    }
    let taken_enc = encoder.lock().ok().and_then(|mut g| g.take());
    if let Some(enc) = taken_enc {
        enc.shutdown();
    }
}

pub fn run_capture_mjpeg(
    source_uri: &str,
    slot: SharedJpegSlot,
    last_viewed: Arc<AtomicU64>,
    stop: Arc<AtomicBool>,
) {
    let Some(ffmpeg) = find_ffmpeg() else { return };
    let Some(spec) = parse_capture_uri(source_uri) else { return };

    let stop_c = Arc::clone(&stop);
    let encoder: Arc<Mutex<Option<PipeEncoder>>> = Arc::new(Mutex::new(None));
    let enc_cb = Arc::clone(&encoder);
    let spec_c = spec.clone();

    let cb = Box::new(move |bytes: &[u8], w: u32, h: u32, stride: usize| -> bool {
        if stop_c.load(Ordering::Relaxed) {
            return false;
        }
        let Ok(mut guard) = enc_cb.lock() else { return false };
        if guard.is_none() {
            match spawn_mjpeg_encoder(
                &ffmpeg,
                w,
                h,
                &spec_c,
                Arc::clone(&slot),
                Arc::clone(&last_viewed),
                Arc::clone(&stop_c),
            ) {
                Some(enc) => *guard = Some(enc),
                None => return false,
            }
        }
        guard
            .as_mut()
            .map(|enc| enc.write_frame(bytes, w, h, stride))
            .unwrap_or(false)
    });

    let _ = run_capture_bgra(&spec, Arc::clone(&stop), cb);
    let taken_enc = encoder.lock().ok().and_then(|mut g| g.take());
    if let Some(enc) = taken_enc {
        enc.shutdown();
    }
    stop.store(true, Ordering::SeqCst);
}

fn spawn_fmp4_encoder(
    ffmpeg: &str,
    in_w: u32,
    in_h: u32,
    spec: &CaptureSpec,
    mut http_stream: TcpStream,
    stop: Arc<AtomicBool>,
) -> Option<PipeEncoder> {
    let size = format!("{in_w}x{in_h}");
    let scale = format!("scale={}:-2", spec.width);
    let fps_s = spec.fps.to_string();

    let mut cmd = Command::new(ffmpeg);
    hide_console_window(&mut cmd);
    let mut child = cmd
        .args([
            "-loglevel", "error",
            "-f", "rawvideo", "-pix_fmt", "bgra", "-s", &size, "-r", &fps_s, "-i", "pipe:0",
            "-vf", &scale, "-c:v", "libx264", "-preset", "ultrafast", "-tune", "zerolatency",
            "-profile:v", "baseline", "-level", "4.0", "-pix_fmt", "yuv420p", "-g", &fps_s,
            "-movflags", "frag_keyframe+empty_moov+default_base_moof+flush_packets",
            "-f", "mp4", "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;

    let stdin = child.stdin.take()?;
    let mut stdout = child.stdout.take()?;
    let reader = thread::spawn(move || {
        let _ = http_stream.set_write_timeout(Some(Duration::from_secs(5)));
        let hdr = concat!(
            "HTTP/1.1 200 OK\r\n",
            "Content-Type: video/mp4\r\n",
            "Cache-Control: no-cache, no-store\r\n",
            "Access-Control-Allow-Origin: *\r\n",
            "Connection: close\r\n\r\n"
        );
        if http_stream.write_all(hdr.as_bytes()).is_ok() {
            let mut buf = [0u8; 32 * 1024];
            while let Ok(n) = stdout.read(&mut buf) {
                if n == 0 || http_stream.write_all(&buf[..n]).is_err() || http_stream.flush().is_err() {
                    break;
                }
            }
        }
        stop.store(true, Ordering::SeqCst);
    });

    Some(PipeEncoder { child, stdin, width: in_w, height: in_h, reader: Some(reader) })
}

fn spawn_mjpeg_encoder(
    ffmpeg: &str,
    in_w: u32,
    in_h: u32,
    spec: &CaptureSpec,
    slot: SharedJpegSlot,
    last_viewed: Arc<AtomicU64>,
    stop: Arc<AtomicBool>,
) -> Option<PipeEncoder> {
    let size = format!("{in_w}x{in_h}");
    let scale = format!("scale={}:-2", spec.width);
    let fps_s = spec.fps.to_string();

    let mut cmd = Command::new(ffmpeg);
    hide_console_window(&mut cmd);
    let mut child = cmd
        .args([
            "-loglevel", "error",
            "-f", "rawvideo", "-pix_fmt", "bgra", "-s", &size, "-r", &fps_s, "-i", "pipe:0",
            "-an", "-vf", &scale, "-f", "image2pipe", "-vcodec", "mjpeg", "-q:v", "4", "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;

    let stdin = child.stdin.take()?;
    let stdout = child.stdout.take()?;
    let reader = thread::spawn(move || {
        pump_mjpeg_frames(stdout, &slot, &last_viewed, &stop);
    });

    Some(PipeEncoder { child, stdin, width: in_w, height: in_h, reader: Some(reader) })
}
