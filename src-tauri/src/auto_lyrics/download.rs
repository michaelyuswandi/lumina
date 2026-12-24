use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

use crate::commands::ai::curl_binary;
use super::{AutoLyricsHub, DownloadProgress};

pub fn emit_progress(app: &AppHandle, hub: &AutoLyricsHub, p: DownloadProgress) {
    hub.set_download(Some(p.clone()));
    let _ = app.emit("auto-lyrics:download-progress", &p);
}

pub fn clear_progress(app: &AppHandle, hub: &AutoLyricsHub) {
    hub.set_download(None);
    let _ = app.emit("auto-lyrics:download-progress", Option::<DownloadProgress>::None);
}

pub fn download_file_with_progress(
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
                    return Err(format!("Unduhan gagal ({status}): {}", err_txt.trim()));
                }
                break;
            }
            Ok(None) => thread::sleep(Duration::from_millis(250)),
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
