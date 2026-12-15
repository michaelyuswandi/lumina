use crate::state::models::{PresentationItem, Slide};

use super::helpers::{abbreviate_label, make_song_item, normalize_newlines};

/// Detect whether a `.txt` file looks like a CCLI SongSelect export.
pub fn looks_like_songselect_txt(raw: &str) -> bool {
    let lower = raw.to_ascii_lowercase();
    lower.contains("ccli song #") || lower.contains("ccli license #")
}

/// Parse a CCLI SongSelect `.usr` file (INI-style key/value format).
pub fn parse_songselect_usr(raw: &str, fallback_title: &str, seq: usize) -> Result<PresentationItem, String> {
    let norm = normalize_newlines(raw);
    let mut title = String::new();
    let mut author = String::new();
    let mut fields_raw = String::new();
    let mut words_raw = String::new();
    let mut ccli = String::new();

    for line in norm.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('[') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else { continue };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim();
        match key.as_str() {
            "title" => title = val.to_string(),
            "author" => author = val.split('|').map(str::trim).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "),
            "fields" => fields_raw = val.to_string(),
            "words" => words_raw = val.to_string(),
            "ccli" | "cclino" | "ccli song #" => ccli = val.to_string(),
            _ => {}
        }
    }

    if title.is_empty() {
        title = fallback_title.to_string();
    }

    let field_names: Vec<String> = fields_raw
        .split("/t")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect();
    let word_blocks: Vec<String> = words_raw
        .split("/t")
        .map(|blk| blk.replace("/n", "\n").trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let mut slides = Vec::new();
    for (idx, block) in word_blocks.iter().enumerate() {
        let raw_lbl = field_names
            .get(idx)
            .map(String::as_str)
            .unwrap_or("Verse");
        let label = abbreviate_label(raw_lbl);
        slides.push(Slide {
            id: format!("ss-s-{}", idx + 1),
            label,
            lines: block.clone(),
            group_label: Some(raw_lbl.to_string()),
            notes: if idx == 0 && !ccli.is_empty() {
                format!("CCLI #{ccli}")
            } else {
                String::new()
            },
            ..Default::default()
        });
    }

    if slides.is_empty() {
        return Err("No lyrics found in SongSelect .usr file".into());
    }
    let final_author = if author.is_empty() { "SongSelect".into() } else { author };
    Ok(make_song_item("ss", &title, &final_author, slides, seq))
}

/// Parse a CCLI SongSelect `.txt` export.
pub fn parse_songselect_txt(raw: &str, fallback_title: &str, seq: usize) -> Result<PresentationItem, String> {
    let norm = normalize_newlines(raw);
    let mut lines: Vec<&str> = norm.lines().collect();

    // Trim leading blank lines
    while lines.first().map(|l| l.trim().is_empty()).unwrap_or(false) {
        lines.remove(0);
    }
    if lines.is_empty() {
        return Err("Empty SongSelect .txt file".into());
    }

    let title = {
        let first = lines[0].trim();
        if first.is_empty() || is_section_header(first) {
            fallback_title.to_string()
        } else {
            lines.remove(0);
            first.to_string()
        }
    };

    // Strip CCLI footer block (starts at "CCLI Song #" or "©" / "For use solely...")
    let mut author = String::new();
    let mut ccli = String::new();
    let mut cutoff = lines.len();
    for (i, line) in lines.iter().enumerate() {
        let l = line.trim();
        let lower = l.to_ascii_lowercase();
        if lower.starts_with("ccli song #") {
            ccli = l.split('#').nth(1).unwrap_or("").trim().to_string();
            cutoff = cutoff.min(i);
        } else if i > cutoff && author.is_empty() && !l.is_empty() && !lower.starts_with('©') && !lower.starts_with("copyright") && !lower.starts_with("for use") && !lower.starts_with("ccli license") {
            author = l.split('|').map(str::trim).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        }
    }
    let body_lines = &lines[..cutoff];

    let mut slides: Vec<Slide> = Vec::new();
    let mut cur_label = String::new();
    let mut cur_group: Option<String> = None;
    let mut cur_buf: Vec<String> = Vec::new();

    let flush = |slides: &mut Vec<Slide>, lbl: &mut String, grp: &mut Option<String>, buf: &mut Vec<String>| {
        if buf.is_empty() {
            return;
        }
        let idx = slides.len() + 1;
        let label = if lbl.is_empty() { format!("S{idx}") } else { lbl.clone() };
        slides.push(Slide {
            id: format!("sst-s-{idx}"),
            label,
            lines: buf.join("\n"),
            group_label: grp.clone(),
            ..Default::default()
        });
        buf.clear();
    };

    for raw_line in body_lines {
        let l = raw_line.trim();
        if l.is_empty() {
            flush(&mut slides, &mut cur_label, &mut cur_group, &mut cur_buf);
            continue;
        }
        if is_section_header(l) {
            flush(&mut slides, &mut cur_label, &mut cur_group, &mut cur_buf);
            cur_group = Some(l.to_string());
            cur_label = abbreviate_label(l);
            continue;
        }
        cur_buf.push(l.to_string());
    }
    flush(&mut slides, &mut cur_label, &mut cur_group, &mut cur_buf);

    if let Some(first_slide) = slides.first_mut() {
        if !ccli.is_empty() {
            first_slide.notes = format!("CCLI #{ccli}");
        }
    }
    let final_author = if author.is_empty() { "SongSelect".into() } else { author };
    Ok(make_song_item("sst", &title, &final_author, slides, seq))
}

fn is_section_header(line: &str) -> bool {
    let lower = line.trim().trim_matches(|c| c == '[' || c == ']').to_ascii_lowercase();
    let prefixes = [
        "verse", "chorus", "pre-chorus", "pre chorus", "bridge", "tag",
        "ending", "outro", "intro", "interlude", "misc", "refrain", "bait", "reff",
    ];
    if line.len() > 32 {
        return false;
    }
    prefixes.iter().any(|p| {
        lower == *p
            || lower
                .strip_prefix(p)
                .map(|r| r.trim().chars().all(|c| c.is_ascii_digit() || c == ':'))
                .unwrap_or(false)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_songselect_usr_and_txt() {
        let usr = "[File]\nType=SongSelect Import File\nTitle=Amazing Grace\nAuthor=John Newton\nFields=Verse 1/tChorus\nWords=Amazing grace/nHow sweet the sound/tMy chains are gone/nI've been set free\nCCLI=22025\n";
        let item = parse_songselect_usr(usr, "fallback", 1).unwrap();
        assert_eq!(item.title, "Amazing Grace");
        assert_eq!(item.author, "John Newton");
        assert_eq!(item.slides.len(), 2);
        assert_eq!(item.slides[0].label, "V1");
        assert!(item.slides[0].lines.contains("How sweet the sound"));
        assert_eq!(item.slides[1].label, "C");

        let txt = "Goodness Of God\n\nVerse 1\nI love You Lord\nOh Your mercy never fails me\n\nChorus\nAll my life You have been faithful\n\nCCLI Song # 7117726\nBen Fielding | Brian Johnson\n© 2018 Capitol CMG\n";
        assert!(looks_like_songselect_txt(txt));
        let item2 = parse_songselect_txt(txt, "fallback", 2).unwrap();
        assert_eq!(item2.title, "Goodness Of God");
        assert_eq!(item2.author, "Ben Fielding, Brian Johnson");
        assert_eq!(item2.slides.len(), 2);
        assert_eq!(item2.slides[0].label, "V1");
        assert_eq!(item2.slides[1].label, "C");
    }
}
