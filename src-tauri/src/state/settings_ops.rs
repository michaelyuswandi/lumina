use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::import::ew_db::read_easyworship_folder;
use crate::import::openlp_db::read_openlp_database;
use crate::import::song_dispatch::parse_song_files;

use super::models::{
    EwScanReport, ImportConflictMode, ImportResult, PresentationItem, ProjectionSnapshot,
    StorageStats,
};
use super::projection::{build_snapshot, AppState};
use super::seed::default_library;

impl AppState {
    pub fn scan_ew_folder(&self, folder_path: &str) -> Result<EwScanReport, String> {
        let items = read_easyworship_folder(Path::new(folder_path))?;
        self.build_scan_report(folder_path, &items)
    }

    pub fn scan_openlp_db(&self, db_path: &str) -> Result<EwScanReport, String> {
        let items = read_openlp_database(Path::new(db_path))?;
        self.build_scan_report(db_path, &items)
    }

    fn build_scan_report(
        &self,
        source_path: &str,
        items: &[PresentationItem],
    ) -> Result<EwScanReport, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        let mut existing_ids: HashSet<String> = data.library.iter().map(|i| i.id.clone()).collect();
        let mut existing_titles: HashSet<String> = data
            .library
            .iter()
            .filter(|i| i.kind != "video")
            .map(|i| i.title.trim().to_ascii_lowercase())
            .collect();

        let mut existing_count = 0usize;
        let mut new_count = 0usize;
        for item in items {
            let title_key = item.title.trim().to_ascii_lowercase();
            if existing_ids.contains(&item.id) || existing_titles.contains(&title_key) {
                existing_count += 1;
            } else {
                existing_ids.insert(item.id.clone());
                existing_titles.insert(title_key);
                new_count += 1;
            }
        }

        let sample_titles = items.iter().take(5).map(|i| i.title.clone()).collect();
        Ok(EwScanReport {
            folder_path: source_path.to_string(),
            total_found: items.len(),
            new_count,
            existing_count,
            sample_titles,
        })
    }

    pub fn import_ew_with_mode(
        &self,
        folder_path: &str,
        mode: ImportConflictMode,
    ) -> Result<ImportResult, String> {
        let items = read_easyworship_folder(Path::new(folder_path))?;
        self.apply_imported_items(items, mode)
    }

    pub fn import_openlp_with_mode(
        &self,
        db_path: &str,
        mode: ImportConflictMode,
    ) -> Result<ImportResult, String> {
        let items = read_openlp_database(Path::new(db_path))?;
        self.apply_imported_items(items, mode)
    }

    pub fn import_song_files_with_mode(
        &self,
        paths: Vec<String>,
        mode: ImportConflictMode,
    ) -> Result<ImportResult, String> {
        let items = parse_song_files(&paths)?;
        self.apply_imported_items(items, mode)
    }

    pub fn import_txt_with_mode(
        &self,
        paths: Vec<String>,
        mode: ImportConflictMode,
    ) -> Result<ImportResult, String> {
        self.import_song_files_with_mode(paths, mode)
    }

    fn apply_imported_items(
        &self,
        items: Vec<PresentationItem>,
        mode: ImportConflictMode,
    ) -> Result<ImportResult, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let mut id_index: HashMap<String, usize> = data
            .library
            .iter()
            .enumerate()
            .map(|(idx, item)| (item.id.clone(), idx))
            .collect();
        let mut title_index: HashMap<String, usize> = data
            .library
            .iter()
            .enumerate()
            .filter(|(_, item)| item.kind != "video")
            .map(|(idx, item)| (item.title.trim().to_ascii_lowercase(), idx))
            .collect();

        let mut added = 0usize;
        let mut updated = 0usize;
        let mut skipped = 0usize;
        let mut to_persist: Vec<PresentationItem> = Vec::new();

        for item in items {
            let title_key = item.title.trim().to_ascii_lowercase();
            let existing_pos = id_index
                .get(&item.id)
                .copied()
                .or_else(|| title_index.get(&title_key).copied());

            if let Some(pos) = existing_pos {
                match mode {
                    ImportConflictMode::SkipExisting => {
                        skipped += 1;
                    }
                    ImportConflictMode::OverwriteExisting => {
                        let existing_id = data.library[pos].id.clone();
                        let existing_bg = data.library[pos].background_media_id.clone();
                        let mut updated_item = item;
                        updated_item.id = existing_id;
                        updated_item.background_media_id = existing_bg;
                        data.library[pos] = updated_item.clone();
                        to_persist.push(updated_item);
                        updated += 1;
                    }
                }
            } else {
                let pos = data.library.len();
                id_index.insert(item.id.clone(), pos);
                title_index.insert(title_key, pos);
                to_persist.push(item.clone());
                data.library.push(item);
                added += 1;
            }
        }

        if !to_persist.is_empty() {
            if let Some(db) = &self.db {
                db.save_items_bulk(&to_persist)?;
            }
        }

        Ok(ImportResult {
            added,
            updated,
            skipped,
            snapshot: build_snapshot(&data),
        })
    }

    pub fn storage_stats(&self) -> Result<StorageStats, String> {
        let data = self.inner.read().map_err(|_| "State lock poisoned".to_string())?;
        let seed_ids: HashSet<String> = default_library().into_iter().map(|i| i.id).collect();
        let song_count = data.library.iter().filter(|i| i.kind != "video").count();
        let video_clip_count = data.library.iter().filter(|i| i.kind == "video").count();
        let sample_count = data.library.iter().filter(|i| seed_ids.contains(&i.id)).count();
        let (db_path, db_size_bytes) = match &self.db {
            Some(db) => (
                db.db_path().to_string_lossy().to_string(),
                db.db_size_bytes(),
            ),
            None => ("In-memory (no disk DB)".into(), 0),
        };
        let media_size_bytes = crate::media::storage::compute_unique_file_bytes(
            data.media
                .iter()
                .filter(|m| m.managed_copy)
                .map(|m| m.path.as_str()),
        );
        let external_media_count = data.media.iter().filter(|m| !m.managed_copy).count();
        let ephemeral_count = data.schedule.iter().filter(|e| e.inline_item.is_some()).count();
        let ephemeral_size_bytes = super::ephemeral_media_ops::compute_dir_bytes(self.ephemeral_dir.as_deref());
        let media_dir = self
            .media_dir
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "In-memory".into());

        Ok(StorageStats {
            db_path,
            db_size_bytes,
            media_dir,
            media_size_bytes,
            external_media_count,
            song_count,
            video_clip_count,
            media_count: data.media.len(),
            sample_count,
            ephemeral_size_bytes,
            ephemeral_count,
        })
    }

    pub fn backup_database(&self, dest_path: &str) -> Result<(), String> {
        let Some(db) = &self.db else {
            return Err("Database not initialized on disk".to_string());
        };
        db.backup_to(Path::new(dest_path))
    }

    pub fn clear_sample_songs(&self) -> Result<ProjectionSnapshot, String> {
        let seed_ids: HashSet<String> = default_library().into_iter().map(|i| i.id).collect();
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.library.retain(|i| !seed_ids.contains(&i.id));
        data.schedule.retain(|e| !seed_ids.contains(&e.item_id));

        if let Some(id) = &data.preview_item_id {
            if seed_ids.contains(id) {
                data.preview_item_id = data.library.first().map(|i| i.id.clone());
                data.preview_slide_index = 0;
            }
        }
        if let Some(id) = &data.live_item_id {
            if seed_ids.contains(id) {
                data.live_item_id = None;
                data.live_slide_index = 0;
            }
        }
        if let Some(db) = &self.db {
            for id in &seed_ids {
                let _ = db.delete_item(id);
            }
            let _ = db.save_schedule(&data.schedule);
            let _ = db.save_kv("seed_dismissed", "1");
        }
        Ok(build_snapshot(&data))
    }

    pub fn clear_all_songs(&self) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.library.retain(|i| i.kind == "video");
        let valid_ids: HashSet<String> = data.library.iter().map(|i| i.id.clone()).collect();
        data.schedule
            .retain(|e| e.inline_item.is_some() || valid_ids.contains(&e.item_id));
        data.preview_item_id = data.library.first().map(|i| i.id.clone());
        data.preview_slide_index = 0;
        if let Some(id) = &data.live_item_id {
            if !valid_ids.contains(id) {
                data.live_item_id = None;
                data.live_slide_index = 0;
            }
        }
        if let Some(db) = &self.db {
            let _ = db.clear_non_video_items();
            let _ = db.save_schedule(&data.schedule);
            let _ = db.save_kv("seed_dismissed", "1");
        }
        Ok(build_snapshot(&data))
    }
}
