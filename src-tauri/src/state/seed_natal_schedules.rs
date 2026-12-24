use serde::Deserialize;

use crate::db::Database;

use super::models::{PresentationItem, ScheduleEntry};
use super::schedule_library_ops::SavedScheduleRecord;

const SEED_KEY: &str = "natal_2026_schedules_v1_seeded";
const KV_SAVED_SCHEDULES: &str = "saved_schedules";
const SEED_JSON: &str = include_str!("seed_natal_2026.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NatalSeedPayload {
    songs: Vec<PresentationItem>,
    schedules: Vec<SavedScheduleRecord>,
}

fn load_seed() -> Result<NatalSeedPayload, String> {
    serde_json::from_str(SEED_JSON).map_err(|e| format!("Invalid natal 2026 seed JSON: {e}"))
}

pub fn ensure_natal_2026(
    db: &Database,
    items: &mut Vec<PresentationItem>,
    schedule: &mut Vec<ScheduleEntry>,
) {
    if db.load_kv(SEED_KEY).ok().flatten().as_deref() == Some("1") {
        return;
    }
    let Ok(seed) = load_seed() else { return };

    for song in &seed.songs {
        let _ = db.save_item(song);
        if let Some(pos) = items.iter().position(|i| i.id == song.id) {
            items[pos] = song.clone();
        } else {
            items.insert(0, song.clone());
        }
    }

    let mut saved: Vec<SavedScheduleRecord> = db
        .load_kv(KV_SAVED_SCHEDULES)
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();

    for rec in &seed.schedules {
        if let Some(pos) = saved.iter().position(|r| r.id == rec.id) {
            saved[pos] = rec.clone();
        } else {
            saved.push(rec.clone());
        }
    }
    if let Ok(raw) = serde_json::to_string(&saved) {
        let _ = db.save_kv(KV_SAVED_SCHEDULES, &raw);
    }

    if schedule.is_empty() {
        if let Some(s25) = seed.schedules.iter().find(|r| r.id == "schlib-natal-25-2026") {
            *schedule = s25.entries.clone();
            let _ = db.save_schedule(schedule);
        }
    }

    let _ = db.save_kv(SEED_KEY, "1");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natal_2026_seed_parses_and_links_all_songs() {
        let seed = load_seed().expect("seed_natal_2026.json must parse");
        assert_eq!(seed.songs.len(), 13);
        assert_eq!(seed.schedules.len(), 2);
        let ids: std::collections::HashSet<&str> =
            seed.songs.iter().map(|s| s.id.as_str()).collect();
        for song in &seed.songs {
            assert!(!song.slides.is_empty(), "Song {} has no slides", song.id);
        }
        for sch in &seed.schedules {
            for e in &sch.entries {
                if e.section_header.is_none() {
                    assert!(
                        ids.contains(e.item_id.as_str()),
                        "Schedule {} references missing song {}",
                        sch.id,
                        e.item_id
                    );
                }
            }
        }
    }
}
