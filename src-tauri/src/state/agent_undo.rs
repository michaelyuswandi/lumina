use std::collections::HashSet;

use super::models::{PresentationItem, PresentationTemplate, ProjectionSnapshot, ScheduleEntry};
use super::projection::{build_snapshot, AppState};
use super::prop_models::PropItem;

#[derive(Debug, Clone)]
pub struct AgentPrepCheckpoint {
    pub library: Vec<PresentationItem>,
    pub schedule: Vec<ScheduleEntry>,
    pub templates: Vec<PresentationTemplate>,
    pub collections: Vec<String>,
    pub active_template_id: String,
    pub global_bg_media_id: Option<String>,
    pub global_bg_preset: Option<String>,
    pub props: Vec<PropItem>,
}

impl AppState {
    pub fn capture_agent_checkpoint(&self) -> Result<AgentPrepCheckpoint, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        Ok(AgentPrepCheckpoint {
            library: data.library.clone(),
            schedule: data.schedule.clone(),
            templates: data.templates.clone(),
            collections: data.collections.clone(),
            active_template_id: data.active_template_id.clone(),
            global_bg_media_id: data.global_bg_media_id.clone(),
            global_bg_preset: data.global_bg_preset.clone(),
            props: data.props.clone(),
        })
    }

    pub fn restore_agent_checkpoint(&self, cp: AgentPrepCheckpoint) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;

        let prev_item_ids: HashSet<String> = data.library.iter().map(|i| i.id.clone()).collect();
        let keep_item_ids: HashSet<String> = cp.library.iter().map(|i| i.id.clone()).collect();
        let prev_tpl_ids: HashSet<String> = data.templates.iter().map(|t| t.id.clone()).collect();
        let keep_tpl_ids: HashSet<String> = cp.templates.iter().map(|t| t.id.clone()).collect();

        data.library = cp.library;
        data.schedule = cp.schedule;
        data.templates = cp.templates;
        data.collections = cp.collections;
        data.active_template_id = cp.active_template_id;
        data.global_bg_media_id = cp.global_bg_media_id;
        data.global_bg_preset = cp.global_bg_preset;
        data.props = cp.props;

        if let Some(ref pid) = data.preview_item_id {
            let exists = data.library.iter().any(|i| &i.id == pid)
                || data.schedule.iter().any(|s| s.item_id == *pid);
            if !exists {
                data.preview_item_id = data.schedule.iter().find(|s| s.section_header.is_none()).map(|s| s.item_id.clone());
                data.preview_slide_index = 0;
            }
        }

        if let Some(db) = &self.db {
            for id in prev_item_ids.difference(&keep_item_ids) {
                let _ = db.delete_item(id);
            }
            let _ = db.save_items_bulk(&data.library);
            let _ = db.save_schedule(&data.schedule);
            for id in prev_tpl_ids.difference(&keep_tpl_ids) {
                let _ = db.delete_template(id);
            }
            for tpl in &data.templates {
                let _ = db.save_template(tpl);
            }
            let _ = db.save_props(&data.props);
            if let Ok(raw) = serde_json::to_string(&data.collections) {
                let _ = db.save_kv("collections", &raw);
            }
            let _ = db.save_kv("active_template_id", &data.active_template_id);
            let _ = db.save_kv("global_bg_media_id", data.global_bg_media_id.as_deref().unwrap_or(""));
            let _ = db.save_kv("global_bg_preset", data.global_bg_preset.as_deref().unwrap_or(""));
        }

        Ok(build_snapshot(&data))
    }
}
