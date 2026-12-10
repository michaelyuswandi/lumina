use super::models::{CustomBackground, ProjectionSnapshot};
use super::projection::{build_snapshot, AppState};

impl AppState {
    pub fn set_background_preset(
        &self,
        preset: Option<String>,
        item_id: Option<String>,
        slide_index: Option<usize>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let clean = preset.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        if let Some(target_item) = item_id {
            if let Some(item) = data.library.iter_mut().find(|i| i.id == target_item) {
                if let Some(idx) = slide_index {
                    if let Some(slide) = item.slides.get_mut(idx) {
                        slide.background_preset = clean;
                        if slide.background_preset.is_some() {
                            slide.background_media_id = None;
                        }
                    }
                } else if let Some(p) = clean {
                    item.background_preset = p;
                    item.background_media_id = None;
                }
                if let Some(db) = &self.db {
                    let _ = db.save_item(item);
                }
            }
        } else {
            data.global_bg_preset = clean.clone();
            if clean.is_some() {
                data.global_bg_media_id = None;
                if let Some(db) = &self.db {
                    let _ = db.save_kv("global_bg_media_id", "");
                }
            }
            if let Some(db) = &self.db {
                let _ = db.save_kv("global_bg_preset", clean.as_deref().unwrap_or(""));
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn upsert_custom_background(&self, mut bg: CustomBackground) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if bg.id.trim().is_empty() {
            data.next_seq += 1;
            bg.id = format!("bg-{}", data.next_seq);
        }
        if let Some(existing) = data.custom_backgrounds.iter_mut().find(|b| b.id == bg.id) {
            *existing = bg;
        } else {
            data.custom_backgrounds.insert(0, bg);
        }
        if let Some(db) = &self.db {
            if let Ok(raw) = serde_json::to_string(&data.custom_backgrounds) {
                let _ = db.save_kv("custom_backgrounds", &raw);
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn delete_custom_background(&self, id: String) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.custom_backgrounds.retain(|b| b.id != id);
        if let Some(db) = &self.db {
            if let Ok(raw) = serde_json::to_string(&data.custom_backgrounds) {
                let _ = db.save_kv("custom_backgrounds", &raw);
            }
        }
        Ok(build_snapshot(&data))
    }
}
