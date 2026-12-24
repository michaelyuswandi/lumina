use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::AppHandle;

use crate::commands::ai::curl_binary;
use super::archive::{extract_archive, pick_release_asset};
#[cfg(target_os = "macos")]
use super::archive::install_engine_via_homebrew;
use super::download::download_file_with_progress;
use super::AutoLyricsHub;

pub use super::catalog::{
    ai_root_dir, bin_dir, find_model_spec, list_model_statuses, model_path,
};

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
