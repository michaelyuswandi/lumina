use super::models::{
    default_screens, sanitize_keystone, KeystoneCorners, OutputPlacement, OutputScreen,
    ProjectionSnapshot, ScreenRole, ScreenTransport,
};
use super::projection::{build_snapshot, AppState, EngineData};

fn persist_screens(state: &AppState, screens: &[OutputScreen]) {
    let Some(db) = &state.db else { return };
    // Never persist transient runtime `enabled = true` for Display/Web windows across cold restarts,
    // or `keystone_grid = true`. Keep headless NDI outputs enabled so OBS stays connected on restart.
    let to_save: Vec<OutputScreen> = screens
        .iter()
        .cloned()
        .map(|mut s| {
            if s.transport != ScreenTransport::Ndi {
                s.enabled = false;
            }
            s.keystone_grid = false;
            s
        })
        .collect();
    if let Ok(raw) = serde_json::to_string(&to_save) {
        let _ = db.save_kv("screens", &raw);
    }
}

pub(super) fn sync_legacy_screen_fields(data: &mut EngineData) {
    if let Some(main) = data.screens.iter().find(|s| s.role == ScreenRole::Main) {
        data.output_open = main.enabled;
        data.output_placement = main.placement;
        if main.display_id.is_some() {
            data.selected_display_name = main.display_id.clone();
        }
    }
    if let Some(singer) = data.screens.iter().find(|s| s.role == ScreenRole::Singer) {
        data.stage_open = singer.enabled;
        data.stage_placement = singer.placement;
        if singer.display_id.is_some() {
            data.selected_stage_display_name = singer.display_id.clone();
        }
    }
}

impl AppState {
    pub fn find_screen(&self, id: &str) -> Result<Option<OutputScreen>, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        Ok(data.screens.iter().find(|s| s.id == id).cloned())
    }

    pub fn list_screens(&self) -> Result<Vec<OutputScreen>, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        Ok(data.screens.clone())
    }

    pub fn upsert_screen(&self, mut screen: OutputScreen) -> Result<(OutputScreen, ProjectionSnapshot), String> {
        screen.font_scale_pct = screen.font_scale_pct.clamp(60, 160);
        screen.layout = screen.layout.map(super::layout_models::sanitize_layout);
        screen.keystone = sanitize_keystone(screen.keystone);
        let clean_name = screen.name.trim().to_string();
        screen.name = if clean_name.is_empty() {
            "Screen".into()
        } else {
            clean_name
        };

        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if screen.id.trim().is_empty() {
            data.next_seq += 1;
            screen.id = format!("scr-{}", data.next_seq);
        } else {
            screen.id = screen
                .id
                .trim()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            if screen.id.is_empty() {
                data.next_seq += 1;
                screen.id = format!("scr-{}", data.next_seq);
            }
        }

        if let Some(existing) = data.screens.iter_mut().find(|s| s.id == screen.id) {
            *existing = screen.clone();
        } else {
            data.screens.push(screen.clone());
        }

        sync_legacy_screen_fields(&mut data);
        persist_screens(self, &data.screens);
        Ok((screen, build_snapshot(&data)))
    }

    pub fn delete_screen(&self, screen_id: &str) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if data.screens.len() <= 1 {
            return Err("At least one screen profile is required".to_string());
        }
        let before = data.screens.len();
        data.screens.retain(|s| s.id != screen_id);
        if data.screens.len() == before {
            return Err(format!("Unknown screen id: {screen_id}"));
        }
        sync_legacy_screen_fields(&mut data);
        persist_screens(self, &data.screens);
        Ok(build_snapshot(&data))
    }

    pub fn set_screen_calibration(
        &self,
        screen_id: &str,
        keystone: Option<KeystoneCorners>,
        keystone_grid: bool,
        persist: bool,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let scr = data
            .screens
            .iter_mut()
            .find(|s| s.id == screen_id)
            .ok_or_else(|| format!("Unknown screen id: {screen_id}"))?;
        scr.keystone = sanitize_keystone(keystone);
        scr.keystone_grid = keystone_grid;
        if persist {
            persist_screens(self, &data.screens);
        }
        Ok(build_snapshot(&data))
    }

    pub fn set_screen_enabled(
        &self,
        screen_id: &str,
        enabled: bool,
        resolved_display: Option<String>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let scr = data
            .screens
            .iter_mut()
            .find(|s| s.id == screen_id)
            .ok_or_else(|| format!("Unknown screen id: {screen_id}"))?;
        scr.enabled = enabled;
        if let Some(disp) = resolved_display {
            scr.display_id = Some(disp);
        }
        sync_legacy_screen_fields(&mut data);
        persist_screens(self, &data.screens);
        Ok(build_snapshot(&data))
    }

    pub fn update_legacy_role_display(
        &self,
        role: ScreenRole,
        enabled: Option<bool>,
        display_id: Option<String>,
        placement: Option<OutputPlacement>,
    ) -> Result<(Option<OutputScreen>, ProjectionSnapshot), String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let updated = if let Some(scr) = data.screens.iter_mut().find(|s| s.role == role) {
            if let Some(en) = enabled {
                scr.enabled = en;
            }
            if display_id.is_some() {
                scr.display_id = display_id;
            }
            if let Some(pl) = placement {
                scr.placement = pl;
            }
            Some(scr.clone())
        } else {
            None
        };
        sync_legacy_screen_fields(&mut data);
        persist_screens(self, &data.screens);
        Ok((updated, build_snapshot(&data)))
    }

    pub fn set_web_port(&self, port: u16) -> Result<ProjectionSnapshot, String> {
        let clamped = port.max(1024);
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.web_port = clamped;
        data.web_server.port = clamped;
        if let Some(db) = &self.db {
            let _ = db.save_kv("web_port", &clamped.to_string());
        }
        Ok(build_snapshot(&data))
    }

    pub fn set_web_server_status(&self, status: super::models::WebServerStatus) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.web_server = status;
        Ok(build_snapshot(&data))
    }

    pub fn reset_screens_to_default(&self) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.screens = default_screens(data.output_placement, data.stage_placement);
        sync_legacy_screen_fields(&mut data);
        persist_screens(self, &data.screens);
        Ok(build_snapshot(&data))
    }

    pub fn set_live_safety_prefs(
        &self,
        blackout_mutes_audio: Option<bool>,
        audio_fade_ms: Option<u32>,
        override_fade_ms: Option<u32>,
        clear_text_fade_ms: Option<u32>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(mute) = blackout_mutes_audio {
            data.blackout_mutes_audio = mute;
            if let Some(db) = &self.db {
                let _ = db.save_kv("blackout_mutes_audio", if mute { "1" } else { "0" });
            }
        }
        if let Some(ms) = audio_fade_ms {
            let clamped = ms.clamp(300, 5000);
            data.audio_fade_ms = clamped;
            if let Some(db) = &self.db {
                let _ = db.save_kv("audio_fade_ms", &clamped.to_string());
            }
        }
        if let Some(ms) = override_fade_ms {
            let clamped = ms.clamp(0, 3000);
            data.override_fade_ms = clamped;
            if let Some(db) = &self.db {
                let _ = db.save_kv("override_fade_ms", &clamped.to_string());
            }
        }
        if let Some(ms) = clear_text_fade_ms {
            let clamped = ms.clamp(0, 2000);
            data.clear_text_fade_ms = clamped;
            if let Some(db) = &self.db {
                let _ = db.save_kv("clear_text_fade_ms", &clamped.to_string());
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn set_output_placement(&self, placement: OutputPlacement) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.output_placement = placement;
        if let Some(m) = data.screens.iter_mut().find(|s| s.role == ScreenRole::Main) {
            m.placement = placement;
        }
        if let Some(db) = &self.db {
            if let Ok(raw) = serde_json::to_string(&placement) {
                let _ = db.save_kv("output_placement", &raw);
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn set_auto_open_output_on_live(&self, enabled: bool) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.auto_open_output_on_live = enabled;
        if let Some(db) = &self.db {
            let _ = db.save_kv("auto_open_output_on_live", if enabled { "1" } else { "0" });
        }
        Ok(build_snapshot(&data))
    }
}
