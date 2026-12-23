use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

use super::http::write_simple;
use crate::commands::broadcast_snapshot;
use crate::state::{AppState, RemoteRole};

const MAX_UPLOAD_BYTES: usize = 512 * 1024 * 1024;
static NEXT_UPLOAD_SEQ: AtomicU64 = AtomicU64::new(1);

pub fn handle_upload<R: Read>(
    stream: &mut TcpStream,
    reader: &mut BufReader<R>,
    app: &AppHandle,
    headers: &HashMap<String, String>,
    content_len: usize,
) {
    let Some(state) = app.try_state::<AppState>() else {
        write_simple(stream, 500, "text/plain", b"State unavailable");
        return;
    };
    let token = headers
        .get("authorization")
        .and_then(|v| v.strip_prefix("Bearer "))
        .or_else(|| headers.get("x-remote-token").map(String::as_str));
    let Some((role, _, _)) = token.and_then(|t| state.validate_remote_token(t)) else {
        write_simple(stream, 401, "text/plain", b"Unauthorized");
        return;
    };
    if role == RemoteRole::Clicker {
        write_simple(stream, 403, "text/plain", b"Clicker cannot upload media");
        return;
    }
    if content_len == 0 || content_len > MAX_UPLOAD_BYTES {
        write_simple(stream, 400, "text/plain", b"Invalid upload size (max 512 MB)");
        return;
    }

    // Allow slower church Wi-Fi chunks during large media uploads.
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));

    if let (Some(deck_id), Some(slide_idx_s)) = (headers.get("x-deck-id"), headers.get("x-slide-index")) {
        let idx = slide_idx_s.parse::<usize>().unwrap_or(0);
        let mut buf = vec![0u8; content_len];
        if reader.read_exact(&mut buf).is_err() {
            write_simple(stream, 400, "text/plain", b"Incomplete upload");
            return;
        }
        match state.save_ephemeral_slide(deck_id, idx, &buf) {
            Ok(media_id) => write_simple(
                stream,
                200,
                "application/json; charset=utf-8",
                format!("{{\"mediaId\":{}}}", serde_json::to_string(&media_id).unwrap_or_default()).as_bytes(),
            ),
            Err(e) => write_simple(stream, 400, "text/plain", e.as_bytes()),
        }
        return;
    }

    let raw_name = headers.get("x-filename").map(String::as_str).unwrap_or("upload.mp4");
    let clean_name: String = raw_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-' || *c == '_' || *c == ' ')
        .collect();
    let ext = std::path::Path::new(&clean_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let kind = match ext.as_str() {
        "mp4" | "mov" | "m4v" | "webm" | "mkv" => "video",
        "png" | "jpg" | "jpeg" | "webp" => "image",
        _ => {
            write_simple(stream, 400, "text/plain", b"Unsupported file type");
            return;
        }
    };

    let ts_ms = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let seq = NEXT_UPLOAD_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_path = std::env::temp_dir().join(format!(
        "lumina-rem-{}-{ts_ms}-{seq}-{}",
        std::process::id(),
        clean_name.replace(' ', "_")
    ));
    let Ok(mut file) = File::create(&tmp_path) else {
        write_simple(stream, 500, "text/plain", b"Failed creating temp file");
        return;
    };
    let mut remaining = content_len;
    let mut chunk = [0u8; 65536];
    while remaining > 0 {
        let to_read = remaining.min(chunk.len());
        if reader.read_exact(&mut chunk[..to_read]).is_err() || file.write_all(&chunk[..to_read]).is_err() {
            let _ = std::fs::remove_file(&tmp_path);
            write_simple(stream, 400, "text/plain", b"Upload stream interrupted");
            return;
        }
        remaining -= to_read;
    }
    let _ = file.flush();
    drop(file);

    let insert_idx = headers.get("x-insert-index").and_then(|s| s.parse::<usize>().ok());
    let res = state.add_ephemeral_media_to_schedule(
        vec![tmp_path.to_string_lossy().to_string()],
        kind.into(),
        insert_idx,
    );
    let _ = std::fs::remove_file(&tmp_path);
    match res {
        Ok(snap) => {
            broadcast_snapshot(app, &snap);
            write_simple(stream, 200, "application/json; charset=utf-8", b"{\"ok\":true}");
        }
        Err(e) => write_simple(stream, 400, "text/plain", e.as_bytes()),
    }
}
