use std::collections::{BTreeSet, HashSet};
use std::net::Ipv4Addr;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;

use super::http_client::http_get_json_timeouts;
use super::models::LuxoraDiscoveredHost;

const PROBE_CONNECT_TIMEOUT: Duration = Duration::from_millis(160);
const PROBE_IO_TIMEOUT: Duration = Duration::from_millis(280);
const LUXORA_PORTS: std::ops::RangeInclusive<u16> = 7878..=7885;
const FALLBACK_LAN_PORTS: [u16; 3] = [7879, 7880, 7881];
const MAX_SUBNETS: usize = 4;
const WORKER_THREADS: usize = 80;

fn is_ignored_iface(name: &str) -> bool {
    let l = name.trim().to_ascii_lowercase();
    l.starts_with("lo")
        || l.starts_with("utun")
        || l.starts_with("tun")
        || l.starts_with("tap")
        || l.starts_with("awdl")
        || l.starts_with("llw")
        || l.starts_with("bridge")
        || l.starts_with("docker")
        || l.starts_with("veth")
        || l.starts_with("vmnet")
        || l.starts_with("tailscale")
}

fn is_scannable_lan_ipv4(ip: Ipv4Addr) -> bool {
    if ip.is_loopback() || ip.is_unspecified() || ip.is_multicast() || ip.is_broadcast() {
        return false;
    }
    let [a, b, _, _] = ip.octets();
    // RFC1918 private LANs + link-local 169.254.x.x
    a == 10 || (a == 192 && b == 168) || (a == 172 && (16..=31).contains(&b)) || (a == 169 && b == 254)
}

#[cfg(unix)]
pub(crate) fn parse_ifconfig_ipv4s(output: &str) -> Vec<Ipv4Addr> {
    let mut ips = Vec::new();
    let mut current_ignored = false;
    for line in output.lines() {
        if !line.starts_with(char::is_whitespace) && !line.trim().is_empty() {
            let iface = line.split(':').next().and_then(|s| s.split_whitespace().next()).unwrap_or("");
            current_ignored = is_ignored_iface(iface);
            continue;
        }
        if current_ignored {
            continue;
        }
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("inet ") {
            let token = rest.split_whitespace().next().unwrap_or("");
            let raw_ip = token.split('/').next().unwrap_or("");
            if let Ok(ip) = raw_ip.parse::<Ipv4Addr>() {
                if is_scannable_lan_ipv4(ip) && !ips.contains(&ip) {
                    ips.push(ip);
                }
            }
        }
    }
    ips
}

#[cfg(windows)]
fn parse_ipconfig_ipv4s(output: &str) -> Vec<Ipv4Addr> {
    let mut ips = Vec::new();
    for line in output.lines() {
        let lower = line.to_ascii_lowercase();
        if !(lower.contains("ipv4") || lower.contains("ip address")) {
            continue;
        }
        let Some((_, rhs)) = line.rsplit_once(':') else { continue };
        let clean = rhs.trim().trim_end_matches("(Preferred)").trim();
        if let Ok(ip) = clean.parse::<Ipv4Addr>() {
            if is_scannable_lan_ipv4(ip) && !ips.contains(&ip) {
                ips.push(ip);
            }
        }
    }
    ips
}

fn collect_local_ipv4s() -> Vec<Ipv4Addr> {
    let mut ips: Vec<Ipv4Addr> = Vec::new();
    #[cfg(unix)]
    if let Ok(out) = Command::new("ifconfig").output() {
        for ip in parse_ifconfig_ipv4s(&String::from_utf8_lossy(&out.stdout)) {
            if !ips.contains(&ip) {
                ips.push(ip);
            }
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        if let Ok(out) = Command::new("ipconfig").creation_flags(CREATE_NO_WINDOW).output() {
            for ip in parse_ipconfig_ipv4s(&String::from_utf8_lossy(&out.stdout)) {
                if !ips.contains(&ip) {
                    ips.push(ip);
                }
            }
        }
    }
    for raw in crate::web::detect_lan_ips() {
        if let Ok(ip) = raw.parse::<Ipv4Addr>() {
            if is_scannable_lan_ipv4(ip) && !ips.contains(&ip) {
                ips.push(ip);
            }
        }
    }
    ips
}

pub(crate) fn probe_luxora(host: &str, port: u16, local_ips: &HashSet<String>) -> Option<LuxoraDiscoveredHost> {
    let (code, info, info_ms) =
        http_get_json_timeouts(host, port, "/api/remote/info", PROBE_CONNECT_TIMEOUT, PROBE_IO_TIMEOUT).ok()?;
    if code != 200 {
        return None;
    }
    let remote_enabled = info.get("enabled").and_then(Value::as_bool)?;
    let pin_required = info.get("pinRequired").and_then(Value::as_bool)?;
    let read_only_mode = info.get("readOnlyMode").and_then(Value::as_bool)?;
    let bridge_locked = info.get("bridgeLocked").and_then(Value::as_bool)?;

    let mut latency_ms = info_ms;
    let mut timeline_name = None;
    let mut active_cue_code = None;
    if let Ok((200, st, st_ms)) =
        http_get_json_timeouts(host, port, "/api/status", PROBE_CONNECT_TIMEOUT, PROBE_IO_TIMEOUT)
    {
        latency_ms = st_ms.min(info_ms.max(1));
        timeline_name = st.get("timeline_name").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
        active_cue_code = st.get("active_cue_code").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    }

    let is_local = host == "127.0.0.1" || host == "localhost" || local_ips.contains(host);
    Some(LuxoraDiscoveredHost {
        host: host.to_string(),
        port,
        latency_ms,
        is_local,
        remote_enabled,
        pin_required,
        read_only_mode,
        bridge_locked,
        timeline_name,
        active_cue_code,
    })
}

fn scan_targets(targets: Vec<(String, u16)>, local_ips: &HashSet<String>) -> Vec<LuxoraDiscoveredHost> {
    if targets.is_empty() {
        return Vec::new();
    }
    let worker_count = targets.len().min(WORKER_THREADS);
    let queue = Arc::new(Mutex::new(targets));
    let found = Arc::new(Mutex::new(Vec::new()));

    std::thread::scope(|scope| {
        for _ in 0..worker_count {
            let q = Arc::clone(&queue);
            let out = Arc::clone(&found);
            scope.spawn(move || loop {
                let next = q.lock().ok().and_then(|mut g| g.pop());
                let Some((host, port)) = next else { break };
                if let Some(hit) = probe_luxora(&host, port, local_ips) {
                    if let Ok(mut guard) = out.lock() {
                        guard.push(hit);
                    }
                }
            });
        }
    });

    found.lock().map(|g| g.clone()).unwrap_or_default()
}

pub fn discover_luxora_servers(hint_host: Option<&str>, hint_port: Option<u16>) -> Vec<LuxoraDiscoveredHost> {
    let local_v4 = collect_local_ipv4s();
    let local_ips: HashSet<String> = local_v4.iter().map(|ip| ip.to_string()).collect();

    let mut prefixes: Vec<[u8; 3]> = Vec::new();
    for ip in &local_v4 {
        let [a, b, c, _] = ip.octets();
        let p = [a, b, c];
        if !prefixes.contains(&p) {
            prefixes.push(p);
            if prefixes.len() >= MAX_SUBNETS {
                break;
            }
        }
    }

    let mut seen_targets: BTreeSet<(String, u16)> = BTreeSet::new();
    let mut primary_targets: Vec<(String, u16)> = Vec::new();
    let mut push_target = |host: String, port: u16| {
        if seen_targets.insert((host.clone(), port)) {
            primary_targets.push((host, port));
        }
    };

    for port in LUXORA_PORTS {
        push_target("127.0.0.1".into(), port);
    }
    if let Some(h) = hint_host.map(str::trim).filter(|h| !h.is_empty()) {
        if let Some(p) = hint_port.filter(|&p| p >= 1024) {
            push_target(h.to_string(), p);
        }
        for port in LUXORA_PORTS {
            push_target(h.to_string(), port);
        }
    }
    for [a, b, c] in &prefixes {
        for last in 1u8..=254u8 {
            push_target(format!("{a}.{b}.{c}.{last}"), 7878);
        }
    }

    let mut results = scan_targets(primary_targets, &local_ips);

    let has_lan_hit = results.iter().any(|r| !r.is_local);
    if !has_lan_hit && !prefixes.is_empty() {
        let mut fallback_targets = Vec::new();
        for [a, b, c] in &prefixes {
            for port in FALLBACK_LAN_PORTS {
                for last in 1u8..=254u8 {
                    let key = (format!("{a}.{b}.{c}.{last}"), port);
                    if seen_targets.insert(key.clone()) {
                        fallback_targets.push(key);
                    }
                }
            }
        }
        results.extend(scan_targets(fallback_targets, &local_ips));
    }

    // Deduplicate local machine's LAN IP when 127.0.0.1 is already present on the same port.
    let localhost_ports: HashSet<u16> = results
        .iter()
        .filter(|r| r.host == "127.0.0.1")
        .map(|r| r.port)
        .collect();
    results.retain(|r| r.host == "127.0.0.1" || !r.is_local || !localhost_ports.contains(&r.port));

    results.sort_by(|a, b| {
        a.is_local
            .cmp(&b.is_local)
            .then_with(|| a.latency_ms.cmp(&b.latency_ms))
            .then_with(|| a.host.cmp(&b.host))
            .then_with(|| a.port.cmp(&b.port))
    });
    results
}
