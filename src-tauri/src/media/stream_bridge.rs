use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::ndi::find_ffmpeg;

pub struct JpegSlot {
    frame: Vec<u8>,
    seq: u64,
}

struct ActiveStream {
    source_uri: String,
    slot: Arc<Mutex<JpegSlot>>,
    last_viewed_ms: Arc<AtomicU64>,
    stop: Arc<AtomicBool>,
}

impl Drop for ActiveStream {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

pub struct LiveStreamHub {
    streams: Mutex<HashMap<String, ActiveStream>>,
}

impl Default for LiveStreamHub {
    fn default() -> Self {
        Self::new()
    }
}

impl LiveStreamHub {
    pub fn new() -> Self {
        Self { streams: Mutex::new(HashMap::new()) }
    }

    pub fn serve_mjpeg(&self, stream: &mut TcpStream, media_id: &str, source_uri: &str, ndi_rt: Option<Arc<crate::ndi::NdiRuntime>>) {
        let slot = self.ensure_worker(media_id, source_uri, ndi_rt);
        let Some((slot_arc, touched)) = slot else {
            let _ = stream.write_all(b"HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\n\r\n");
            return;
        };

        let _ = stream.set_write_timeout(Some(Duration::from_secs(4)));
        let hdr = concat!(
            "HTTP/1.1 200 OK\r\n",
            "Content-Type: multipart/x-mixed-replace; boundary=luminaframe\r\n",
            "Cache-Control: no-cache, no-store\r\n",
            "Access-Control-Allow-Origin: *\r\n",
            "Connection: close\r\n\r\n"
        );
        if stream.write_all(hdr.as_bytes()).is_err() {
            return;
        }

        let mut last_seq = 0u64;
        let start = Instant::now();
        loop {
            touched.store(now_ms(), Ordering::Relaxed);
            let next_frame = {
                let Ok(g) = slot_arc.lock() else { break };
                if g.seq != last_seq && !g.frame.is_empty() {
                    last_seq = g.seq;
                    Some(g.frame.clone())
                } else {
                    None
                }
            };
            if let Some(jpg) = next_frame {
                let part_hdr = format!(
                    "--luminaframe\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
                    jpg.len()
                );
                if stream.write_all(part_hdr.as_bytes()).is_err()
                    || stream.write_all(&jpg).is_err()
                    || stream.write_all(b"\r\n").is_err()
                    || stream.flush().is_err()
                {
                    break;
                }
            } else {
                if last_seq == 0 && start.elapsed() > Duration::from_secs(20) {
                    break;
                }
                thread::sleep(Duration::from_millis(18));
            }
        }
    }

    fn ensure_worker(
        &self,
        media_id: &str,
        source_uri: &str,
        ndi_rt: Option<Arc<crate::ndi::NdiRuntime>>,
    ) -> Option<(Arc<Mutex<JpegSlot>>, Arc<AtomicU64>)> {
        let mut g = self.streams.lock().ok()?;
        let now = now_ms();
        g.retain(|_, s| now.saturating_sub(s.last_viewed_ms.load(Ordering::Relaxed)) < 12_000 && !s.stop.load(Ordering::Relaxed));

        if let Some(existing) = g.get(media_id) {
            if existing.source_uri == source_uri && !existing.stop.load(Ordering::Relaxed) {
                existing.last_viewed_ms.store(now, Ordering::Relaxed);
                return Some((Arc::clone(&existing.slot), Arc::clone(&existing.last_viewed_ms)));
            }
        }

        let slot = Arc::new(Mutex::new(JpegSlot { frame: Vec::new(), seq: 0 }));
        let last_viewed = Arc::new(AtomicU64::new(now));
        let stop = Arc::new(AtomicBool::new(false));
        let slot_c = Arc::clone(&slot);
        let viewed_c = Arc::clone(&last_viewed);
        let stop_c = Arc::clone(&stop);
        let uri_owned = source_uri.to_string();

        thread::spawn(move || {
            if let Some(ndi_name) = uri_owned.strip_prefix("live://ndi/") {
                if let Some(rt) = ndi_rt {
                    crate::ndi::run_ndi_receiver_mjpeg(rt, ndi_name, slot_c, viewed_c, stop_c);
                }
            } else if uri_owned.starts_with("live://window/") || uri_owned.starts_with("live://display/") {
                crate::capture::stream::run_capture_mjpeg(&uri_owned, slot_c, viewed_c, stop_c);
            } else {
                run_ffmpeg_stream(&uri_owned, slot_c, viewed_c, stop_c);
            }
        });

        g.insert(
            media_id.to_string(),
            ActiveStream {
                source_uri: source_uri.to_string(),
                slot: Arc::clone(&slot),
                last_viewed_ms: Arc::clone(&last_viewed),
                stop,
            },
        );
        Some((slot, last_viewed))
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn build_ffmpeg_input(uri: &str) -> Option<(Vec<String>, String, u32, u8, u8)> {
    let (clean, w, fps, q) = crate::ndi::parse_stream_quality(uri);
    if let Some(rest) = clean.strip_prefix("live://rtmp-listen/") {
        let mut parts = rest.splitn(2, '/');
        let port = parts.next().unwrap_or("1935");
        let key = parts.next().unwrap_or("live/lumina").trim_start_matches('/');
        let url = format!("rtmp://0.0.0.0:{port}/{key}");
        return Some((vec!["-listen".into(), "1".into()], url, w, fps, q));
    }
    if let Some(url) = clean.strip_prefix("live://stream/") {
        let mut flags = Vec::new();
        if url.starts_with("rtsp://") {
            flags.extend(["-rtsp_transport".into(), "tcp".into()]);
        }
        return Some((flags, url.to_string(), w, fps, q));
    }
    None
}

fn run_ffmpeg_stream(
    uri: &str,
    slot: Arc<Mutex<JpegSlot>>,
    last_viewed: Arc<AtomicU64>,
    stop: Arc<AtomicBool>,
) {
    let Some(ffmpeg) = find_ffmpeg() else { return };
    let Some((in_flags, url, out_w, out_fps, out_q)) = build_ffmpeg_input(uri) else { return };
    let scale = format!("scale={out_w}:-2");
    let fps_s = out_fps.to_string();
    let q_s = out_q.to_string();

    while !stop.load(Ordering::SeqCst) && now_ms().saturating_sub(last_viewed.load(Ordering::Relaxed)) < 10_000 {
        let mut cmd = Command::new(&ffmpeg);
        crate::ndi::hide_console_window(&mut cmd);
        cmd.arg("-loglevel").arg("error").arg("-fflags").arg("nobuffer").arg("-flags").arg("low_delay");
        for f in &in_flags {
            cmd.arg(f);
        }
        cmd.arg("-i").arg(&url)
            .args(["-an", "-vf", &scale, "-r", &fps_s, "-f", "image2pipe", "-vcodec", "mjpeg", "-q:v", &q_s, "pipe:1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());

        let Ok(mut child) = cmd.spawn() else { break };
        let Some(stdout) = child.stdout.take() else {
            kill_child(&mut child);
            break;
        };
        pump_mjpeg_frames(stdout, &slot, &last_viewed, &stop);
        kill_child(&mut child);
        if stop.load(Ordering::SeqCst) {
            break;
        }
        thread::sleep(Duration::from_millis(600));
    }
    stop.store(true, Ordering::SeqCst);
}

pub fn pump_mjpeg_frames<R: Read>(
    mut reader: R,
    slot: &Arc<Mutex<JpegSlot>>,
    last_viewed: &Arc<AtomicU64>,
    stop: &Arc<AtomicBool>,
) {
    let mut chunk = [0u8; 32 * 1024];
    let mut buf: Vec<u8> = Vec::with_capacity(256 * 1024);
    while !stop.load(Ordering::SeqCst) {
        if now_ms().saturating_sub(last_viewed.load(Ordering::Relaxed)) > 10_000 {
            stop.store(true, Ordering::SeqCst);
            break;
        }
        let Ok(n) = reader.read(&mut chunk) else { break };
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        while let Some(soi) = find_marker(&buf, 0, 0xD8) {
            if soi > 0 {
                buf.drain(..soi);
            }
            let Some(eoi) = find_marker(&buf, 2, 0xD9) else { break };
            let end = eoi + 2;
            let frame = buf[..end].to_vec();
            buf.drain(..end);
            if let Ok(mut g) = slot.lock() {
                g.frame = frame;
                g.seq = g.seq.wrapping_add(1);
            }
        }
        if buf.len() > 4 * 1024 * 1024 {
            buf.clear();
        }
    }
}

pub fn push_jpeg_frame(slot: &Arc<Mutex<JpegSlot>>, frame: Vec<u8>) {
    if let Ok(mut g) = slot.lock() {
        g.frame = frame;
        g.seq = g.seq.wrapping_add(1);
    }
}

pub type SharedJpegSlot = Arc<Mutex<JpegSlot>>;

fn find_marker(buf: &[u8], from: usize, marker: u8) -> Option<usize> {
    if buf.len() < from + 2 {
        return None;
    }
    (from..buf.len() - 1).find(|&i| buf[i] == 0xFF && buf[i + 1] == marker)
}

fn kill_child(c: &mut Child) {
    let _ = c.kill();
    let _ = c.wait();
}

pub fn is_previewable_live_uri(uri: &str) -> bool {
    uri.starts_with("live://window/")
        || uri.starts_with("live://display/")
        || uri.starts_with("live://stream/")
        || uri.starts_with("live://rtmp-listen/")
        || uri.starts_with("live://ndi/")
}

pub fn serve_live_preview(stream: &mut TcpStream, app: &tauri::AppHandle, decoded_uri: Option<String>, fmp4: bool) {
    use tauri::Manager;
    let uri = decoded_uri.unwrap_or_default();
    let clean = uri.trim();
    if !is_previewable_live_uri(clean) {
        let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n");
        return;
    }
    let ndi_rt = app.try_state::<crate::ndi::NdiHub>().and_then(|n| n.runtime());
    if fmp4 {
        crate::media::fmp4_bridge::serve_fmp4(stream, clean, ndi_rt);
    } else if let Some(hub) = app.try_state::<LiveStreamHub>() {
        hub.serve_mjpeg(stream, &format!("preview:{clean}"), clean, ndi_rt);
    } else {
        let _ = stream.write_all(b"HTTP/1.1 503 Service Unavailable\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n");
    }
}
