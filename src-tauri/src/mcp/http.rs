use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;
use tauri::{AppHandle, Manager};

use super::{schema, tools, McpHub};

const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;
const PROTOCOL_VERSION: &str = "2025-03-26";

pub fn handle_connection(mut stream: TcpStream, app: &AppHandle) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

    let Some(req) = read_http_request(&mut stream) else {
        return;
    };

    if req.path != "/mcp" {
        write_json(&mut stream, 404, &json!({ "error": "Not found. Use POST /mcp." }));
        return;
    }

    // Refuse requests originating from browser pages (DNS-rebinding defense).
    if req.has_origin {
        write_json(&mut stream, 403, &json!({ "error": "Browser Origin requests are forbidden." }));
        return;
    }

    if req.method == "OPTIONS" {
        write_status(&mut stream, 403, "Forbidden", "");
        return;
    }

    if req.method != "POST" {
        write_status(&mut stream, 405, "Method Not Allowed", "");
        return;
    }

    let Some(hub) = app.try_state::<McpHub>() else {
        write_json(&mut stream, 500, &json!({ "error": "MCP hub unavailable" }));
        return;
    };
    let (expected_token, allow_live_control) = hub.auth_snapshot();
    let provided = req.authorization.as_deref().and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("");
    if expected_token.is_empty() || provided != expected_token {
        write_json(&mut stream, 401, &json!({ "error": "Unauthorized: invalid Bearer token" }));
        return;
    }

    let payload: Value = match serde_json::from_slice(&req.body) {
        Ok(v) => v,
        Err(e) => {
            write_json(
                &mut stream,
                400,
                &rpc_error(Value::Null, -32700, format!("Parse error: {e}")),
            );
            return;
        }
    };

    let id = payload.get("id").cloned();
    let method = payload.get("method").and_then(Value::as_str).unwrap_or("");
    let params = payload.get("params").cloned().unwrap_or_else(|| json!({}));

    if id.is_none() || method.starts_with("notifications/") {
        write_status(&mut stream, 202, "Accepted", "");
        return;
    }
    let req_id = id.unwrap_or(Value::Null);

    let resp = match method {
        "initialize" => json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "result": {
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "lumina-mcp",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        }),
        "ping" => json!({ "jsonrpc": "2.0", "id": req_id, "result": {} }),
        "tools/list" => json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "result": {
                "tools": schema::tool_definitions(allow_live_control)
            }
        }),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            match tools::dispatch_tool(app, name, &args, allow_live_control) {
                Ok(data) => {
                    let text = serde_json::to_string_pretty(&data).unwrap_or_else(|_| data.to_string());
                    json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": {
                            "content": [{ "type": "text", "text": text }],
                            "isError": false
                        }
                    })
                }
                Err(err) => json!({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "result": {
                        "content": [{ "type": "text", "text": err }],
                        "isError": true
                    }
                }),
            }
        }
        _ => rpc_error(req_id, -32601, format!("Method not found: {method}")),
    };

    write_json(&mut stream, 200, &resp);
}

fn rpc_error(id: Value, code: i64, message: String) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message }
    })
}

struct ParsedReq {
    method: String,
    path: String,
    authorization: Option<String>,
    has_origin: bool,
    body: Vec<u8>,
}

fn read_http_request(stream: &mut TcpStream) -> Option<ParsedReq> {
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    let header_end;
    loop {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            header_end = pos + 4;
            break;
        }
        if buf.len() > 64 * 1024 {
            return None;
        }
    }

    let hdr_str = std::str::from_utf8(&buf[..header_end]).ok()?;
    let mut lines = hdr_str.split("\r\n");
    let first = lines.next()?;
    let mut parts = first.split_whitespace();
    let method = parts.next()?.to_string();
    let raw_path = parts.next()?;
    let path = raw_path.split('?').next().unwrap_or(raw_path).to_string();

    let mut content_len: usize = 0;
    let mut authorization = None;
    let mut has_origin = false;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            if key == "content-length" {
                content_len = val.parse().unwrap_or(0);
            } else if key == "authorization" {
                authorization = Some(val.to_string());
            } else if key == "origin" && !val.is_empty() {
                has_origin = true;
            }
        }
    }
    if content_len > MAX_BODY_BYTES {
        return None;
    }

    let mut body = buf[header_end..].to_vec();
    while body.len() < content_len {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&tmp[..n]);
    }
    body.truncate(content_len);

    Some(ParsedReq {
        method,
        path,
        authorization,
        has_origin,
        body,
    })
}

fn write_json(stream: &mut TcpStream, code: u16, body: &Value) {
    let text = serde_json::to_string(body).unwrap_or_else(|_| "{}".into());
    let reason = match code {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        _ => "Internal Server Error",
    };
    let resp = format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
        text.len()
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

fn write_status(stream: &mut TcpStream, code: u16, reason: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}
