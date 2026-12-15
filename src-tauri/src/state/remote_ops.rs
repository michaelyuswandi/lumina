use std::time::{SystemTime, UNIX_EPOCH};

use super::models::ProjectionSnapshot;
use super::projection::{build_snapshot, AppState};
use super::remote_models::{RemoteConfig, RemoteRole, RemoteSession, RemoteSessionInfo};

const MAX_FAILED_PINS: u32 = 5;
const LOCKOUT_MS: u64 = 15_000;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn gen_token(seq: u64) -> String {
    let t = now_ms();
    format!("rem-{:x}-{:x}-{}", t, seq, std::process::id())
}

impl AppState {
    pub fn remote_config(&self) -> RemoteConfig {
        self.inner
            .read()
            .map(|d| d.remote_config.clone())
            .unwrap_or_default()
    }

    pub fn update_remote_config(&self, mut cfg: RemoteConfig) -> Result<ProjectionSnapshot, String> {
        cfg.clicker_pin = sanitize_pin(&cfg.clicker_pin, "1122");
        cfg.assistant_pin = sanitize_pin(&cfg.assistant_pin, "3344");
        cfg.full_pin = sanitize_pin(&cfg.full_pin, "7788");
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if !cfg.enabled {
            data.remote_sessions.clear();
        }
        data.remote_failed_attempts = 0;
        data.remote_lockout_until_ms = 0;
        data.remote_config = cfg.clone();
        if let Some(db) = &self.db {
            if let Ok(raw) = serde_json::to_string(&cfg) {
                let _ = db.save_kv("remote_config", &raw);
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn authenticate_remote(
        &self,
        pin: &str,
        device_name: &str,
    ) -> Result<(String, RemoteSessionInfo), String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if !data.remote_config.enabled {
            return Err("Remote control is disabled by the operator".into());
        }
        let now = now_ms();
        if now < data.remote_lockout_until_ms {
            let secs = (data.remote_lockout_until_ms - now).div_ceil(1000);
            return Err(format!("Too many invalid PIN attempts. Try again in {secs}s."));
        }
        let trimmed = pin.trim();
        let role = if !data.remote_config.full_pin.is_empty() && trimmed == data.remote_config.full_pin {
            RemoteRole::Full
        } else if !data.remote_config.assistant_pin.is_empty()
            && trimmed == data.remote_config.assistant_pin
        {
            RemoteRole::Assistant
        } else if !data.remote_config.clicker_pin.is_empty()
            && trimmed == data.remote_config.clicker_pin
        {
            RemoteRole::Clicker
        } else {
            data.remote_failed_attempts += 1;
            if data.remote_failed_attempts >= MAX_FAILED_PINS {
                data.remote_lockout_until_ms = now.saturating_add(LOCKOUT_MS);
                data.remote_failed_attempts = 0;
                return Err("Too many invalid PIN attempts. Locked for 15s.".into());
            }
            return Err("Invalid PIN".into());
        };

        data.remote_failed_attempts = 0;
        data.remote_lockout_until_ms = 0;
        data.next_seq += 1;
        let id = format!("rsess-{}", data.next_seq);
        let token = gen_token(data.next_seq);
        let clean_name = device_name.trim();
        let info = RemoteSessionInfo {
            id,
            device_name: if clean_name.is_empty() {
                "Remote Device".into()
            } else {
                clean_name.chars().take(36).collect()
            },
            role,
            connected_at_ms: now,
            last_seen_ms: now,
        };
        data.remote_sessions.push(RemoteSession {
            token: token.clone(),
            info: info.clone(),
        });
        Ok((token, info))
    }

    pub fn validate_remote_token(&self, token: &str) -> Option<(RemoteRole, bool, bool)> {
        let mut data = self.inner.write().ok()?;
        if !data.remote_config.enabled {
            return None;
        }
        let locked = data.remote_config.live_locked;
        let sess = data.remote_sessions.iter_mut().find(|s| s.token == token)?;
        sess.info.last_seen_ms = now_ms();
        Some((sess.info.role, locked, true))
    }

    pub fn kick_remote_session(&self, session_id: &str) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.remote_sessions.retain(|s| s.info.id != session_id);
        Ok(build_snapshot(&data))
    }

    pub fn is_live_item_id(&self, item_id: &str) -> bool {
        self.inner
            .read()
            .ok()
            .and_then(|d| d.live_item_id.as_deref().map(|id| id == item_id))
            .unwrap_or(false)
    }

    pub fn find_schedule_entry_item_id(&self, entry_id: &str) -> Option<String> {
        self.inner
            .read()
            .ok()?
            .schedule
            .iter()
            .find(|e| e.entry_id == entry_id)
            .map(|e| e.item_id.clone())
    }

    pub fn search_bible_verses(
        &self,
        query: &str,
        version: Option<&str>,
    ) -> Result<Vec<crate::bible::books::BibleVerse>, String> {
        let Some(db) = &self.db else {
            return Ok(vec![]);
        };
        db.search_bible(query, version, None, None, None, None)
    }
}

fn sanitize_pin(raw: &str, fallback: &str) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_alphanumeric()).take(8).collect();
    if digits.len() < 4 {
        fallback.to_string()
    } else {
        digits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_auth_roles_kick_and_rate_limit_work() {
        let state = AppState::new(None);
        assert!(state.authenticate_remote("1122", "iPad").is_err());

        let mut cfg = RemoteConfig::default();
        cfg.enabled = true;
        state.update_remote_config(cfg).unwrap();

        let (tok_c, info_c) = state.authenticate_remote("1122", "Mimbar").unwrap();
        assert_eq!(info_c.role, RemoteRole::Clicker);
        assert_eq!(state.validate_remote_token(&tok_c), Some((RemoteRole::Clicker, false, true)));

        let (_tok_a, info_a) = state.authenticate_remote("3344", "Op 2").unwrap();
        assert_eq!(info_a.role, RemoteRole::Assistant);

        let (_tok_f, info_f) = state.authenticate_remote("7788", "Lead").unwrap();
        assert_eq!(info_f.role, RemoteRole::Full);

        state.kick_remote_session(&info_c.id).unwrap();
        assert!(state.validate_remote_token(&tok_c).is_none());

        for _ in 0..4 {
            assert_eq!(state.authenticate_remote("0000", "Bad").unwrap_err(), "Invalid PIN");
        }
        let locked_err = state.authenticate_remote("0000", "Bad").unwrap_err();
        assert!(locked_err.contains("Locked"));
        assert!(state.authenticate_remote("1122", "Mimbar").unwrap_err().contains("Try again"));
    }
}
