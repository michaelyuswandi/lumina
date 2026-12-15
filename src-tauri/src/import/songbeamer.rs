use std::collections::HashMap;

use crate::state::models::{PresentationItem, Slide};

use super::helpers::{abbreviate_label, make_song_item, normalize_newlines};

/// Parse a SongBeamer `.sng` file.
/// Supports `#Title=`, `#Author=`, `#CCLI=`, `#VerseOrder=`, slide breaks (`---` / `--`), and section markers.
pub fn parse_songbeamer(raw: &str, fallback_title: &str, seq: usize) -> Result<PresentationItem, String> {
    let norm = normalize_newlines(raw);
    let mut title = String::new();
    let mut author = String::new();
    let mut ccli = String::new();
    let mut verse_order = String::new();

    let mut body_lines: Vec<&str> = Vec::new();
    let mut in_body = false;

    for line in norm.lines() {
        if !in_body {
            let trimmed = line.trim();
            if trimmed == "---" {
                in_body = true;
                continue;
            }
            if let Some(rest) = trimmed.strip_prefix('#') {
                if let Some((k, v)) = rest.split_once('=') {
                    match k.trim().to_ascii_lowercase().as_str() {
                        "title" => title = v.trim().to_string(),
                        "author" | "melody" | "text" => {
                            if author.is_empty() && !v.trim().is_empty() {
                                author = v.trim().to_string();
                            }
                        }
                        "ccli" => ccli = v.trim().to_string(),
                        "verseorder" => verse_order = v.trim().to_string(),
                        _ => {}
                    }
                }
                continue;
            }
            if !trimmed.is_empty() {
                in_body = true;
                body_lines.push(line);
            }
        } else {
            body_lines.push(line);
        }
    }

    let mut raw_slides: Vec<(String, String, String)> = Vec::new(); // (section_key, label, text)
    let mut cur_section = String::new();
    let mut cur_lines: Vec<String> = Vec::new();

    let flush = |out: &mut Vec<(String, String, String)>, sec: &str, buf: &mut Vec<String>| {
        if buf.is_empty() {
            return;
        }
        let idx = out.len() + 1;
        let lbl = if sec.is_empty() {
            format!("S{idx}")
        } else {
            abbreviate_label(sec)
        };
        let key = if sec.is_empty() {
            lbl.clone()
        } else {
            sec.to_string()
        };
        out.push((key, lbl, buf.join("\n")));
        buf.clear();
    };

    for line in body_lines {
        let trimmed = line.trim();
        if trimmed == "---" || trimmed == "--" || trimmed == "--A" {
            flush(&mut raw_slides, &cur_section, &mut cur_lines);
            if trimmed == "---" {
                cur_section.clear();
            }
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        // Strip SongBeamer language prefix markers like `#1 `, `#2 `, `##1 `
        let clean = strip_lang_prefix(trimmed);
        if cur_lines.is_empty() && looks_like_sng_section(clean) {
            cur_section = clean.to_string();
            continue;
        }
        cur_lines.push(clean.to_string());
    }
    flush(&mut raw_slides, &cur_section, &mut cur_lines);

    if raw_slides.is_empty() {
        return Err("No slides found in SongBeamer .sng file".into());
    }

    // Apply #VerseOrder= if present and matches section keys
    let mut slides: Vec<Slide> = Vec::new();
    let order_keys: Vec<String> = verse_order
        .split(',')
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    if !order_keys.is_empty() {
        let mut by_section: HashMap<String, Vec<(String, String, String)>> = HashMap::new();
        for entry in &raw_slides {
            by_section
                .entry(entry.0.to_ascii_lowercase())
                .or_default()
                .push(entry.clone());
        }
        for key in &order_keys {
            if let Some(entries) = by_section.get(key) {
                for (sec, lbl, txt) in entries {
                    let idx = slides.len() + 1;
                    slides.push(Slide {
                        id: format!("sng-s-{idx}"),
                        label: lbl.clone(),
                        lines: txt.clone(),
                        group_label: Some(sec.clone()),
                        ..Default::default()
                    });
                }
            }
        }
    }

    if slides.is_empty() {
        for (sec, lbl, txt) in raw_slides {
            let idx = slides.len() + 1;
            slides.push(Slide {
                id: format!("sng-s-{idx}"),
                label: lbl,
                lines: txt,
                group_label: Some(sec),
                ..Default::default()
            });
        }
    }

    if !ccli.is_empty() {
        if let Some(first) = slides.first_mut() {
            first.notes = format!("CCLI #{ccli}");
        }
    }

    let final_title = if title.is_empty() { fallback_title } else { &title };
    let final_author = if author.is_empty() { "SongBeamer" } else { &author };
    Ok(make_song_item("sng", final_title, final_author, slides, seq))
}

fn strip_lang_prefix(line: &str) -> &str {
    let s = line.trim();
    if let Some(rest) = s.strip_prefix("##") {
        if let Some((num, tail)) = rest.split_once(' ') {
            if num.chars().all(|c| c.is_ascii_digit()) {
                return tail.trim();
            }
        }
    } else if let Some(rest) = s.strip_prefix('#') {
        if let Some((num, tail)) = rest.split_once(' ') {
            if num.chars().all(|c| c.is_ascii_digit()) {
                return tail.trim();
            }
        }
    }
    s
}

fn looks_like_sng_section(line: &str) -> bool {
    if line.len() > 24 {
        return false;
    }
    let lower = line.to_ascii_lowercase();
    let prefixes = [
        "verse", "vers", "strophe", "chorus", "refrain", "pre-chorus",
        "bridge", "ending", "outro", "intro", "tag", "misc", "unbenannt",
    ];
    prefixes.iter().any(|p| {
        lower == *p
            || lower
                .strip_prefix(p)
                .map(|r| r.trim().chars().all(|c| c.is_ascii_digit()))
                .unwrap_or(false)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_songbeamer_with_verse_order() {
        let sng = "#LangCount=1\n#Title=Bapa Engkau Sungguh Baik\n#Author=Bambang Irwanto\n#VerseOrder=Verse 1,Chorus,Verse 1\n---\nVerse 1\nBapa Engkau sungguh baik\nKasih-Mu melimpah di hidupku\n---\nChorus\nKu naikkan syukur pada-Mu\n";
        let item = parse_songbeamer(sng, "fallback", 1).unwrap();
        assert_eq!(item.title, "Bapa Engkau Sungguh Baik");
        assert_eq!(item.author, "Bambang Irwanto");
        assert_eq!(item.slides.len(), 3);
        assert_eq!(item.slides[0].label, "V1");
        assert_eq!(item.slides[1].label, "C");
        assert_eq!(item.slides[2].label, "V1");
    }
}
