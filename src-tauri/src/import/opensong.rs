use std::collections::HashMap;

use crate::state::models::{PresentationItem, Slide};

use super::helpers::{
    abbreviate_label, decode_xml_entities, extract_xml_tag_body, make_song_item, normalize_newlines,
    strip_cdata,
};

/// Parse an OpenSong XML file (`.opensong` or XML with `<song><title>...<lyrics>[V1]...`).
/// Lines starting with `.` are chord lines (stored in `slide.notes`); space-prefixed lines are clean lyrics.
pub fn parse_opensong(raw: &str, fallback_title: &str, seq: usize) -> Result<PresentationItem, String> {
    let norm = normalize_newlines(raw);
    let title = extract_xml_tag_body(&norm, "title")
        .map(|s| decode_xml_entities(strip_cdata(s)).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| fallback_title.to_string());
    let author = extract_xml_tag_body(&norm, "author")
        .map(|s| decode_xml_entities(strip_cdata(s)).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "OpenSong".to_string());
    let presentation = extract_xml_tag_body(&norm, "presentation")
        .map(|s| decode_xml_entities(strip_cdata(s)).trim().to_string())
        .unwrap_or_default();
    let key_sig = extract_xml_tag_body(&norm, "key")
        .map(|s| decode_xml_entities(strip_cdata(s)).trim().to_string())
        .unwrap_or_default();
    let ccli = extract_xml_tag_body(&norm, "ccli")
        .map(|s| decode_xml_entities(strip_cdata(s)).trim().to_string())
        .unwrap_or_default();

    let lyrics_raw = extract_xml_tag_body(&norm, "lyrics")
        .map(|s| decode_xml_entities(strip_cdata(s)))
        .ok_or_else(|| "OpenSong XML missing <lyrics> tag".to_string())?;

    let mut sections_ordered: Vec<(String, Vec<(String, String)>)> = Vec::new();
    let mut sections_map: HashMap<String, Vec<(String, String)>> = HashMap::new();

    let mut cur_tag = "V1".to_string();
    let mut cur_lyrics: Vec<String> = Vec::new();
    let mut cur_notes: Vec<String> = Vec::new();
    let mut cur_blocks: Vec<(String, String)> = Vec::new();

    let flush_block = |lbuf: &mut Vec<String>, nbuf: &mut Vec<String>, blocks: &mut Vec<(String, String)>| {
        if lbuf.is_empty() {
            nbuf.clear();
            return;
        }
        blocks.push((lbuf.join("\n"), nbuf.join("\n")));
        lbuf.clear();
        nbuf.clear();
    };

    let flush_section = |tag: &str,
                         blocks: &mut Vec<(String, String)>,
                         ordered: &mut Vec<(String, Vec<(String, String)>)>,
                         map: &mut HashMap<String, Vec<(String, String)>>| {
        if blocks.is_empty() {
            return;
        }
        let cloned = std::mem::take(blocks);
        map.insert(tag.to_ascii_uppercase(), cloned.clone());
        ordered.push((tag.to_string(), cloned));
    };

    for raw_line in lyrics_raw.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            flush_block(&mut cur_lyrics, &mut cur_notes, &mut cur_blocks);
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            flush_block(&mut cur_lyrics, &mut cur_notes, &mut cur_blocks);
            flush_section(&cur_tag, &mut cur_blocks, &mut sections_ordered, &mut sections_map);
            cur_tag = trimmed
                .trim_matches(|c| c == '[' || c == ']')
                .trim()
                .to_string();
            if cur_tag.is_empty() {
                cur_tag = "V1".into();
            }
            continue;
        }
        if trimmed.starts_with(';') {
            // Comment line
            continue;
        }
        if let Some(chords) = raw_line.strip_prefix('.') {
            let c = chords.trim();
            if !c.is_empty() {
                cur_notes.push(c.to_string());
            }
            continue;
        }
        if trimmed == "||" || trimmed == "---" {
            // OpenSong explicit slide break
            flush_block(&mut cur_lyrics, &mut cur_notes, &mut cur_blocks);
            continue;
        }
        // Standard OpenSong lyric line starts with space or digit (multi-verse), strip underscores used for spacing
        let lyric = raw_line
            .trim_start_matches([' ', '\t'])
            .replace('_', "")
            .replace("||", "\n")
            .trim()
            .to_string();
        if !lyric.is_empty() {
            cur_lyrics.push(lyric.clone());
            cur_notes.push(lyric);
        }
    }
    flush_block(&mut cur_lyrics, &mut cur_notes, &mut cur_blocks);
    flush_section(&cur_tag, &mut cur_blocks, &mut sections_ordered, &mut sections_map);

    if sections_ordered.is_empty() {
        return Err("No lyrics sections found in OpenSong file".into());
    }

    let pres_order: Vec<String> = presentation
        .split_whitespace()
        .map(|t| t.trim().to_ascii_uppercase())
        .filter(|t| sections_map.contains_key(t))
        .collect();

    let mut slides: Vec<Slide> = Vec::new();
    let push_blocks = |slides: &mut Vec<Slide>, tag: &str, blocks: &[(String, String)]| {
        for (lines, notes) in blocks {
            let idx = slides.len() + 1;
            let has_chords = notes != lines;
            slides.push(Slide {
                id: format!("os-s-{idx}"),
                label: abbreviate_label(tag),
                lines: lines.clone(),
                notes: if has_chords { notes.clone() } else { String::new() },
                group_label: Some(tag.to_string()),
                ..Default::default()
            });
        }
    };

    if !pres_order.is_empty() {
        for key in pres_order {
            if let Some(blocks) = sections_map.get(&key) {
                push_blocks(&mut slides, &key, blocks);
            }
        }
    } else {
        for (tag, blocks) in &sections_ordered {
            push_blocks(&mut slides, tag, blocks);
        }
    }

    let mut meta = Vec::new();
    if !key_sig.is_empty() { meta.push(format!("Key: {key_sig}")); }
    if !ccli.is_empty() { meta.push(format!("CCLI #{ccli}")); }
    if !meta.is_empty() {
        let header = meta.join(" • ");
        if let Some(first) = slides.first_mut() {
            first.notes = if first.notes.is_empty() {
                header
            } else {
                format!("{header}\n{}", first.notes)
            };
        }
    }

    Ok(make_song_item("os", &title, &author, slides, seq))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_opensong_with_presentation_order_and_chords() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <song>
          <title>How Great Is Our God</title>
          <author>Chris Tomlin</author>
          <key>C</key>
          <presentation>V1 C V1</presentation>
          <lyrics>[V1]
.C                Am7
 The splendor of a King
.F2
 Clothed in majesty
[C]
.C
 How great is our God</lyrics>
        </song>"#;
        let item = parse_opensong(xml, "fallback", 1).unwrap();
        assert_eq!(item.title, "How Great Is Our God");
        assert_eq!(item.author, "Chris Tomlin");
        assert_eq!(item.slides.len(), 3);
        assert_eq!(item.slides[0].label, "V1");
        assert_eq!(item.slides[0].lines, "The splendor of a King\nClothed in majesty");
        assert!(item.slides[0].notes.contains("Key: C"));
        assert!(item.slides[0].notes.contains("Am7"));
        assert_eq!(item.slides[1].label, "C");
        assert_eq!(item.slides[2].label, "V1");
    }
}
