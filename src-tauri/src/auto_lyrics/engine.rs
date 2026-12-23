use serde_json::Value;
use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::commands::ai::curl_binary;

pub struct EngineProcess {
    pub child: Option<Child>,
    pub port: Option<u16>,
    pub engine_path: PathBuf,
    pub model_path: PathBuf,
    pub kind: String,
}

impl EngineProcess {
    pub fn is_alive(&mut self) -> bool {
        if self.kind == "cli" {
            return self.engine_path.is_file() && self.model_path.is_file();
        }
        match self.child.as_mut() {
            Some(c) => matches!(c.try_wait(), Ok(None)),
            None => false,
        }
    }

    pub fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

fn find_free_port() -> Result<u16, String> {
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .map_err(|e| format!("Gagal mencari port lokal untuk whisper-server: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Gagal membaca port lokal: {e}"))?
        .port();
    Ok(port)
}

fn recommended_threads() -> usize {
    let cpus = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    // Sisakan minimal 2 thread untuk render UI Lumina, video, dan NDI.
    cpus.saturating_sub(2).clamp(2, 6)
}

pub fn spawn_engine(
    engine_path: PathBuf,
    engine_kind: String,
    model_path: PathBuf,
    language: &str,
    compute_mode: &str,
) -> Result<EngineProcess, String> {
    if !engine_path.is_file() {
        return Err("Binary whisper engine tidak ditemukan.".to_string());
    }
    if !model_path.is_file() {
        return Err("File model Whisper belum terunduh.".to_string());
    }

    if engine_kind == "cli" {
        return Ok(EngineProcess {
            child: None,
            port: None,
            engine_path,
            model_path,
            kind: "cli".to_string(),
        });
    }

    let port = find_free_port()?;
    let threads = recommended_threads();

    let mut cmd = Command::new(&engine_path);
    if let Some(parent) = engine_path.parent() {
        cmd.current_dir(parent);
    }
    crate::ndi::hide_console_window(&mut cmd);
    cmd.arg("--host")
        .arg("127.0.0.1")
        .arg("--port")
        .arg(port.to_string())
        .arg("-m")
        .arg(&model_path)
        .arg("-l")
        .arg(if language.trim().is_empty() { "id" } else { language.trim() })
        .arg("-t")
        .arg(threads.to_string());

    if compute_mode == "cpu" {
        cmd.arg("-ng");
    }

    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Gagal menjalankan whisper-server: {e}"))?;

    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(12) {
        if let Ok(Some(status)) = child.try_wait() {
            return Err(format!(
                "whisper-server berhenti saat memuat model (exit {status}). Coba ganti Compute Mode ke CPU Only."
            ));
        }
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return Ok(EngineProcess {
                child: Some(child),
                port: Some(port),
                engine_path,
                model_path,
                kind: "server".to_string(),
            });
        }
        thread::sleep(Duration::from_millis(200));
    }

    let _ = child.kill();
    let _ = child.wait();
    Err("Timeout menunggu whisper-server memuat model.".to_string())
}

pub fn transcribe_wav_bytes(
    engine_kind: &str,
    engine_path: &Path,
    model_path: &Path,
    server_port: Option<u16>,
    wav_bytes: &[u8],
    language: &str,
    prompt: &str,
    compute_mode: &str,
) -> Result<(String, u64), String> {
    let t0 = Instant::now();
    let temp_wav = std::env::temp_dir().join(format!(
        "lumina_al_{}_{}.wav",
        std::process::id(),
        super::matcher::now_ms()
    ));
    fs::write(&temp_wav, wav_bytes)
        .map_err(|e| format!("Gagal menulis buffer audio sementara: {e}"))?;

    let lang = if language.trim().is_empty() { "id" } else { language.trim() };

    let res = if engine_kind == "server" {
        let port = server_port.ok_or_else(|| "Port whisper-server tidak aktif.".to_string())?;
        transcribe_via_server(port, &temp_wav, lang, prompt)
    } else {
        transcribe_via_cli(engine_path, model_path, &temp_wav, lang, prompt, compute_mode)
    };

    let _ = fs::remove_file(&temp_wav);
    let text = res?;
    Ok((text, t0.elapsed().as_millis() as u64))
}

fn transcribe_via_server(
    port: u16,
    wav_path: &Path,
    language: &str,
    prompt: &str,
) -> Result<String, String> {
    let scheme = "http";
    let host = "127.0.0.1";
    let endpoint = format!("{scheme}://{host}:{port}/inference");
    let mut cmd = Command::new(curl_binary());
    crate::ndi::hide_console_window(&mut cmd);
    cmd.arg("-sS")
        .arg("-m")
        .arg("10")
        .arg("-X")
        .arg("POST")
        .arg("-F")
        .arg(format!("file=@{}", wav_path.display()))
        .arg("-F")
        .arg(format!("language={language}"))
        .arg("-F")
        .arg("temperature=0.0")
        .arg("-F")
        .arg("response_format=json");

    if !prompt.trim().is_empty() {
        cmd.arg("-F").arg(format!("prompt={}", prompt.trim()));
    }
    cmd.arg(&endpoint);

    let out = cmd
        .output()
        .map_err(|e| format!("Gagal mengirim audio ke whisper-server: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!("whisper-server gagal merespons: {err}"));
    }
    let body = String::from_utf8_lossy(&out.stdout);
    let parsed: Value = serde_json::from_str(body.trim())
        .map_err(|e| format!("Respons JSON whisper-server tidak valid: {e}"))?;
    Ok(parsed["text"].as_str().unwrap_or("").trim().to_string())
}

fn transcribe_via_cli(
    engine_path: &Path,
    model_path: &Path,
    wav_path: &Path,
    language: &str,
    prompt: &str,
    compute_mode: &str,
) -> Result<String, String> {
    let threads = recommended_threads();
    let mut cmd = Command::new(engine_path);
    if let Some(parent) = engine_path.parent() {
        cmd.current_dir(parent);
    }
    crate::ndi::hide_console_window(&mut cmd);
    cmd.arg("-m")
        .arg(model_path)
        .arg("-f")
        .arg(wav_path)
        .arg("-l")
        .arg(language)
        .arg("-t")
        .arg(threads.to_string())
        .arg("-nt");

    if compute_mode == "cpu" {
        cmd.arg("-ng");
    }
    if !prompt.trim().is_empty() {
        cmd.arg("--prompt").arg(prompt.trim());
    }

    let out = cmd
        .output()
        .map_err(|e| format!("Gagal menjalankan whisper-cli: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!("whisper-cli gagal: {err}"));
    }
    let text = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    Ok(text)
}
