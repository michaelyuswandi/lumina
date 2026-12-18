use std::time::{SystemTime, UNIX_EPOCH};

use super::models::ProjectionSnapshot;
use super::projection::{build_snapshot, AppState, EngineData};
use super::prop_models::{ActivePropState, PropItem, PropRouting};

pub fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub(super) fn persist_props(state: &AppState, props: &[PropItem]) {
    if let Some(db) = &state.db {
        let _ = db.save_props(props);
    }
}

pub(super) fn apply_toggle_prop(
    data: &mut EngineData,
    prop_id: &str,
    force_active: Option<bool>,
    now_ms: u64,
) -> Result<(), String> {
    let prop = data
        .props
        .iter()
        .find(|p| p.id == prop_id)
        .cloned()
        .ok_or_else(|| format!("Unknown prop id: {prop_id}"))?;

    let is_active = data.active_props.iter().any(|a| a.prop_id == prop_id);
    let target_active = force_active.unwrap_or(!is_active);

    if !target_active {
        data.active_props.retain(|a| a.prop_id != prop_id);
        return Ok(());
    }

    if let Some(group) = prop.mutex_group.as_deref().map(str::trim).filter(|g| !g.is_empty()) {
        let same_group_ids: Vec<String> = data
            .props
            .iter()
            .filter(|p| {
                p.id != prop_id
                    && p.mutex_group.as_deref().map(str::trim) == Some(group)
            })
            .map(|p| p.id.clone())
            .collect();
        data.active_props
            .retain(|a| !same_group_ids.iter().any(|gid| gid == &a.prop_id));
    }

    data.next_seq += 1;
    let seq = data.next_seq;
    let expires_at_epoch_ms = prop
        .auto_clear_sec
        .filter(|&s| s > 0)
        .map(|s| now_ms.saturating_add((s as u64) * 1000));

    data.active_props.retain(|a| a.prop_id != prop_id);
    data.active_props.push(ActivePropState {
        prop_id: prop_id.to_string(),
        activated_at_epoch_ms: now_ms,
        expires_at_epoch_ms,
        activation_seq: seq,
    });
    Ok(())
}

pub(super) fn apply_clear_all_props(data: &mut EngineData, group_filter: Option<&str>) {
    match group_filter.map(str::trim).filter(|g| !g.is_empty()) {
        None => data.active_props.clear(),
        Some(group) => {
            let group_ids: Vec<String> = data
                .props
                .iter()
                .filter(|p| p.mutex_group.as_deref().map(str::trim) == Some(group))
                .map(|p| p.id.clone())
                .collect();
            data.active_props
                .retain(|a| !group_ids.iter().any(|gid| gid == &a.prop_id));
        }
    }
}

pub(super) fn apply_schedule_prop_cues(data: &mut EngineData) {
    let Some(live_id) = data.live_item_id.as_deref() else { return };
    let cues: Vec<_> = data
        .schedule
        .iter()
        .find(|s| s.item_id == live_id)
        .map(|s| s.on_live_prop_actions.clone())
        .unwrap_or_default();
    if cues.is_empty() { return; }
    let now_ms = now_epoch_ms();
    for cue in cues {
        let _ = apply_toggle_prop(data, &cue.prop_id, Some(cue.active), now_ms);
    }
}

impl AppState {
    pub fn upsert_prop(&self, mut prop: PropItem) -> Result<ProjectionSnapshot, String> {
        let clean_name = prop.name.trim().to_string();
        if clean_name.is_empty() {
            return Err("Prop name cannot be empty".into());
        }
        prop.name = clean_name;
        prop.auto_clear_sec = prop.auto_clear_sec.filter(|&s| s > 0);
        prop.mutex_group = prop
            .mutex_group
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        prop.hotkey = prop
            .hotkey
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        prop.updated_at_ms = now_epoch_ms();

        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if prop.id.trim().is_empty() {
            data.next_seq += 1;
            prop.id = format!("prop-{}", data.next_seq);
            if prop.z_order == 0 {
                prop.z_order = (data.props.len() as i32 + 1) * 10;
            }
            data.props.push(prop);
        } else if let Some(existing) = data.props.iter_mut().find(|p| p.id == prop.id) {
            let had_auto = existing.auto_clear_sec;
            *existing = prop.clone();
            if had_auto != prop.auto_clear_sec {
                if let Some(act) = data.active_props.iter_mut().find(|a| a.prop_id == prop.id) {
                    act.expires_at_epoch_ms = prop
                        .auto_clear_sec
                        .map(|s| act.activated_at_epoch_ms.saturating_add((s as u64) * 1000));
                }
            }
        } else {
            data.props.push(prop);
        }

        persist_props(self, &data.props);
        Ok(build_snapshot(&data))
    }

    pub fn delete_prop(&self, prop_id: &str) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let before = data.props.len();
        data.props.retain(|p| p.id != prop_id);
        if data.props.len() == before {
            return Err(format!("Unknown prop id: {prop_id}"));
        }
        data.active_props.retain(|a| a.prop_id != prop_id);
        persist_props(self, &data.props);
        Ok(build_snapshot(&data))
    }

    pub fn duplicate_prop(&self, prop_id: &str) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let src = data
            .props
            .iter()
            .find(|p| p.id == prop_id)
            .cloned()
            .ok_or_else(|| format!("Unknown prop id: {prop_id}"))?;
        data.next_seq += 1;
        let new_id = format!("prop-{}", data.next_seq);
        let mut copy = src;
        copy.id = new_id;
        copy.name = format!("{} (Copy)", copy.name);
        copy.hotkey = None;
        copy.z_order += 1;
        copy.updated_at_ms = now_epoch_ms();
        data.props.push(copy);
        persist_props(self, &data.props);
        Ok(build_snapshot(&data))
    }

    pub fn toggle_prop(
        &self,
        prop_id: &str,
        force_active: Option<bool>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        apply_toggle_prop(&mut data, prop_id, force_active, now_epoch_ms())?;
        self.prop_wake.1.notify_all();
        Ok(build_snapshot(&data))
    }

    pub fn clear_all_props(&self, group_filter: Option<String>) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        apply_clear_all_props(&mut data, group_filter.as_deref());
        Ok(build_snapshot(&data))
    }

    pub fn update_prop_routing(
        &self,
        prop_id: &str,
        routing: PropRouting,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let prop = data
            .props
            .iter_mut()
            .find(|p| p.id == prop_id)
            .ok_or_else(|| format!("Unknown prop id: {prop_id}"))?;
        prop.routing = routing;
        prop.updated_at_ms = now_epoch_ms();
        persist_props(self, &data.props);
        Ok(build_snapshot(&data))
    }

    pub fn reorder_props(&self, ordered_ids: Vec<String>) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let mut reordered = Vec::with_capacity(data.props.len());
        for id in &ordered_ids {
            if let Some(pos) = data.props.iter().position(|p| &p.id == id) {
                reordered.push(data.props.remove(pos));
            }
        }
        reordered.append(&mut data.props);
        for (idx, p) in reordered.iter_mut().enumerate() {
            p.z_order = (idx as i32 + 1) * 10;
        }
        data.props = reordered;
        persist_props(self, &data.props);
        Ok(build_snapshot(&data))
    }

    pub fn set_schedule_prop_cues(
        &self,
        entry_id: String,
        cues: Vec<super::models::SchedulePropCue>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let entry = data
            .schedule
            .iter_mut()
            .find(|e| e.entry_id == entry_id && e.section_header.is_none())
            .ok_or_else(|| format!("Unknown schedule entry id: {entry_id}"))?;
        entry.on_live_prop_actions = cues;
        if let Some(db) = &self.db {
            let _ = db.save_schedule(&data.schedule);
        }
        Ok(build_snapshot(&data))
    }

    pub fn wait_prop_reaper(&self, now_ms: u64) {
        let min_exp = self
            .inner
            .read()
            .ok()
            .and_then(|d| d.active_props.iter().filter_map(|a| a.expires_at_epoch_ms).min());
        let wait = match min_exp {
            Some(exp) => std::time::Duration::from_millis(exp.saturating_sub(now_ms).clamp(50, 250)),
            None => std::time::Duration::from_secs(2),
        };
        if let Ok(guard) = self.prop_wake.0.lock() {
            let _ = self.prop_wake.1.wait_timeout(guard, wait);
        }
    }

    pub fn reap_expired_props(&self, now_ms: u64) -> Option<ProjectionSnapshot> {
        {
            let Ok(data) = self.inner.read() else { return None };
            let any_expired = data
                .active_props
                .iter()
                .any(|a| a.expires_at_epoch_ms.map(|exp| exp <= now_ms).unwrap_or(false));
            if !any_expired {
                return None;
            }
        }
        let Ok(mut data) = self.inner.write() else { return None };
        let before = data.active_props.len();
        data.active_props
            .retain(|a| a.expires_at_epoch_ms.map(|exp| exp > now_ms).unwrap_or(true));
        if data.active_props.len() == before {
            return None;
        }
        Some(build_snapshot(&data))
    }
}
