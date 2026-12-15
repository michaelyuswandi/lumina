use std::collections::HashMap;
use std::path::Path;

use rusqlite::{Connection, OpenFlags};

use crate::state::models::{PresentationItem, Slide};

use super::helpers::{abbreviate_label, decode_xml_entities, extract_xml_attr, strip_cdata};

/// Read songs from an OpenLP `songs.sqlite` database.
pub fn read_openlp_database(db_path: &Path) -> Result<Vec<PresentationItem>, String> {
    if !db_path.exists() {
        return Err(format!("OpenLP database not found: {}", db_path.display()));
    }
    let conn = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("Cannot open OpenLP database: {e}"))?;

    // Map song_id -> authors
    let mut authors_map: HashMap<i64, Vec<String>> = HashMap::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT a_s.song_id, a.display_name FROM authors_songs a_s JOIN authors a ON a.id = a_s.author_id",
    ) {
        if let Ok(rows) = stmt.query_map([], |row| {
            let sid: i64 = row.get(0)?;
            let name: String = row.get::<_, Option<String>>(1)?.unwrap_or_default();
            Ok((sid, name))
        }) {
            for r in rows.flatten() {
                let n = r.1.trim().to_string();
                if !n.is_empty() {
                    authors_map.entry(r.0).or_default().push(n);
                }
            }
        }
    }

    let mut stmt = conn
        .prepare("SELECT id, title, lyrics, COALESCE(verse_order, ''), COALESCE(ccli_number, '') FROM songs")
        .map_err(|e| format!("Not a valid OpenLP songs.sqlite table: {e}"))?;

    let rows = stmt
        .query_map([], |row| {
            let id: i64 = row.get(0)?;
            let title: String = row.get::<_, Option<String>>(1)?.unwrap_or_default();
            let lyrics: String = row.get::<_, Option<String>>(2)?.unwrap_or_default();
            let verse_order: String = row.get::<_, Option<String>>(3)?.unwrap_or_default();
            let ccli: String = row.get::<_, Option<String>>(4)?.unwrap_or_default();
            Ok((id, title, lyrics, verse_order, ccli))
        })
        .map_err(|e| e.to_string())?;

    let mut items = Vec::new();
    for row in rows.flatten() {
        let (song_id, raw_title, raw_lyrics, verse_order, ccli) = row;
        let clean_title = raw_title.trim().to_string();
        if clean_title.is_empty() {
            continue;
        }
        let mut slides = parse_openlp_lyrics_xml(&raw_lyrics, &verse_order);
        if slides.is_empty() {
            continue;
        }
        if !ccli.trim().is_empty() {
            slides[0].notes = format!("CCLI #{}", ccli.trim());
        }
        let author = authors_map
            .get(&song_id)
            .map(|list| list.join(", "))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "OpenLP".into());

        items.push(PresentationItem {
            id: format!("openlp-{song_id}"),
            title: clean_title,
            kind: "song".into(),
            author,
            background_preset: "slate-amber".into(),
            slides,
            ..Default::default()
        });
    }

    Ok(items)
}

/// Parse OpenLP internal lyrics XML (`<song><lyrics><verse type="v" label="1"><![CDATA[...]]></verse></lyrics></song>`).
/// Splits `[---]` slide-break markers inside a verse into multiple slides.
pub fn parse_openlp_lyrics_xml(xml: &str, verse_order: &str) -> Vec<Slide> {
    let mut ordered: Vec<(String, Vec<String>)> = Vec::new();
    let mut by_key: HashMap<String, Vec<String>> = HashMap::new();

    let mut pos = 0usize;
    while let Some(rel) = xml[pos..].find("<verse") {
        let start = pos + rel;
        let Some(gt_rel) = xml[start..].find('>') else { break };
        let tag = &xml[start..start + gt_rel + 1];
        let body_start = start + gt_rel + 1;
        if tag.ends_with("/>") {
            pos = body_start;
            continue;
        }
        let Some(end_rel) = xml[body_start..].find("</verse>") else { break };
        let body = &xml[body_start..body_start + end_rel];
        pos = body_start + end_rel + "</verse>".len();

        let vtype = extract_xml_attr(tag, "type").unwrap_or("v").trim();
        let vlabel = extract_xml_attr(tag, "label").unwrap_or("1").trim();
        let key = format!("{vtype}{vlabel}").to_ascii_lowercase();
        let raw_text = decode_xml_entities(strip_cdata(body));
        let chunks: Vec<String> = raw_text
            .split("[---]")
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty())
            .collect();
        if !chunks.is_empty() {
            by_key.insert(key.clone(), chunks.clone());
            ordered.push((key, chunks));
        }
    }

    let mut slides: Vec<Slide> = Vec::new();
    let seq: Vec<String> = verse_order
        .split_whitespace()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|k| by_key.contains_key(k))
        .collect();

    if !seq.is_empty() {
        for key in seq {
            if let Some(chunks) = by_key.get(&key) {
                for text in chunks {
                    let idx = slides.len() + 1;
                    slides.push(Slide {
                        id: format!("olp-s-{idx}"),
                        label: abbreviate_label(&key),
                        lines: text.clone(),
                        group_label: Some(key.to_ascii_uppercase()),
                        ..Default::default()
                    });
                }
            }
        }
    } else {
        for (key, chunks) in ordered {
            for text in chunks {
                let idx = slides.len() + 1;
                slides.push(Slide {
                    id: format!("olp-s-{idx}"),
                    label: abbreviate_label(&key),
                    lines: text,
                    group_label: Some(key.to_ascii_uppercase()),
                    ..Default::default()
                });
            }
        }
    }

    slides
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_openlp_lyrics_xml_with_cdata_and_order() {
        let xml = r#"<?xml version='1.0' encoding='UTF-8'?><song version="1.0"><lyrics><verse type="v" label="1"><![CDATA[Kasih pasti lemah lembut]]></verse><verse type="c" label="1"><![CDATA[Ajarilah kami ini saling mengasihi]]></verse></lyrics></song>"#;
        let slides = parse_openlp_lyrics_xml(xml, "v1 c1 v1");
        assert_eq!(slides.len(), 3);
        assert_eq!(slides[0].label, "V1");
        assert_eq!(slides[1].label, "C1");
        assert_eq!(slides[2].lines, "Kasih pasti lemah lembut");
    }
}
