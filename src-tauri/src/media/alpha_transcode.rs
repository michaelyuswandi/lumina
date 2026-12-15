use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::ndi::{find_ffmpeg, hide_console_window};

/// Returns true when the file extension typically carries a native alpha channel.
pub fn is_alpha_container(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(ext.as_str(), "mov" | "webm")
}

/// Ensures a transparent motion-lyric video uses the alpha codec supported by the host WebView:
/// - macOS WKWebView: HEVC with Alpha (`.mov`, `hevc_videotoolbox -alpha_quality 0.85 -tag:v hvc1`)
/// - Windows WebView2 / Linux WebKitGTK: VP9 Alpha (`.webm`, `libvpx-vp9 -pix_fmt yuva420p`)
///
/// Returns the path to use (either the cached transcoded file or the original path if no transcode is needed/available).
pub fn prepare_alpha_media(input: &Path, media_dir: Option<&Path>) -> PathBuf {
    if !is_alpha_container(input) {
        return input.to_path_buf();
    }
    let ext = input
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    #[cfg(target_os = "macos")]
    let (target_ext, needs_transcode) = ("mov", ext == "webm" || is_likely_prores_mov(input));

    #[cfg(not(target_os = "macos"))]
    let (target_ext, needs_transcode) = ("webm", ext == "mov");

    if !needs_transcode {
        return input.to_path_buf();
    }

    let Some(ffmpeg) = find_ffmpeg() else {
        return input.to_path_buf();
    };
    let cache_dir = media_dir
        .map(|d| d.join("alpha_cache"))
        .unwrap_or_else(|| std::env::temp_dir().join("lumina_alpha_cache"));
    if fs::create_dir_all(&cache_dir).is_err() {
        return input.to_path_buf();
    }

    let key = stable_file_key(input);
    let out_path = cache_dir.join(format!("alpha-{key:016x}.{target_ext}"));
    if out_path.exists() && fs::metadata(&out_path).map(|m| m.len() > 1024).unwrap_or(false) {
        return out_path;
    }

    let tmp_path = cache_dir.join(format!("alpha-{key:016x}.tmp.{target_ext}"));
    let ok = run_alpha_ffmpeg(&ffmpeg, input, &tmp_path);
    let valid_tmp = ok
        && tmp_path.exists()
        && fs::metadata(&tmp_path).map(|m| m.len() > 1024).unwrap_or(false);
    if valid_tmp {
        // Windows fs::rename fails if destination already exists; remove stale file first.
        if out_path.exists() {
            let _ = fs::remove_file(&out_path);
        }
        if fs::rename(&tmp_path, &out_path).is_ok() {
            return out_path;
        }
    }
    let _ = fs::remove_file(&tmp_path);
    input.to_path_buf()
}

#[cfg(target_os = "macos")]
fn is_likely_prores_mov(path: &Path) -> bool {
    // HEVC-with-alpha .mov files are compact (< 25 MB typical); ProRes 4444 .mov is much larger
    // or contains "ap4h"/"ap4x" in the header. Check the first 4KB for ProRes 4444 FourCC.
    let Ok(mut f) = fs::File::open(path) else { return false };
    let mut head = [0u8; 4096];
    let n = std::io::Read::read(&mut f, &mut head).unwrap_or(0);
    let slice = &head[..n];
    slice.windows(4).any(|w| w == b"ap4h" || w == b"ap4x" || w == b"rle ")
}

fn run_alpha_ffmpeg(ffmpeg: &str, input: &Path, output: &Path) -> bool {
    let mut cmd = Command::new(ffmpeg);
    hide_console_window(&mut cmd);
    cmd.arg("-y").arg("-loglevel").arg("error").arg("-i").arg(input);

    #[cfg(target_os = "macos")]
    {
        cmd.args([
            "-c:v", "hevc_videotoolbox",
            "-alpha_quality", "0.85",
            "-vtag", "hvc1",
            "-pix_fmt", "bgra",
            "-an",
        ]);
    }
    #[cfg(not(target_os = "macos"))]
    {
        cmd.args([
            "-c:v", "libvpx-vp9",
            "-pix_fmt", "yuva420p",
            "-b:v", "4M",
            "-deadline", "realtime",
            "-cpu-used", "4",
            "-auto-alt-ref", "0",
            "-an",
        ]);
    }

    cmd.arg(output)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn stable_file_key(path: &Path) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let feed = |h: &mut u64, bytes: &[u8]| {
        for &b in bytes {
            *h ^= b as u64;
            *h = h.wrapping_mul(0x100000001b3);
        }
    };
    feed(&mut h, path.to_string_lossy().as_bytes());
    if let Ok(meta) = fs::metadata(path) {
        feed(&mut h, &meta.len().to_le_bytes());
        if let Ok(modified) = meta.modified() {
            if let Ok(d) = modified.duration_since(std::time::UNIX_EPOCH) {
                feed(&mut h, &d.as_secs().to_le_bytes());
            }
        }
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_alpha_containers_only() {
        assert!(is_alpha_container(Path::new("GLORIA_C1_01.mov")));
        assert!(is_alpha_container(Path::new("verse_01.WEBM")));
        assert!(!is_alpha_container(Path::new("verse_01.mp4")));
    }
}
