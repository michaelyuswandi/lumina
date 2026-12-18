use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;
use tauri::{AppHandle, Manager};

use crate::state::AppState;

use super::{resolve_media_target, MediaTarget};

const STREAM_BUF_BYTES: usize = 64 * 1024;

pub fn start_media_stream_server(app: AppHandle) -> Option<u16> {
    let listener = TcpListener::bind("127.0.0.1:0").ok()?;
    let port = listener.local_addr().ok()?.port();
    std::thread::Builder::new()
        .name("lumina-media-http".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let app_clone = app.clone();
                std::thread::spawn(move || {
                    if let Some(state) = app_clone.try_state::<AppState>() {
                        handle_conn(stream, &state);
                    }
                });
            }
        })
        .ok()?;
    Some(port)
}

fn handle_conn(mut stream: TcpStream, state: &AppState) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_nodelay(true);
    let Ok(reader_stream) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(reader_stream);
    let mut req_line = String::new();
    if reader.read_line(&mut req_line).unwrap_or(0) == 0 {
        return;
    }
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_target = parts.next().unwrap_or("/");
    let mut range_header: Option<String> = None;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).unwrap_or(0);
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("range") {
                range_header = Some(v.trim().to_string());
            }
        }
    }
    if method == "OPTIONS" {
        let _ = stream.write_all(
            b"HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, HEAD, OPTIONS\r\nAccess-Control-Allow-Headers: Range, Content-Type\r\nConnection: close\r\n\r\n",
        );
        return;
    }
    let head_only = method == "HEAD";
    if method != "GET" && !head_only {
        let _ = stream.write_all(b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    }
    match resolve_media_target(state, raw_target) {
        MediaTarget::NotFound => {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        }
        MediaTarget::ThumbBytes(buf) => {
            let hdr = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\nCache-Control: public, max-age=3600\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
                buf.len()
            );
            if stream.write_all(hdr.as_bytes()).is_ok() && !head_only {
                let _ = stream.write_all(&buf);
            }
        }
        MediaTarget::File(path, mime) => {
            stream_file(&mut stream, &path, &mime, range_header.as_deref(), head_only);
        }
    }
}

fn stream_file(stream: &mut TcpStream, path: &Path, mime: &str, range_hdr: Option<&str>, head_only: bool) {
    let Ok(mut file) = File::open(path) else {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    };
    let Ok(meta) = file.metadata() else {
        let _ = stream.write_all(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    };
    let total_len = meta.len();
    let (status_line, start, end, content_range) = match range_hdr {
        Some(hdr) => match parse_stream_range(hdr, total_len) {
            Some((s, e)) => ("206 Partial Content", s, e, Some(format!("bytes {s}-{e}/{total_len}"))),
            None => {
                let msg = format!(
                    "HTTP/1.1 416 Range Not Satisfiable\r\nAccept-Ranges: bytes\r\nContent-Range: bytes */{total_len}\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
                let _ = stream.write_all(msg.as_bytes());
                return;
            }
        },
        None => ("200 OK", 0, total_len.saturating_sub(1), None),
    };
    let len = if total_len == 0 { 0 } else { end - start + 1 };
    let mut head = format!(
        "HTTP/1.1 {status_line}\r\nContent-Type: {mime}\r\nAccept-Ranges: bytes\r\nContent-Length: {len}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Expose-Headers: Content-Range, Content-Length, Accept-Ranges\r\n"
    );
    if let Some(cr) = content_range {
        head.push_str(&format!("Content-Range: {cr}\r\n"));
    }
    head.push_str("Connection: close\r\n\r\n");
    if stream.write_all(head.as_bytes()).is_err() || head_only || len == 0 {
        return;
    }
    if start > 0 && file.seek(SeekFrom::Start(start)).is_err() {
        return;
    }
    let mut remaining = len;
    let mut buf = vec![0u8; STREAM_BUF_BYTES];
    while remaining > 0 {
        let to_read = (remaining as usize).min(buf.len());
        let Ok(n) = file.read(&mut buf[..to_read]) else {
            break;
        };
        if n == 0 || stream.write_all(&buf[..n]).is_err() {
            break;
        }
        remaining -= n as u64;
    }
}

fn parse_stream_range(header_val: &str, total_len: u64) -> Option<(u64, u64)> {
    if total_len == 0 {
        return None;
    }
    let spec = header_val.strip_prefix("bytes=")?.split(',').next()?.trim();
    let (start_s, end_s) = spec.split_once('-')?;
    if start_s.is_empty() {
        let suffix: u64 = end_s.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        return Some((total_len.saturating_sub(suffix), total_len - 1));
    }
    let start: u64 = start_s.parse().ok()?;
    if start >= total_len {
        return None;
    }
    let end = if end_s.is_empty() {
        total_len - 1
    } else {
        end_s.parse::<u64>().ok()?.min(total_len - 1).max(start)
    };
    Some((start, end))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn http_stream_supports_200_206_head_and_416() {
        let tmp = std::env::temp_dir().join(format!("sli-stream-{}.mp4", std::process::id()));
        let payload: Vec<u8> = (0..1024).map(|i| (i % 251) as u8).collect();
        std::fs::write(&tmp, &payload).unwrap();

        let state = Arc::new(AppState::default());
        let snap = state.import_media_paths(vec![tmp.to_string_lossy().into()], None).unwrap();
        let media_id = snap.media[0].id.clone();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let st_srv = Arc::clone(&state);
        std::thread::spawn(move || {
            for s in listener.incoming().flatten().take(4) {
                handle_conn(s, &st_srv);
            }
        });

        let req = |hdr: &str| {
            let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
            c.write_all(hdr.as_bytes()).unwrap();
            let mut out = Vec::new();
            c.read_to_end(&mut out).unwrap();
            out
        };

        let r1 = req(&format!("GET /asset/{media_id} HTTP/1.1\r\nHost: localhost\r\nRange: bytes=100-199\r\n\r\n"));
        let r1_s = String::from_utf8_lossy(&r1[..r1.windows(4).position(|w| w == b"\r\n\r\n").unwrap()]);
        assert!(r1_s.starts_with("HTTP/1.1 206 Partial Content"));
        assert!(r1_s.contains("Content-Range: bytes 100-199/1024"));
        assert_eq!(&r1[r1.len() - 100..], &payload[100..200]);

        let r2 = req(&format!("GET /asset/{media_id} HTTP/1.1\r\nHost: localhost\r\nRange: bytes=900-\r\n\r\n"));
        assert!(String::from_utf8_lossy(&r2).contains("Content-Range: bytes 900-1023/1024"));
        assert_eq!(&r2[r2.len() - 124..], &payload[900..1024]);

        let r3 = req(&format!("HEAD /asset/{media_id} HTTP/1.1\r\nHost: localhost\r\n\r\n"));
        let r3_s = String::from_utf8_lossy(&r3);
        assert!(r3_s.starts_with("HTTP/1.1 200 OK"));
        assert!(r3_s.contains("Content-Length: 1024"));

        let r4 = req(&format!("GET /asset/{media_id} HTTP/1.1\r\nHost: localhost\r\nRange: bytes=5000-\r\n\r\n"));
        assert!(String::from_utf8_lossy(&r4).starts_with("HTTP/1.1 416 Range Not Satisfiable"));

        let _ = std::fs::remove_file(&tmp);
    }
}
