use crate::state::models::{PresentationItem, Slide};

use super::helpers::{abbreviate_label, make_song_item, normalize_newlines};

/// Parse a ChordPro song (`.cho`, `.chopro`, `.chordpro`, `.crd`).
/// Clean lyrics go into `slide.lines` for Main projection; chorded lyrics + Key/Tempo go into `slide.notes` for Stage Monitor.
pub fn parse_chordpro(raw: &str, fallback_title: &str, seq: usize) -> Result<PresentationItem, String> {
    let norm = normalize_newlines(raw);
    let mut title = String::new();
    let mut author = String::new();
    let mut key_sig = String::new();
    let mut tempo = String::new();
    let mut ccli = String::new();

    let mut slides: Vec<Slide> = Vec::new();
    let mut cur_label = String::new();
    let mut cur_group: Option<String> = None;
    let mut lyric_buf: Vec<String> = Vec::new();
    let mut chord_buf: Vec<String> = Vec::new();
    let mut verse_num = 0usize;

    let flush = |slides: &mut Vec<Slide>,
                 lbl: &mut String,
                 grp: &mut Option<String>,
                 lbuf: &mut Vec<String>,
                 cbuf: &mut Vec<String>,
                 vnum: &mut usize| {
        if lbuf.is_empty() {
            cbuf.clear();
            return;
        }
        let idx = slides.len() + 1;
        let label = if lbl.is_empty() {
            *vnum += 1;
            format!("V{}", *vnum)
        } else {
            lbl.clone()
        };
        let has_chords = cbuf.iter().any(|l| l.contains('[') && l.contains(']'));
        slides.push(Slide {
            id: format!("cho-s-{idx}"),
            label,
            lines: lbuf.join("\n"),
            notes: if has_chords { cbuf.join("\n") } else { String::new() },
            group_label: grp.clone(),
            ..Default::default()
        });
        lbuf.clear();
        cbuf.clear();
    };

    for raw_line in norm.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            flush(&mut slides, &mut cur_label, &mut cur_group, &mut lyric_buf, &mut chord_buf, &mut verse_num);
            continue;
        }
        if trimmed.starts_with('#') {
            continue;
        }
        if let Some(dir) = trimmed.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            let (cmd_raw, arg_raw) = dir
                .split_once(':')
                .map(|(a, b)| (a.trim(), b.trim()))
                .unwrap_or((dir.trim(), ""));
            let cmd = cmd_raw.to_ascii_lowercase();
            match cmd.as_str() {
                "title" | "t" => title = arg_raw.to_string(),
                "artist" | "a" | "composer" | "author" | "lyricist" => {
                    if author.is_empty() {
                        author = arg_raw.to_string();
                    }
                }
                "key" => key_sig = arg_raw.to_string(),
                "tempo" => tempo = arg_raw.to_string(),
                "ccli" => ccli = arg_raw.to_string(),
                "start_of_chorus" | "soc" => {
                    flush(&mut slides, &mut cur_label, &mut cur_group, &mut lyric_buf, &mut chord_buf, &mut verse_num);
                    let g = if arg_raw.is_empty() { "Chorus" } else { arg_raw };
                    cur_group = Some(g.to_string());
                    cur_label = abbreviate_label(g);
                }
                "start_of_verse" | "sov" => {
                    flush(&mut slides, &mut cur_label, &mut cur_group, &mut lyric_buf, &mut chord_buf, &mut verse_num);
                    if arg_raw.is_empty() {
                        verse_num += 1;
                        cur_group = Some(format!("Verse {verse_num}"));
                        cur_label = format!("V{verse_num}");
                    } else {
                        cur_group = Some(arg_raw.to_string());
                        cur_label = abbreviate_label(arg_raw);
                    }
                }
                "start_of_bridge" | "sob" => {
                    flush(&mut slides, &mut cur_label, &mut cur_group, &mut lyric_buf, &mut chord_buf, &mut verse_num);
                    let g = if arg_raw.is_empty() { "Bridge" } else { arg_raw };
                    cur_group = Some(g.to_string());
                    cur_label = abbreviate_label(g);
                }
                "end_of_chorus" | "eoc" | "end_of_verse" | "eov" | "end_of_bridge" | "eob" => {
                    flush(&mut slides, &mut cur_label, &mut cur_group, &mut lyric_buf, &mut chord_buf, &mut verse_num);
                    cur_label.clear();
                    cur_group = None;
                }
                "comment" | "c" | "comment_italic" | "ci" | "comment_box" | "cb" => {
                    if !arg_raw.is_empty() {
                        flush(&mut slides, &mut cur_label, &mut cur_group, &mut lyric_buf, &mut chord_buf, &mut verse_num);
                        cur_group = Some(arg_raw.to_string());
                        cur_label = abbreviate_label(arg_raw);
                    }
                }
                _ => {}
            }
            continue;
        }

        if let Some(sec_label) = parse_bracket_section_header(trimmed) {
            flush(&mut slides, &mut cur_label, &mut cur_group, &mut lyric_buf, &mut chord_buf, &mut verse_num);
            cur_group = Some(sec_label.to_string());
            cur_label = abbreviate_label(sec_label);
            continue;
        }

        let clean = strip_inline_chords(trimmed);
        if !clean.is_empty() {
            lyric_buf.push(clean);
            chord_buf.push(trimmed.to_string());
        } else if trimmed.contains('[') {
            // Pure instrumental chord line -> stage notes only
            chord_buf.push(trimmed.to_string());
        }
    }
    flush(&mut slides, &mut cur_label, &mut cur_group, &mut lyric_buf, &mut chord_buf, &mut verse_num);

    if slides.is_empty() {
        return Err("No lyrics found in ChordPro file".into());
    }

    let mut meta_parts = Vec::new();
    if !key_sig.is_empty() { meta_parts.push(format!("Key: {key_sig}")); }
    if !tempo.is_empty() { meta_parts.push(format!("Tempo: {tempo}")); }
    if !ccli.is_empty() { meta_parts.push(format!("CCLI #{ccli}")); }
    if !meta_parts.is_empty() {
        let header = meta_parts.join(" • ");
        if let Some(first) = slides.first_mut() {
            if first.notes.is_empty() {
                first.notes = header;
            } else {
                first.notes = format!("{header}\n{}", first.notes);
            }
        }
    }

    let final_title = if title.is_empty() { fallback_title } else { &title };
    let final_author = if author.is_empty() { "ChordPro" } else { &author };
    Ok(make_song_item("cho", final_title, final_author, slides, seq))
}

/// Detect single-line bracketed section headers like `[Chorus]` or `[Verse 1]` (not chords like `[G]`).
fn parse_bracket_section_header(line: &str) -> Option<&str> {
    let inner = line.strip_prefix('[')?.strip_suffix(']')?.trim();
    if inner.is_empty() || inner.contains('[') || inner.contains(']') || inner.len() > 28 {
        return None;
    }
    let lower = inner.to_ascii_lowercase();
    let prefixes = [
        "verse", "chorus", "pre-chorus", "pre chorus", "prechorus", "bridge",
        "tag", "ending", "outro", "intro", "interlude", "refrain", "reff", "bait",
    ];
    let matched = prefixes.iter().any(|p| {
        lower == *p
            || lower
                .strip_prefix(p)
                .map(|r| r.trim().chars().all(|c| c.is_ascii_digit() || c == ':'))
                .unwrap_or(false)
    });
    if matched { Some(inner) } else { None }
}

/// Remove inline `[Chord]` markers and collapse duplicate spaces.
pub fn strip_inline_chords(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_bracket = false;
    for ch in line.chars() {
        match ch {
            '[' => in_bracket = true,
            ']' => in_bracket = false,
            _ if !in_bracket => out.push(ch),
            _ => {}
        }
    }
    let mut collapsed = String::with_capacity(out.len());
    let mut prev_space = false;
    for ch in out.trim().chars() {
        if ch.is_whitespace() {
            if !prev_space {
                collapsed.push(' ');
                prev_space = true;
            }
        } else {
            collapsed.push(ch);
            prev_space = false;
        }
    }
    collapsed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_chordpro_separating_lyrics_and_chords() {
        let src = "{title: Amazing Grace}\n{artist: John Newton}\n{key: G}\n{tempo: 72}\n{start_of_verse: Verse 1}\n[G]Amazing [G7]grace how [C]sweet the [G]sound\nThat saved a wretch like [D]me\n{end_of_verse}\n{soc}\n[G]My chains are [C]gone\n{eoc}\n";
        let item = parse_chordpro(src, "fallback", 1).unwrap();
        assert_eq!(item.title, "Amazing Grace");
        assert_eq!(item.author, "John Newton");
        assert_eq!(item.slides.len(), 2);
        assert_eq!(item.slides[0].label, "V1");
        assert_eq!(item.slides[0].lines, "Amazing grace how sweet the sound\nThat saved a wretch like me");
        assert!(item.slides[0].notes.contains("Key: G"));
        assert!(item.slides[0].notes.contains("[G]Amazing [G7]grace"));
        assert_eq!(item.slides[1].label, "C");
        assert_eq!(item.slides[1].lines, "My chains are gone");
    }
}
