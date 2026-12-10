mod http;
mod schema;
mod tools;
mod tools_extra;

use serde::{Deserialize, Serialize};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

use crate::state::AppState;

const MCP_KV_KEY: &str = "mcp_config";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub bearer_token: String,
    #[serde(default)]
    pub allow_live_control: bool,
}

fn default_port() -> u16 {
    4243
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            port: default_port(),
            bearer_token: new_session_key(),
            allow_live_control: false,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpStatus {
    pub enabled: bool,
    pub running: bool,
    pub port: u16,
    pub url: String,
    pub bearer_token: String,
    pub allow_live_control: bool,
    pub error: Option<String>,
    pub last_activity: Option<String>,
}

struct RunningMcp {
    port: u16,
    shutdown: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

struct HubInner {
    config: McpConfig,
    server: Option<RunningMcp>,
    error: Option<String>,
    last_activity: Option<String>,
}

pub struct McpHub {
    inner: Mutex<HubInner>,
}

impl Default for McpHub {
    fn default() -> Self {
        Self::new()
    }
}

static KEY_SEQ: AtomicU64 = AtomicU64::new(1);

fn new_session_key() -> String {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    let seq = KEY_SEQ.fetch_add(1, Ordering::Relaxed);
    let a = mix64(ts ^ seq.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let b = mix64(a ^ u64::from(std::process::id()).rotate_left(21));
    format!("{a:016x}{b:016x}")
}

fn mix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn loopback_url(port: u16) -> String {
    format!("http://{}:{port}/mcp", Ipv4Addr::LOCALHOST)
}

impl McpHub {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(HubInner {
                config: McpConfig::default(),
                server: None,
                error: None,
                last_activity: None,
            }),
        }
    }

    pub fn init_from_state(&self, app: &AppHandle, state: &AppState) {
        let mut cfg = state
            .load_kv(MCP_KV_KEY)
            .and_then(|raw| serde_json::from_str::<McpConfig>(&raw).ok())
            .unwrap_or_default();
        if cfg.bearer_token.trim().is_empty() {
            cfg.bearer_token = new_session_key();
            persist_config(state, &cfg);
        }
        cfg.port = cfg.port.max(1024);
        let _ = self.apply_config(app, state, cfg);
    }

    pub fn apply_config(&self, app: &AppHandle, state: &AppState, mut cfg: McpConfig) -> McpStatus {
        cfg.port = cfg.port.max(1024);
        if cfg.bearer_token.trim().is_empty() {
            cfg.bearer_token = new_session_key();
        }
        persist_config(state, &cfg);

        let Ok(mut guard) = self.inner.lock() else {
            return fallback_status(cfg, Some("MCP lock poisoned".into()));
        };

        guard.config = cfg.clone();
        if !cfg.enabled {
            if let Some(mut srv) = guard.server.take() {
                stop_server(&mut srv);
            }
            guard.error = None;
            return build_status(&guard);
        }

        if guard.server.as_ref().map(|s| s.port == cfg.port).unwrap_or(false) {
            guard.error = None;
            return build_status(&guard);
        }
        if let Some(mut old) = guard.server.take() {
            stop_server(&mut old);
        }
        match start_listener(app.clone(), cfg.port) {
            Ok(srv) => {
                guard.server = Some(srv);
                guard.error = None;
            }
            Err(e) => {
                guard.error = Some(e);
            }
        }
        build_status(&guard)
    }

    pub fn regenerate_token(&self, app: &AppHandle, state: &AppState) -> McpStatus {
        let mut cfg = self.inner.lock().map(|g| g.config.clone()).unwrap_or_default();
        cfg.bearer_token = new_session_key();
        self.apply_config(app, state, cfg)
    }

    pub fn status(&self) -> McpStatus {
        let Ok(guard) = self.inner.lock() else {
            return fallback_status(McpConfig::default(), Some("MCP lock poisoned".into()));
        };
        build_status(&guard)
    }

    pub(crate) fn auth_snapshot(&self) -> (String, bool) {
        self.inner
            .lock()
            .map(|g| (g.config.bearer_token.clone(), g.config.allow_live_control))
            .unwrap_or_else(|_| (String::new(), false))
    }

    pub(crate) fn record_activity(&self, app: &AppHandle, message: String) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.last_activity = Some(message.clone());
        }
        let _ = app.emit("mcp:activity", message);
    }
}

fn persist_config(state: &AppState, cfg: &McpConfig) {
    if let Ok(raw) = serde_json::to_string(cfg) {
        state.save_kv(MCP_KV_KEY, &raw);
    }
}

fn fallback_status(cfg: McpConfig, error: Option<String>) -> McpStatus {
    McpStatus {
        enabled: cfg.enabled,
        running: false,
        port: cfg.port,
        url: loopback_url(cfg.port),
        bearer_token: cfg.bearer_token,
        allow_live_control: cfg.allow_live_control,
        error,
        last_activity: None,
    }
}

fn build_status(guard: &HubInner) -> McpStatus {
    McpStatus {
        enabled: guard.config.enabled,
        running: guard.server.is_some(),
        port: guard.config.port,
        url: loopback_url(guard.config.port),
        bearer_token: guard.config.bearer_token.clone(),
        allow_live_control: guard.config.allow_live_control,
        error: guard.error.clone(),
        last_activity: guard.last_activity.clone(),
    }
}

fn stop_server(srv: &mut RunningMcp) {
    srv.shutdown.store(true, Ordering::SeqCst);
    let _ = TcpStream::connect_timeout(
        &SocketAddr::from((Ipv4Addr::LOCALHOST, srv.port)),
        Duration::from_millis(80),
    );
    if let Some(h) = srv.handle.take() {
        let _ = h.join();
    }
}

fn start_listener(app: AppHandle, port: u16) -> Result<RunningMcp, String> {
    let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
        .map_err(|e| format!("Cannot bind localhost:{port}: {e}"))?;
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("Failed configuring MCP listener: {e}"))?;

    let shutdown = Arc::new(AtomicBool::new(false));
    let sd = Arc::clone(&shutdown);

    let handle = thread::spawn(move || {
        while !sd.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let app_c = app.clone();
                    thread::spawn(move || {
                        let _ = stream.set_nonblocking(false);
                        http::handle_connection(stream, &app_c);
                    });
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(35));
                }
                Err(_) => break,
            }
        }
    });

    Ok(RunningMcp { port, shutdown, handle: Some(handle) })
}

pub fn notify_activity(app: &AppHandle, msg: impl Into<String>) {
    if let Some(hub) = app.try_state::<McpHub>() {
        hub.record_activity(app, msg.into());
    }
}
