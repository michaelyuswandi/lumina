use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use super::ai::curl_binary;

pub struct StreamedTurn {
    pub content: String,
    pub tool_calls: Vec<Value>,
}

#[derive(Default)]
struct ToolCallAcc {
    id: String,
    kind: String,
    name: String,
    arguments: String,
}

pub fn run_streaming_chat_turn<F>(
    url: &str,
    api_key: &str,
    base_payload: &Value,
    cancel: &AtomicBool,
    mut on_delta: F,
) -> Result<StreamedTurn, String>
where
    F: FnMut(&str),
{
    let mut payload = base_payload.clone();
    if let Some(obj) = payload.as_object_mut() {
        obj.insert("stream".into(), json!(true));
    }

    let mut cmd = Command::new(curl_binary());
    crate::ndi::hide_console_window(&mut cmd);
    cmd.arg("-sS")
        .arg("-N")
        .arg("--no-buffer")
        .arg("-m")
        .arg("90")
        .arg("-X")
        .arg("POST")
        .arg("-H")
        .arg("Content-Type: application/json")
        .arg("-H")
        .arg("Accept: text/event-stream");
    if !api_key.trim().is_empty() {
        cmd.arg("-H").arg(format!("Authorization: Bearer {}", api_key.trim()));
    }
    cmd.arg("--data-binary")
        .arg("@-")
        .arg(url)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| format!("Gagal menjalankan curl streaming: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let body = payload.to_string();
        stdin
            .write_all(body.as_bytes())
            .map_err(|e| format!("Gagal menulis payload ke curl: {e}"))?;
    }

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "Gagal membaca stdout curl streaming.".to_string())?;
    let mut reader = BufReader::new(stdout);

    let mut content = String::new();
    let mut tool_acc: BTreeMap<usize, ToolCallAcc> = BTreeMap::new();
    let mut saw_sse = false;
    let mut raw_non_sse = String::new();
    let mut line = String::new();

    loop {
        if cancel.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(StreamedTurn { content, tool_calls: Vec::new() });
        }
        line.clear();
        let n = reader.read_line(&mut line).map_err(|e| format!("Gagal membaca stream AI: {e}"))?;
        if n == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with(':') {
            continue;
        }
        if let Some(data) = trimmed.strip_prefix("data:") {
            saw_sse = true;
            let data = data.trim();
            if data == "[DONE]" {
                break;
            }
            let Ok(chunk) = serde_json::from_str::<Value>(data) else { continue };
            if let Some(err) = chunk.get("error") {
                let _ = child.kill();
                let _ = child.wait();
                let msg = err["message"].as_str().map(str::to_string).unwrap_or_else(|| err.to_string());
                return Err(format!("AI Provider error: {msg}"));
            }
            let delta = &chunk["choices"][0]["delta"];
            if let Some(piece) = delta.get("content").and_then(Value::as_str) {
                if !piece.is_empty() {
                    content.push_str(piece);
                    on_delta(piece);
                }
            }
            if let Some(tcs) = delta.get("tool_calls").and_then(Value::as_array) {
                for tc in tcs {
                    let idx = tc.get("index").and_then(Value::as_u64).unwrap_or(0) as usize;
                    let entry = tool_acc.entry(idx).or_default();
                    if let Some(id) = tc.get("id").and_then(Value::as_str) {
                        if !id.is_empty() { entry.id = id.to_string(); }
                    }
                    if let Some(k) = tc.get("type").and_then(Value::as_str) {
                        if !k.is_empty() { entry.kind = k.to_string(); }
                    }
                    if let Some(f) = tc.get("function") {
                        if let Some(name) = f.get("name").and_then(Value::as_str) {
                            entry.name.push_str(name);
                        }
                        if let Some(args) = f.get("arguments").and_then(Value::as_str) {
                            entry.arguments.push_str(args);
                        }
                    }
                }
            }
        } else if !saw_sse {
            raw_non_sse.push_str(&line);
        }
    }

    let status = child.wait().map_err(|e| format!("Gagal menunggu proses curl: {e}"))?;
    if !saw_sse {
        let body = raw_non_sse.trim();
        if let Ok(parsed) = serde_json::from_str::<Value>(body) {
            if let Some(err) = parsed.get("error") {
                let msg = err["message"].as_str().map(str::to_string).unwrap_or_else(|| err.to_string());
                return Err(format!("AI Provider error: {msg}"));
            }
            let msg = &parsed["choices"][0]["message"];
            let c = msg.get("content").and_then(Value::as_str).unwrap_or("").to_string();
            if !c.is_empty() {
                on_delta(&c);
            }
            let tcs = msg.get("tool_calls").and_then(Value::as_array).cloned().unwrap_or_default();
            if !c.is_empty() || !tcs.is_empty() {
                return Ok(StreamedTurn { content: c, tool_calls: tcs });
            }
        }
        if !status.success() || !body.is_empty() {
            let preview: String = body.chars().take(280).collect();
            return Err(format!("AI Provider gagal: {preview}"));
        }
    }

    let tool_calls: Vec<Value> = tool_acc
        .into_iter()
        .enumerate()
        .map(|(i, (_, acc))| {
            let id = if acc.id.is_empty() { format!("call_{i}") } else { acc.id };
            let kind = if acc.kind.is_empty() { "function".to_string() } else { acc.kind };
            json!({
                "id": id,
                "type": kind,
                "function": { "name": acc.name, "arguments": acc.arguments }
            })
        })
        .collect();

    Ok(StreamedTurn { content, tool_calls })
}
