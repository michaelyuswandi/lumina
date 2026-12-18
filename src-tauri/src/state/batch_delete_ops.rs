use std::collections::HashSet;

use crate::media::storage::{remove_managed_file_if_unused, remove_thumbnail};

use super::ephemeral_ops::remove_ephemeral_dir;
use super::models::ProjectionSnapshot;
use super::projection::{build_snapshot, AppState};
use super::prop_ops::persist_props;

impl AppState {
    pub fn remove_media_many(&self, media_ids: Vec<String>) -> Result<ProjectionSnapshot, String> {
        let id_set: HashSet<String> = media_ids.into_iter().filter(|s| !s.is_empty()).collect();
        if id_set.is_empty() {
            return self.snapshot();
        }
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let removed: Vec<_> = data
            .media
            .iter()
            .filter(|m| id_set.contains(&m.id))
            .cloned()
            .collect();
        data.media.retain(|m| !id_set.contains(&m.id));
        let removed_item_ids: HashSet<String> = data
            .library
            .iter()
            .filter(|i| {
                i.clip_media_id.as_deref().is_some_and(|id| id_set.contains(id))
                    || (matches!(i.kind.as_str(), "image" | "live")
                        && i.background_media_id.as_deref().is_some_and(|id| id_set.contains(id)))
            })
            .map(|i| i.id.clone())
            .collect();
        data.library.retain(|i| !removed_item_ids.contains(&i.id));
        data.schedule.retain(|e| !removed_item_ids.contains(&e.item_id));
        if data.preview_item_id.as_deref().is_some_and(|id| removed_item_ids.contains(id)) {
            data.preview_item_id = data.library.first().map(|i| i.id.clone());
            data.preview_slide_index = 0;
        }
        if data.global_bg_media_id.as_deref().is_some_and(|id| id_set.contains(id)) {
            data.global_bg_media_id = None;
        }
        data.audio_deck.queue.retain(|q| !id_set.contains(q));
        if data.audio_deck.track_id.as_deref().is_some_and(|id| id_set.contains(id)) {
            data.audio_deck.track_id = None;
            data.audio_deck.playing = false;
        }
        if !data.audio_deck.queue.is_empty() && data.audio_deck.queue_index >= data.audio_deck.queue.len() {
            data.audio_deck.queue_index = data.audio_deck.queue.len() - 1;
        }
        for id in &id_set {
            data.audio_meta.remove(id);
        }
        for pl in &mut data.audio_playlists {
            pl.track_ids.retain(|id| !id_set.contains(id));
        }
        super::audio_ops::persist_audio_deck(self.db.as_ref(), &data.audio_deck);
        super::audio_ops::persist_audio_playlists(self.db.as_ref(), &data.audio_playlists);
        super::audio_ops::persist_audio_meta(self.db.as_ref(), &data.audio_meta);
        for item in &mut data.library {
            let mut changed = false;
            if item.background_media_id.as_deref().is_some_and(|id| id_set.contains(id)) {
                item.background_media_id = None;
                changed = true;
            }
            if item.audio_media_id.as_deref().is_some_and(|id| id_set.contains(id)) {
                item.audio_media_id = None;
                changed = true;
            }
            for slide in &mut item.slides {
                if slide.background_media_id.as_deref().is_some_and(|id| id_set.contains(id)) {
                    slide.background_media_id = None;
                    changed = true;
                }
            }
            if changed {
                if let Some(db) = &self.db {
                    let _ = db.save_item(item);
                }
            }
        }
        for asset in removed {
            let still_used = data.media.iter().any(|m| m.path == asset.path);
            if asset.managed_copy && !still_used {
                remove_managed_file_if_unused(&asset.path, self.media_dir.as_deref());
            }
            remove_thumbnail(self.thumbs_dir.as_deref(), &asset.id);
        }
        if let Some(db) = &self.db {
            for media_id in &id_set {
                let _ = db.delete_media(media_id);
            }
            for item_id in &removed_item_ids {
                let _ = db.delete_item(item_id);
            }
            let _ = db.save_schedule(&data.schedule);
        }
        Ok(build_snapshot(&data))
    }

    pub fn delete_songs_many(&self, item_ids: Vec<String>) -> Result<ProjectionSnapshot, String> {
        let id_set: HashSet<String> = item_ids.into_iter().filter(|s| !s.is_empty()).collect();
        if id_set.is_empty() {
            return self.snapshot();
        }
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.library.retain(|i| !id_set.contains(&i.id));
        data.schedule.retain(|e| !id_set.contains(&e.item_id));
        if data.preview_item_id.as_deref().is_some_and(|id| id_set.contains(id)) {
            data.preview_item_id = data.library.first().map(|i| i.id.clone());
            data.preview_slide_index = 0;
        }
        if data.live_item_id.as_deref().is_some_and(|id| id_set.contains(id)) {
            data.live_item_id = None;
            data.live_frozen_item = None;
            data.live_slide_index = 0;
            data.live_reveal_step = 0;
        }
        for item_id in &id_set {
            remove_ephemeral_dir(self.deck_media_dir.as_deref(), item_id);
        }
        if let Some(db) = &self.db {
            for item_id in &id_set {
                let _ = db.delete_item(item_id);
            }
            let _ = db.save_schedule(&data.schedule);
        }
        Ok(build_snapshot(&data))
    }

    pub fn delete_custom_backgrounds_many(&self, ids: Vec<String>) -> Result<ProjectionSnapshot, String> {
        let id_set: HashSet<String> = ids.into_iter().filter(|s| !s.is_empty()).collect();
        if id_set.is_empty() {
            return self.snapshot();
        }
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.custom_backgrounds.retain(|b| !id_set.contains(&b.id));
        if let Some(db) = &self.db {
            if let Ok(raw) = serde_json::to_string(&data.custom_backgrounds) {
                let _ = db.save_kv("custom_backgrounds", &raw);
            }
        }
        Ok(build_snapshot(&data))
    }

    pub fn delete_props_many(&self, prop_ids: Vec<String>) -> Result<ProjectionSnapshot, String> {
        let id_set: HashSet<String> = prop_ids.into_iter().filter(|s| !s.is_empty()).collect();
        if id_set.is_empty() {
            return self.snapshot();
        }
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.props.retain(|p| !id_set.contains(&p.id));
        data.active_props.retain(|a| !id_set.contains(&a.prop_id));
        persist_props(self, &data.props);
        Ok(build_snapshot(&data))
    }

    pub fn delete_templates_many(&self, template_ids: Vec<String>) -> Result<ProjectionSnapshot, String> {
        let id_set: HashSet<String> = template_ids.into_iter().filter(|s| !s.is_empty()).collect();
        if id_set.is_empty() {
            return self.snapshot();
        }
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let remaining = data.templates.iter().filter(|t| !id_set.contains(&t.id)).count();
        if remaining == 0 {
            return Err("At least one template must remain".to_string());
        }
        let removed_ids: Vec<String> = data
            .templates
            .iter()
            .filter(|t| id_set.contains(&t.id))
            .map(|t| t.id.clone())
            .collect();
        data.templates.retain(|t| !id_set.contains(&t.id));
        if id_set.contains(&data.active_template_id) {
            data.active_template_id = data.templates[0].id.clone();
            if let Some(db) = &self.db {
                let _ = db.save_kv("active_template_id", &data.active_template_id);
            }
        }
        for item in &mut data.library {
            if item.template_id.as_deref().is_some_and(|tid| id_set.contains(tid)) {
                item.template_id = None;
                if let Some(db) = &self.db {
                    let _ = db.save_item(item);
                }
            }
        }
        if let Some(db) = &self.db {
            for tid in &removed_ids {
                db.delete_template(tid)?;
            }
        }
        Ok(build_snapshot(&data))
    }
}
