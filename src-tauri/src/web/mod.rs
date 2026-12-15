pub mod browser_out;
mod html_serve;
mod http;
pub mod phone_cam;
mod phone_cam_http;
mod phone_cam_page;
mod remote;
mod remote_search;
mod remote_upload;
mod tls;

use std::io::Write;
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use tauri::{AppHandle, Manager};

use crate::state::{AppState, LiveProjectionUpdate, ProjectionSnapshot, WebServerStatus};

struct RunningServer {
    port: u16,
    shutdown: Arc<AtomicBool>,
    clients: Arc<Mutex<Vec<(u64, mpsc::Sender<String>)>>>,
    handle: Option<JoinHandle<()>>,
}

pub struct WebServerHub {
    inner: Mutex<Option<RunningServer>>,
}

impl Default for WebServerHub {
    fn default() -> Self {
        Self::new()
    }
}

impl WebServerHub {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(None),
        }
    }

    pub fn ensure_started_forced(&self, app: &AppHandle, state: &AppState) -> WebServerStatus {
        let port = state.live_update().map(|s| s.web_server.port.max(1024)).unwrap_or(4242);
        let mut guard = match self.inner.lock() {
            Ok(g) => g,
            Err(_) => return WebServerStatus::default(),
        };
        if let Some(srv) = guard.as_ref() {
            if srv.port == port {
                let count = srv.clients.lock().map(|c| c.len()).unwrap_or(0);
                let status = WebServerStatus {
                    running: true, port, lan_ips: detect_lan_ips(), active_clients: count, error: None,
                };
                let _ = state.set_web_server_status(status.clone());
                return status;
            }
        }
        if let Some(mut old) = guard.take() { stop_server(&mut old); }
        match start_listener(app.clone(), port) {
            Ok(srv) => {
                *guard = Some(srv);
                let status = WebServerStatus {
                    running: true, port, lan_ips: detect_lan_ips(), active_clients: 0, error: None,
                };
                let _ = state.set_web_server_status(status.clone());
                status
            }
            Err(err) => WebServerStatus {
                running: false, port, lan_ips: detect_lan_ips(), active_clients: 0, error: Some(err),
            },
        }
    }

    pub fn sync_for_state(&self, app: &AppHandle, state: &AppState) -> WebServerStatus {
        let Ok(snap) = state.live_update() else {
            return WebServerStatus::default();
        };
        let (has_live_input, has_phone_cam) = state
            .snapshot()
            .map(|s| {
                let live = s.media.iter().any(|m| m.kind == crate::state::MediaKind::LiveInput);
                let phone = s.media.iter().any(|m| {
                    m.kind == crate::state::MediaKind::LiveInput && m.path.starts_with("live://phone/")
                });
                (live, phone)
            })
            .unwrap_or((false, false));
        let need_running = has_live_input
            || state.remote_config().enabled
            || snap
                .screens
                .iter()
                .any(|s| s.enabled && s.transport == crate::state::ScreenTransport::Web);
        let port = snap.web_server.port.max(1024);

        let mut guard = match self.inner.lock() {
            Ok(g) => g,
            Err(_) => return WebServerStatus::default(),
        };

        if !need_running {
            if let Some(mut srv) = guard.take() {
                stop_server(&mut srv);
            }
            let status = WebServerStatus {
                running: false,
                port,
                lan_ips: detect_lan_ips(),
                active_clients: 0,
                error: None,
            };
            let _ = state.set_web_server_status(status.clone());
            return status;
        }

        let lan_ips = detect_lan_ips();
        if has_phone_cam {
            if let Some(ph) = app.try_state::<phone_cam::PhoneCamHub>() {
                ph.ensure_started(app, port, lan_ips.clone());
            }
        }

        if let Some(srv) = guard.as_ref() {
            if srv.port == port {
                let count = srv.clients.lock().map(|c| c.len()).unwrap_or(0);
                let status = WebServerStatus {
                    running: true,
                    port,
                    lan_ips,
                    active_clients: count,
                    error: None,
                };
                let _ = state.set_web_server_status(status.clone());
                return status;
            }
        }

        if let Some(mut old) = guard.take() {
            stop_server(&mut old);
        }

        match start_listener(app.clone(), port) {
            Ok(srv) => {
                *guard = Some(srv);
                let status = WebServerStatus {
                    running: true,
                    port,
                    lan_ips,
                    active_clients: 0,
                    error: None,
                };
                let _ = state.set_web_server_status(status.clone());
                status
            }
            Err(err) => {
                let status = WebServerStatus {
                    running: false,
                    port,
                    lan_ips,
                    active_clients: 0,
                    error: Some(err),
                };
                let _ = state.set_web_server_status(status.clone());
                status
            }
        }
    }

    pub fn broadcast_snapshot(&self, snap: &ProjectionSnapshot) {
        let Ok(guard) = self.inner.lock() else { return };
        let Some(srv) = guard.as_ref() else { return };
        let Ok(json) = serde_json::to_string(snap) else { return };
        let frame = format!("event: projection\ndata: {json}\n\n");
        let Ok(mut clients) = srv.clients.lock() else { return };
        clients.retain(|(_, tx)| tx.send(frame.clone()).is_ok());
    }

    pub fn broadcast_live(&self, live: &LiveProjectionUpdate) {
        let Ok(guard) = self.inner.lock() else { return };
        let Some(srv) = guard.as_ref() else { return };
        let Ok(json) = serde_json::to_string(live) else { return };
        let frame = format!("event: live\ndata: {json}\n\n");
        let Ok(mut clients) = srv.clients.lock() else { return };
        clients.retain(|(_, tx)| tx.send(frame.clone()).is_ok());
    }
}

fn stop_server(srv: &mut RunningServer) {
    srv.shutdown.store(true, Ordering::SeqCst);
    if let Ok(mut clients) = srv.clients.lock() {
        clients.clear();
    }
    // Wake the blocking accept loop on localhost so it exits immediately.
    let _ = TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], srv.port)),
        Duration::from_millis(80),
    );
    if let Some(handle) = srv.handle.take() {
        let _ = handle.join();
    }
}

fn start_listener(app: AppHandle, port: u16) -> Result<RunningServer, String> {
    let listener = TcpListener::bind(("0.0.0.0", port))
        .map_err(|e| format!("Cannot bind LAN port {port}: {e}"))?;
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("Failed configuring listener: {e}"))?;

    const MAX_ACTIVE_CONNECTIONS: usize = 64;
    let shutdown = Arc::new(AtomicBool::new(false));
    let clients: Arc<Mutex<Vec<(u64, mpsc::Sender<String>)>>> = Arc::new(Mutex::new(Vec::new()));
    let active_conns = Arc::new(AtomicUsize::new(0));
    let sd = Arc::clone(&shutdown);
    let cl = Arc::clone(&clients);

    let handle = thread::spawn(move || {
        while !sd.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    if active_conns.load(Ordering::Relaxed) >= MAX_ACTIVE_CONNECTIONS {
                        let _ = stream.write_all(b"HTTP/1.1 503 Service Unavailable\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
                        continue;
                    }
                    active_conns.fetch_add(1, Ordering::Relaxed);
                    let conns_c = Arc::clone(&active_conns);
                    let app_c = app.clone();
                    let cl_c = Arc::clone(&cl);
                    let sd_c = Arc::clone(&sd);
                    thread::spawn(move || {
                        struct ConnGuard(Arc<AtomicUsize>);
                        impl Drop for ConnGuard {
                            fn drop(&mut self) { self.0.fetch_sub(1, Ordering::Relaxed); }
                        }
                        let _guard = ConnGuard(conns_c);
                        let _ = stream.set_nonblocking(false);
                        http::handle_connection(stream, &app_c, &cl_c, &sd_c);
                    });
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(40));
                }
                Err(_) => break,
            }
        }
    });

    Ok(RunningServer {
        port,
        shutdown,
        clients,
        handle: Some(handle),
    })
}

pub fn detect_lan_ips() -> Vec<String> {
    let mut ips = Vec::new();
    for probe in ["192.168.1.1:80", "10.0.0.1:80", "172.16.0.1:80", "8.8.8.8:80"] {
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
            if sock.connect(probe).is_ok() {
                if let Ok(addr) = sock.local_addr() {
                    let ip = addr.ip().to_string();
                    if !ip.starts_with("127.") && ip != "0.0.0.0" && !ips.contains(&ip) {
                        ips.push(ip);
                    }
                }
            }
        }
    }
    if ips.is_empty() {
        ips.push("127.0.0.1".into());
    }
    ips
}

pub fn refresh_clients(app: &AppHandle) {
    if let (Some(state), Some(hub)) = (app.try_state::<AppState>(), app.try_state::<WebServerHub>())
    {
        let status = hub.sync_for_state(app, &state);
        if let Ok(mut live) = state.live_update() {
            live.web_server = status;
            crate::commands::broadcast_live_update(app, &live);
        }
    }
}
