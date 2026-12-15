use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

use serde_json::Value;

const CONNECT_TIMEOUT: Duration = Duration::from_millis(380);
const IO_TIMEOUT: Duration = Duration::from_millis(750);
const MAX_RESP_BYTES: usize = 2 * 1024 * 1024;

pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

fn resolve_addrs(host: &str, port: u16) -> Result<Vec<SocketAddr>, String> {
    let trimmed = host.trim();
    if trimmed.is_empty() {
        return Err("Host Luxora belum diisi".into());
    }
    if let Ok(ip) = trimmed.parse::<IpAddr>() {
        return Ok(vec![SocketAddr::new(ip, port)]);
    }
    let target = format!("{trimmed}:{port}");
    let mut addrs: Vec<SocketAddr> = target
        .to_socket_addrs()
        .map_err(|e| format!("Alamat Luxora tidak valid ({target}): {e}"))?
        .collect();
    if addrs.is_empty() {
        return Err(format!("Host Luxora tidak ditemukan ({target})"));
    }
    addrs.sort_by_key(|a| if a.is_ipv4() { 0u8 } else { 1u8 });
    Ok(addrs)
}

fn connect_any(addrs: &[SocketAddr], connect_timeout: Duration) -> Result<TcpStream, String> {
    let mut last_err = String::new();
    for addr in addrs {
        match TcpStream::connect_timeout(addr, connect_timeout) {
            Ok(s) => return Ok(s),
            Err(e) => last_err = format!("Gagal terhubung ke Luxora ({addr}): {e}"),
        }
    }
    Err(if last_err.is_empty() { "Gagal terhubung ke Luxora".into() } else { last_err })
}

fn decode_chunked(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len());
    let mut pos = 0usize;
    while pos < input.len() {
        let Some(rel_crlf) = input[pos..].windows(2).position(|w| w == b"\r\n") else { break };
        let size_line = String::from_utf8_lossy(&input[pos..pos + rel_crlf]);
        let hex_part = size_line.split(';').next().unwrap_or("").trim();
        let Ok(chunk_len) = usize::from_str_radix(hex_part, 16) else { break };
        pos += rel_crlf + 2;
        if chunk_len == 0 || pos + chunk_len > input.len() {
            break;
        }
        out.extend_from_slice(&input[pos..pos + chunk_len]);
        pos += chunk_len;
        if input.get(pos..pos + 2) == Some(b"\r\n") {
            pos += 2;
        }
    }
    out
}

pub fn http_request(
    host: &str,
    port: u16,
    method: &str,
    path: &str,
    token: Option<&str>,
    json_body: Option<&Value>,
) -> Result<(HttpResponse, u32), String> {
    http_request_timeout(host, port, method, path, token, json_body, IO_TIMEOUT)
}

pub fn http_request_timeout(
    host: &str,
    port: u16,
    method: &str,
    path: &str,
    token: Option<&str>,
    json_body: Option<&Value>,
    io_timeout: Duration,
) -> Result<(HttpResponse, u32), String> {
    http_request_timeouts(host, port, method, path, token, json_body, CONNECT_TIMEOUT, io_timeout)
}

pub fn http_request_timeouts(
    host: &str,
    port: u16,
    method: &str,
    path: &str,
    token: Option<&str>,
    json_body: Option<&Value>,
    connect_timeout: Duration,
    io_timeout: Duration,
) -> Result<(HttpResponse, u32), String> {
    let start = Instant::now();
    let addrs = resolve_addrs(host, port)?;
    let mut stream = connect_any(&addrs, connect_timeout)?;
    let _ = stream.set_read_timeout(Some(io_timeout));
    let _ = stream.set_write_timeout(Some(io_timeout));

    let body_bytes = match json_body {
        Some(v) => serde_json::to_vec(v).map_err(|e| e.to_string())?,
        None => Vec::new(),
    };

    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {host}:{port}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n",
        body_bytes.len()
    );
    if let Some(tok) = token.filter(|t| !t.trim().is_empty()) {
        req.push_str(&format!("X-Luxora-Token: {tok}\r\n"));
    }
    req.push_str("\r\n");

    stream.write_all(req.as_bytes()).map_err(|e| format!("Write error: {e}"))?;
    if !body_bytes.is_empty() {
        stream.write_all(&body_bytes).map_err(|e| format!("Body write error: {e}"))?;
    }
    stream.flush().map_err(|e| format!("Flush error: {e}"))?;

    let mut raw = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                if raw.len() + n > MAX_RESP_BYTES {
                    return Err("Respons Luxora terlalu besar".into());
                }
                raw.extend_from_slice(&chunk[..n]);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => {
                if raw.is_empty() {
                    return Err("Timeout menunggu respons Luxora".into());
                }
                break;
            }
            Err(e) => return Err(format!("Read error: {e}")),
        }
    }

    let hdr_end = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| "Respons HTTP Luxora tidak lengkap".to_string())?;
    let hdr_str = String::from_utf8_lossy(&raw[..hdr_end]);
    let status = hdr_str
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    let raw_body = &raw[hdr_end + 4..];
    let is_chunked = hdr_str
        .lines()
        .any(|l| l.to_ascii_lowercase().starts_with("transfer-encoding:") && l.to_ascii_lowercase().contains("chunked"));
    let body = if is_chunked { decode_chunked(raw_body) } else { raw_body.to_vec() };
    let latency_ms = start.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
    Ok((HttpResponse { status, body }, latency_ms))
}

fn parse_json_body(body: &[u8]) -> Result<Value, String> {
    if body.is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_slice::<Value>(body).map_err(|e| format!("Respons JSON Luxora tidak valid: {e}"))
}

pub fn http_get_json(host: &str, port: u16, path: &str) -> Result<(u16, Value, u32), String> {
    let (resp, ms) = http_request(host, port, "GET", path, None, None)?;
    let val = parse_json_body(&resp.body)?;
    Ok((resp.status, val, ms))
}

pub fn http_get_json_timeouts(
    host: &str,
    port: u16,
    path: &str,
    connect_timeout: Duration,
    io_timeout: Duration,
) -> Result<(u16, Value, u32), String> {
    let (resp, ms) = http_request_timeouts(host, port, "GET", path, None, None, connect_timeout, io_timeout)?;
    let val = parse_json_body(&resp.body)?;
    Ok((resp.status, val, ms))
}

pub fn http_post_json(
    host: &str,
    port: u16,
    path: &str,
    token: Option<&str>,
    payload: &Value,
) -> Result<(u16, Value, u32), String> {
    http_post_json_timeout(host, port, path, token, payload, IO_TIMEOUT)
}

pub fn http_post_json_timeout(
    host: &str,
    port: u16,
    path: &str,
    token: Option<&str>,
    payload: &Value,
    io_timeout: Duration,
) -> Result<(u16, Value, u32), String> {
    let (resp, ms) = http_request_timeout(host, port, "POST", path, token, Some(payload), io_timeout)?;
    let val = parse_json_body(&resp.body)?;
    Ok((resp.status, val, ms))
}
