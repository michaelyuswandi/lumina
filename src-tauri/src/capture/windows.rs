use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use windows_capture::capture::{Context, GraphicsCaptureApiHandler};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
use windows_capture::monitor::Monitor;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};
use windows_capture::window::Window;

use super::{CaptureKind, CapturePermissionStatus, CaptureSpec, CaptureTarget, FrameCallback};

pub fn permission_status() -> CapturePermissionStatus {
    CapturePermissionStatus {
        supported: true,
        granted: true,
        platform: "windows".into(),
        hint: "Windows Graphics Capture siap digunakan tanpa izin tambahan.".into(),
    }
}

pub fn request_permission() -> bool {
    true
}

pub fn open_settings() -> Result<(), String> {
    Ok(())
}

pub fn list_targets() -> Result<Vec<CaptureTarget>, String> {
    let mut out = Vec::new();
    if let Ok(monitors) = Monitor::enumerate() {
        for (idx, mon) in monitors.into_iter().enumerate() {
            let name = mon.name().unwrap_or_else(|_| format!("Display {}", idx + 1));
            let w = mon.width().unwrap_or(1920);
            let h = mon.height().unwrap_or(1080);
            out.push(CaptureTarget {
                id: (idx + 1).to_string(),
                kind: "display".into(),
                title: format!("{name} ({w}×{h})"),
                app_name: "Windows Display".into(),
                width: w,
                height: h,
            });
        }
    }

    if let Ok(windows) = Window::enumerate() {
        for win in windows {
            if !win.is_valid() {
                continue;
            }
            let title = win.title().unwrap_or_default().trim().to_string();
            if title.is_empty() {
                continue;
            }
            let w = win.width().unwrap_or(0).max(0) as u32;
            let h = win.height().unwrap_or(0).max(0) as u32;
            if w < 80 || h < 60 {
                continue;
            }
            let app_name = win.process_name().unwrap_or_default();
            let hwnd = win.as_raw_hwnd() as usize;
            out.push(CaptureTarget {
                id: hwnd.to_string(),
                kind: "window".into(),
                title,
                app_name,
                width: w,
                height: h,
            });
        }
    }
    Ok(out)
}

struct WgcHandler {
    callback: FrameCallback,
    stop: Arc<AtomicBool>,
}

impl GraphicsCaptureApiHandler for WgcHandler {
    type Flags = (FrameCallback, Arc<AtomicBool>);
    type Error = String;

    fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
        let (callback, stop) = ctx.flags;
        Ok(Self { callback, stop })
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame,
        capture_control: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        if self.stop.load(Ordering::SeqCst) {
            capture_control.stop();
            return Ok(());
        }
        let mut buf = frame.buffer().map_err(|e| format!("WGC buffer error: {e}"))?;
        let w = buf.width();
        let h = buf.height();
        let stride = buf.row_pitch() as usize;
        let bytes = buf.as_raw_buffer();
        if !(self.callback)(bytes, w, h, stride) {
            self.stop.store(true, Ordering::SeqCst);
            capture_control.stop();
        }
        Ok(())
    }

    fn on_closed(&mut self) -> Result<(), Self::Error> {
        self.stop.store(true, Ordering::SeqCst);
        Ok(())
    }
}

pub fn run_capture_bgra(
    spec: &CaptureSpec,
    stop: Arc<AtomicBool>,
    on_frame: FrameCallback,
) -> Result<(), String> {
    let min_interval = MinimumUpdateIntervalSettings::Custom(Duration::from_millis(
        (1000 / spec.fps.max(1) as u64).max(16),
    ));

    match spec.kind {
        CaptureKind::Window => {
            let hwnd_num: usize = spec
                .target_id
                .parse()
                .map_err(|_| format!("HWND tidak valid: {}", spec.target_id))?;
            let win = Window::from_raw_hwnd(hwnd_num as *mut c_void);
            let settings = Settings::new(
                win,
                CursorCaptureSettings::WithoutCursor,
                DrawBorderSettings::WithoutBorder,
                SecondaryWindowSettings::Default,
                min_interval,
                DirtyRegionSettings::Default,
                ColorFormat::Bgra8,
                (on_frame, stop),
            );
            WgcHandler::start(settings).map_err(|e| format!("WGC window capture gagal: {e}"))
        }
        CaptureKind::Display => {
            let idx: usize = spec
                .target_id
                .parse()
                .map_err(|_| format!("Monitor index tidak valid: {}", spec.target_id))?;
            let mon = Monitor::from_index(idx)
                .map_err(|e| format!("Monitor #{idx} tidak ditemukan: {e}"))?;
            let settings = Settings::new(
                mon,
                CursorCaptureSettings::WithoutCursor,
                DrawBorderSettings::WithoutBorder,
                SecondaryWindowSettings::Default,
                min_interval,
                DirtyRegionSettings::Default,
                ColorFormat::Bgra8,
                (on_frame, stop),
            );
            WgcHandler::start(settings).map_err(|e| format!("WGC display capture gagal: {e}"))
        }
    }
}
