use tauri::{AppHandle, State};

use crate::mcp::{McpConfig, McpHub, McpStatus};
use crate::state::AppState;

#[tauri::command]
pub fn get_mcp_status(hub: State<'_, McpHub>) -> McpStatus {
    hub.status()
}

#[tauri::command]
pub fn update_mcp_config(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, McpHub>,
    enabled: bool,
    port: u16,
    allow_live_control: bool,
    allow_lan: Option<bool>,
) -> McpStatus {
    let cur = hub.status();
    let cfg = McpConfig {
        enabled,
        port,
        bearer_token: cur.bearer_token,
        allow_live_control,
        allow_lan: allow_lan.unwrap_or(cur.allow_lan),
    };
    hub.apply_config(&app, &state, cfg)
}

#[tauri::command]
pub fn regenerate_mcp_token(
    app: AppHandle,
    state: State<'_, AppState>,
    hub: State<'_, McpHub>,
) -> McpStatus {
    hub.regenerate_token(&app, &state)
}
