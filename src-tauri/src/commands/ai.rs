use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};
use tauri::State;

use crate::state::AppState;

const AI_CONFIG_KV_KEY: &str = "ai_provider_config";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiProviderConfig {
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub allow_live_control: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiProbeResult {
    pub ok: bool,
    pub endpoint: String,
    pub models: Vec<String>,
    pub active_model: String,
    pub model_verified: bool,
    pub message: String,
}

pub(crate) fn normalize_base(base_url: &str) -> Result<String, String> {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err("AI Endpoint (Base URL) belum diisi. Silakan atur Endpoint & API Key di Pengaturan AI.".into());
    }
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err("AI Endpoint harus diawali http:// atau https://".into());
    }
    Ok(trimmed.to_string())
}

pub(crate) fn load_ai_config(state: &AppState) -> AiProviderConfig {
    state
        .load_kv(AI_CONFIG_KV_KEY)
        .and_then(|raw| serde_json::from_str::<AiProviderConfig>(&raw).ok())
        .unwrap_or_default()
}

pub(crate) fn curl_binary() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Ok(root) = std::env::var("SystemRoot") {
            let sys_curl = std::path::PathBuf::from(root).join(r"System32\curl.exe");
            if sys_curl.is_file() {
                return sys_curl.to_string_lossy().into_owned();
            }
        }
        return "curl.exe".to_string();
    }
    #[cfg(not(target_os = "windows"))]
    {
        "curl".to_string()
    }
}

pub(crate) fn run_curl_post(url: &str, api_key: &str, body: &str, timeout_secs: u32) -> Result<(u16, String), String> {
    let mut cmd = Command::new(curl_binary());
    crate::ndi::hide_console_window(&mut cmd);
    cmd.arg("-sS")
        .arg("-m")
        .arg(timeout_secs.to_string())
        .arg("-X")
        .arg("POST")
        .arg("-H")
        .arg("Content-Type: application/json");
    if !api_key.trim().is_empty() {
        cmd.arg("-H").arg(format!("Authorization: Bearer {}", api_key.trim()));
    }
    cmd.arg("-w")
        .arg("\n__HTTP_CODE__:%{http_code}")
        .arg("--data-binary")
        .arg("@-")
        .arg(url)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| format!("Gagal menjalankan curl: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(body.as_bytes()).map_err(|e| format!("Gagal menulis payload ke curl: {e}"))?;
    }
    let out = child.wait_with_output().map_err(|e| format!("Gagal menunggu respons AI provider: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "Tidak dapat terhubung ke endpoint AI.".into()
        } else {
            format!("Koneksi ke endpoint AI gagal: {err}")
        });
    }
    let raw = String::from_utf8_lossy(&out.stdout).to_string();
    let (resp_body, code) = match raw.rsplit_once("\n__HTTP_CODE__:") {
        Some((b, c)) => (b.trim().to_string(), c.trim().parse::<u16>().unwrap_or(0)),
        None => (raw.trim().to_string(), 200),
    };
    Ok((code, resp_body))
}

fn run_curl_get(url: &str, api_key: &str) -> Result<(u16, String), String> {
    let mut cmd = Command::new(curl_binary());
    crate::ndi::hide_console_window(&mut cmd);
    cmd.arg("-sS").arg("-m").arg("12");
    if !api_key.trim().is_empty() {
        cmd.arg("-H").arg(format!("Authorization: Bearer {}", api_key.trim()));
    }
    cmd.arg("-w").arg("\n__HTTP_CODE__:%{http_code}").arg(url);
    let out = cmd.output().map_err(|e| format!("Gagal mengecek model: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() { "Endpoint AI tidak terjangkau.".into() } else { format!("Koneksi gagal: {err}") });
    }
    let raw = String::from_utf8_lossy(&out.stdout).to_string();
    let (resp_body, code) = match raw.rsplit_once("\n__HTTP_CODE__:") {
        Some((b, c)) => (b.trim().to_string(), c.trim().parse::<u16>().unwrap_or(0)),
        None => (raw.trim().to_string(), 200),
    };
    Ok((code, resp_body))
}

fn strip_code_fences(raw: &str) -> String {
    let s = raw.trim();
    if let Some(rest) = s.strip_prefix("```json") {
        return rest.trim().strip_suffix("```").unwrap_or(rest).trim().to_string();
    }
    if let Some(rest) = s.strip_prefix("```") {
        return rest.trim().strip_suffix("```").unwrap_or(rest).trim().to_string();
    }
    s.to_string()
}

fn parse_models_response(body: &str) -> Result<Vec<String>, String> {
    let val: Value = serde_json::from_str(body).map_err(|e| format!("Respons /models tidak valid: {e}"))?;
    let mut models = Vec::new();
    if let Some(arr) = val["data"].as_array() {
        for item in arr {
            if let Some(id) = item["id"].as_str() {
                models.push(id.to_string());
            }
        }
    } else if let Some(arr) = val["models"].as_array() {
        for item in arr {
            if let Some(name) = item["name"].as_str() {
                models.push(name.strip_prefix("models/").unwrap_or(name).to_string());
            }
        }
    }
    models.sort();
    models.dedup();
    Ok(models)
}

#[tauri::command]
pub fn get_ai_config(state: State<'_, AppState>) -> AiProviderConfig {
    load_ai_config(&state)
}

#[tauri::command]
pub fn save_ai_config(state: State<'_, AppState>, mut config: AiProviderConfig) -> Result<AiProviderConfig, String> {
    config.base_url = config.base_url.trim().trim_end_matches('/').to_string();
    config.api_key = config.api_key.trim().to_string();
    config.model = config.model.trim().to_string();
    let raw = serde_json::to_string(&config).map_err(|e| e.to_string())?;
    state.save_kv(AI_CONFIG_KV_KEY, &raw);
    Ok(config)
}

#[tauri::command]
pub async fn probe_ai_models(
    base_url: String,
    api_key: String,
    selected_model: Option<String>,
) -> Result<AiProbeResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let base = normalize_base(&base_url)?;
        let url = if base.ends_with("/models") { base.clone() } else { format!("{base}/models") };
        let (code, body) = run_curl_get(&url, &api_key)?;
        if code >= 400 || code == 0 {
            let preview = &body[..body.len().min(220)];
            return Ok(AiProbeResult {
                ok: false,
                endpoint: url,
                models: Vec::new(),
                active_model: selected_model.unwrap_or_default(),
                model_verified: false,
                message: format!("HTTP {code}: {preview}"),
            });
        }
        let models = parse_models_response(&body)?;
        let wanted = selected_model.unwrap_or_default().trim().to_string();
        let active_model = if !wanted.is_empty() {
            wanted
        } else {
            models.first().cloned().unwrap_or_default()
        };
        let verified = !active_model.is_empty() && models.iter().any(|m| m == &active_model);
        let msg = if models.is_empty() {
            "Terhubung, tetapi endpoint tidak mengembalikan daftar model.".into()
        } else if verified {
            format!("Terhubung • {} model tersedia • Aktif: {}", models.len(), active_model)
        } else if !active_model.is_empty() {
            format!("Terhubung • {} model tersedia • Model \"{}\" tidak ditemukan di daftar endpoint", models.len(), active_model)
        } else {
            format!("Terhubung • {} model tersedia", models.len())
        };
        Ok(AiProbeResult { ok: true, endpoint: url, models, active_model, model_verified: verified, message: msg })
    })
    .await
    .map_err(|e| format!("Task cek model gagal: {e}"))?
}

#[tauri::command]
pub async fn ai_list_models(base_url: String, api_key: String) -> Result<Vec<String>, String> {
    let res = probe_ai_models(base_url, api_key, None).await?;
    if !res.ok {
        return Err(res.message);
    }
    Ok(res.models)
}

#[tauri::command]
pub async fn ai_chat_completion(
    base_url: String,
    api_key: String,
    model: String,
    system_prompt: String,
    user_prompt: String,
    image_data_urls: Option<Vec<String>>,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let base = normalize_base(&base_url)?;
        let url = if base.ends_with("/chat/completions") { base } else { format!("{base}/chat/completions") };
        let clean_model = model.trim().to_string();
        if clean_model.is_empty() {
            return Err("Nama Model AI belum diisi. Silakan pilih model di Pengaturan AI.".into());
        }
        let user_content = match image_data_urls {
            Some(urls) if !urls.is_empty() => {
                let mut parts = vec![serde_json::json!({ "type": "text", "text": user_prompt })];
                for u in urls {
                    parts.push(serde_json::json!({ "type": "image_url", "image_url": { "url": u } }));
                }
                Value::Array(parts)
            }
            _ => Value::String(user_prompt),
        };
        let payload_with_fmt = serde_json::json!({
            "model": clean_model,
            "messages": [
                { "role": "system", "content": system_prompt },
                { "role": "user", "content": user_content }
            ],
            "temperature": 0.3,
            "response_format": { "type": "json_object" }
        });
        let (mut code, mut body) = run_curl_post(&url, &api_key, &payload_with_fmt.to_string(), 45)?;
        if code == 400 {
            let payload_plain = serde_json::json!({
                "model": clean_model,
                "messages": [
                    { "role": "system", "content": system_prompt },
                    { "role": "user", "content": user_content }
                ],
                "temperature": 0.3
            });
            let retry = run_curl_post(&url, &api_key, &payload_plain.to_string(), 45)?;
            code = retry.0;
            body = retry.1;
        }
        if code >= 400 || code == 0 {
            return Err(format!("AI Provider HTTP {code}: {}", &body[..body.len().min(280)]));
        }
        let parsed: Value = serde_json::from_str(&body).map_err(|e| format!("Respons JSON AI tidak valid: {e}"))?;
        let content = parsed["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| "Respons AI tidak memiliki choices[0].message.content".to_string())?;
        Ok(strip_code_fences(content))
    })
    .await
    .map_err(|e| format!("Task AI gagal: {e}"))?
}
