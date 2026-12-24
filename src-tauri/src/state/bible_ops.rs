use std::path::Path;

use crate::bible::books::{BibleBookInfo, BibleStatus, BibleVerse};
use crate::bible::parser::parse_bible_file;

use super::models::{PresentationItem, ProjectionSnapshot, ScheduleEntry, Slide};
use super::projection::{build_snapshot, AppState};

impl AppState {
    pub fn bible_status(&self) -> Result<BibleStatus, String> {
        let Some(db) = &self.db else {
            return Ok(BibleStatus { total_verses: 0, versions: Vec::new() });
        };
        db.bible_status()
    }

    pub fn list_bible_books(&self, version: Option<String>) -> Result<Vec<BibleBookInfo>, String> {
        let Some(db) = &self.db else {
            return Ok(Vec::new());
        };
        db.list_bible_books(version.as_deref())
    }

    pub fn search_bible(
        &self,
        query: String,
        version: Option<String>,
        book: Option<String>,
        chapter: Option<u32>,
        verse_start: Option<u32>,
        verse_end: Option<u32>,
    ) -> Result<Vec<BibleVerse>, String> {
        let Some(db) = &self.db else {
            return Ok(Vec::new());
        };
        db.search_bible(
            &query,
            version.as_deref(),
            book.as_deref(),
            chapter,
            verse_start,
            verse_end,
        )
    }

    pub fn import_bible_file(&self, path: String, version: String) -> Result<BibleStatus, String> {
        let verses = parse_bible_file(Path::new(&path), &version)?;
        let Some(db) = &self.db else {
            return Err("Database unavailable".into());
        };
        db.insert_bible_verses(&verses)?;
        db.bible_status()
    }

    /// Creates a Scripture PresentationItem (1 verse per slide) and routes to preview/live/schedule.
    pub fn project_bible_verses(
        &self,
        verses: Vec<BibleVerse>,
        action: String,
        index: Option<usize>,
    ) -> Result<ProjectionSnapshot, String> {
        if verses.is_empty() {
            return Err("Select at least one Bible verse".into());
        }
        let first = &verses[0];
        let last = &verses[verses.len() - 1];
        let ref_label = if verses.len() == 1 || (first.chapter == last.chapter && first.verse == last.verse) {
            format!("{} {}:{}", first.book, first.chapter, first.verse)
        } else if first.book == last.book && first.chapter == last.chapter {
            format!("{} {}:{}-{}", first.book, first.chapter, first.verse, last.verse)
        } else {
            format!("{} {}:{}–{}:{}", first.book, first.chapter, first.verse, last.chapter, last.verse)
        };
        let slug: String = ref_label
            .to_ascii_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let item_id = format!("bible-{}-{}", first.version.to_ascii_lowercase(), slug);

        let slides: Vec<Slide> = verses
            .iter()
            .flat_map(|v| {
                let chunks = split_long_verse(&v.text, 220);
                let multi = chunks.len() > 1;
                chunks.into_iter().enumerate().map(move |(ci, chunk)| {
                    let suffix = if multi {
                        format!("{}", (b'a' + (ci.min(25) as u8)) as char)
                    } else {
                        String::new()
                    };
                    Slide {
                        id: format!("bv-{}-{}-{}{}", v.book_order, v.chapter, v.verse, suffix),
                        label: format!("{}:{}{}", v.chapter, v.verse, suffix),
                        lines: format!("{chunk}\n\n— {} {}:{} ({})", v.book, v.chapter, v.verse, v.version),
                        ..Default::default()
                    }
                })
            })
            .collect();

        let item = PresentationItem {
            id: item_id.clone(),
            title: format!("{ref_label} ({})", first.version),
            kind: "scripture".into(),
            author: format!("Bible {}", first.version),
            background_preset: "deep-ocean".into(),
            slides,
            ..Default::default()
        };

        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        if let Some(pos) = data.library.iter().position(|i| i.id == item_id) {
            data.library[pos] = item.clone();
        } else {
            data.library.push(item.clone());
        }
        if let Some(db) = &self.db {
            let _ = db.save_item(&item);
        }

        match action.as_str() {
            "live" => {
                data.preview_item_id = Some(item_id.clone());
                data.preview_slide_index = 0;
                data.live_item_id = Some(item_id);
                data.live_slide_index = 0;
                data.live_reveal_step = 0;
                data.live_frozen_item = Some(item);
                super::go_live_ops::preserve_override_on_live_change(&mut data);
            }
            "schedule" => {
                data.next_seq += 1;
                let entry_id = format!("sch-{}", data.next_seq);
                let pos = index.map(|i| i.min(data.schedule.len())).unwrap_or(data.schedule.len());
                data.schedule.insert(
                    pos,
                    ScheduleEntry {
                        entry_id,
                        item_id: item_id.clone(),
                        inline_item: None,
                        section_header: None,
                        section_color: None,
                        on_live_prop_actions: Vec::new(),
                    },
                );
                data.preview_item_id = Some(item_id);
                data.preview_slide_index = 0;
                if let Some(db) = &self.db {
                    let _ = db.save_schedule(&data.schedule);
                }
            }
            _ => {
                data.preview_item_id = Some(item_id);
                data.preview_slide_index = 0;
            }
        }
        Ok(build_snapshot(&data))
    }
}

fn split_long_verse(text: &str, max_chars: usize) -> Vec<String> {
    let clean = text.trim();
    if clean.chars().count() <= max_chars {
        return vec![clean.to_string()];
    }
    let mut parts = Vec::new();
    let mut cur = String::new();
    for word in clean.split_whitespace() {
        let next_len = if cur.is_empty() { word.chars().count() } else { cur.chars().count() + 1 + word.chars().count() };
        if !cur.is_empty() && next_len > max_chars {
            parts.push(cur.trim().to_string());
            cur.clear();
        }
        if !cur.is_empty() { cur.push(' '); }
        cur.push_str(word);
    }
    if !cur.trim().is_empty() {
        parts.push(cur.trim().to_string());
    }
    if parts.is_empty() { vec![clean.to_string()] } else { parts }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_long_verse_keeps_short_and_splits_long() {
        let short = "Karena begitu besar kasih Allah akan dunia ini.";
        assert_eq!(split_long_verse(short, 220), vec![short]);
        let long = "Pada waktu itu juga dipanggillah panitera-panitera raja, dalam bulan yang ketiga, yakni bulan Siwan, pada tanggal dua puluh tiga, dan sesuai dengan segala yang diperintahkan Mordekhai ditulislah surat kepada orang Yahudi dan kepada para wakil pemerintah, para bupati dan para pembesar daerah.";
        let chunks = split_long_verse(long, 140);
        assert!(chunks.len() >= 2);
        assert!(chunks.iter().all(|c| c.chars().count() <= 140));
    }
}
