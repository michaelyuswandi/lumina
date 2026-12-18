pub mod alpha_transcode;
pub mod fmp4_bridge;
pub mod http_stream;
pub mod storage;
pub mod stream_bridge;

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use tauri::http::{header, Request, Response, StatusCode};
use tauri::{AppHandle, Manager};

use crate::state::AppState;

const MAX_RANGE_CHUNK: u64 = 4 * 1024 * 1024;
const MAX_EXPLICIT_RANGE_CHUNK: u64 = 32 * 1024 * 1024;

pub(super) enum MediaTarget {
    File(PathBuf, String),
    ThumbBytes(Vec<u8>),
    NotFound,
}

pub fn mime_for_path(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "mp4" | "m4v" => "video/mp4",
        #[cfg(target_os = "windows")]
        "mov" => "video/mp4",
        #[cfg(not(target_os = "windows"))]
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "avi" => "video/x-msvideo",
        "wmv" => "video/x-ms-wmv",
        "ts" | "m2ts" => "video/mp2t",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "m4a" | "aac" => "audio/mp4",
        "ogg" => "audio/ogg",
        "flac" => "audio/flac",
        _ => "application/octet-stream",
    }
}

fn effective_mime<'a>(path: &Path, stored: &'a str) -> &'a str {
    if stored.is_empty() || stored == "application/octet-stream" {
        return mime_for_path(path);
    }
    #[cfg(target_os = "windows")]
    if stored == "video/quicktime" {
        return "video/mp4";
    }
    stored
}

/// Serve registered media assets via `media://` with HTTP 206 Range support
/// so WebKit / WebView2 stream hardware-decoded video & audio with zero IPC copy.
pub fn handle_media_request(app: &AppHandle, req: Request<Vec<u8>>) -> Response<Vec<u8>> {
    if req.method().as_str() == "OPTIONS" {
        return Response::builder()
            .status(StatusCode::NO_CONTENT)
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .header(header::ACCESS_CONTROL_ALLOW_METHODS, "GET, HEAD, OPTIONS")
            .header(header::ACCESS_CONTROL_ALLOW_HEADERS, "Range, Content-Type")
            .body(Vec::new())
            .unwrap_or_default();
    }
    let path_str = req.uri().path().trim_start_matches('/');
    let Some(state) = app.try_state::<AppState>() else {
        return empty_status(StatusCode::INTERNAL_SERVER_ERROR);
    };
    let is_head = req.method().as_str() == "HEAD";
    let range_header = req
        .headers()
        .get(header::RANGE)
        .and_then(|v| v.to_str().ok());
    build_media_response_inner(&state, path_str, range_header, is_head)
}

pub fn build_media_response(
    state: &AppState,
    path_str: &str,
    range_header: Option<&str>,
) -> Response<Vec<u8>> {
    build_media_response_inner(state, path_str, range_header, false)
}

pub(super) fn resolve_media_target(state: &AppState, raw_path: &str) -> MediaTarget {
    let path_str = raw_path.split('?').next().unwrap_or("").trim_start_matches('/');
    let sub_path = path_str
        .strip_prefix("thumb/eph/")
        .or_else(|| path_str.strip_prefix("asset/eph/"))
        .and_then(|s| state.ephemeral_file(s))
        .or_else(|| {
            path_str
                .strip_prefix("thumb/deck/")
                .or_else(|| path_str.strip_prefix("asset/deck/"))
                .and_then(|s| state.deck_media_file(s))
        });
    if let Some(p) = sub_path {
        return MediaTarget::File(p.clone(), mime_for_path(&p).to_string());
    }
    if let Some(thumb_id) = path_str.strip_prefix("thumb/") {
        return state
            .thumbnail_file(thumb_id)
            .filter(|_| !thumb_id.is_empty())
            .and_then(|p| std::fs::read(&p).ok())
            .map_or(MediaTarget::NotFound, MediaTarget::ThumbBytes);
    }
    let asset_id = path_str.strip_prefix("asset/").unwrap_or("");
    let Ok(Some(asset)) = (!asset_id.is_empty()).then(|| state.find_media(asset_id)).transpose().map(|o| o.flatten()) else {
        return MediaTarget::NotFound;
    };
    let file_path = PathBuf::from(&asset.path);
    let mime = effective_mime(&file_path, asset.mime.as_str()).to_string();
    MediaTarget::File(file_path, mime)
}

fn build_media_response_inner(
    state: &AppState,
    path_str: &str,
    range_header: Option<&str>,
    head_only: bool,
) -> Response<Vec<u8>> {
    match resolve_media_target(state, path_str) {
        MediaTarget::NotFound => empty_status(StatusCode::NOT_FOUND),
        MediaTarget::ThumbBytes(buf) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "image/jpeg")
            .header(header::CONTENT_LENGTH, buf.len().to_string())
            .header(header::CACHE_CONTROL, "public, max-age=3600")
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .body(buf)
            .unwrap_or_else(|_| empty_status(StatusCode::INTERNAL_SERVER_ERROR)),
        MediaTarget::File(file_path, mime) => serve_local_file(&file_path, &mime, range_header, head_only),
    }
}

fn should_auto_chunk(mime: &str, total_len: u64) -> bool {
    (mime.starts_with("video/") || mime.starts_with("audio/")) && total_len > MAX_RANGE_CHUNK
}

fn serve_local_file(file_path: &Path, mime: &str, range_header: Option<&str>, head_only: bool) -> Response<Vec<u8>> {
    let Ok(mut file) = File::open(file_path) else {
        return empty_status(StatusCode::NOT_FOUND);
    };
    let Ok(meta) = file.metadata() else {
        return empty_status(StatusCode::INTERNAL_SERVER_ERROR);
    };
    let total_len = meta.len();

    if let Some(range_str) = range_header {
        if let Some((start, end)) = parse_range(range_str, total_len) {
            return build_partial_response(&mut file, mime, start, end, total_len, head_only);
        }
        return Response::builder()
            .status(StatusCode::RANGE_NOT_SATISFIABLE)
            .header(header::ACCEPT_RANGES, "bytes")
            .header(header::CONTENT_RANGE, format!("bytes */{total_len}"))
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .body(Vec::new())
            .unwrap_or_else(|_| empty_status(StatusCode::INTERNAL_SERVER_ERROR));
    }

    if should_auto_chunk(mime, total_len) && !head_only {
        return build_partial_response(&mut file, mime, 0, MAX_RANGE_CHUNK - 1, total_len, false);
    }

    if head_only {
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, mime)
            .header(header::ACCEPT_RANGES, "bytes")
            .header(header::CONTENT_LENGTH, total_len.to_string())
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .header(header::ACCESS_CONTROL_EXPOSE_HEADERS, "Content-Range, Content-Length, Accept-Ranges")
            .body(Vec::new())
            .unwrap_or_else(|_| empty_status(StatusCode::INTERNAL_SERVER_ERROR));
    }

    let mut buf = Vec::with_capacity(total_len as usize);
    if file.read_to_end(&mut buf).is_err() {
        return empty_status(StatusCode::INTERNAL_SERVER_ERROR);
    }

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, buf.len().to_string())
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(header::ACCESS_CONTROL_EXPOSE_HEADERS, "Content-Range, Content-Length, Accept-Ranges")
        .body(buf)
        .unwrap_or_else(|_| empty_status(StatusCode::INTERNAL_SERVER_ERROR))
}

fn build_partial_response(
    file: &mut File,
    mime: &str,
    start: u64,
    end: u64,
    total_len: u64,
    head_only: bool,
) -> Response<Vec<u8>> {
    let chunk_len = (end - start + 1) as usize;
    let buf = if head_only {
        Vec::new()
    } else {
        let mut data = vec![0u8; chunk_len];
        if file.seek(SeekFrom::Start(start)).is_err() || file.read_exact(&mut data).is_err() {
            return empty_status(StatusCode::INTERNAL_SERVER_ERROR);
        }
        data
    };

    Response::builder()
        .status(StatusCode::PARTIAL_CONTENT)
        .header(header::CONTENT_TYPE, mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{total_len}"))
        .header(header::CONTENT_LENGTH, chunk_len.to_string())
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(header::ACCESS_CONTROL_EXPOSE_HEADERS, "Content-Range, Content-Length, Accept-Ranges")
        .body(buf)
        .unwrap_or_else(|_| empty_status(StatusCode::INTERNAL_SERVER_ERROR))
}

fn parse_range(header_val: &str, total_len: u64) -> Option<(u64, u64)> {
    if total_len == 0 {
        return None;
    }
    let spec = header_val.strip_prefix("bytes=")?.split(',').next()?.trim();
    let (start_s, end_s) = spec.split_once('-')?;

    if start_s.is_empty() {
        let suffix: u64 = end_s.parse().ok()?;
        let start = total_len.saturating_sub(suffix);
        return Some((start, total_len - 1));
    }

    let start: u64 = start_s.parse().ok()?;
    if start >= total_len {
        return None;
    }

    let max_open = (start + MAX_RANGE_CHUNK - 1).min(total_len - 1);
    let max_explicit = (start + MAX_EXPLICIT_RANGE_CHUNK - 1).min(total_len - 1);
    let end = if end_s.is_empty() {
        max_open
    } else {
        let parsed: u64 = end_s.parse().ok()?;
        parsed.min(max_explicit).max(start)
    };

    Some((start, end))
}

fn empty_status(status: StatusCode) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(header::ACCESS_CONTROL_ALLOW_METHODS, "GET, HEAD, OPTIONS")
        .body(Vec::new())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mime_covers_svg_flac_mkv_and_416_includes_cors() {
        assert_eq!(mime_for_path(Path::new("logo.SVG")), "image/svg+xml");
        assert_eq!(mime_for_path(Path::new("bgm.flac")), "audio/flac");
        assert_eq!(mime_for_path(Path::new("clip.mkv")), "video/x-matroska");
        assert!(!should_auto_chunk("image/png", MAX_RANGE_CHUNK + 1));
        assert!(should_auto_chunk("video/mp4", MAX_RANGE_CHUNK + 1));
        let tmp = std::env::temp_dir().join(format!("sli-media-416-{}.mp4", std::process::id()));
        std::fs::write(&tmp, b"12345").unwrap();
        let resp = serve_local_file(&tmp, "video/mp4", Some("bytes=999-"), false);
        assert_eq!(resp.status(), StatusCode::RANGE_NOT_SATISFIABLE);
        assert_eq!(resp.headers().get(header::ACCESS_CONTROL_ALLOW_ORIGIN).unwrap(), "*");
        let _ = std::fs::remove_file(&tmp);
    }
}
