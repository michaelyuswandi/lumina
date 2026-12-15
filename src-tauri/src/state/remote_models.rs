use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RemoteRole {
    Clicker,
    Assistant,
    Full,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteConfig {
    pub enabled: bool,
    pub live_locked: bool,
    pub clicker_pin: String,
    pub assistant_pin: String,
    pub full_pin: String,
    #[serde(default = "default_true")]
    pub allow_props_control: bool,
}

impl Default for RemoteConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            live_locked: false,
            clicker_pin: "1122".into(),
            assistant_pin: "3344".into(),
            full_pin: "7788".into(),
            allow_props_control: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteSessionInfo {
    pub id: String,
    pub device_name: String,
    pub role: RemoteRole,
    pub connected_at_ms: u64,
    pub last_seen_ms: u64,
}

#[derive(Debug, Clone)]
pub struct RemoteSession {
    pub token: String,
    pub info: RemoteSessionInfo,
}
