use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

use crate::commands::ai::curl_binary;
use super::{AutoLyricsHub, DownloadProgress, WhisperModelStatus};

pub struct ModelSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub filename: &'static str,
    pub size_mb: u32,
    pub min_bytes: u64,
    pub recommended: bool,
    pub description: &'static str,
    pub hardware_hint: &'static str,
    pub url: &'static str,
}

pub const MODEL_CATALOG: &[ModelSpec] = &[
    ModelSpec {
        id: "base-q5_1",
        name: "Whisper Base (Q5_1)",
        filename: "ggml-base-q5_1.bin",
        size_mb: 60,
        min_bytes: 45_000_000,
        recommended: false,
        description: "Paling ringan untuk PC gereja spek rendah / CPU lama.",
        hardware_hint: "CPU i3/i5 lama • RAM 4 GB",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base-q5_1.bin",
    },
    ModelSpec {
        id: "small-q5_1",
        name: "Whisper Small (Q5_1)",
        filename: "ggml-small-q5_1.bin",
        size_mb: 190,
        min_bytes: 160_000_000,
        recommended: true,
        description: "Keseimbangan terbaik untuk Bahasa Indonesia tanpa GPU khusus.",
        hardware_hint: "CPU i5/Ryzen 5 • RAM 8 GB",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
    },
    ModelSpec {
        id: "large-v3-turbo-q5_0",
        name: "Whisper Large-v3 Turbo (Q5_0)",
        filename: "ggml-large-v3-turbo-q5_0.bin",
        size_mb: 574,
        min_bytes: 500_000_000,
        recommended: false,
        description: "Akurasi tertinggi saat bernyanyi/vibrato. Butuh akselerasi GPU/Metal.",
        hardware_hint: "Mac Apple Silicon / PC GPU",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin",
    },
];

pub fn find_model_spec(id: &str) -> Option<&'static ModelSpec> {
    MODEL_CATALOG.iter().find(|m| m.id == id)
}

pub fn ai_root_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let base = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Gagal menentukan folder data aplikasi: {e}"))?;
    Ok(base.join("ai"))
}

pub fn bin_dir(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(ai_root_dir(app)?.join("bin"))
}

pub fn models_dir(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(ai_root_dir(app)?.join("models"))
}

pub fn model_path(app: &AppHandle, model_id: &str) -> Result<PathBuf, String> {
    let spec = find_model_spec(model_id)
        .ok_or_else(|| format!("Model tidak dikenal: {model_id}"))?;
    Ok(models_dir(app)?.join(spec.filename))
}

pub fn list_model_statuses(app: &AppHandle) -> Vec<WhisperModelStatus> {
    let mdir = models_dir(app).ok();
    MODEL_CATALOG
        .iter()
        .map(|spec| {
            let file_size = mdir
                .as_ref()
                .and_then(|d| fs::metadata(d.join(spec.filename)).ok())
                .map(|m| m.len())
                .unwrap_or(0);
            let installed = file_size >= spec.min_bytes;
            WhisperModelStatus {
                id: spec.id.to_string(),
                name: spec.name.to_string(),
                filename: spec.filename.to_string(),
                size_mb: spec.size_mb,
                recommended: spec.recommended,
                description: spec.description.to_string(),
                hardware_hint: spec.hardware_hint.to_string(),
                installed,
                file_size_bytes: file_size,
            }
        })
        .collect()
}

fn find_binary_recursive(dir: &Path, names: &[&str], depth: usize) -> Option<PathBuf> {
    for name in names {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    if depth == 0 {
        return None;
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(found) = find_binary_recursive(&path, names, depth - 1) {
                    return Some(found);
                }
            }
        }
    }
    None
}

#[cfg(unix)]
fn ensure_executable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(meta) = fs::metadata(path) {
        let mut perms = meta.permissions();
        let mode = perms.mode();
        if mode & 0o111 == 0 {
            perms.set_mode(mode | 0o755);
            let _ = fs::set_permissions(path, perms);
        }
    }
}

#[cfg(not(unix))]
fn ensure_executable(_path: &Path) {}

/// Detect installed whisper engine binary: custom path -> app_data_dir/ai/bin (recursive) -> system PATH.
/// Returns (Option<PathBuf>, kind: "server" | "cli" | "none", source: "manual" | "local" | "system" | "none").
pub fn detect_engine_binary(app: &AppHandle, custom_path: &str) -> (Option<PathBuf>, String, String) {
    let custom = custom_path.trim();
    if !custom.is_empty() {
        let p = PathBuf::from(custom);
        if p.is_file() {
            ensure_executable(&p);
            let kind = classify_binary_name(&p);
            return (Some(p), kind, "manual".to_string());
        }
    }

    #[cfg(target_os = "windows")]
    let names = ["whisper-server.exe", "whisper-cli.exe", "main.exe"];
    #[cfg(not(target_os = "windows"))]
    let names = ["whisper-server", "whisper-cli", "whisper-cpp", "main"];

    if let Ok(bdir) = bin_dir(app) {
        if bdir.is_dir() {
            if let Some(found) = find_binary_recursive(&bdir, &names, 3) {
                ensure_executable(&found);
                let kind = classify_binary_name(&found);
                return (Some(found), kind, "local".to_string());
            }
        }
    }

    // Check common Homebrew / system locations
    #[cfg(not(target_os = "windows"))]
    let sys_dirs = ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"];
    #[cfg(target_os = "windows")]
    let sys_dirs: [&str; 0] = [];

    for dir in &sys_dirs {
        for name in &names {
            let p = PathBuf::from(dir).join(name);
            if p.is_file() {
                return (Some(p.clone()), classify_binary_name(&p), "system".to_string());
            }
        }
    }

    (None, "none".to_string(), "none".to_string())
}

fn classify_binary_name(path: &Path) -> String {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if name.contains("server") {
        "server".to_string()
    } else {
        "cli".to_string()
    }
}

fn emit_progress(app: &AppHandle, hub: &AutoLyricsHub, p: DownloadProgress) {
    hub.set_download(Some(p.clone()));
    let _ = app.emit("auto-lyrics:download-progress", &p);
}

fn clear_progress(app: &AppHandle, hub: &AutoLyricsHub) {
    hub.set_download(None);
    let _ = app.emit("auto-lyrics:download-progress", Option::<DownloadProgress>::None);
}

fn download_file_with_progress(
    app: &AppHandle,
    hub: &AutoLyricsHub,
    url: &str,
    dest: &Path,
    target_id: &str,
    kind: &str,
    expected_bytes: u64,
) -> Result<u64, String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Gagal membuat folder tujuan: {e}"))?;
    }
    let part_path = dest.with_extension("part");
    let _ = fs::remove_file(&part_path);

    hub.download_cancel.store(false, Ordering::SeqCst);

    emit_progress(
        app,
        hub,
        DownloadProgress {
            target_id: target_id.to_string(),
            kind: kind.to_string(),
            downloaded_bytes: 0,
            total_bytes: expected_bytes,
            percent: 0.0,
            status: "downloading".to_string(),
            message: "Menghubungkan ke server...".to_string(),
        },
    );

    let mut cmd = Command::new(curl_binary());
    crate::ndi::hide_console_window(&mut cmd);
    cmd.arg("-fSL")
        .arg("--retry")
        .arg("2")
        .arg("--connect-timeout")
        .arg("15")
        .arg("-o")
        .arg(&part_path)
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Gagal menjalankan curl untuk mengunduh: {e}"))?;

    loop {
        if hub.download_cancel.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_file(&part_path);
            clear_progress(app, hub);
            return Err("Unduhan dibatalkan oleh pengguna.".to_string());
        }

        let current_bytes = fs::metadata(&part_path).map(|m| m.len()).unwrap_or(0);
        let pct = if expected_bytes > 0 {
            ((current_bytes as f32 / expected_bytes as f32) * 100.0).min(99.5)
        } else {
            0.0
        };
        emit_progress(
            app,
            hub,
            DownloadProgress {
                target_id: target_id.to_string(),
                kind: kind.to_string(),
                downloaded_bytes: current_bytes,
                total_bytes: expected_bytes,
                percent: pct,
                status: "downloading".to_string(),
                message: format!(
                    "Mengunduh {:.1} MB{}",
                    current_bytes as f64 / 1_048_576.0,
                    if expected_bytes > 0 {
                        format!(" / {:.0} MB", expected_bytes as f64 / 1_048_576.0)
                    } else {
                        String::new()
                    }
                ),
            },
        );

        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    let mut err_txt = String::new();
                    if let Some(mut stderr) = child.stderr.take() {
                        use std::io::Read;
                        let _ = stderr.read_to_string(&mut err_txt);
                    }
                    let _ = fs::remove_file(&part_path);
                    clear_progress(app, hub);
                    return Err(format!(
                        "Unduhan gagal ({}): {}",
                        status,
                        err_txt.trim()
                    ));
                }
                break;
            }
            Ok(None) => {
                thread::sleep(Duration::from_millis(250));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = fs::remove_file(&part_path);
                clear_progress(app, hub);
                return Err(format!("Gagal memantau proses unduhan: {e}"));
            }
        }
    }

    let final_size = fs::metadata(&part_path).map(|m| m.len()).unwrap_or(0);
    if final_size == 0 {
        let _ = fs::remove_file(&part_path);
        clear_progress(app, hub);
        return Err("File hasil unduhan kosong.".to_string());
    }

    fs::rename(&part_path, dest).map_err(|e| format!("Gagal menyimpan file unduhan: {e}"))?;

    emit_progress(
        app,
        hub,
        DownloadProgress {
            target_id: target_id.to_string(),
            kind: kind.to_string(),
            downloaded_bytes: final_size,
            total_bytes: final_size,
            percent: 100.0,
            status: "done".to_string(),
            message: "Unduhan selesai.".to_string(),
        },
    );
    clear_progress(app, hub);
    Ok(final_size)
}

pub fn download_model(app: &AppHandle, hub: &AutoLyricsHub, model_id: &str) -> Result<u64, String> {
    let spec = find_model_spec(model_id)
        .ok_or_else(|| format!("Model tidak ditemukan di katalog: {model_id}"))?;
    let dest = model_path(app, model_id)?;
    let expected = (spec.size_mb as u64) * 1_048_576;
    let size = download_file_with_progress(app, hub, spec.url, &dest, model_id, "model", expected)?;
    if size < spec.min_bytes {
        let _ = fs::remove_file(&dest);
        return Err(format!(
            "Ukuran file model tidak valid ({:.1} MB). Silakan coba unduh ulang.",
            size as f64 / 1_048_576.0
        ));
    }
    Ok(size)
}

pub fn delete_model(app: &AppHandle, model_id: &str) -> Result<(), String> {
    let dest = model_path(app, model_id)?;
    if dest.exists() {
        fs::remove_file(&dest).map_err(|e| format!("Gagal menghapus model: {e}"))?;
    }
    Ok(())
}

pub fn delete_engine(app: &AppHandle) -> Result<(), String> {
    let bdir = bin_dir(app)?;
    if bdir.exists() {
        fs::remove_dir_all(&bdir).map_err(|e| format!("Gagal menghapus folder engine: {e}"))?;
    }
    Ok(())
}

/// Download prebuilt whisper.cpp binary archive from official GitHub Releases (when available for OS).
pub fn download_engine(app: &AppHandle, hub: &AutoLyricsHub) -> Result<PathBuf, String> {
    let api_url = "https://api.github.com/repos/ggml-org/whisper.cpp/releases/latest";
    let mut cmd = Command::new(curl_binary());
    crate::ndi::hide_console_window(&mut cmd);
    cmd.arg("-fsSL")
        .arg("-m")
        .arg("15")
        .arg("-H")
        .arg("User-Agent: Lumina-App")
        .arg(api_url);

    let out = cmd
        .output()
        .map_err(|e| format!("Gagal menghubungi GitHub Releases whisper.cpp: {e}"))?;
    if !out.status.success() {
        return Err("Tidak dapat mengambil info rilis whisper.cpp dari GitHub. Periksa koneksi internet.".to_string());
    }

    let val: Value = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("Format respons GitHub Releases tidak valid: {e}"))?;
    let assets = val["assets"]
        .as_array()
        .ok_or_else(|| "Daftar asset rilis whisper.cpp kosong.".to_string())?;

    if let Some((asset_name, download_url, asset_size)) = pick_release_asset(assets) {
        let bdir = bin_dir(app)?;
        fs::create_dir_all(&bdir).map_err(|e| format!("Gagal membuat folder engine: {e}"))?;
        let archive_path = bdir.join(&asset_name);

        download_file_with_progress(
            app,
            hub,
            &download_url,
            &archive_path,
            "engine",
            "engine",
            asset_size,
        )?;

        extract_archive(&archive_path, &bdir)?;
        let _ = fs::remove_file(&archive_path);

        let (detected, _, _) = detect_engine_binary(app, "");
        return detected.ok_or_else(|| {
            "Arsip berhasil diekstrak, tetapi file whisper-server / whisper-cli tidak ditemukan di dalamnya.".to_string()
        });
    }

    #[cfg(target_os = "macos")]
    {
        return install_engine_via_homebrew(app, hub);
    }

    #[cfg(not(target_os = "macos"))]
    {
        Err("Tidak menemukan paket binary whisper.cpp yang cocok untuk sistem operasi ini. Silakan pilih binary whisper-server / whisper-cli secara manual.".to_string())
    }
}

#[cfg(target_os = "macos")]
fn install_engine_via_homebrew(app: &AppHandle, hub: &AutoLyricsHub) -> Result<PathBuf, String> {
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

fn pick_release_asset(assets: &[Value]) -> Option<(String, String, u64)> {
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

fn extract_archive(archive: &Path, dest: &Path) -> Result<(), String> {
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
