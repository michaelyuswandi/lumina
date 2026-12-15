use std::collections::HashSet;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener};

#[cfg(unix)]
use super::discovery::parse_ifconfig_ipv4s;
use super::discovery::probe_luxora;

#[test]
fn probes_mock_luxora_server_and_rejects_non_luxora() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = std::thread::spawn(move || {
        for _ in 0..2 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 1024];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let body = if req.contains("/api/remote/info") {
                r#"{"enabled":true,"pinRequired":true,"readOnlyMode":false,"bridgeLocked":false}"#
            } else {
                r#"{"active_cue_code":"C1","timeline_name":"Ibadah Raya"}"#
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let local = HashSet::new();
    let hit = probe_luxora("127.0.0.1", port, &local).expect("should detect mock Luxora");
    assert_eq!(hit.host, "127.0.0.1");
    assert_eq!(hit.port, port);
    assert!(hit.is_local);
    assert!(hit.remote_enabled);
    assert!(hit.pin_required);
    assert_eq!(hit.timeline_name.as_deref(), Some("Ibadah Raya"));
    assert_eq!(hit.active_cue_code.as_deref(), Some("C1"));
    handle.join().unwrap();
}

#[test]
fn rejects_non_luxora_json_response() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 512];
        let _ = stream.read(&mut buf);
        let body = r#"{"status":"ok"}"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let _ = stream.write_all(resp.as_bytes());
    });

    let local = HashSet::new();
    assert!(probe_luxora("127.0.0.1", port, &local).is_none());
    handle.join().unwrap();
}

#[cfg(unix)]
#[test]
fn parses_macos_ifconfig_skipping_virtual_ifaces() {
    let sample = "\
lo0: flags=8049<UP,LOOPBACK,RUNNING,MULTICAST> mtu 16384
\tinet 127.0.0.1 netmask 0xff000000
en0: flags=8863<UP,BROADCAST,SMART,RUNNING,SIMPLEX,MULTICAST> mtu 1500
\tinet 192.168.50.22 netmask 0xffffff00 broadcast 192.168.50.255
utun4: flags=8051<UP,POINTOPOINT,RUNNING,MULTICAST> mtu 1500
\tinet 10.8.0.2 --> 10.8.0.1 netmask 0xffffffff
";
    let ips = parse_ifconfig_ipv4s(sample);
    assert_eq!(ips, vec![Ipv4Addr::new(192, 168, 50, 22)]);
}
