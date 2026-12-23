use std::net::TcpStream;
use tauri::{AppHandle, Manager};

use super::http::write_simple;
use super::remote::percent_decode;
use crate::state::{AppState, MediaKind, RemoteRole};

pub fn handle_search(
    stream: &mut TcpStream,
    app: &AppHandle,
    auth_token: Option<&str>,
    query: &str,
    kind_filter: Option<&str>,
) {
    let Some(state) = app.try_state::<AppState>() else {
        write_simple(stream, 500, "text/plain", b"State unavailable");
        return;
    };
    let Some((role, _, _)) = auth_token.and_then(|t| state.validate_remote_token(t)) else {
        write_simple(stream, 401, "text/plain", b"Unauthorized");
        return;
    };
    if role == RemoteRole::Clicker {
        write_simple(stream, 403, "text/plain", b"Clicker role cannot search library");
        return;
    }
    let q = percent_decode(query);
    let q_lower = q.trim().to_ascii_lowercase();
    let mode = kind_filter.unwrap_or("songs");
    let Ok(snap) = state.snapshot() else {
        write_simple(stream, 500, "text/plain", b"Snapshot error");
        return;
    };

    if mode == "media" {
        let list: Vec<_> = snap
            .media
            .into_iter()
            .filter(|m| !matches!(m.kind, MediaKind::Audio | MediaKind::Logo))
            .filter(|m| q_lower.is_empty() || m.name.to_ascii_lowercase().contains(&q_lower))
            .take(50)
            .map(|m| {
                let is_vid = m.kind != MediaKind::LiveInput && (matches!(m.kind, MediaKind::BgVideo | MediaKind::ClipVideo) || m.mime.starts_with("video/"));
                serde_json::json!({
                    "id": m.id,
                    "title": m.name,
                    "author": if is_vid { "Video" } else if m.kind == MediaKind::LiveInput { "Input" } else { "Image" },
                    "kind": if is_vid { "video" } else if m.kind == MediaKind::LiveInput { "live" } else { "image" },
                    "mediaId": m.id,
                    "slidesCount": 1
                })
            })
            .collect();
        let bytes = serde_json::to_vec(&list).unwrap_or_default();
        write_simple(stream, 200, "application/json; charset=utf-8", &bytes);
        return;
    }

    let ids = if q_lower.is_empty() { None } else { state.search_songs(&q).ok() };
    let list: Vec<_> = snap
        .library
        .into_iter()
        .filter(|i| match mode {
            "decks" => matches!(i.kind.as_str(), "presentation" | "image" | "announcement"),
            "all" => i.kind != "scripture",
            _ => !matches!(i.kind.as_str(), "video" | "image" | "scripture" | "presentation" | "announcement" | "live"),
        })
        .filter(|i| {
            ids.as_ref()
                .map(|v| v.contains(&i.id) || i.title.to_ascii_lowercase().contains(&q_lower))
                .unwrap_or(true)
        })
        .take(50)
        .map(|i| serde_json::json!({
            "id": i.id,
            "title": i.title,
            "author": i.author,
            "kind": i.kind,
            "slidesCount": i.slides.len()
        }))
        .collect();
    let bytes = serde_json::to_vec(&list).unwrap_or_default();
    write_simple(stream, 200, "application/json; charset=utf-8", &bytes);
}

pub fn handle_bible(stream: &mut TcpStream, app: &AppHandle, auth_token: Option<&str>, q: &str, ver: Option<&str>) {
    let Some(state) = app.try_state::<AppState>() else {
        write_simple(stream, 500, "text/plain", b"State unavailable");
        return;
    };
    let Some((role, _, _)) = auth_token.and_then(|t| state.validate_remote_token(t)) else {
        write_simple(stream, 401, "text/plain", b"Unauthorized");
        return;
    };
    if role == RemoteRole::Clicker {
        write_simple(stream, 403, "text/plain", b"Clicker role cannot search Bible");
        return;
    }
    let decoded_q = percent_decode(q);
    let decoded_v = ver.map(percent_decode).filter(|s| !s.is_empty());
    let verses = state.search_bible_verses(&decoded_q, decoded_v.as_deref()).unwrap_or_default();
    let bytes = serde_json::to_vec(&verses).unwrap_or_default();
    write_simple(stream, 200, "application/json; charset=utf-8", &bytes);
}

pub fn handle_bible_versions(stream: &mut TcpStream, app: &AppHandle, auth_token: Option<&str>) {
    let Some(state) = app.try_state::<AppState>() else {
        write_simple(stream, 500, "text/plain", b"State unavailable");
        return;
    };
    let Some((role, _, _)) = auth_token.and_then(|t| state.validate_remote_token(t)) else {
        write_simple(stream, 401, "text/plain", b"Unauthorized");
        return;
    };
    if role == RemoteRole::Clicker {
        write_simple(stream, 403, "text/plain", b"Clicker role cannot list Bible versions");
        return;
    }
    let versions = state.bible_status().map(|s| s.versions).unwrap_or_default();
    let bytes = serde_json::to_vec(&versions).unwrap_or_default();
    write_simple(stream, 200, "application/json; charset=utf-8", &bytes);
}
