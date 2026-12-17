use std::collections::{HashMap, VecDeque};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rustls::{ServerConnection, StreamOwned};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use super::phone_cam_http::handle_tls_connection;
use super::tls::build_local_tls_bundle;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignalMsg {
    pub viewer_id: String,
    pub kind: String,
    pub payload: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneSlotInfo {
    pub slot: String,
    pub name: String,
    pub connected: bool,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneCamStatus {
    pub running: bool,
    pub http_port: u16,
    pub https_port: u16,
    pub lan_ips: Vec<String>,
    pub ca_ready: bool,
    pub error: Option<String>,
    pub slots: Vec<PhoneSlotInfo>,
}

struct PhoneSlotState {
    pin: String,
    name: String,
    width: u32,
    height: u32,
    fps: u32,
    last_seen_ms: u64,
    to_phone: VecDeque<SignalMsg>,
    to_viewers: HashMap<String, VecDeque<SignalMsg>>,
}

struct HttpsRunner {
    port: u16,
    lan_key: String,
    shutdown: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Drop for HttpsRunner {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect_timeout(
            &SocketAddr::from(([127, 0, 0, 1], self.port)),
            Duration::from_millis(80),
        );
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

struct HubInner {
    http_port: u16,
    https_port: u16,
    lan_ips: Vec<String>,
    ca_cert_pem: Option<String>,
    error: Option<String>,
    runner: Option<HttpsRunner>,
    slots: HashMap<String, PhoneSlotState>,
}

pub struct PhoneCamHub {
    inner: Mutex<HubInner>,
}

impl Default for PhoneCamHub {
    fn default() -> Self {
        Self::new()
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl PhoneCamHub {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(HubInner {
                http_port: 4242, https_port: 4244, lan_ips: Vec::new(),
                ca_cert_pem: None, error: None, runner: None, slots: HashMap::new(),
            }),
        }
    }

    pub fn ensure_started(&self, app: &AppHandle, http_port: u16, lan_ips: Vec<String>) -> PhoneCamStatus {
        let https_port = http_port.saturating_add(2);
        let lan_key = lan_ips.join(",");
        let Ok(mut g) = self.inner.lock() else { return self.status(); };
        g.http_port = http_port;
        g.https_port = https_port;
        g.lan_ips = lan_ips.clone();

        if let Some(r) = &g.runner {
            if r.port == https_port && r.lan_key == lan_key { drop(g); return self.status(); }
        }
        if let Some(old) = g.runner.take() {
            drop(old);
        }

        let cert_dir = app.path().app_data_dir().ok().map(|d| d.join("certs"));
        match build_local_tls_bundle(cert_dir.as_ref(), &lan_ips) {
            Ok(bundle) => {
                g.ca_cert_pem = Some(bundle.ca_cert_pem);
                match TcpListener::bind(("0.0.0.0", https_port)) {
                    Ok(listener) => {
                        let shutdown = Arc::new(AtomicBool::new(false));
                        let (sd, tls_cfg, app_c) = (Arc::clone(&shutdown), bundle.server_config, app.clone());
                        let handle = thread::spawn(move || {
                            while !sd.load(Ordering::SeqCst) {
                                match listener.accept() {
                                    Ok((stream, _)) => {
                                        if sd.load(Ordering::SeqCst) {
                                            break;
                                        }
                                        let (cfg, app_h) = (Arc::clone(&tls_cfg), app_c.clone());
                                        thread::spawn(move || {
                                            let _ = stream.set_read_timeout(Some(Duration::from_secs(6)));
                                            let _ = stream.set_write_timeout(Some(Duration::from_secs(6)));
                                            if let Ok(conn) = ServerConnection::new(cfg) {
                                                let mut tls_stream = StreamOwned::new(conn, stream);
                                                handle_tls_connection(&mut tls_stream, &app_h);
                                            }
                                        });
                                    }
                                    Err(_) => break,
                                }
                            }
                        });
                        g.error = None;
                        g.runner = Some(HttpsRunner { port: https_port, lan_key, shutdown, handle: Some(handle) });
                    }
                    Err(e) => g.error = Some(format!("Cannot bind HTTPS port {https_port}: {e}")),
                }
            }
            Err(e) => g.error = Some(e),
        }
        drop(g);
        self.status()
    }

    pub fn ca_cert_pem(&self) -> Option<String> {
        self.inner.lock().ok().and_then(|g| g.ca_cert_pem.clone())
    }

    pub fn status(&self) -> PhoneCamStatus {
        let now = now_ms();
        let Ok(g) = self.inner.lock() else {
            return PhoneCamStatus {
                running: false, http_port: 4242, https_port: 4244, lan_ips: vec![],
                ca_ready: false, error: Some("Lock error".into()), slots: vec![],
            };
        };
        let slots = g
            .slots
            .iter()
            .map(|(k, v)| PhoneSlotInfo {
                slot: k.clone(),
                name: v.name.clone(),
                connected: now.saturating_sub(v.last_seen_ms) < 5000,
                width: v.width,
                height: v.height,
                fps: v.fps,
            })
            .collect();
        PhoneCamStatus {
            running: g.runner.is_some(),
            http_port: g.http_port,
            https_port: g.https_port,
            lan_ips: g.lan_ips.clone(),
            ca_ready: g.ca_cert_pem.is_some(),
            error: g.error.clone(),
            slots,
        }
    }

    pub fn phone_poll(&self, slot: &str, pin: &str, name: &str, w: u32, h: u32, fps: u32) -> Result<Vec<SignalMsg>, String> {
        let Ok(mut g) = self.inner.lock() else { return Err("Lock error".into()); };
        let now = now_ms();
        let entry = g.slots.entry(slot.to_string()).or_insert_with(|| PhoneSlotState {
            pin: pin.to_string(),
            name: name.to_string(),
            width: w, height: h, fps,
            last_seen_ms: now,
            to_phone: VecDeque::new(),
            to_viewers: HashMap::new(),
        });
        if !entry.pin.is_empty() && !pin.is_empty() && entry.pin != pin && now.saturating_sub(entry.last_seen_ms) < 5000 {
            return Err("Invalid PIN".into());
        }
        entry.pin = pin.to_string();
        if !name.is_empty() { entry.name = name.to_string(); }
        if w > 0 { entry.width = w; }
        if h > 0 { entry.height = h; }
        if fps > 0 { entry.fps = fps; }
        entry.last_seen_ms = now;
        let mut msgs = Vec::new();
        while let Some(m) = entry.to_phone.pop_front() {
            msgs.push(m);
        }
        Ok(msgs)
    }

    pub fn viewer_join(&self, slot: &str, viewer_id: &str) {
        let Ok(mut g) = self.inner.lock() else { return };
        let entry = g.slots.entry(slot.to_string()).or_insert_with(|| PhoneSlotState {
            pin: String::new(), name: slot.to_string(),
            width: 0, height: 0, fps: 30, last_seen_ms: 0,
            to_phone: VecDeque::new(), to_viewers: HashMap::new(),
        });
        entry.to_viewers.entry(viewer_id.to_string()).or_default().clear();
        entry.to_phone.push_back(SignalMsg {
            viewer_id: viewer_id.to_string(),
            kind: "viewer_join".into(),
            payload: String::new(),
        });
    }

    pub fn viewer_leave(&self, slot: &str, viewer_id: &str) {
        let Ok(mut g) = self.inner.lock() else { return };
        if let Some(entry) = g.slots.get_mut(slot) {
            entry.to_viewers.remove(viewer_id);
            entry.to_phone.push_back(SignalMsg {
                viewer_id: viewer_id.to_string(),
                kind: "viewer_leave".into(),
                payload: String::new(),
            });
        }
    }

    pub fn viewer_poll(&self, slot: &str, viewer_id: &str) -> (bool, Vec<SignalMsg>) {
        let Ok(mut g) = self.inner.lock() else { return (false, vec![]); };
        let now = now_ms();
        let Some(entry) = g.slots.get_mut(slot) else { return (false, vec![]); };
        let online = now.saturating_sub(entry.last_seen_ms) < 5000;
        let mut msgs = Vec::new();
        if let Some(q) = entry.to_viewers.get_mut(viewer_id) {
            while let Some(m) = q.pop_front() {
                msgs.push(m);
            }
        }
        (online, msgs)
    }

    pub fn push_signal(&self, slot: &str, from: &str, viewer_id: &str, kind: &str, payload: &str) {
        let Ok(mut g) = self.inner.lock() else { return };
        let Some(entry) = g.slots.get_mut(slot) else { return };
        let msg = SignalMsg {
            viewer_id: viewer_id.to_string(),
            kind: kind.to_string(),
            payload: payload.to_string(),
        };
        if from == "phone" {
            let q = entry.to_viewers.entry(viewer_id.to_string()).or_default();
            if q.len() < 128 { q.push_back(msg); }
        } else if entry.to_phone.len() < 128 {
            entry.to_phone.push_back(msg);
        }
    }

    pub fn disconnect_phone(&self, slot: &str) {
        let Ok(mut g) = self.inner.lock() else { return };
        if let Some(entry) = g.slots.get_mut(slot) {
            entry.last_seen_ms = 0;
            entry.to_phone.clear();
        }
    }
}
