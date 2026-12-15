use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use super::{CapturePermissionStatus, CaptureSpec, CaptureTarget, FrameCallback};

pub fn permission_status() -> CapturePermissionStatus {
    CapturePermissionStatus {
        supported: false,
        granted: false,
        platform: "linux".into(),
        hint: "Native Window Capture saat ini tersedia di macOS (ScreenCaptureKit) dan Windows (WGC). Di Linux, gunakan Capture Screen bawaan di tab HDMI/Camera atau OBS Virtual Camera / NDI.".into(),
    }
}

pub fn request_permission() -> bool {
    false
}

pub fn open_settings() -> Result<(), String> {
    Ok(())
}

pub fn list_targets() -> Result<Vec<CaptureTarget>, String> {
    Ok(Vec::new())
}

pub fn run_capture_bgra(
    _spec: &CaptureSpec,
    _stop: Arc<AtomicBool>,
    _on_frame: FrameCallback,
) -> Result<(), String> {
    Err("Native window capture belum didukung di Linux".into())
}
