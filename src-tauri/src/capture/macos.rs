use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use screencapturekit::cv::CVPixelBufferLockFlags;
use screencapturekit::prelude::*;

use super::{CaptureKind, CapturePermissionStatus, CaptureSpec, CaptureTarget, FrameCallback};

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGPreflightScreenCaptureAccess() -> bool;
    fn CGRequestScreenCaptureAccess() -> bool;
}

pub fn permission_status() -> CapturePermissionStatus {
    let granted = unsafe { CGPreflightScreenCaptureAccess() };
    let hint = if granted {
        "ScreenCaptureKit siap digunakan (izin Screen Recording aktif)."
    } else {
        "Aktifkan Lumina di System Settings → Privacy & Security → Screen & System Audio Recording, lalu restart aplikasi."
    };
    CapturePermissionStatus {
        supported: true,
        granted,
        platform: "macos".into(),
        hint: hint.into(),
    }
}

pub fn request_permission() -> bool {
    unsafe { CGRequestScreenCaptureAccess() }
}

pub fn open_settings() -> Result<(), String> {
    Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture")
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Gagal membuka System Settings: {e}"))
}

pub fn list_targets() -> Result<Vec<CaptureTarget>, String> {
    let content = SCShareableContent::get()
        .map_err(|e| format!("Gagal membaca daftar window/layar macOS (pastikan izin Screen Recording aktif): {e:?}"))?;

    let mut out = Vec::new();
    for (idx, disp) in content.displays().iter().enumerate() {
        out.push(CaptureTarget {
            id: disp.display_id().to_string(),
            kind: "display".into(),
            title: format!("Display {} ({}×{})", idx + 1, disp.width(), disp.height()),
            app_name: "macOS Display".into(),
            width: disp.width().max(0) as u32,
            height: disp.height().max(0) as u32,
        });
    }

    for win in content.windows().iter() {
        let rect = win.frame();
        let w = rect.size.width.round().max(0.0) as u32;
        let h = rect.size.height.round().max(0.0) as u32;
        if w < 80 || h < 60 {
            continue;
        }
        let title = win.title().unwrap_or_default().trim().to_string();
        let app_name = win
            .owning_application()
            .map(|a| a.application_name())
            .unwrap_or_default()
            .trim()
            .to_string();
        if title.is_empty() && app_name.is_empty() {
            continue;
        }
        if app_name == "Window Server" || app_name == "Dock" || app_name == "Control Center" {
            continue;
        }
        let label = if title.is_empty() { app_name.clone() } else { title };
        out.push(CaptureTarget {
            id: win.window_id().to_string(),
            kind: "window".into(),
            title: label,
            app_name,
            width: w,
            height: h,
        });
    }

    Ok(out)
}

struct BgraOutputHandler {
    callback: Arc<Mutex<FrameCallback>>,
    stop: Arc<AtomicBool>,
}

impl SCStreamOutputTrait for BgraOutputHandler {
    fn did_output_sample_buffer(&self, sample: CMSampleBuffer, of_type: SCStreamOutputType) {
        if of_type != SCStreamOutputType::Screen || self.stop.load(Ordering::Relaxed) {
            return;
        }
        let Some(pixel_buf) = sample.pixel_buffer() else { return };
        let Ok(guard) = pixel_buf.lock(CVPixelBufferLockFlags::READ_ONLY) else { return };
        let Some(slice) = (unsafe { guard.as_slice() }) else { return };
        let w = guard.width() as u32;
        let h = guard.height() as u32;
        let stride = guard.bytes_per_row();
        if w == 0 || h == 0 || stride == 0 {
            return;
        }
        if let Ok(mut cb) = self.callback.lock() {
            if !(cb)(slice, w, h, stride) {
                self.stop.store(true, Ordering::SeqCst);
            }
        }
    }
}

pub fn run_capture_bgra(
    spec: &CaptureSpec,
    stop: Arc<AtomicBool>,
    on_frame: FrameCallback,
) -> Result<(), String> {
    let target_num: u32 = spec
        .target_id
        .parse()
        .map_err(|_| format!("ID target capture tidak valid: {}", spec.target_id))?;

    let content = SCShareableContent::get()
        .map_err(|e| format!("ScreenCaptureKit get content error: {e:?}"))?;

    let filter = match spec.kind {
        CaptureKind::Window => {
            let windows = content.windows();
            let win = windows
                .iter()
                .find(|w| w.window_id() == target_num)
                .ok_or_else(|| format!("Window ID {target_num} tidak ditemukan atau sudah ditutup"))?;
            SCContentFilter::create()
                .with_window(win)
                .build()
                .map_err(|e| format!("Gagal membuat window filter: {e:?}"))?
        }
        CaptureKind::Display => {
            let displays = content.displays();
            let disp = displays
                .iter()
                .find(|d| d.display_id() == target_num)
                .ok_or_else(|| format!("Display ID {target_num} tidak ditemukan"))?;
            SCContentFilter::create()
                .with_display(disp)
                .with_excluding_windows(&[])
                .build()
                .map_err(|e| format!("Gagal membuat display filter: {e:?}"))?
        }
    };

    let interval = CMTime::new(1, spec.fps as i32);
    let config = SCStreamConfiguration::new()
        .with_width(spec.width)
        .with_height(spec.height)
        .with_pixel_format(PixelFormat::BGRA)
        .with_minimum_frame_interval(&interval)
        .with_shows_cursor(false);

    let mut stream = SCStream::new(&filter, &config)
        .map_err(|e| format!("Gagal membuat SCStream: {e:?}"))?;

    let handler = BgraOutputHandler {
        callback: Arc::new(Mutex::new(on_frame)),
        stop: Arc::clone(&stop),
    };
    stream
        .add_output_handler(handler, SCStreamOutputType::Screen)
        .map_err(|e| format!("Gagal memasang output handler: {e:?}"))?;
    stream
        .start_capture()
        .map_err(|e| format!("Gagal memulai ScreenCaptureKit: {e:?}"))?;

    while !stop.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(50));
    }

    let _ = stream.stop_capture();
    Ok(())
}
