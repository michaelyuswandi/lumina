use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::time::{SystemTime, UNIX_EPOCH};

use super::models::ProjectionSnapshot;
use super::projection::{build_snapshot, AppState};
use super::remote_models::{RemoteConfig, RemoteRole, RemoteSession, RemoteSessionInfo};

const MAX_FAILED_PINS: u32 = 5;
const LOCKOUT_MS: u64 = 15_000;
const SESSION_IDLE_TTL_MS: u64 = 24 * 60 * 60 * 1000;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn gen_token(seq: u64) -> String {
    #[cfg(unix)]
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        use std::io::Read;
        let mut buf = [0u8; 16];
        if f.read_exact(&mut buf).is_ok() {
            let hex: String = buf.iter().map(|b| format!("{b:02x}")).collect();
            return format!("rem-{hex}");
        }
    }
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1);
    let mut h1 = RandomState::new().build_hasher();
    h1.write_u64(ts ^ seq);
    let mut h2 = RandomState::new().build_hasher();
    h2.write_u64(h1.finish() ^ u64::from(std::process::id()));
    format!("rem-{:016x}{:016x}", mix64(h1.finish()), mix64(h2.finish()))
}

fn mix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    let (ab, bb) = (a.as_bytes(), b.as_bytes());
    let mut diff = ab.len() ^ bb.len();
    for i in 0..ab.len().min(bb.len()) {
        diff |= usize::from(ab[i] ^ bb[i]);
    }
    diff == 0
}

fn validate_pin(raw: &str, label: &str) -> Result<String, String> {
    let clean: String = raw.trim().chars().filter(|c| c.is_ascii_alphanumeric()).take(8).collect();
    if clean.len() < 4 {
        return Err(format!("{label} PIN harus 4–8 karakter (huruf/angka)."));
    }
    Ok(clean)
}

impl AppState {
    pub fn remote_config(&self) -> RemoteConfig {
        self.inner.read().map(|d| d.remote_config.clone()).unwrap_or_default()
    }

    pub fn update_remote_config(&self, mut cfg: RemoteConfig) -> Result<ProjectionSnapshot, String> {
        cfg.clicker_pin = validate_pin(&cfg.clicker_pin, "Clicker")?;
        cfg.assistant_pin = validate_pin(&cfg.assistant_pin, "Assistant")?;
        cfg.full_pin = validate_pin(&cfg.full_pin, "Full")?;
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let prev = data.remote_config.clone();
        if !cfg.enabled {
            data.remote_sessions.clear();
        } else {
            // Revoke active sessions whose role PIN was rotated.
            let drop_clicker = prev.clicker_pin != cfg.clicker_pin;
            let drop_asst = prev.assistant_pin != cfg.assistant_pin;
            let drop_full = prev.full_pin != cfg.full_pin;
            data.remote_sessions.retain(|s| match s.info.role {
                RemoteRole::Clicker => !drop_clicker,
                RemoteRole::Assistant => !drop_asst,
                RemoteRole::Full => !drop_full,
            });
        }
        data.remote_rate_limits.clear();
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
        self.authenticate_remote_from(pin, device_name, "default")
    }

    pub fn authenticate_remote_from(
        &self,
        pin: &str,
        device_name: &str,
        client_key: &str,
    ) -> Result<(String, RemoteSessionInfo), String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if !data.remote_config.enabled {
            return Err("Remote control is disabled by the operator".into());
        }
        let now = now_ms();
        // Prune expired idle sessions and expired lockouts opportunistically.
        data.remote_sessions.retain(|s| now.saturating_sub(s.info.last_seen_ms) < SESSION_IDLE_TTL_MS);
        data.remote_rate_limits.retain(|_, (fails, until)| *fails > 0 || *until > now);

        let key = if client_key.trim().is_empty() { "default" } else { client_key.trim() };
        if let Some(&(_, until)) = data.remote_rate_limits.get(key) {
            if now < until {
                let secs = (until - now).div_ceil(1000);
                return Err(format!("Too many invalid PIN attempts. Try again in {secs}s."));
            }
        }

        let trimmed = pin.trim();
        let role = if !data.remote_config.full_pin.is_empty() && constant_time_eq(trimmed, &data.remote_config.full_pin) {
            RemoteRole::Full
        } else if !data.remote_config.assistant_pin.is_empty() && constant_time_eq(trimmed, &data.remote_config.assistant_pin) {
            RemoteRole::Assistant
        } else if !data.remote_config.clicker_pin.is_empty() && constant_time_eq(trimmed, &data.remote_config.clicker_pin) {
            RemoteRole::Clicker
        } else {
            let entry = data.remote_rate_limits.entry(key.to_string()).or_insert((0, 0));
            entry.0 += 1;
            if entry.0 >= MAX_FAILED_PINS {
                entry.0 = 0;
                entry.1 = now.saturating_add(LOCKOUT_MS);
                return Err("Too many invalid PIN attempts. Locked for 15s.".into());
            }
            return Err("Invalid PIN".into());
        };

        data.remote_rate_limits.remove(key);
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
        let now = now_ms();
        let locked = data.remote_config.live_locked;
        let sess = data.remote_sessions.iter_mut().find(|s| constant_time_eq(&s.token, token))?;
        if now.saturating_sub(sess.info.last_seen_ms) >= SESSION_IDLE_TTL_MS {
            return None;
        }
        sess.info.last_seen_ms = now;
        Some((sess.info.role, locked, true))
    }

    pub fn get_remote_session_info(&self, token: &str) -> Option<(RemoteSessionInfo, bool)> {
        let mut data = self.inner.write().ok()?;
        if !data.remote_config.enabled {
            return None;
        }
        let now = now_ms();
        let locked = data.remote_config.live_locked;
        let sess = data.remote_sessions.iter_mut().find(|s| constant_time_eq(&s.token, token))?;
        if now.saturating_sub(sess.info.last_seen_ms) >= SESSION_IDLE_TTL_MS {
            return None;
        }
        sess.info.last_seen_ms = now;
        Some((sess.info.clone(), locked))
    }

    pub fn kick_remote_session(&self, session_id: &str) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.remote_sessions.retain(|s| s.info.id != session_id);
        Ok(build_snapshot(&data))
    }

    pub fn is_live_item_id(&self, item_id: &str) -> bool {
        self.inner.read().ok().and_then(|d| d.live_item_id.as_deref().map(|id| id == item_id)).unwrap_or(false)
    }

    pub fn find_schedule_entry_item_id(&self, entry_id: &str) -> Option<String> {
        self.inner.read().ok()?.schedule.iter().find(|e| e.entry_id == entry_id).map(|e| e.item_id.clone())
    }

    pub fn search_bible_verses(&self, query: &str, version: Option<&str>) -> Result<Vec<crate::bible::books::BibleVerse>, String> {
        let Some(db) = &self.db else { return Ok(vec![]); };
        db.search_bible(query, version, None, None, None, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_auth_roles_kick_rotation_and_per_ip_lockout_work() {
        let state = AppState::new(None);
        assert!(state.authenticate_remote("1122", "iPad").is_err());

        let mut cfg = RemoteConfig::default();
        cfg.enabled = true;
        cfg.clicker_pin = "12".into();
        assert!(state.update_remote_config(cfg.clone()).is_err());

        cfg.clicker_pin = "1122".into();
        state.update_remote_config(cfg.clone()).unwrap();

        let (tok_c, info_c) = state.authenticate_remote_from("1122", "Mimbar", "192.168.1.10").unwrap();
        assert_eq!(info_c.role, RemoteRole::Clicker);
        assert_eq!(state.validate_remote_token(&tok_c), Some((RemoteRole::Clicker, false, true)));
        assert!(tok_c.starts_with("rem-") && tok_c.len() >= 36);

        let (tok_a, info_a) = state.authenticate_remote_from("3344", "Op 2", "192.168.1.11").unwrap();
        assert_eq!(info_a.role, RemoteRole::Assistant);

        // Rotating clicker PIN revokes clicker session but keeps assistant session alive.
        cfg.clicker_pin = "5566".into();
        state.update_remote_config(cfg).unwrap();
        assert!(state.validate_remote_token(&tok_c).is_none());
        assert!(state.validate_remote_token(&tok_a).is_some());

        state.kick_remote_session(&info_a.id).unwrap();
        assert!(state.validate_remote_token(&tok_a).is_none());

        // Per-IP lockout must not lock out another IP.
        for _ in 0..4 {
            assert_eq!(state.authenticate_remote_from("0000", "Bad", "192.168.1.99").unwrap_err(), "Invalid PIN");
        }
        assert!(state.authenticate_remote_from("0000", "Bad", "192.168.1.99").unwrap_err().contains("Locked"));
        assert!(state.authenticate_remote_from("5566", "Mimbar", "192.168.1.99").unwrap_err().contains("Try again"));
        assert!(state.authenticate_remote_from("5566", "Mimbar", "192.168.1.10").is_ok());
    }
}
