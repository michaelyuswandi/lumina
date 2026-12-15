use super::models::ProjectionSnapshot;
use super::projection::{build_snapshot, AppState};

impl AppState {
    pub fn toggle_favorite(&self, item_id: String) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(item) = data.library.iter_mut().find(|i| i.id == item_id) {
            item.is_favorite = !item.is_favorite;
            if let Some(db) = &self.db {
                let _ = db.save_item(item);
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn set_item_collections(
        &self,
        item_id: String,
        collections: Vec<String>,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(item) = data.library.iter_mut().find(|i| i.id == item_id) {
            item.collections = collections;
            if let Some(db) = &self.db {
                let _ = db.save_item(item);
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn create_collection(&self, name: String) -> Result<ProjectionSnapshot, String> {
        let clean = name.trim().to_string();
        if clean.is_empty() {
            return Err("Group name cannot be empty".into());
        }
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if !data.collections.iter().any(|c| c.eq_ignore_ascii_case(&clean)) {
            data.collections.push(clean);
            if let Some(db) = &self.db {
                if let Ok(raw) = serde_json::to_string(&data.collections) {
                    let _ = db.save_kv("collections", &raw);
                }
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn delete_collection(&self, name: String) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.collections.retain(|c| c != &name);
        let mut modified = Vec::new();
        for item in &mut data.library {
            let before = item.collections.len();
            item.collections.retain(|c| c != &name);
            if item.collections.len() != before {
                modified.push(item.clone());
            }
        }
        if let Some(db) = &self.db {
            if let Ok(raw) = serde_json::to_string(&data.collections) {
                let _ = db.save_kv("collections", &raw);
            }
            if !modified.is_empty() {
                let _ = db.save_items_bulk(&modified);
            }
        }
        Ok(build_snapshot(&data))
    }
}
