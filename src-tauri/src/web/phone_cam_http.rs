use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};

use serde::Deserialize;
use tauri::{AppHandle, Manager};

use super::phone_cam::PhoneCamHub;
use super::phone_cam_page::PHONE_CAM_HTML;
use super::remote::percent_decode;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SignalBody {
    slot: String,
    #[serde(default)]
    from: String,
    #[serde(default)]
    viewer_id: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    payload: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ViewerBody {
    slot: String,
    viewer_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DisconnectBody {
    slot: String,
}

pub fn handle_tls_connection<S: Read + Write>(stream: &mut S, app: &AppHandle) {
    let mut header_buf = Vec::with_capacity(2048);
    let mut byte = [0u8; 1];
    while header_buf.len() < 16384 {
        match stream.read(&mut byte) {
            Ok(0) | Err(_) => return,
            Ok(_) => {
                header_buf.push(byte[0]);
                if header_buf.ends_with(b"\r\n\r\n") {
                    break;
                }
            }
        }
    }
    let header_str = String::from_utf8_lossy(&header_buf);
    let mut lines = header_str.split("\r\n");
    let Some(req_line) = lines.next() else { return };
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_target = parts.next().unwrap_or("/");

    let mut headers = HashMap::new();
    for line in lines {
        if line.is_empty() { break; }
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    let content_len = headers
        .get("content-length")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(256 * 1024);

    let mut body = vec![0u8; content_len];
    if content_len > 0 && stream.read_exact(&mut body).is_err() {
        return;
    }

    let (path, qs) = raw_target.split_once('?').unwrap_or((raw_target, ""));
    let _ = dispatch_phone_cam(stream, app, method, path, qs, &body);
}

pub fn handle_http_phone_cam<R: BufRead, W: Write>(
    reader: &mut R,
    stream: &mut W,
    app: &AppHandle,
    method: &str,
    path: &str,
    qs: &str,
    content_len: usize,
) -> bool {
    if path != "/phone-cam" && !path.starts_with("/api/phone-cam/") {
        return false;
    }
    let len = content_len.min(256 * 1024);
    let mut body = vec![0u8; len];
    if method == "POST" && len > 0 && reader.read_exact(&mut body).is_err() {
        write_resp(stream, 400, "text/plain", b"Invalid body", None);
        return true;
    }
    dispatch_phone_cam(stream, app, method, path, qs, &body);
    true
}

fn dispatch_phone_cam<W: Write>(
    stream: &mut W,
    app: &AppHandle,
    method: &str,
    path: &str,
    qs: &str,
    body: &[u8],
) -> bool {
    if method == "OPTIONS" {
        let hdr = "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nConnection: close\r\n\r\n";
        let _ = stream.write_all(hdr.as_bytes());
        return true;
    }
    if path == "/phone-cam" {
        write_resp(stream, 200, "text/html; charset=utf-8", PHONE_CAM_HTML.as_bytes(), None);
        return true;
    }
    let Some(hub) = app.try_state::<PhoneCamHub>() else {
        write_resp(stream, 500, "text/plain", b"PhoneCamHub unavailable", None);
        return true;
    };

    if path == "/api/phone-cam/ca.crt" {
        if let Some(pem) = hub.ca_cert_pem() {
            write_resp(
                stream,
                200,
                "application/x-x509-ca-cert",
                pem.as_bytes(),
                Some("Content-Disposition: attachment; filename=\"lumina-local-ca.crt\"\r\n"),
            );
        } else {
            write_resp(stream, 404, "text/plain", b"CA cert not ready", None);
        }
        return true;
    }
    if path == "/api/phone-cam/status" {
        let json = serde_json::to_vec(&hub.status()).unwrap_or_else(|_| b"{}".to_vec());
        write_resp(stream, 200, "application/json", &json, None);
        return true;
    }
    if path == "/api/phone-cam/phone-poll" {
        let slot = qparam(qs, "slot").unwrap_or_else(|| "cam1".into());
        let pin = qparam(qs, "pin").unwrap_or_default();
        let name = qparam(qs, "name").unwrap_or_else(|| "Phone Cam".into());
        let w = qparam(qs, "w").and_then(|s| s.parse().ok()).unwrap_or(0);
        let h = qparam(qs, "h").and_then(|s| s.parse().ok()).unwrap_or(0);
        let fps = qparam(qs, "fps").and_then(|s| s.parse().ok()).unwrap_or(30);
        match hub.phone_poll(&slot, &pin, &name, w, h, fps) {
            Ok(messages) => {
                let json = serde_json::to_vec(&serde_json::json!({ "ok": true, "messages": messages }))
                    .unwrap_or_else(|_| b"{}".to_vec());
                write_resp(stream, 200, "application/json", &json, None);
            }
            Err(e) => {
                write_resp(stream, 403, "text/plain", e.as_bytes(), None);
            }
        }
        return true;
    }
    if path == "/api/phone-cam/viewer-poll" {
        let slot = qparam(qs, "slot").unwrap_or_else(|| "cam1".into());
        let vid = qparam(qs, "viewerId").unwrap_or_default();
        let (online, messages) = hub.viewer_poll(&slot, &vid);
        let json = serde_json::to_vec(&serde_json::json!({ "online": online, "messages": messages }))
            .unwrap_or_else(|_| b"{}".to_vec());
        write_resp(stream, 200, "application/json", &json, None);
        return true;
    }
    if method == "POST" && path == "/api/phone-cam/viewer-join" {
        if let Ok(req) = serde_json::from_slice::<ViewerBody>(body) {
            hub.viewer_join(&req.slot, &req.viewer_id);
            write_resp(stream, 200, "application/json", b"{\"ok\":true}", None);
        } else {
            write_resp(stream, 400, "text/plain", b"Bad JSON", None);
        }
        return true;
    }
    if method == "POST" && path == "/api/phone-cam/viewer-leave" {
        if let Ok(req) = serde_json::from_slice::<ViewerBody>(body) {
            hub.viewer_leave(&req.slot, &req.viewer_id);
            write_resp(stream, 200, "application/json", b"{\"ok\":true}", None);
        } else {
            write_resp(stream, 400, "text/plain", b"Bad JSON", None);
        }
        return true;
    }
    if method == "POST" && path == "/api/phone-cam/signal" {
        if let Ok(req) = serde_json::from_slice::<SignalBody>(body) {
            hub.push_signal(&req.slot, &req.from, &req.viewer_id, &req.kind, &req.payload);
            write_resp(stream, 200, "application/json", b"{\"ok\":true}", None);
        } else {
            write_resp(stream, 400, "text/plain", b"Bad JSON", None);
        }
        return true;
    }
    if method == "POST" && path == "/api/phone-cam/disconnect" {
        if let Ok(req) = serde_json::from_slice::<DisconnectBody>(body) {
            hub.disconnect_phone(&req.slot);
        }
        write_resp(stream, 200, "application/json", b"{\"ok\":true}", None);
        return true;
    }
    write_resp(stream, 404, "text/plain", b"Not Found", None);
    true
}

fn qparam(qs: &str, key: &str) -> Option<String> {
    qs.split('&')
        .filter_map(|p| p.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| percent_decode(v))
}

fn write_resp<W: Write>(stream: &mut W, code: u16, ctype: &str, body: &[u8], extra_hdr: Option<&str>) {
    let reason = match code {
        200 => "OK", 400 => "Bad Request", 403 => "Forbidden", 404 => "Not Found", _ => "Error",
    };
    let extra = extra_hdr.unwrap_or("");
    let head = format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nAccess-Control-Allow-Origin: *\r\n{extra}Connection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}
