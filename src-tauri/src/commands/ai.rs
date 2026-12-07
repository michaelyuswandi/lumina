use std::io::Write;
use std::process::{Command, Stdio};

fn normalize_base(base_url: &str) -> String {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        "http://localhost:8317/v1".to_string()
    } else {
        trimmed.to_string()
    }
}

fn curl_binary() -> String {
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

fn run_curl_post(url: &str, api_key: &str, body: &str) -> Result<(u16, String), String> {
    let mut cmd = Command::new(curl_binary());
    crate::ndi::hide_console_window(&mut cmd);
    cmd.arg("-sS")
        .arg("-m")
        .arg("45")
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
        stdin
            .write_all(body.as_bytes())
            .map_err(|e| format!("Gagal menulis payload ke curl: {e}"))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("Gagal menunggu respons CLIProxy: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "Tidak dapat terhubung ke CLIProxy. Pastikan CLIProxy sedang berjalan.".into()
        } else {
            format!("Koneksi CLIProxy gagal: {err}")
        });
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

#[tauri::command]
pub async fn ai_chat_completion(
    base_url: String,
    api_key: String,
    model: String,
    system_prompt: String,
    user_prompt: String,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let base = normalize_base(&base_url);
        let url = if base.ends_with("/chat/completions") {
            base
        } else {
            format!("{base}/chat/completions")
        };
        let clean_model = if model.trim().is_empty() {
            "gemini-3.5-flash-lite".to_string()
        } else {
            model.trim().to_string()
        };

        let payload_with_fmt = serde_json::json!({
            "model": clean_model,
            "messages": [
                { "role": "system", "content": system_prompt },
                { "role": "user", "content": user_prompt }
            ],
            "temperature": 0.4,
            "response_format": { "type": "json_object" }
        });

        let (mut code, mut body) = run_curl_post(&url, &api_key, &payload_with_fmt.to_string())?;
        if code == 400 {
            let payload_plain = serde_json::json!({
                "model": clean_model,
                "messages": [
                    { "role": "system", "content": system_prompt },
                    { "role": "user", "content": user_prompt }
                ],
                "temperature": 0.4
            });
            let retry = run_curl_post(&url, &api_key, &payload_plain.to_string())?;
            code = retry.0;
            body = retry.1;
        }

        if code >= 400 || code == 0 {
            return Err(format!("CLIProxy HTTP {code}: {}", &body[..body.len().min(280)]));
        }

        let parsed: serde_json::Value =
            serde_json::from_str(&body).map_err(|e| format!("Respons JSON CLIProxy tidak valid: {e}"))?;
        let content = parsed["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| "Respons CLIProxy tidak memiliki choices[0].message.content".to_string())?;
        Ok(strip_code_fences(content))
    })
    .await
    .map_err(|e| format!("Task AI gagal: {e}"))?
}

#[tauri::command]
pub async fn ai_list_models(base_url: String, api_key: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let base = normalize_base(&base_url);
        let url = format!("{base}/models");
        let mut cmd = Command::new(curl_binary());
        crate::ndi::hide_console_window(&mut cmd);
        cmd.arg("-sS").arg("-m").arg("8");
        if !api_key.trim().is_empty() {
            cmd.arg("-H").arg(format!("Authorization: Bearer {}", api_key.trim()));
        }
        cmd.arg(&url);
        let out = cmd.output().map_err(|e| format!("Gagal mengecek model: {e}"))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            return Err(if err.is_empty() { "CLIProxy tidak terjangkau".into() } else { err });
        }
        let body = String::from_utf8_lossy(&out.stdout);
        let val: serde_json::Value =
            serde_json::from_str(&body).map_err(|e| format!("Respons /models tidak valid: {e}"))?;
        let mut models = Vec::new();
        if let Some(arr) = val["data"].as_array() {
            for item in arr {
                if let Some(id) = item["id"].as_str() {
                    models.push(id.to_string());
                }
            }
        }
        Ok(models)
    })
    .await
    .map_err(|e| format!("Task list models gagal: {e}"))?
}
