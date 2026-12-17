use serde_json::{json, Value};
use std::io::Write;
use std::net::TcpStream;
use std::time::Duration;
use tauri::{AppHandle, Manager};

use super::http_parse::read_http_request;
use super::{resources_prompts, schema, tools, AuthCheck, McpHub};

const PROTOCOL_VERSION: &str = "2025-03-26";
const MAX_KEEPALIVE_REQUESTS: usize = 64;
const MCP_INSTRUCTIONS: &str = "Lumina Church Presentation Engine MCP. \
Song lyrics use section headers like [V1], [PC], [C], [B] separated by blank lines. \
Call get_live_status to inspect current live/preview/output state before acting. \
For whole-service setup, use build_schedule_from_list + auto_match_backgrounds. \
Call get_fx_catalog once before creating templates or motion/shader FX. \
Never disturb active live output unless allowLiveControl is enabled and requested.";

pub fn handle_connection(mut stream: TcpStream, app: &AppHandle) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(20)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));

    for _ in 0..MAX_KEEPALIVE_REQUESTS {
        let Some(req) = read_http_request(&mut stream) else {
            return;
        };
        let keep_alive = req.keep_alive;

        if req.path != "/mcp" {
            write_json(&mut stream, 404, &json!({ "error": "Not found. Use POST /mcp." }), false);
            return;
        }
        // Refuse requests originating from browser pages (DNS-rebinding defense).
        if req.has_origin {
            write_json(&mut stream, 403, &json!({ "error": "Browser Origin requests are forbidden." }), false);
            return;
        }
        if req.method == "OPTIONS" {
            write_status(&mut stream, 403, "Forbidden", "", &[], false);
            return;
        }
        if req.method != "POST" {
            write_status(&mut stream, 405, "Method Not Allowed", "", &[("Allow", "POST")], false);
            return;
        }

        let Some(hub) = app.try_state::<McpHub>() else {
            write_json(&mut stream, 500, &json!({ "error": "MCP hub unavailable" }), false);
            return;
        };

        let provided = req.authorization.as_deref().and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("");
        let allow_live_control = match hub.verify_auth(provided) {
            AuthCheck::Ok(live) => live,
            AuthCheck::Unauthorized => {
                write_json(&mut stream, 401, &json!({ "error": "Unauthorized: invalid Bearer token" }), false);
                return;
            }
            AuthCheck::LockedOut(secs) => {
                let retry = secs.to_string();
                let body = serde_json::to_string(&json!({
                    "error": format!("Too many invalid Bearer token attempts. Try again in {secs}s.")
                })).unwrap_or_default();
                write_status(&mut stream, 429, "Too Many Requests", &body, &[("Content-Type", "application/json"), ("Retry-After", &retry)], false);
                return;
            }
        };

        let payload: Value = match serde_json::from_slice(&req.body) {
            Ok(v) => v,
            Err(e) => {
                write_json(&mut stream, 400, &rpc_error(Value::Null, -32700, format!("Parse error: {e}")), keep_alive);
                if !keep_alive { return; }
                continue;
            }
        };

        let id = payload.get("id").cloned();
        let method = payload.get("method").and_then(Value::as_str).unwrap_or("");
        let params = payload.get("params").cloned().unwrap_or_else(|| json!({}));

        if id.is_none() || method.starts_with("notifications/") {
            write_status(&mut stream, 202, "Accepted", "", &[], keep_alive);
            if !keep_alive || !hub.is_running() { return; }
            continue;
        }
        let req_id = id.unwrap_or(Value::Null);

        let resp = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "protocolVersion": PROTOCOL_VERSION,
                    "capabilities": { "tools": {}, "resources": {}, "prompts": {} },
                    "serverInfo": { "name": "lumina-mcp", "version": env!("CARGO_PKG_VERSION") },
                    "instructions": MCP_INSTRUCTIONS
                }
            }),
            "ping" => json!({ "jsonrpc": "2.0", "id": req_id, "result": {} }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": { "tools": schema::tool_definitions(allow_live_control) }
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
                            "result": { "content": [{ "type": "text", "text": text }], "isError": false }
                        })
                    }
                    Err(err) => json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": { "content": [{ "type": "text", "text": err }], "isError": true }
                    }),
                }
            }
            "resources/list" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": { "resources": resources_prompts::resource_definitions() }
            }),
            "resources/read" => {
                let uri = params.get("uri").and_then(Value::as_str).unwrap_or("");
                match resources_prompts::read_resource(app, uri) {
                    Ok(result) => json!({ "jsonrpc": "2.0", "id": req_id, "result": result }),
                    Err((code, msg)) => rpc_error(req_id, code, msg),
                }
            }
            "prompts/list" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": { "prompts": resources_prompts::prompt_definitions() }
            }),
            "prompts/get" => {
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                match resources_prompts::get_prompt(name, &args) {
                    Ok(result) => json!({ "jsonrpc": "2.0", "id": req_id, "result": result }),
                    Err((code, msg)) => rpc_error(req_id, code, msg),
                }
            }
            _ => rpc_error(req_id, -32601, format!("Method not found: {method}")),
        };

        write_json(&mut stream, 200, &resp, keep_alive);
        if !keep_alive || !hub.is_running() {
            return;
        }
    }
}

fn rpc_error(id: Value, code: i64, message: String) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn write_json(stream: &mut TcpStream, code: u16, body: &Value, keep_alive: bool) {
    let text = serde_json::to_string(body).unwrap_or_else(|_| "{}".into());
    let reason = match code {
        200 => "OK", 400 => "Bad Request", 401 => "Unauthorized",
        403 => "Forbidden", 404 => "Not Found", _ => "Internal Server Error",
    };
    write_status(stream, code, reason, &text, &[("Content-Type", "application/json")], keep_alive);
}

fn write_status(
    stream: &mut TcpStream,
    code: u16,
    reason: &str,
    body: &str,
    extra_headers: &[(&str, &str)],
    keep_alive: bool,
) {
    let conn = if keep_alive { "keep-alive" } else { "close" };
    let mut hdr = format!("HTTP/1.1 {code} {reason}\r\n");
    for (k, v) in extra_headers {
        hdr.push_str(&format!("{k}: {v}\r\n"));
    }
    hdr.push_str(&format!("Content-Length: {}\r\nConnection: {conn}\r\n\r\n", body.len()));
    let _ = stream.write_all(hdr.as_bytes());
    if !body.is_empty() {
        let _ = stream.write_all(body.as_bytes());
    }
    let _ = stream.flush();
}
