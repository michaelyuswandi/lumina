use serde::{Deserialize, Serialize};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod linux;

pub mod stream;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureTarget {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub app_name: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapturePermissionStatus {
    pub supported: bool,
    pub granted: bool,
    pub platform: String,
    pub hint: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureKind {
    Window,
    Display,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureSpec {
    pub kind: CaptureKind,
    pub target_id: String,
    pub width: u32,
    pub height: u32,
    pub fps: u8,
    pub audio: bool,
}

pub type FrameCallback = Box<dyn FnMut(&[u8], u32, u32, usize) -> bool + Send>;

pub fn parse_capture_uri(uri: &str) -> Option<CaptureSpec> {
    let (kind, rest) = if let Some(r) = uri.strip_prefix("live://window/") {
        (CaptureKind::Window, r)
    } else if let Some(r) = uri.strip_prefix("live://display/") {
        (CaptureKind::Display, r)
    } else {
        return None;
    };

    let (id_raw, query) = match rest.split_once('?') {
        Some((id, q)) => (id, q),
        None => (rest, ""),
    };
    let target_id = id_raw.trim().to_string();
    if target_id.is_empty() {
        return None;
    }

    let mut width: u32 = 1920;
    let mut height: u32 = 1080;
    let mut fps: u8 = 30;
    let mut audio = false;

    for pair in query.split('&') {
        let Some((k, v)) = pair.split_once('=') else { continue };
        match k {
            "w" => {
                if let Ok(n) = v.parse::<u32>() {
                    width = n.clamp(320, 3840);
                }
            }
            "h" => {
                if let Ok(n) = v.parse::<u32>() {
                    height = n.clamp(180, 2160);
                }
            }
            "fps" => {
                if let Ok(n) = v.parse::<u8>() {
                    fps = n.clamp(10, 60);
                }
            }
            "audio" => audio = v == "1" || v.eq_ignore_ascii_case("true"),
            _ => {}
        }
    }

    // Ensure even dimensions for H.264 yuv420p encoding.
    width &= !1;
    height &= !1;

    Some(CaptureSpec {
        kind,
        target_id,
        width,
        height,
        fps,
        audio,
    })
}

pub fn list_targets() -> Result<Vec<CaptureTarget>, String> {
    #[cfg(target_os = "macos")]
    { macos::list_targets() }
    #[cfg(target_os = "windows")]
    { windows::list_targets() }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    { linux::list_targets() }
}

pub fn permission_status() -> CapturePermissionStatus {
    #[cfg(target_os = "macos")]
    { macos::permission_status() }
    #[cfg(target_os = "windows")]
    { windows::permission_status() }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    { linux::permission_status() }
}

pub fn request_permission() -> bool {
    #[cfg(target_os = "macos")]
    { macos::request_permission() }
    #[cfg(target_os = "windows")]
    { windows::request_permission() }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    { linux::request_permission() }
}

pub fn open_settings() -> Result<(), String> {
    #[cfg(target_os = "macos")]
    { macos::open_settings() }
    #[cfg(target_os = "windows")]
    { windows::open_settings() }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    { linux::open_settings() }
}

pub fn run_capture_bgra(
    spec: &CaptureSpec,
    stop: Arc<AtomicBool>,
    on_frame: FrameCallback,
) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    { macos::run_capture_bgra(spec, stop, on_frame) }
    #[cfg(target_os = "windows")]
    { windows::run_capture_bgra(spec, stop, on_frame) }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    { linux::run_capture_bgra(spec, stop, on_frame) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_window_and_display_capture_uris() {
        let w = parse_capture_uri("live://window/4821?w=1921&h=1081&fps=60&audio=1").unwrap();
        assert_eq!(w.kind, CaptureKind::Window);
        assert_eq!(w.target_id, "4821");
        assert_eq!((w.width, w.height, w.fps, w.audio), (1920, 1080, 60, true));

        let d = parse_capture_uri("live://display/1").unwrap();
        assert_eq!(d.kind, CaptureKind::Display);
        assert_eq!(d.target_id, "1");
        assert_eq!((d.width, d.height, d.fps, d.audio), (1920, 1080, 30, false));

        assert!(parse_capture_uri("live://window/").is_none());
        assert!(parse_capture_uri("live://ndi/Source").is_none());
    }
}
