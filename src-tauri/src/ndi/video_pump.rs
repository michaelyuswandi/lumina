use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use super::FrameSlot;

pub fn hide_console_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

pub fn find_ffmpeg() -> Option<String> {
    let mut candidates: Vec<String> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            #[cfg(target_os = "windows")]
            for name in ["ffmpeg.exe", "ffmpeg-x86_64-pc-windows-msvc.exe"] {
                candidates.push(dir.join(name).to_string_lossy().into_owned());
            }
            #[cfg(target_os = "macos")]
            for name in ["ffmpeg", "ffmpeg-aarch64-apple-darwin", "ffmpeg-x86_64-apple-darwin"] {
                candidates.push(dir.join(name).to_string_lossy().into_owned());
            }
            #[cfg(target_os = "linux")]
            for name in ["ffmpeg", "ffmpeg-x86_64-unknown-linux-gnu", "ffmpeg-aarch64-unknown-linux-gnu"] {
                candidates.push(dir.join(name).to_string_lossy().into_owned());
            }
        }
    }
    #[cfg(target_os = "windows")]
    candidates.extend([
        r"C:\ffmpeg\bin\ffmpeg.exe".to_string(),
        r"C:\Program Files\ffmpeg\bin\ffmpeg.exe".to_string(),
        "ffmpeg.exe".to_string(),
        "ffmpeg".to_string(),
    ]);
    #[cfg(not(target_os = "windows"))]
    candidates.extend([
        "/opt/homebrew/bin/ffmpeg".to_string(),
        "/usr/local/bin/ffmpeg".to_string(),
        "/usr/bin/ffmpeg".to_string(),
        "ffmpeg".to_string(),
    ]);
    for c in candidates {
        if Path::new(&c).is_file() {
            return Some(c);
        }
        if c == "ffmpeg" || c == "ffmpeg.exe" {
            let mut probe = Command::new(&c);
            probe.arg("-version").stdout(Stdio::null()).stderr(Stdio::null());
            hide_console_window(&mut probe);
            if probe.status().map(|s| s.success()).unwrap_or(false) {
                return Some(c);
            }
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq)]
pub struct VideoPumpSpec {
    pub path: String,
    pub seek_seconds: f64,
    pub seek_nonce: u64,
    pub looping: bool,
    pub fps: u8,
    pub width: u32,
    pub height: u32,
}

pub struct VideoPump {
    pub spec: VideoPumpSpec,
    stop: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
    handle: Option<JoinHandle<()>>,
}

impl VideoPump {
    pub fn start(ffmpeg_bin: &str, spec: VideoPumpSpec, slot: Arc<Mutex<FrameSlot>>) -> Result<Self, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let child_arc: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
        let mut cmd = Command::new(ffmpeg_bin);
        hide_console_window(&mut cmd);
        cmd.arg("-loglevel").arg("error");
        if spec.looping {
            cmd.arg("-stream_loop").arg("-1");
        }
        if spec.seek_seconds > 0.05 {
            cmd.arg("-ss").arg(format!("{:.3}", spec.seek_seconds));
        }
        let vf = format!(
            "scale={}:{}:force_original_aspect_ratio=decrease,pad={}:{}:(ow-iw)/2:(oh-ih)/2:black",
            spec.width, spec.height, spec.width, spec.height
        );
        cmd.arg("-re")
            .arg("-i")
            .arg(&spec.path)
            .arg("-vf")
            .arg(vf)
            .arg("-r")
            .arg(spec.fps.clamp(15, 60).to_string())
            .arg("-f")
            .arg("rawvideo")
            .arg("-pix_fmt")
            .arg("rgba")
            .arg("pipe:1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());

        let mut spawned = cmd.spawn().map_err(|e| format!("Failed starting ffmpeg: {e}"))?;
        let mut stdout = spawned
            .stdout
            .take()
            .ok_or_else(|| "Failed capturing ffmpeg stdout".to_string())?;
        if let Ok(mut g) = child_arc.lock() {
            *g = Some(spawned);
        }

        let stop_c = Arc::clone(&stop);
        let child_c = Arc::clone(&child_arc);
        let w = spec.width;
        let h = spec.height;
        let frame_bytes = (w as usize) * (h as usize) * 4;

        let handle = thread::spawn(move || {
            let mut buf = vec![0u8; frame_bytes];
            while !stop_c.load(Ordering::SeqCst) {
                if stdout.read_exact(&mut buf).is_err() {
                    break;
                }
                if let Ok(mut g) = slot.lock() {
                    g.width = w;
                    g.height = h;
                    if g.rgba.len() != frame_bytes {
                        g.rgba.resize(frame_bytes, 0);
                    }
                    g.rgba.copy_from_slice(&buf);
                    g.revision = g.revision.wrapping_add(1);
                }
            }
            if let Ok(mut g) = child_c.lock() {
                if let Some(mut c) = g.take() {
                    let _ = c.kill();
                    let _ = c.wait();
                }
            }
        });

        Ok(Self {
            spec,
            stop,
            child: child_arc,
            handle: Some(handle),
        })
    }
}

impl Drop for VideoPump {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Ok(mut g) = self.child.lock() {
            if let Some(mut c) = g.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
        }
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}
