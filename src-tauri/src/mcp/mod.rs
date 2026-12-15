mod auth;
mod http;
mod http_parse;
mod schema;
mod schema_fx;
mod schema_pkg2;
mod tools;
mod tools_extra;
mod tools_fx;
mod tools_pkg2;
mod tools_schedule;

use serde::{Deserialize, Serialize};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

use auth::{constant_time_eq, new_session_key, now_ms};
use crate::state::AppState;

const MCP_KV_KEY: &str = "mcp_config";
const MAX_CONCURRENT_CONNS: usize = 32;
const MAX_AUTH_FAILURES: u32 = 8;
const AUTH_LOCKOUT_MS: u64 = 15_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpConfig {
    #[serde(default)] pub enabled: bool,
    #[serde(default = "default_port")] pub port: u16,
    #[serde(default)] pub bearer_token: String,
    #[serde(default)] pub allow_live_control: bool,
    #[serde(default)] pub allow_lan: bool,
}

fn default_port() -> u16 { 4243 }

impl Default for McpConfig {
    fn default() -> Self {
        Self { enabled: false, port: default_port(), bearer_token: new_session_key(), allow_live_control: false, allow_lan: false }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpStatus {
    pub enabled: bool,
    pub running: bool,
    pub port: u16,
    pub url: String,
    pub lan_urls: Vec<String>,
    pub bearer_token: String,
    pub allow_live_control: bool,
    pub allow_lan: bool,
    pub prep_tool_count: usize,
    pub live_tool_count: usize,
    pub error: Option<String>,
    pub last_activity: Option<String>,
}

pub(crate) enum AuthCheck {
    Ok(bool),
    Unauthorized,
    LockedOut(u64),
}

struct RunningMcp {
    port: u16,
    allow_lan: bool,
    shutdown: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

struct HubInner {
    config: McpConfig,
    server: Option<RunningMcp>,
    error: Option<String>,
    last_activity: Option<String>,
    failed_attempts: u32,
    lockout_until_ms: u64,
}

pub struct McpHub {
    inner: Mutex<HubInner>,
}

impl Default for McpHub {
    fn default() -> Self { Self::new() }
}

static ACTIVE_CONNS: AtomicUsize = AtomicUsize::new(0);

fn loopback_url(port: u16) -> String { format!("http://{}:{port}/mcp", Ipv4Addr::LOCALHOST) }

impl McpHub {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(HubInner {
                config: McpConfig::default(), server: None, error: None,
                last_activity: None, failed_attempts: 0, lockout_until_ms: 0,
            }),
        }
    }

    pub fn init_from_state(&self, app: &AppHandle, state: &AppState) {
        let mut cfg = state.load_kv(MCP_KV_KEY).and_then(|raw| serde_json::from_str::<McpConfig>(&raw).ok()).unwrap_or_default();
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
        guard.failed_attempts = 0;
        guard.lockout_until_ms = 0;
        if !cfg.enabled {
            if let Some(mut srv) = guard.server.take() { stop_server(&mut srv); }
            guard.error = None;
            return build_status(&guard);
        }
        if guard.server.as_ref().map(|s| s.port == cfg.port && s.allow_lan == cfg.allow_lan).unwrap_or(false) {
            guard.error = None;
            return build_status(&guard);
        }
        if let Some(mut old) = guard.server.take() { stop_server(&mut old); }
        match start_listener(app.clone(), cfg.port, cfg.allow_lan) {
            Ok(srv) => { guard.server = Some(srv); guard.error = None; }
            Err(e) => { guard.error = Some(e); }
        }
        build_status(&guard)
    }

    pub fn regenerate_token(&self, app: &AppHandle, state: &AppState) -> McpStatus {
        let mut cfg = self.inner.lock().map(|g| g.config.clone()).unwrap_or_default();
        cfg.bearer_token = new_session_key();
        self.apply_config(app, state, cfg)
    }

    pub fn status(&self) -> McpStatus {
        self.inner.lock().map(|g| build_status(&g))
            .unwrap_or_else(|_| fallback_status(McpConfig::default(), Some("MCP lock poisoned".into())))
    }

    pub(crate) fn is_running(&self) -> bool {
        self.inner.lock().map(|g| g.config.enabled && g.server.is_some()).unwrap_or(false)
    }

    pub(crate) fn verify_auth(&self, provided: &str) -> AuthCheck {
        let Ok(mut g) = self.inner.lock() else { return AuthCheck::Unauthorized; };
        let now = now_ms();
        if now < g.lockout_until_ms {
            return AuthCheck::LockedOut((g.lockout_until_ms - now).div_ceil(1000));
        }
        let expected = g.config.bearer_token.as_bytes();
        if !expected.is_empty() && constant_time_eq(expected, provided.as_bytes()) {
            g.failed_attempts = 0;
            g.lockout_until_ms = 0;
            return AuthCheck::Ok(g.config.allow_live_control);
        }
        g.failed_attempts += 1;
        if g.failed_attempts >= MAX_AUTH_FAILURES {
            g.failed_attempts = 0;
            g.lockout_until_ms = now + AUTH_LOCKOUT_MS;
            return AuthCheck::LockedOut(AUTH_LOCKOUT_MS.div_ceil(1000));
        }
        AuthCheck::Unauthorized
    }

    pub(crate) fn record_activity(&self, app: &AppHandle, message: String) {
        if let Ok(mut guard) = self.inner.lock() { guard.last_activity = Some(message.clone()); }
        let _ = app.emit("mcp:activity", message);
    }
}

fn persist_config(state: &AppState, cfg: &McpConfig) {
    if let Ok(raw) = serde_json::to_string(cfg) { state.save_kv(MCP_KV_KEY, &raw); }
}

fn lan_urls_for(port: u16, allow_lan: bool) -> Vec<String> {
    if !allow_lan { return Vec::new(); }
    crate::web::detect_lan_ips().into_iter().map(|ip| format!("http://{ip}:{port}/mcp")).collect()
}

fn fallback_status(cfg: McpConfig, error: Option<String>) -> McpStatus {
    let (prep_tool_count, live_tool_count) = schema::tool_counts(cfg.allow_live_control);
    McpStatus {
        enabled: cfg.enabled, running: false, port: cfg.port, url: loopback_url(cfg.port),
        lan_urls: lan_urls_for(cfg.port, cfg.allow_lan), bearer_token: cfg.bearer_token,
        allow_live_control: cfg.allow_live_control, allow_lan: cfg.allow_lan,
        prep_tool_count, live_tool_count, error, last_activity: None,
    }
}

fn build_status(guard: &HubInner) -> McpStatus {
    let (prep_tool_count, live_tool_count) = schema::tool_counts(guard.config.allow_live_control);
    McpStatus {
        enabled: guard.config.enabled, running: guard.server.is_some(), port: guard.config.port,
        url: loopback_url(guard.config.port), lan_urls: lan_urls_for(guard.config.port, guard.config.allow_lan),
        bearer_token: guard.config.bearer_token.clone(), allow_live_control: guard.config.allow_live_control,
        allow_lan: guard.config.allow_lan, prep_tool_count, live_tool_count,
        error: guard.error.clone(), last_activity: guard.last_activity.clone(),
    }
}

fn stop_server(srv: &mut RunningMcp) {
    srv.shutdown.store(true, Ordering::SeqCst);
    let _ = TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, srv.port)), Duration::from_millis(80));
    if let Some(h) = srv.handle.take() { let _ = h.join(); }
}

fn start_listener(app: AppHandle, port: u16, allow_lan: bool) -> Result<RunningMcp, String> {
    let bind_ip = if allow_lan { Ipv4Addr::UNSPECIFIED } else { Ipv4Addr::LOCALHOST };
    let label = if allow_lan { "0.0.0.0" } else { "localhost" };
    let listener = TcpListener::bind(SocketAddr::from((bind_ip, port))).map_err(|e| format!("Cannot bind {label}:{port}: {e}"))?;
    listener.set_nonblocking(true).map_err(|e| format!("Failed configuring MCP listener: {e}"))?;
    let shutdown = Arc::new(AtomicBool::new(false));
    let sd = Arc::clone(&shutdown);
    let handle = thread::spawn(move || {
        while !sd.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _)) => {
                    if ACTIVE_CONNS.load(Ordering::Relaxed) >= MAX_CONCURRENT_CONNS {
                        drop(stream);
                        continue;
                    }
                    ACTIVE_CONNS.fetch_add(1, Ordering::Relaxed);
                    let app_c = app.clone();
                    thread::spawn(move || {
                        struct ConnGuard;
                        impl Drop for ConnGuard {
                            fn drop(&mut self) { ACTIVE_CONNS.fetch_sub(1, Ordering::Relaxed); }
                        }
                        let _guard = ConnGuard;
                        let _ = stream.set_nonblocking(false);
                        http::handle_connection(stream, &app_c);
                    });
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(35)),
                Err(_) => break,
            }
        }
    });
    Ok(RunningMcp { port, allow_lan, shutdown, handle: Some(handle) })
}

pub fn notify_activity(app: &AppHandle, msg: impl Into<String>) {
    if let Some(hub) = app.try_state::<McpHub>() { hub.record_activity(app, msg.into()); }
}

pub fn openai_tool_definitions(allow_live_control: bool) -> Vec<serde_json::Value> {
    schema::tool_definitions(allow_live_control)
        .into_iter()
        .filter_map(|t| {
            let name = t.get("name")?.as_str()?;
            let desc = t.get("description")?.as_str().unwrap_or("");
            let params = t.get("inputSchema").cloned().unwrap_or_else(|| serde_json::json!({ "type": "object", "properties": {} }));
            Some(serde_json::json!({
                "type": "function",
                "function": {
                    "name": name,
                    "description": desc,
                    "parameters": params
                }
            }))
        })
        .collect()
}

pub fn dispatch_tool_call(
    app: &AppHandle,
    name: &str,
    args: &serde_json::Value,
    allow_live_control: bool,
) -> Result<serde_json::Value, String> {
    tools::dispatch_tool(app, name, args, allow_live_control)
}
