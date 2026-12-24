use serde_json::Value;
use std::path::Path;
use std::process::Command;
#[cfg(target_os = "macos")]
use std::path::PathBuf;
#[cfg(target_os = "macos")]
use std::process::Stdio;
#[cfg(target_os = "macos")]
use std::sync::atomic::Ordering;
#[cfg(target_os = "macos")]
use std::thread;
#[cfg(target_os = "macos")]
use std::time::Duration;
#[cfg(target_os = "macos")]
use tauri::AppHandle;

#[cfg(target_os = "macos")]
use super::download::{clear_progress, emit_progress};
#[cfg(target_os = "macos")]
use super::installer::detect_engine_binary;
#[cfg(target_os = "macos")]
use super::{AutoLyricsHub, DownloadProgress};

#[cfg(target_os = "macos")]
pub fn install_engine_via_homebrew(app: &AppHandle, hub: &AutoLyricsHub) -> Result<PathBuf, String> {
    let brew = ["/opt/homebrew/bin/brew", "/usr/local/bin/brew"]
        .iter()
        .map(PathBuf::from)
        .find(|p| p.is_file())
        .ok_or_else(|| {
            "Rilis resmi whisper.cpp tidak menyediakan binary macOS siap pakai dan Homebrew belum terpasang. Pasang Homebrew (brew.sh) atau pilih binary whisper-server / whisper-cli secara manual.".to_string()
        })?;

    hub.download_cancel.store(false, Ordering::SeqCst);
    emit_progress(
        app,
        hub,
        DownloadProgress {
            target_id: "engine".to_string(),
            kind: "engine".to_string(),
            downloaded_bytes: 0,
            total_bytes: 0,
            percent: 15.0,
            status: "downloading".to_string(),
            message: "Memasang whisper-cpp via Homebrew di background...".to_string(),
        },
    );

    let mut child = Command::new(&brew)
        .args(["install", "whisper-cpp"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Gagal menjalankan Homebrew: {e}"))?;

    let mut fake_pct: f32 = 15.0;
    loop {
        if hub.download_cancel.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            clear_progress(app, hub);
            return Err("Pemasangan engine via Homebrew dibatalkan.".to_string());
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    let mut err_txt = String::new();
                    if let Some(mut stderr) = child.stderr.take() {
                        use std::io::Read;
                        let _ = stderr.read_to_string(&mut err_txt);
                    }
                    clear_progress(app, hub);
                    let preview = err_txt.trim();
                    return Err(if preview.is_empty() {
                        format!("Homebrew gagal memasang whisper-cpp ({status}).")
                    } else {
                        format!("Homebrew gagal memasang whisper-cpp: {}", &preview[..preview.len().min(220)])
                    });
                }
                break;
            }
            Ok(None) => {
                fake_pct = (fake_pct + 2.5).min(92.0);
                emit_progress(
                    app,
                    hub,
                    DownloadProgress {
                        target_id: "engine".to_string(),
                        kind: "engine".to_string(),
                        downloaded_bytes: 0,
                        total_bytes: 0,
                        percent: fake_pct,
                        status: "downloading".to_string(),
                        message: "Memasang whisper-cpp via Homebrew...".to_string(),
                    },
                );
                thread::sleep(Duration::from_millis(600));
            }
            Err(e) => {
                let _ = child.kill();
                clear_progress(app, hub);
                return Err(format!("Gagal memantau proses Homebrew: {e}"));
            }
        }
    }

    clear_progress(app, hub);
    let (detected, _, _) = detect_engine_binary(app, "");
    detected.ok_or_else(|| {
        "Homebrew selesai memasang whisper-cpp, tetapi binary whisper-server / whisper-cli tidak ditemukan. Klik Refresh atau pilih manual.".to_string()
    })
}

pub fn pick_release_asset(assets: &[Value]) -> Option<(String, String, u64)> {
    let mut candidates: Vec<(i32, String, String, u64)> = Vec::new();
    for asset in assets {
        let name = asset["name"].as_str().unwrap_or("").to_string();
        let url = asset["browser_download_url"].as_str().unwrap_or("").to_string();
        let size = asset["size"].as_u64().unwrap_or(0);
        let lower = name.to_ascii_lowercase();
        if url.is_empty() || !(lower.ends_with(".zip") || lower.ends_with(".tar.gz")) {
            continue;
        }
        #[cfg(target_os = "windows")]
        {
            if lower.contains("bin") && (lower.contains("x64") || lower.contains("win64")) && !lower.contains("arm") {
                let score = if lower.contains("blas") || lower.contains("vulkan") { 10 } else { 20 };
                candidates.push((score, name, url, size));
            }
        }
        #[cfg(target_os = "macos")]
        {
            if lower.contains("mac") || lower.contains("darwin") || lower.contains("osx") {
                let score = if lower.contains("arm64") { 20 } else { 10 };
                candidates.push((score, name, url, size));
            }
        }
        #[cfg(target_os = "linux")]
        {
            if lower.contains("linux") && (lower.contains("x64") || lower.contains("x86_64")) {
                candidates.push((20, name, url, size));
            }
        }
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    candidates.into_iter().next().map(|(_, n, u, s)| (n, u, s))
}

pub fn extract_archive(archive: &Path, dest: &Path) -> Result<(), String> {
    let name = archive
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    #[cfg(target_os = "windows")]
    if name.ends_with(".zip") {
        let mut cmd = Command::new("powershell");
        crate::ndi::hide_console_window(&mut cmd);
        cmd.args([
            "-NoProfile",
            "-Command",
            &format!(
                "Expand-Archive -Path '{}' -DestinationPath '{}' -Force",
                archive.display(),
                dest.display()
            ),
        ]);
        let st = cmd.status().map_err(|e| format!("Gagal mengekstrak ZIP: {e}"))?;
        if !st.success() {
            return Err("Ekstraksi ZIP whisper.cpp gagal.".to_string());
        }
        return Ok(());
    }

    #[cfg(not(target_os = "windows"))]
    if name.ends_with(".zip") {
        let st = Command::new("unzip")
            .arg("-o")
            .arg(archive)
            .arg("-d")
            .arg(dest)
            .status()
            .map_err(|e| format!("Gagal menjalankan unzip: {e}"))?;
        if !st.success() {
            return Err("Ekstraksi ZIP whisper.cpp gagal.".to_string());
        }
        return Ok(());
    }

    if name.ends_with(".tar.gz") {
        let st = Command::new("tar")
            .arg("-xzf")
            .arg(archive)
            .arg("-C")
            .arg(dest)
            .status()
            .map_err(|e| format!("Gagal menjalankan tar: {e}"))?;
        if !st.success() {
            return Err("Ekstraksi tar.gz whisper.cpp gagal.".to_string());
        }
        return Ok(());
    }

    Err(format!("Format arsip tidak didukung: {name}"))
}
