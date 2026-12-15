use rusqlite::{Connection, OpenFlags};
use std::collections::HashMap;
use std::path::Path;

use crate::state::models::PresentationItem;

use super::ew_paradox::{find_paradox_song_files, read_easyworship_paradox};
use super::ew_rtf::parse_ew_rtf;

/// Load songs from an EasyWorship Data directory:
/// - EasyWorship 6/7 SQLite (`Songs.db` + `SongWords.db`)
/// - EasyWorship 2007/2009 Borland Paradox (`Songs.DB` + `Songs.MB`)
pub fn read_easyworship_folder(folder: &Path) -> Result<Vec<PresentationItem>, String> {
    let songs_path = folder.join("Songs.db");
    let words_path = folder.join("SongWords.db");

    if !songs_path.exists() || !words_path.exists() {
        if let Some((paradox_db, paradox_mb)) = find_paradox_song_files(folder) {
            return read_easyworship_paradox(&paradox_db, &paradox_mb);
        }
        return Err(
            "Folder must contain EasyWorship 6/7 (Songs.db + SongWords.db) or EasyWorship 2007/2009 (Songs.DB + Songs.MB)"
                .to_string(),
        );
    }

    let words_conn = Connection::open_with_flags(&words_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("Cannot open SongWords.db: {e}"))?;
    let mut words_map: HashMap<i64, String> = HashMap::new();
    {
        let mut stmt = words_conn
            .prepare("SELECT song_id, words FROM word WHERE song_id IS NOT NULL")
            .map_err(|e| format!("Failed reading SongWords.db: {e}"))?;
        let rows = stmt
            .query_map([], |row| {
                let id: i64 = row.get(0)?;
                let rtf: String = row.get::<_, Option<String>>(1)?.unwrap_or_default();
                Ok((id, rtf))
            })
            .map_err(|e| e.to_string())?;
        for r in rows.flatten() {
            words_map.insert(r.0, r.1);
        }
    }

    let songs_conn = Connection::open_with_flags(&songs_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("Cannot open Songs.db: {e}"))?;

    let mut stmt = songs_conn
        .prepare("SELECT rowid, song_uid, title, COALESCE(author, '') FROM song")
        .map_err(|e| format!("Failed reading Songs.db: {e}"))?;

    let rows = stmt
        .query_map([], |row| {
            let rowid: i64 = row.get(0)?;
            let uid: Option<String> = row.get(1)?;
            let title: String = row.get(2)?;
            let author: String = row.get(3)?;
            Ok((rowid, uid, title, author))
        })
        .map_err(|e| e.to_string())?;

    let mut items = Vec::new();
    for row in rows.flatten() {
        let (rowid, uid, raw_title, raw_author) = row;
        let clean_title = raw_title.trim().to_string();
        if clean_title.is_empty() {
            continue;
        }
        let rtf = words_map.get(&rowid).map(String::as_str).unwrap_or("");
        let slides = parse_ew_rtf(rtf);
        let id = uid
            .filter(|s| !s.trim().is_empty())
            .map(|s| format!("ew-{s}"))
            .unwrap_or_else(|| format!("ew-{rowid}"));

        items.push(PresentationItem {
            id,
            title: clean_title,
            kind: "song".into(),
            author: if raw_author.trim().is_empty() {
                "EasyWorship".into()
            } else {
                raw_author.trim().to_string()
            },
            background_preset: "slate-amber".into(),
            slides,
            ..Default::default()
        });
    }

    Ok(items)
}
