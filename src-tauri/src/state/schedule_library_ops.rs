use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::audio_models::{AudioPlaylist, AudioTrackMeta};
use super::audio_ops::{persist_audio_deck, persist_audio_meta, persist_audio_playlists};
use super::ephemeral_ops::prune_orphaned_ephemeral;
use super::models::{ProjectionSnapshot, ScheduleEntry};
use super::projection::{build_snapshot, AppState};

const KV_SAVED_SCHEDULES: &str = "saved_schedules";
const KV_ACTIVE_META: &str = "active_schedule_meta";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveScheduleMeta {
    pub id: Option<String>,
    pub name: Option<String>,
    pub file_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedScheduleMeta {
    pub id: String,
    pub name: String,
    pub updated_at_ms: u64,
    pub item_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedScheduleRecord {
    pub id: String,
    pub name: String,
    pub updated_at_ms: u64,
    pub entries: Vec<ScheduleEntry>,
    #[serde(default)]
    pub audio_queue: Vec<String>,
    #[serde(default)]
    pub audio_playlists: Vec<AudioPlaylist>,
    #[serde(default)]
    pub audio_meta: HashMap<String, AudioTrackMeta>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleLibraryState {
    pub active: ActiveScheduleMeta,
    pub items: Vec<SavedScheduleMeta>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleLoadResult {
    pub active: ActiveScheduleMeta,
    pub items: Vec<SavedScheduleMeta>,
    pub snapshot: ProjectionSnapshot,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn to_meta(rec: &SavedScheduleRecord) -> SavedScheduleMeta {
    SavedScheduleMeta {
        id: rec.id.clone(),
        name: rec.name.clone(),
        updated_at_ms: rec.updated_at_ms,
        item_count: rec.entries.iter().filter(|e| e.section_header.is_none()).count(),
    }
}

fn sorted_metas(records: &[SavedScheduleRecord]) -> Vec<SavedScheduleMeta> {
    let mut list: Vec<SavedScheduleMeta> = records.iter().map(to_meta).collect();
    list.sort_by(|a, b| b.updated_at_ms.cmp(&a.updated_at_ms));
    list
}

fn clean_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() { "Untitled Schedule".into() } else { trimmed.to_string() }
}

impl AppState {
    fn read_saved_records(&self) -> Result<Vec<SavedScheduleRecord>, String> {
        let Some(db) = &self.db else { return Ok(Vec::new()) };
        match db.load_kv(KV_SAVED_SCHEDULES)? {
            Some(raw) => serde_json::from_str(&raw).map_err(|e| format!("Corrupt saved schedules: {e}")),
            None => Ok(Vec::new()),
        }
    }

    fn write_saved_records(&self, records: &[SavedScheduleRecord]) -> Result<(), String> {
        let Some(db) = &self.db else { return Ok(()) };
        let raw = serde_json::to_string(records).map_err(|e| e.to_string())?;
        db.save_kv(KV_SAVED_SCHEDULES, &raw)
    }

    fn read_active_meta(&self) -> Result<ActiveScheduleMeta, String> {
        let Some(db) = &self.db else { return Ok(ActiveScheduleMeta::default()) };
        match db.load_kv(KV_ACTIVE_META)? {
            Some(raw) => serde_json::from_str(&raw).map_err(|e| e.to_string()),
            None => Ok(ActiveScheduleMeta::default()),
        }
    }

    fn write_active_meta(&self, meta: &ActiveScheduleMeta) -> Result<(), String> {
        let Some(db) = &self.db else { return Ok(()) };
        let raw = serde_json::to_string(meta).map_err(|e| e.to_string())?;
        db.save_kv(KV_ACTIVE_META, &raw)
    }

    pub fn get_schedule_library(&self) -> Result<ScheduleLibraryState, String> {
        let active = self.read_active_meta()?;
        let records = self.read_saved_records()?;
        Ok(ScheduleLibraryState { active, items: sorted_metas(&records) })
    }

    pub fn set_active_schedule_file_path(&self, file_path: Option<String>) -> Result<ActiveScheduleMeta, String> {
        let mut active = self.read_active_meta()?;
        active.file_path = file_path.filter(|p| !p.trim().is_empty());
        self.write_active_meta(&active)?;
        Ok(active)
    }

    pub fn save_schedule_to_library(
        &self,
        target_id: Option<String>,
        name: String,
    ) -> Result<ScheduleLibraryState, String> {
        let display_name = clean_name(&name);
        let (entries, audio_queue, audio_playlists, audio_meta, new_seq) = {
            let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
            data.next_seq += 1;
            (
                data.schedule.clone(),
                data.audio_deck.queue.clone(),
                data.audio_playlists.clone(),
                data.audio_meta.clone(),
                data.next_seq,
            )
        };
        let mut records = self.read_saved_records()?;
        let ts = now_ms();
        let saved_id = if let Some(id) = target_id.filter(|s| !s.trim().is_empty()) {
            if let Some(pos) = records.iter().position(|r| r.id == id) {
                records[pos] = SavedScheduleRecord {
                    id: id.clone(),
                    name: display_name.clone(),
                    updated_at_ms: ts,
                    entries,
                    audio_queue,
                    audio_playlists,
                    audio_meta,
                };
                id
            } else {
                let new_id = id;
                records.push(SavedScheduleRecord {
                    id: new_id.clone(),
                    name: display_name.clone(),
                    updated_at_ms: ts,
                    entries,
                    audio_queue,
                    audio_playlists,
                    audio_meta,
                });
                new_id
            }
        } else {
            let new_id = format!("schlib-{ts}-{new_seq}");
            records.push(SavedScheduleRecord {
                id: new_id.clone(),
                name: display_name.clone(),
                updated_at_ms: ts,
                entries,
                audio_queue,
                audio_playlists,
                audio_meta,
            });
            new_id
        };
        self.write_saved_records(&records)?;
        let mut active = self.read_active_meta()?;
        active.id = Some(saved_id);
        active.name = Some(display_name);
        self.write_active_meta(&active)?;
        Ok(ScheduleLibraryState { active, items: sorted_metas(&records) })
    }

    pub fn load_saved_schedule(&self, id: &str) -> Result<ScheduleLoadResult, String> {
        let records = self.read_saved_records()?;
        let rec = records
            .iter()
            .find(|r| r.id == id)
            .cloned()
            .ok_or_else(|| "Saved schedule not found".to_string())?;
        let snapshot = {
            let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
            let valid_ids: HashSet<String> = data.library.iter().map(|i| i.id.clone()).collect();
            data.schedule = rec
                .entries
                .into_iter()
                .filter(|e| e.section_header.is_some() || e.inline_item.is_some() || valid_ids.contains(&e.item_id))
                .collect();
            prune_orphaned_ephemeral(self.ephemeral_dir.as_deref(), &data.schedule);
            if !rec.audio_queue.is_empty() {
                let media_ids: HashSet<String> = data.media.iter().map(|m| m.id.clone()).collect();
                data.audio_deck.queue = rec.audio_queue.into_iter().filter(|m| media_ids.contains(m)).collect();
                data.audio_deck.queue_index = 0;
                data.audio_deck.track_id = data.audio_deck.queue.first().cloned();
                data.audio_deck.playing = false;
                persist_audio_deck(self.db.as_ref(), &data.audio_deck);
            }
            for pl in rec.audio_playlists {
                if !data.audio_playlists.iter().any(|p| p.id == pl.id) { data.audio_playlists.push(pl); }
            }
            for (k, v) in rec.audio_meta { data.audio_meta.entry(k).or_insert(v); }
            persist_audio_playlists(self.db.as_ref(), &data.audio_playlists);
            persist_audio_meta(self.db.as_ref(), &data.audio_meta);
            if let Some(db) = &self.db { let _ = db.save_schedule(&data.schedule); }
            build_snapshot(&data)
        };
        let active = ActiveScheduleMeta { id: Some(rec.id), name: Some(rec.name), file_path: None };
        self.write_active_meta(&active)?;
        Ok(ScheduleLoadResult { active, items: sorted_metas(&records), snapshot })
    }

    pub fn rename_saved_schedule(&self, id: &str, name: String) -> Result<ScheduleLibraryState, String> {
        let display_name = clean_name(&name);
        let mut records = self.read_saved_records()?;
        let rec = records
            .iter_mut()
            .find(|r| r.id == id)
            .ok_or_else(|| "Saved schedule not found".to_string())?;
        rec.name = display_name.clone();
        rec.updated_at_ms = now_ms();
        self.write_saved_records(&records)?;
        let mut active = self.read_active_meta()?;
        if active.id.as_deref() == Some(id) {
            active.name = Some(display_name);
            self.write_active_meta(&active)?;
        }
        Ok(ScheduleLibraryState { active, items: sorted_metas(&records) })
    }

    pub fn duplicate_saved_schedule(&self, id: &str) -> Result<ScheduleLibraryState, String> {
        let mut records = self.read_saved_records()?;
        let src = records
            .iter()
            .find(|r| r.id == id)
            .cloned()
            .ok_or_else(|| "Saved schedule not found".to_string())?;
        let ts = now_ms();
        let copy_id = format!("schlib-{ts}-{}", records.len() + 1);
        records.push(SavedScheduleRecord {
            id: copy_id,
            name: format!("{} (Copy)", src.name),
            updated_at_ms: ts,
            entries: src.entries,
            audio_queue: src.audio_queue,
            audio_playlists: src.audio_playlists,
            audio_meta: src.audio_meta,
        });
        self.write_saved_records(&records)?;
        let active = self.read_active_meta()?;
        Ok(ScheduleLibraryState { active, items: sorted_metas(&records) })
    }

    pub fn delete_saved_schedule(&self, id: &str) -> Result<ScheduleLibraryState, String> {
        let mut records = self.read_saved_records()?;
        records.retain(|r| r.id != id);
        self.write_saved_records(&records)?;
        let mut active = self.read_active_meta()?;
        if active.id.as_deref() == Some(id) {
            active.id = None;
            active.name = None;
            self.write_active_meta(&active)?;
        }
        Ok(ScheduleLibraryState { active, items: sorted_metas(&records) })
    }

    pub fn new_blank_schedule(&self) -> Result<ScheduleLoadResult, String> {
        let snapshot = self.clear_schedule_mode(false)?;
        let active = ActiveScheduleMeta::default();
        self.write_active_meta(&active)?;
        let records = self.read_saved_records()?;
        Ok(ScheduleLoadResult { active, items: sorted_metas(&records), snapshot })
    }
}
