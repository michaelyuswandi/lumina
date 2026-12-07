use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::db::Database;

use super::live_snapshot::{build_live_update, LiveProjectionUpdate};
use super::models::{
    AudioDeckState, AudioEndMode, AudioPlaylist, AudioTrackMeta, ProjectionSnapshot, ScheduleEntry,
};
use super::projection::{build_snapshot, AppState, EngineData};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScheduleFileV2 {
    version: u32,
    schedule: Vec<ScheduleEntry>,
    #[serde(default)]
    audio_queue: Vec<String>,
    #[serde(default)]
    audio_playlists: Vec<AudioPlaylist>,
    #[serde(default)]
    audio_meta: HashMap<String, AudioTrackMeta>,
}

pub(super) fn serialize_schedule_v2(data: &EngineData) -> Result<String, String> {
    let doc = ScheduleFileV2 {
        version: 2,
        schedule: data.schedule.clone(),
        audio_queue: data.audio_deck.queue.clone(),
        audio_playlists: data.audio_playlists.clone(),
        audio_meta: data.audio_meta.clone(),
    };
    serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())
}

pub(super) fn parse_schedule_v2(
    raw: &str,
    data: &mut EngineData,
    db: Option<&Database>,
) -> Result<Vec<ScheduleEntry>, String> {
    let parsed_v2 = serde_json::from_str::<ScheduleFileV2>(raw).ok();
    let entries: Vec<ScheduleEntry> = if let Some(ref v2) = parsed_v2 {
        v2.schedule.clone()
    } else {
        serde_json::from_str(raw).map_err(|e| format!("Invalid schedule file: {e}"))?
    };
    if let Some(v2) = parsed_v2 {
        let media_ids: HashSet<&str> = data.media.iter().map(|m| m.id.as_str()).collect();
        if !v2.audio_queue.is_empty() {
            data.audio_deck.queue = v2.audio_queue.into_iter().filter(|id| media_ids.contains(id.as_str())).collect();
            data.audio_deck.queue_index = 0;
            data.audio_deck.track_id = data.audio_deck.queue.first().cloned();
            data.audio_deck.playing = false;
            persist_audio_deck(db, &data.audio_deck);
        }
        for pl in v2.audio_playlists {
            if !data.audio_playlists.iter().any(|p| p.id == pl.id) { data.audio_playlists.push(pl); }
        }
        for (k, v) in v2.audio_meta { data.audio_meta.entry(k).or_insert(v); }
        persist_audio_playlists(db, &data.audio_playlists);
        persist_audio_meta(db, &data.audio_meta);
    }
    Ok(entries)
}

pub(super) fn persist_audio_deck(db: Option<&Database>, deck: &AudioDeckState) {
    if let Some(db) = db {
        let mut clean = deck.clone();
        clean.playing = false;
        if let Ok(raw) = serde_json::to_string(&clean) {
            let _ = db.save_kv("audio_deck_state", &raw);
        }
    }
}

pub(super) fn persist_audio_playlists(db: Option<&Database>, playlists: &[AudioPlaylist]) {
    if let Some(db) = db {
        if let Ok(raw) = serde_json::to_string(playlists) {
            let _ = db.save_kv("audio_playlists", &raw);
        }
    }
}

pub(super) fn persist_audio_meta(db: Option<&Database>, meta: &HashMap<String, AudioTrackMeta>) {
    if let Some(db) = db {
        if let Ok(raw) = serde_json::to_string(meta) {
            let _ = db.save_kv("audio_track_meta", &raw);
        }
    }
}

fn shuffle_slice(items: &mut [String]) {
    if items.len() < 2 {
        return;
    }
    let mut seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15);
    if seed == 0 {
        seed = 0x9E37_79B9_7F4A_7C15;
    }
    for i in (1..items.len()).rev() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let j = (seed as usize) % (i + 1);
        items.swap(i, j);
    }
}

impl AppState {
    pub fn reorder_audio_queue_live(
        &self,
        from_index: usize,
        to_index: usize,
    ) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let d = &mut data.audio_deck;
        if from_index < d.queue.len() && to_index < d.queue.len() && from_index != to_index {
            let item = d.queue.remove(from_index);
            d.queue.insert(to_index, item);
            if let Some(ref tid) = d.track_id {
                if let Some(pos) = d.queue.iter().position(|id| id == tid) {
                    d.queue_index = pos;
                }
            }
            persist_audio_deck(self.db.as_ref(), d);
        }
        Ok(build_live_update(&data))
    }

    pub fn shuffle_audio_queue_live(&self) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let d = &mut data.audio_deck;
        if d.queue.len() > 1 {
            if let Some(tid) = d.track_id.clone() {
                if let Some(pos) = d.queue.iter().position(|id| id == &tid) {
                    d.queue.swap(0, pos);
                    shuffle_slice(&mut d.queue[1..]);
                    d.queue_index = 0;
                } else {
                    shuffle_slice(&mut d.queue);
                    d.queue_index = 0;
                    d.track_id = Some(d.queue[0].clone());
                }
            } else {
                shuffle_slice(&mut d.queue);
                d.queue_index = 0;
            }
            persist_audio_deck(self.db.as_ref(), d);
        }
        Ok(build_live_update(&data))
    }

    pub fn set_audio_deck_prefs_live(
        &self,
        end_mode: Option<AudioEndMode>,
        crossfade_ms: Option<u32>,
    ) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let d = &mut data.audio_deck;
        if let Some(mode) = end_mode {
            d.end_mode = mode;
            d.looping = mode == AudioEndMode::Loop;
        }
        if let Some(ms) = crossfade_ms {
            d.crossfade_ms = ms.min(6000);
        }
        persist_audio_deck(self.db.as_ref(), d);
        Ok(build_live_update(&data))
    }

    pub fn save_audio_playlist(
        &self,
        id: Option<String>,
        name: String,
        track_ids: Vec<String>,
        fade_ms: Option<u32>,
    ) -> Result<ProjectionSnapshot, String> {
        let clean = name.trim().to_string();
        if clean.is_empty() {
            return Err("Playlist name cannot be empty".into());
        }
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let target_id = if let Some(existing_id) = id.filter(|s| !s.is_empty()) {
            if let Some(pl) = data.audio_playlists.iter_mut().find(|p| p.id == existing_id) {
                pl.name = clean;
                pl.track_ids = track_ids;
                pl.fade_ms = fade_ms.map(|ms| ms.min(6000));
            }
            existing_id
        } else {
            data.next_seq += 1;
            let new_id = format!("apl-{}", data.next_seq);
            data.audio_playlists.push(AudioPlaylist {
                id: new_id.clone(),
                name: clean,
                track_ids,
                fade_ms: fade_ms.map(|ms| ms.min(6000)),
            });
            new_id
        };
        data.audio_deck.active_playlist_id = Some(target_id);
        persist_audio_playlists(self.db.as_ref(), &data.audio_playlists);
        persist_audio_deck(self.db.as_ref(), &data.audio_deck);
        Ok(build_snapshot(&data))
    }

    pub fn load_audio_playlist(
        &self,
        playlist_id: String,
        auto_play: bool,
    ) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let pl = data
            .audio_playlists
            .iter()
            .find(|p| p.id == playlist_id)
            .cloned()
            .ok_or_else(|| format!("Unknown playlist id: {playlist_id}"))?;
        let valid_tracks: Vec<String> = pl
            .track_ids
            .into_iter()
            .filter(|id| data.media.iter().any(|m| &m.id == id))
            .collect();
        let d = &mut data.audio_deck;
        d.queue = valid_tracks;
        d.queue_index = 0;
        d.track_id = d.queue.first().cloned();
        d.active_playlist_id = Some(pl.id);
        if let Some(ms) = pl.fade_ms {
            d.crossfade_ms = ms.min(6000);
        }
        d.seek_seconds = 0.0;
        d.seek_nonce += 1;
        d.playing = auto_play && d.track_id.is_some();
        persist_audio_deck(self.db.as_ref(), d);
        Ok(build_snapshot(&data))
    }

    pub fn delete_audio_playlist(&self, playlist_id: String) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.audio_playlists.retain(|p| p.id != playlist_id);
        if data.audio_deck.active_playlist_id.as_deref() == Some(&playlist_id) {
            data.audio_deck.active_playlist_id = None;
            persist_audio_deck(self.db.as_ref(), &data.audio_deck);
        }
        persist_audio_playlists(self.db.as_ref(), &data.audio_playlists);
        Ok(build_snapshot(&data))
    }

    pub fn set_audio_track_meta(
        &self,
        media_id: String,
        mut meta: AudioTrackMeta,
    ) -> Result<LiveProjectionUpdate, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if !data.media.iter().any(|m| m.id == media_id) {
            return Err(format!("Unknown audio media id: {media_id}"));
        }
        let existing = data.audio_meta.get(&media_id).cloned().unwrap_or_default();
        if meta.duration_sec.is_none() {
            meta.duration_sec = existing.duration_sec;
        }
        meta.trim_start_sec = meta.trim_start_sec.map(|v| v.max(0.0));
        meta.trim_end_sec = meta.trim_end_sec.map(|v| v.max(0.0));
        if let (Some(s), Some(e)) = (meta.trim_start_sec, meta.trim_end_sec) {
            if e <= s + 0.1 {
                meta.trim_end_sec = None;
            }
        }
        meta.fade_in_ms = meta.fade_in_ms.map(|v| v.min(10000));
        meta.fade_out_ms = meta.fade_out_ms.map(|v| v.min(10000));
        meta.gain_l = meta.gain_l.map(|v| v.clamp(0.0, 1.5));
        meta.gain_r = meta.gain_r.map(|v| v.clamp(0.0, 1.5));
        meta.playback_rate = meta.playback_rate.map(|v| v.clamp(0.2, 2.0));
        meta.rotate_deg = meta.rotate_deg.map(|v| v.clamp(-180.0, 360.0));
        meta.crop_top = meta.crop_top.map(|v| v.clamp(0.0, 45.0));
        meta.crop_right = meta.crop_right.map(|v| v.clamp(0.0, 45.0));
        meta.crop_bottom = meta.crop_bottom.map(|v| v.clamp(0.0, 45.0));
        meta.crop_left = meta.crop_left.map(|v| v.clamp(0.0, 45.0));
        meta.overlay_opacity = meta.overlay_opacity.map(|v| v.clamp(0.0, 0.9));
        meta.cue_markers.retain(|c| !c.label.trim().is_empty() && c.time_sec >= 0.0);
        meta.cue_markers.sort_by(|a, b| a.time_sec.partial_cmp(&b.time_sec).unwrap_or(std::cmp::Ordering::Equal));
        data.audio_meta.insert(media_id, meta);
        persist_audio_meta(self.db.as_ref(), &data.audio_meta);
        Ok(build_live_update(&data))
    }
}
