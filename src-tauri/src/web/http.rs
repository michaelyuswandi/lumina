use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use tauri::http::{header, StatusCode};
use tauri::{AppHandle, Manager};

use crate::media::build_media_response;
use crate::state::AppState;

static NEXT_CLIENT_ID: AtomicU64 = AtomicU64::new(1);

pub fn handle_connection(
    mut stream: TcpStream,
    app: &AppHandle,
    clients: &Arc<Mutex<Vec<(u64, mpsc::Sender<String>)>>>,
    shutdown: &AtomicBool,
) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let Ok(cloned) = stream.try_clone() else { return };
    let mut reader = BufReader::new(cloned);

    let mut request_line = String::new();
    if reader.read_line(&mut request_line).unwrap_or(0) == 0 || request_line.len() > 8192 {
        return;
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_target = parts.next().unwrap_or("/");
    if method == "OPTIONS" {
        let hdr = "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, HEAD, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type, Authorization, X-Remote-Token, X-Filename, X-Deck-Id, X-Slide-Index, X-Insert-Index\r\nConnection: close\r\n\r\n";
        let _ = stream.write_all(hdr.as_bytes());
        return;
    }
    if method != "GET" && method != "HEAD" && method != "POST" {
        write_simple(&mut stream, 405, "text/plain", b"Method Not Allowed");
        return;
    }

    let mut headers = HashMap::new();
    for _ in 0..64 {
        let mut line = String::new();
        let n = reader.read_line(&mut line).unwrap_or(0);
        if n == 0 {
            break;
        }
        if line.len() > 8192 {
            write_simple(&mut stream, 400, "text/plain", b"Header too large");
            return;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let range_header = headers.get("range").map(String::as_str);
    let auth_token = headers.get("authorization").and_then(|v| v.strip_prefix("Bearer ")).or_else(|| headers.get("x-remote-token").map(String::as_str));
    let content_len = headers.get("content-length").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    let (path, query_str) = raw_target.split_once('?').unwrap_or((raw_target, ""));
    if super::phone_cam_http::handle_http_phone_cam(&mut reader, &mut stream, app, method, path, query_str, content_len) { return; }
    if method == "POST" && path == "/api/remote/upload" {
        super::remote_upload::handle_upload(&mut stream, &mut reader, app, &headers, content_len);
    } else if method == "POST" && path == "/api/remote/auth" {
        let Ok(body) = super::remote::read_body_limited(&mut reader, content_len) else {
            write_simple(&mut stream, 400, "text/plain", b"Invalid body");
            return;
        };
        super::remote::handle_auth(&mut stream, app, &body);
    } else if method == "POST" && path == "/api/remote/action" {
        let Ok(body) = super::remote::read_body_limited(&mut reader, content_len) else {
            write_simple(&mut stream, 400, "text/plain", b"Invalid body");
            return;
        };
        super::remote::handle_action(&mut stream, app, auth_token, &body);
    } else if path == "/api/remote/search" {
        let q = query_param(query_str, "q").unwrap_or("");
        let kind = query_param(query_str, "kind");
        super::remote_search::handle_search(&mut stream, app, auth_token, q, kind);
    } else if path == "/api/remote/bible" {
        let q = query_param(query_str, "q").unwrap_or("");
        let ver = query_param(query_str, "version");
        super::remote_search::handle_bible(&mut stream, app, auth_token, q, ver);
    } else if path == "/api/snapshot" {
        serve_snapshot(&mut stream, app);
    } else if path == "/api/events" {
        serve_sse(stream, app, clients, shutdown);
    } else if path == "/api/live-preview-fmp4" || path == "/api/live-preview" {
        crate::media::stream_bridge::serve_live_preview(&mut stream, app, query_param(query_str, "uri").map(super::remote::percent_decode), path.ends_with("-fmp4"));
    } else if let Some(media_id) = path.strip_prefix("/api/live-stream-fmp4/") {
        serve_live_stream(&mut stream, app, media_id, true);
    } else if let Some(media_id) = path.strip_prefix("/api/live-stream/") {
        serve_live_stream(&mut stream, app, media_id, false);
    } else if let Some(tail) = path.strip_prefix("/api/live-html/") {
        super::html_serve::serve_live_html_route(&mut stream, app, tail);
    } else if let Some(media_sub) = path.strip_prefix("/api/media/") {
        serve_media(&mut stream, app, &format!("asset/{media_sub}"), range_header, method == "HEAD");
    } else if let Some(thumb_sub) = path.strip_prefix("/api/thumb/") {
        serve_media(&mut stream, app, &format!("thumb/{thumb_sub}"), range_header, method == "HEAD");
    } else {
        serve_frontend(&mut stream, app, path);
    }
}

fn serve_snapshot(stream: &mut TcpStream, app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        write_simple(stream, 500, "text/plain", b"State unavailable");
        return;
    };
    let Ok(snap) = state.output_snapshot() else {
        write_simple(stream, 500, "text/plain", b"Snapshot error");
        return;
    };
    let Ok(body) = serde_json::to_vec(&snap) else {
        write_simple(stream, 500, "text/plain", b"Serialize error");
        return;
    };
    write_simple(stream, 200, "application/json; charset=utf-8", &body);
}

fn serve_sse(
    mut stream: TcpStream,
    app: &AppHandle,
    clients: &Arc<Mutex<Vec<(u64, mpsc::Sender<String>)>>>,
    shutdown: &AtomicBool,
) {
    let _ = stream.set_read_timeout(None);
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let hdr = concat!(
        "HTTP/1.1 200 OK\r\n",
        "Content-Type: text/event-stream; charset=utf-8\r\n",
        "Cache-Control: no-cache, no-store\r\n",
        "Connection: keep-alive\r\n",
        "Access-Control-Allow-Origin: *\r\n\r\n"
    );
    if stream.write_all(hdr.as_bytes()).is_err() {
        return;
    }

    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(snap) = state.output_snapshot() {
            if let Ok(json) = serde_json::to_string(&snap) {
                let msg = format!("event: projection\ndata: {json}\n\n");
                if stream.write_all(msg.as_bytes()).is_err() || stream.flush().is_err() {
                    return;
                }
            }
        }
    }

    let client_id = NEXT_CLIENT_ID.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = mpsc::channel::<String>();
    if let Ok(mut guard) = clients.lock() {
        guard.push((client_id, tx));
    }
    super::refresh_clients(app);

    while !shutdown.load(Ordering::SeqCst) {
        match rx.recv_timeout(Duration::from_secs(15)) {
            Ok(frame) => {
                if stream.write_all(frame.as_bytes()).is_err() || stream.flush().is_err() {
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if stream.write_all(b": keepalive\n\n").is_err() || stream.flush().is_err() {
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    if let Ok(mut guard) = clients.lock() {
        guard.retain(|(id, _)| *id != client_id);
    }
    super::refresh_clients(app);
}

fn serve_live_stream(stream: &mut TcpStream, app: &AppHandle, media_id: &str, fmp4: bool) {
    let Some(st) = app.try_state::<AppState>() else { write_simple(stream, 500, "text/plain", b"State unavailable"); return; };
    let Ok(Some(asset)) = st.find_media(media_id) else { write_simple(stream, 404, "text/plain", b"Live input not found"); return; };
    let ndi_rt = app.try_state::<crate::ndi::NdiHub>().and_then(|n| n.runtime());
    if fmp4 { crate::media::fmp4_bridge::serve_fmp4(stream, &asset.path, ndi_rt); }
    else if let Some(hub) = app.try_state::<crate::media::stream_bridge::LiveStreamHub>() { hub.serve_mjpeg(stream, media_id, &asset.path, ndi_rt); }
    else { write_simple(stream, 500, "text/plain", b"Stream hub unavailable"); }
}

fn serve_media(
    stream: &mut TcpStream,
    app: &AppHandle,
    subpath: &str,
    range_header: Option<&str>,
    head_only: bool,
) {
    let Some(state) = app.try_state::<AppState>() else {
        write_simple(stream, 500, "text/plain", b"State unavailable");
        return;
    };
    let resp = build_media_response(&state, subpath, range_header);
    let status = resp.status();
    let reason = status.canonical_reason().unwrap_or("OK");
    let ctype = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream");
    let mut head = format!(
        "HTTP/1.1 {} {reason}\r\nContent-Type: {ctype}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n",
        status.as_u16()
    );
    if let Some(cr) = resp.headers().get(header::CONTENT_RANGE).and_then(|v| v.to_str().ok()) {
        head.push_str(&format!("Content-Range: {cr}\r\n"));
    }
    if let Some(ar) = resp.headers().get(header::ACCEPT_RANGES).and_then(|v| v.to_str().ok()) {
        head.push_str(&format!("Accept-Ranges: {ar}\r\n"));
    }
    let body = resp.body();
    if status != StatusCode::RANGE_NOT_SATISFIABLE {
        head.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    head.push_str("\r\n");
    let _ = stream.write_all(head.as_bytes());
    if !head_only && !body.is_empty() {
        let _ = stream.write_all(body);
    }
}

fn serve_frontend(stream: &mut TcpStream, app: &AppHandle, raw_path: &str) {
    let clean = raw_path.trim_start_matches('/');
    let rel = if clean.is_empty() || !clean.contains('.') {
        "index.html"
    } else {
        clean
    };
    if rel.contains("..") {
        write_simple(stream, 400, "text/plain", b"Bad path");
        return;
    }

    if let Some(asset) = app.asset_resolver().get(rel.to_string()) {
        write_simple(stream, 200, &asset.mime_type, &asset.bytes);
        return;
    }

    for base in ["../dist", "dist"] {
        let candidate = PathBuf::from(base).join(rel);
        if let Ok(bytes) = std::fs::read(&candidate) {
            write_simple(stream, 200, mime_for_asset(rel), &bytes);
            return;
        }
    }
    write_simple(stream, 404, "text/plain", b"Not Found (build frontend dist first)");
}

pub(super) fn mime_for_asset(path: &str) -> &'static str {
    if path.ends_with(".html") || path.ends_with(".htm") { "text/html; charset=utf-8" }
    else if path.ends_with(".js") || path.ends_with(".mjs") { "application/javascript; charset=utf-8" }
    else if path.ends_with(".css") { "text/css; charset=utf-8" }
    else if path.ends_with(".woff") { "font/woff" }
    else if path.ends_with(".woff2") { "font/woff2" }
    else if path.ends_with(".ttf") { "font/ttf" }
    else if path.ends_with(".otf") { "font/otf" }
    else if path.ends_with(".wasm") { "application/wasm" }
    else if path.ends_with(".svg") { "image/svg+xml" }
    else if path.ends_with(".png") { "image/png" }
    else if path.ends_with(".jpg") || path.ends_with(".jpeg") { "image/jpeg" }
    else if path.ends_with(".gif") { "image/gif" }
    else if path.ends_with(".webp") { "image/webp" }
    else if path.ends_with(".mp4") { "video/mp4" }
    else if path.ends_with(".webm") { "video/webm" }
    else if path.ends_with(".mp3") { "audio/mpeg" }
    else if path.ends_with(".wav") { "audio/wav" }
    else if path.ends_with(".json") { "application/json" }
    else { "application/octet-stream" }
}

fn query_param<'a>(qs: &'a str, key: &str) -> Option<&'a str> {
    qs.split('&').filter_map(|p| p.split_once('=')).find(|(k, _)| *k == key).map(|(_, v)| v)
}

pub(super) fn write_simple(stream: &mut TcpStream, code: u16, ctype: &str, body: &[u8]) {
    let reason = match code {
        200 => "OK", 400 => "Bad Request", 401 => "Unauthorized", 403 => "Forbidden",
        404 => "Not Found", 405 => "Method Not Allowed", 409 => "Conflict", _ => "Internal Server Error",
    };
    let head = format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}
