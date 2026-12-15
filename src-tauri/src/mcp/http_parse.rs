use std::io::Read;
use std::net::TcpStream;

pub const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

pub struct ParsedReq {
    pub method: String,
    pub path: String,
    pub authorization: Option<String>,
    pub has_origin: bool,
    pub keep_alive: bool,
    pub body: Vec<u8>,
}

pub fn read_http_request(stream: &mut TcpStream) -> Option<ParsedReq> {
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
    let version = parts.next().unwrap_or("HTTP/1.1");
    let path = raw_path.split('?').next().unwrap_or(raw_path).to_string();

    let mut content_len: usize = 0;
    let mut chunked = false;
    let mut authorization = None;
    let mut has_origin = false;
    let mut conn_hdr: Option<String> = None;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            match key.as_str() {
                "content-length" => content_len = val.parse().unwrap_or(0),
                "transfer-encoding" if val.to_ascii_lowercase().contains("chunked") => chunked = true,
                "authorization" => authorization = Some(val.to_string()),
                "origin" if !val.is_empty() => has_origin = true,
                "connection" => conn_hdr = Some(val.to_ascii_lowercase()),
                _ => {}
            }
        }
    }

    let keep_alive = match conn_hdr.as_deref() {
        Some(v) if v.contains("close") => false,
        Some(v) if v.contains("keep-alive") => true,
        _ => version != "HTTP/1.0",
    };

    let body = if chunked {
        read_chunked_body(stream, &buf[header_end..])?
    } else {
        if content_len > MAX_BODY_BYTES {
            return None;
        }
        let mut raw = buf[header_end..].to_vec();
        while raw.len() < content_len {
            let n = stream.read(&mut tmp).ok()?;
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&tmp[..n]);
        }
        raw.truncate(content_len);
        raw
    };

    Some(ParsedReq {
        method,
        path,
        authorization,
        has_origin,
        keep_alive,
        body,
    })
}

fn read_chunked_body(stream: &mut TcpStream, initial: &[u8]) -> Option<Vec<u8>> {
    let mut raw = initial.to_vec();
    let mut out = Vec::new();
    let mut pos = 0usize;
    let mut tmp = [0u8; 4096];

    loop {
        let line_end = loop {
            if let Some(rel) = raw[pos..].windows(2).position(|w| w == b"\r\n") {
                break pos + rel;
            }
            if raw.len() - pos > 4096 {
                return None;
            }
            let n = stream.read(&mut tmp).ok()?;
            if n == 0 {
                return None;
            }
            raw.extend_from_slice(&tmp[..n]);
        };
        let size_str = std::str::from_utf8(&raw[pos..line_end]).ok()?.split(';').next()?.trim();
        let chunk_len = usize::from_str_radix(size_str, 16).ok()?;
        pos = line_end + 2;
        if chunk_len == 0 {
            return Some(out);
        }
        if out.len().saturating_add(chunk_len) > MAX_BODY_BYTES {
            return None;
        }
        let needed = pos + chunk_len + 2;
        while raw.len() < needed {
            let n = stream.read(&mut tmp).ok()?;
            if n == 0 {
                return None;
            }
            raw.extend_from_slice(&tmp[..n]);
        }
        out.extend_from_slice(&raw[pos..pos + chunk_len]);
        if &raw[pos + chunk_len..pos + chunk_len + 2] != b"\r\n" {
            return None;
        }
        pos = needed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::TcpListener;

    fn send_and_parse(raw: &[u8]) -> Option<ParsedReq> {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let payload = raw.to_vec();
        std::thread::spawn(move || {
            let mut client = TcpStream::connect(addr).unwrap();
            client.write_all(&payload).unwrap();
            let _ = client.shutdown(std::net::Shutdown::Write);
        });
        let (mut server, _) = listener.accept().unwrap();
        read_http_request(&mut server)
    }

    #[test]
    fn parses_chunked_and_keep_alive() {
        let raw = b"POST /mcp HTTP/1.1\r\nHost: localhost\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n";
        let req = send_and_parse(raw).unwrap();
        assert_eq!(req.method, "POST");
        assert_eq!(req.path, "/mcp");
        assert!(req.keep_alive);
        assert_eq!(req.body, b"hello world");
    }

    #[test]
    fn parses_connection_close() {
        let raw = b"POST /mcp HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Length: 2\r\n\r\n{}";
        let req = send_and_parse(raw).unwrap();
        assert!(!req.keep_alive);
        assert_eq!(req.body, b"{}");
    }
}
