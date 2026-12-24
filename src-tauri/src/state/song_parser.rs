use super::models::Slide;

/// Parse raw lyrics text into slides. Section tags (`[Verse 1]`, `Chorus:`, bare `Chorus`)
/// become slide metadata labels and never appear in slide lyric lines.
pub fn parse_lyrics_to_slides(raw: &str) -> Vec<Slide> {
    let normalized = raw.replace("\r\n", "\n");
    let blocks: Vec<&str> = normalized
        .split("\n\n")
        .map(str::trim)
        .filter(|b| !b.is_empty())
        .collect();

    if blocks.is_empty() {
        return vec![Slide { id: "s-1".into(), label: "S1".into(), ..Default::default() }];
    }

    let mut slides = Vec::with_capacity(blocks.len());
    let mut pending_label: Option<String> = None;
    let mut active_base: Option<String> = None;
    let mut active_part: usize = 0;

    for block in blocks {
        let mut lines_iter = block.lines();
        let first = lines_iter.next().unwrap_or("").trim();

        if let Some(tag) = extract_section_tag(first) {
            let rest: Vec<&str> = lines_iter.collect();
            let body = rest.join("\n").trim().to_string();
            if body.is_empty() {
                // Standalone header block (e.g. `[Verse 1]\n\nLine 1`) attaches to next block.
                pending_label = Some(tag);
                continue;
            }
            let idx = slides.len() + 1;
            active_base = Some(tag.clone());
            active_part = 1;
            slides.push(Slide { id: format!("s-{idx}"), label: tag, lines: body, ..Default::default() });
            pending_label = None;
        } else {
            let idx = slides.len() + 1;
            let label = if let Some(tag) = pending_label.take() {
                active_base = Some(tag.clone());
                active_part = 1;
                tag
            } else if let Some(base) = &active_base {
                active_part += 1;
                format!("{base}({active_part})")
            } else {
                format!("S{idx}")
            };
            slides.push(Slide { id: format!("s-{idx}"), label, lines: block.to_string(), ..Default::default() });
        }
    }

    if slides.is_empty() {
        slides.push(Slide {
            id: "s-1".into(),
            label: pending_label.unwrap_or_else(|| "S1".into()),
            ..Default::default()
        });
    }
    slides
}

fn extract_section_tag(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.starts_with('[') && trimmed.ends_with(']') && trimmed.len() <= 28 {
        return Some(abbreviate_tag(&trimmed[1..trimmed.len() - 1]));
    }
    if trimmed.ends_with(':') && trimmed.len() <= 24 {
        let inner = trimmed.trim_end_matches(':').trim();
        if is_known_section(inner) {
            return Some(abbreviate_tag(inner));
        }
    }
    if trimmed.len() <= 20 && is_known_section_line(trimmed) {
        return Some(abbreviate_tag(trimmed));
    }
    None
}

fn is_known_section(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    ["verse", "bait", "chorus", "reff", "bridge", "pre-chorus", "pre chorus", "tag", "intro", "outro", "ending"]
        .iter()
        .any(|k| lower.starts_with(k))
}

fn is_known_section_line(s: &str) -> bool {
    let lower = s.trim().to_ascii_lowercase();
    let mut parts = lower.split_whitespace();
    let Some(first) = parts.next() else {
        return false;
    };
    let rest: Vec<&str> = parts.collect();
    let is_section_word = matches!(
        first,
        "verse" | "bait" | "chorus" | "reff" | "bridge" | "pre-chorus" | "tag" | "intro" | "outro" | "ending"
    );
    is_section_word && (rest.is_empty() || (rest.len() == 1 && rest[0].chars().all(|c| c.is_ascii_digit())))
}

fn abbreviate_tag(raw: &str) -> String {
    let lower = raw.trim().to_ascii_lowercase();
    if lower.starts_with("verse") || lower.starts_with("bait") {
        let num = lower.split_whitespace().nth(1).unwrap_or("1");
        return format!("V{num}");
    }
    if lower.starts_with("pre-chorus") || lower.starts_with("pre chorus") {
        return "PC".into();
    }
    if lower.starts_with("chorus") || lower.starts_with("reff") {
        return "C".into();
    }
    if lower.starts_with("bridge") {
        return "B".into();
    }
    if lower.starts_with("tag") {
        return "T".into();
    }
    raw.trim().chars().take(8).collect()
}

#[cfg(test)]
mod tests {
    use super::parse_lyrics_to_slides;

    #[test]
    fn inherits_previous_section_with_part_numbers() {
        let slides = parse_lyrics_to_slides("[Verse 1]\nLine 1\n\nLine 2\n\nLine 3\n\n[Chorus]\nRef 1\n\nRef 2");
        let labels: Vec<&str> = slides.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(labels, vec!["V1", "V1(2)", "V1(3)", "C", "C(2)"]);

        let standalone = parse_lyrics_to_slides("[Verse 1]\n\nLine 1\n\nLine 2");
        let sl_labels: Vec<&str> = standalone.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(sl_labels, vec!["V1", "V1(2)"]);

        let untagged = parse_lyrics_to_slides("Line 1\n\nLine 2");
        let ut_labels: Vec<&str> = untagged.iter().map(|s| s.label.as_str()).collect();
        assert_eq!(ut_labels, vec!["S1", "S2"]);

        let roundtrip = parse_lyrics_to_slides("[V1(2)]\nPart 2");
        assert_eq!(roundtrip[0].label, "V1(2)");
    }
}
