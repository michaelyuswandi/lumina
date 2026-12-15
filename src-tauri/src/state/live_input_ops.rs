use super::models::{MediaAsset, MediaKind, ProjectionSnapshot};
use super::projection::{build_snapshot, AppState};

pub fn is_live_uri(path: &str) -> bool {
    path.starts_with("live://")
}

impl AppState {
    pub fn add_live_input(
        &self,
        name: String,
        path: String,
        mime: String,
    ) -> Result<ProjectionSnapshot, String> {
        let clean_name = name.trim().to_string();
        let clean_path = path.trim().to_string();
        if clean_name.is_empty() {
            return Err("Live input name cannot be empty".into());
        }
        if !is_live_uri(&clean_path) {
            return Err("Live input URI must start with live://".into());
        }

        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(existing) = data.media.iter_mut().find(|m| m.kind == MediaKind::LiveInput && m.path == clean_path) {
            existing.name = clean_name;
            existing.mime = mime;
            existing.file_exists = true;
            let cloned = existing.clone();
            if let Some(db) = &self.db {
                let _ = db.save_media(&cloned);
            }
            return Ok(build_snapshot(&data));
        }

        data.next_seq += 1;
        let id = format!("media-{}", data.next_seq);
        let asset = MediaAsset {
            id,
            name: clean_name,
            kind: MediaKind::LiveInput,
            path: clean_path,
            mime,
            is_favorite: false,
            collections: vec![],
            managed_copy: false,
            content_hash: None,
            file_exists: true,
            has_thumbnail: false,
        };
        if let Some(db) = &self.db {
            let _ = db.save_media(&asset);
        }
        data.media.insert(0, asset);
        Ok(build_snapshot(&data))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_live_input_creates_and_deduplicates() {
        let state = AppState::default();
        let snap1 = state
            .add_live_input("Kamera HDMI".into(), "live://camera/dev-1".into(), "video/live-camera".into())
            .unwrap();
        assert!(snap1.media.iter().any(|m| m.kind == MediaKind::LiveInput && m.name == "Kamera HDMI"));

        let snap2 = state
            .add_live_input("Kamera Panggung".into(), "live://camera/dev-1".into(), "video/live-camera".into())
            .unwrap();
        let count = snap2.media.iter().filter(|m| m.path == "live://camera/dev-1").count();
        assert_eq!(count, 1);
        assert!(snap2.media.iter().any(|m| m.name == "Kamera Panggung"));
    }
}
