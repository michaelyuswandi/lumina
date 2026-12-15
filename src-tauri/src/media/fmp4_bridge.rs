use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::ndi::recv_ffi::{NdiRecvSymbols, NdiVideoFrameRecvV2};
use crate::ndi::{find_ffmpeg, hide_console_window, parse_stream_quality, NdiRuntime};

pub fn build_fmp4_stream_args(uri: &str) -> Option<(Vec<String>, u32, u8)> {
    let (clean, w, fps, _q) = parse_stream_quality(uri);
    let mut args = vec![
        "-loglevel".to_string(), "error".into(),
        "-fflags".into(), "nobuffer".into(),
        "-flags".into(), "low_delay".into(),
    ];

    if let Some(rest) = clean.strip_prefix("live://rtmp-listen/") {
        let mut parts = rest.splitn(2, '/');
        let port = parts.next().unwrap_or("1935");
        let key = parts.next().unwrap_or("live/lumina").trim_start_matches('/');
        args.extend(["-listen".into(), "1".into(), "-i".into(), format!("rtmp://0.0.0.0:{port}/{key}")]);
    } else if let Some(url) = clean.strip_prefix("live://stream/") {
        if url.starts_with("rtsp://") {
            args.extend(["-rtsp_transport".into(), "tcp".into()]);
        }
        args.extend(["-i".into(), url.to_string()]);
    } else {
        return None;
    }

    let scale = format!("scale={w}:-2");
    let fps_s = fps.to_string();
    args.extend([
        "-vf".into(), scale,
        "-r".into(), fps_s.clone(),
        "-c:v".into(), "libx264".into(),
        "-preset".into(), "ultrafast".into(),
        "-tune".into(), "zerolatency".into(),
        "-profile:v".into(), "baseline".into(),
        "-level".into(), "4.0".into(),
        "-pix_fmt".into(), "yuv420p".into(),
        "-g".into(), fps_s,
        "-c:a".into(), "aac".into(),
        "-b:a".into(), "128k".into(),
        "-ar".into(), "48000".into(),
        "-ac".into(), "2".into(),
        "-movflags".into(), "frag_keyframe+empty_moov+default_base_moof+flush_packets".into(),
        "-f".into(), "mp4".into(),
        "pipe:1".into(),
    ]);
    Some((args, w, fps))
}

pub fn serve_fmp4(stream: &mut TcpStream, source_uri: &str, ndi_rt: Option<Arc<NdiRuntime>>) {
    let Some(ffmpeg) = find_ffmpeg() else {
        let _ = stream.write_all(b"HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\n\r\n");
        return;
    };

    if let Some(ndi_tail) = source_uri.strip_prefix("live://ndi/") {
        let Some(rt) = ndi_rt else {
            let _ = stream.write_all(b"HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\n\r\n");
            return;
        };
        serve_ndi_fmp4(stream, rt, &ffmpeg, ndi_tail);
        return;
    }

    if source_uri.starts_with("live://window/") || source_uri.starts_with("live://display/") {
        crate::capture::stream::serve_capture_fmp4(stream, &ffmpeg, source_uri);
        return;
    }

    let Some((args, _, _)) = build_fmp4_stream_args(source_uri) else {
        let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\n\r\n");
        return;
    };

    let mut cmd = Command::new(&ffmpeg);
    hide_console_window(&mut cmd);
    let Ok(mut child) = cmd
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        let _ = stream.write_all(b"HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\n\r\n");
        return;
    };

    if let Some(stdout) = child.stdout.take() {
        pump_mp4_to_http(stream, stdout);
    }
    kill_child(&mut child);
}

fn serve_ndi_fmp4(stream: &mut TcpStream, rt: Arc<NdiRuntime>, ffmpeg: &str, ndi_tail: &str) {
    let (source_name, out_w, out_fps, _) = parse_stream_quality(ndi_tail);
    let Ok(syms) = NdiRecvSymbols::load(&rt) else {
        let _ = stream.write_all(b"HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\n\r\n");
        return;
    };
    let Ok(recv) = syms.create_receiver(source_name) else {
        let _ = stream.write_all(b"HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\n\r\n");
        return;
    };
    let Ok(mut out_stream) = stream.try_clone() else {
        let _ = stream.write_all(b"HTTP/1.1 500 Internal Server Error\r\nConnection: close\r\n\r\n");
        return;
    };

    // Wait briefly for the first NDI frame to learn exact source dimensions.
    let mut first_frame = None;
    for _ in 0..24 {
        if let Some(vf) = recv.capture_video(250) {
            first_frame = Some(vf);
            break;
        }
    }
    let Some(first) = first_frame else {
        let _ = stream.write_all(b"HTTP/1.1 504 Gateway Timeout\r\nConnection: close\r\n\r\n");
        return;
    };
    let (w, h) = (first.xres, first.yres);
    let scale = format!("scale={out_w}:-2");
    let fps_s = out_fps.to_string();

    let mut cmd = Command::new(ffmpeg);
    hide_console_window(&mut cmd);
    let Ok(mut child) = cmd
        .args([
            "-loglevel", "error",
            "-f", "rawvideo", "-pix_fmt", "bgra", "-s", &format!("{w}x{h}"), "-r", &fps_s, "-i", "pipe:0",
            "-vf", &scale, "-c:v", "libx264", "-preset", "ultrafast", "-tune", "zerolatency",
            "-profile:v", "baseline", "-level", "4.0", "-pix_fmt", "yuv420p", "-g", &fps_s,
            "-movflags", "frag_keyframe+empty_moov+default_base_moof+flush_packets",
            "-f", "mp4", "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        recv.free_video(&first);
        let _ = stream.write_all(b"HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\n\r\n");
        return;
    };

    let Some(mut stdin) = child.stdin.take() else {
        recv.free_video(&first);
        kill_child(&mut child);
        return;
    };
    let Some(stdout) = child.stdout.take() else {
        recv.free_video(&first);
        kill_child(&mut child);
        return;
    };

    // Keep NdiReceiverHandle on this thread (!Send) and stream FFmpeg stdout on a worker thread.
    let stop = Arc::new(AtomicBool::new(false));
    let stop_c = Arc::clone(&stop);
    let reader = thread::spawn(move || {
        pump_mp4_to_http(&mut out_stream, stdout);
        stop_c.store(true, Ordering::SeqCst);
    });

    let mut ok = write_bgra_frame(&mut stdin, &first, w, h);
    recv.free_video(&first);
    while ok && !stop.load(Ordering::SeqCst) {
        let Some(vf) = recv.capture_video(250) else {
            thread::sleep(Duration::from_millis(8));
            continue;
        };
        ok = if vf.xres == w && vf.yres == h {
            write_bgra_frame(&mut stdin, &vf, w, h)
        } else {
            false
        };
        recv.free_video(&vf);
    }

    drop(stdin);
    kill_child(&mut child);
    let _ = reader.join();
}

fn write_bgra_frame(stdin: &mut std::process::ChildStdin, vf: &NdiVideoFrameRecvV2, w: i32, h: i32) -> bool {
    let row_bytes = (w as usize) * 4;
    let stride = vf.line_stride_in_bytes.max(row_bytes as i32) as usize;
    let total = stride.saturating_mul(h as usize);
    let slice = unsafe { std::slice::from_raw_parts(vf.p_data, total) };
    if stride == row_bytes {
        return stdin.write_all(slice).is_ok();
    }
    for row in 0..(h as usize) {
        let start = row * stride;
        if stdin.write_all(&slice[start..start + row_bytes]).is_err() {
            return false;
        }
    }
    true
}

fn pump_mp4_to_http<R: Read>(stream: &mut TcpStream, mut stdout: R) {
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let hdr = concat!(
        "HTTP/1.1 200 OK\r\n",
        "Content-Type: video/mp4\r\n",
        "Cache-Control: no-cache, no-store\r\n",
        "Access-Control-Allow-Origin: *\r\n",
        "Connection: close\r\n\r\n"
    );
    if stream.write_all(hdr.as_bytes()).is_err() {
        return;
    }
    let mut buf = [0u8; 32 * 1024];
    loop {
        let Ok(n) = stdout.read(&mut buf) else { break };
        if n == 0 {
            break;
        }
        if stream.write_all(&buf[..n]).is_err() || stream.flush().is_err() {
            break;
        }
    }
}

fn kill_child(c: &mut Child) {
    let _ = c.kill();
    let _ = c.wait();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_fmp4_args_for_rtsp_and_rtmp_with_quality() {
        let (args, w, fps) = build_fmp4_stream_args("live://stream/rtsp://10.0.0.5:554/s?w=1920&fps=60&q=4").unwrap();
        assert_eq!((w, fps), (1920, 60));
        assert!(args.iter().any(|a| a == "-rtsp_transport"));
        assert!(args.iter().any(|a| a == "libx264"));
        assert!(args.iter().any(|a| a == "aac"));
    }
}
