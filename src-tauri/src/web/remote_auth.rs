use serde::Deserialize;
use std::collections::HashMap;
use std::io::{BufReader, Read};
use std::net::TcpStream;
use tauri::{AppHandle, Manager};

use super::http::{query_param, write_simple};
use crate::commands::broadcast_snapshot;
use crate::state::AppState;

const MAX_JSON_BODY: usize = 512 * 1024;

fn read_body_limited<R: Read>(reader: &mut BufReader<R>, content_len: usize) -> Result<Vec<u8>, ()> {
    if content_len > MAX_JSON_BODY {
        return Err(());
    }
    let mut buf = vec![0u8; content_len];
    reader.read_exact(&mut buf).map_err(|_| ())?;
    Ok(buf)
}

pub fn dispatch_remote<R: Read>(
    stream: &mut TcpStream,
    reader: &mut BufReader<R>,
    app: &AppHandle,
    method: &str,
    path: &str,
    query_str: &str,
    headers: &HashMap<String, String>,
    auth_token: Option<&str>,
    content_len: usize,
) -> bool {
    if method == "POST" && path == "/api/remote/upload" {
        super::remote_upload::handle_upload(stream, reader, app, headers, content_len);
    } else if method == "POST" && path == "/api/remote/auth" {
        let Ok(body) = read_body_limited(reader, content_len) else {
            write_simple(stream, 400, "text/plain", b"Invalid body");
            return true;
        };
        handle_auth(stream, app, &body);
    } else if method == "GET" && path == "/api/remote/me" {
        handle_me(stream, app, auth_token);
    } else if method == "POST" && path == "/api/remote/action" {
        let Ok(body) = read_body_limited(reader, content_len) else {
            write_simple(stream, 400, "text/plain", b"Invalid body");
            return true;
        };
        super::remote::handle_action(stream, app, auth_token, &body);
    } else if path == "/api/remote/search" {
        let q = query_param(query_str, "q").unwrap_or("");
        let kind = query_param(query_str, "kind");
        super::remote_search::handle_search(stream, app, auth_token, q, kind);
    } else if path == "/api/remote/bible" {
        let q = query_param(query_str, "q").unwrap_or("");
        let ver = query_param(query_str, "version");
        super::remote_search::handle_bible(stream, app, auth_token, q, ver);
    } else if path == "/api/remote/bible-versions" {
        super::remote_search::handle_bible_versions(stream, app, auth_token);
    } else {
        return false;
    }
    true
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuthReq {
    pin: String,
    device_name: Option<String>,
}

pub fn handle_auth(stream: &mut TcpStream, app: &AppHandle, body: &[u8]) {
    let Some(state) = app.try_state::<AppState>() else {
        write_simple(stream, 500, "text/plain", b"State unavailable");
        return;
    };
    let Ok(req) = serde_json::from_slice::<AuthReq>(body) else {
        write_simple(stream, 400, "text/plain", b"Invalid auth payload");
        return;
    };
    let client_ip = stream
        .peer_addr()
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "unknown".into());
    match state.authenticate_remote_from(&req.pin, req.device_name.as_deref().unwrap_or("Remote"), &client_ip) {
        Ok((token, session)) => {
            if let Ok(snap) = state.snapshot() {
                broadcast_snapshot(app, &snap);
            }
            let resp = serde_json::json!({ "token": token, "session": session });
            let bytes = serde_json::to_vec(&resp).unwrap_or_default();
            write_simple(stream, 200, "application/json; charset=utf-8", &bytes);
        }
        Err(msg) => write_simple(
            stream,
            403,
            "application/json; charset=utf-8",
            format!("{{\"error\":{}}}", serde_json::to_string(&msg).unwrap_or_default()).as_bytes(),
        ),
    }
}

pub fn handle_me(stream: &mut TcpStream, app: &AppHandle, auth_token: Option<&str>) {
    let Some(state) = app.try_state::<AppState>() else {
        write_simple(stream, 500, "text/plain", b"State unavailable");
        return;
    };
    let Some((session, live_locked)) = auth_token.and_then(|t| state.get_remote_session_info(t)) else {
        write_simple(stream, 401, "application/json; charset=utf-8", b"{\"error\":\"Unauthorized\"}");
        return;
    };
    let resp = serde_json::json!({ "session": session, "liveLocked": live_locked });
    let bytes = serde_json::to_vec(&resp).unwrap_or_default();
    write_simple(stream, 200, "application/json; charset=utf-8", &bytes);
}
