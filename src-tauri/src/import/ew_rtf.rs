use crate::state::models::Slide;
use crate::state::song_parser::parse_lyrics_to_slides;

/// Parse EasyWorship RTF lyrics (both EW6/7 `\sdslidemarker` and legacy `\par` RTF) into Slides.
pub fn parse_ew_rtf(raw: &str) -> Vec<Slide> {
    if !raw.trim_start().starts_with('{') {
        return parse_lyrics_to_slides(raw);
    }

    let plain = rtf_to_marked_text(raw);
    if plain.contains("<<SLIDE>>") {
        return split_ew_slides(&plain);
    }
    parse_lyrics_to_slides(&plain)
}

/// Convert generic RTF text (e.g. from ProPresenter 5/6) into clean plain text with preserved line breaks.
pub fn rtf_to_plain_text(raw: &str) -> String {
    let trimmed = raw.trim_start();
    if !trimmed.starts_with('{') {
        return raw.trim().to_string();
    }
    let marked = rtf_to_marked_text(trimmed);
    let cleaned = marked.replace("<<SLIDE>>", "\n");
    let lines: Vec<&str> = cleaned
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.trim().starts_with("<<LABEL:"))
        .collect();
    lines.join("\n").trim().to_string()
}

fn split_ew_slides(marked: &str) -> Vec<Slide> {
    let mut slides = Vec::new();
    let mut pending_label: Option<String> = None;

    for raw_chunk in marked.split("<<SLIDE>>") {
        let mut lines: Vec<String> = Vec::new();
        for line in raw_chunk.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(lbl) = trimmed.strip_prefix("<<LABEL:") {
                if let Some(clean) = lbl.strip_suffix(">>") {
                    pending_label = Some(abbreviate_ew_label(clean.trim()));
                }
                continue;
            }
            lines.push(trimmed.to_string());
        }
        if lines.is_empty() {
            continue;
        }
        let idx = slides.len() + 1;
        let label = pending_label.take().unwrap_or_else(|| format!("S{idx}"));
        slides.push(Slide {
            id: format!("ew-s-{idx}"),
            label,
            lines: lines.join("\n"),
            ..Default::default()
        });
    }

    if slides.is_empty() {
        slides.push(Slide {
            id: "ew-s-1".into(),
            label: "S1".into(),
            ..Default::default()
        });
    }
    slides
}

fn abbreviate_ew_label(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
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
    raw.chars().take(6).collect()
}

fn rtf_to_marked_text(rtf: &str) -> String {
    let bytes = rtf.as_bytes();
    let mut out = String::with_capacity(rtf.len() / 3);
    let mut i = 0;
    let mut depth: usize = 0;
    let mut skip_depth: Option<usize> = None;
    let mut hidden_para_depth: Option<usize> = None;
    let mut slide_marker_depth: Option<usize> = None;
    let mut uc_skip: usize = 1;
    let mut uc_stack: Vec<usize> = Vec::new();

    while i < bytes.len() {
        let b = bytes[i];
        match b {
            b'{' => {
                depth += 1;
                uc_stack.push(uc_skip);
                i += 1;
                if i < bytes.len() && bytes[i] == b'\\' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
                    if skip_depth.is_none() {
                        skip_depth = Some(depth);
                    }
                    i += 2;
                }
            }
            b'}' => {
                if hidden_para_depth == Some(depth) {
                    out.push_str(">>\n");
                    hidden_para_depth = None;
                }
                if slide_marker_depth == Some(depth) {
                    out.push_str("\n<<SLIDE>>\n");
                    slide_marker_depth = None;
                }
                if skip_depth == Some(depth) {
                    skip_depth = None;
                }
                depth = depth.saturating_sub(1);
                uc_skip = uc_stack.pop().unwrap_or(1);
                i += 1;
            }
            b'\\' => {
                i += 1;
                if i >= bytes.len() {
                    break;
                }
                let next = bytes[i];
                if next == b'\'' && i + 2 < bytes.len() {
                    if skip_depth.is_none() {
                        if let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                            if let Ok(val) = u8::from_str_radix(hex_str, 16) {
                                out.push(cp1252_to_char(val));
                            }
                        }
                    }
                    i += 3;
                    continue;
                }
                if !next.is_ascii_alphabetic() {
                    if skip_depth.is_none() && (next == b'\\' || next == b'{' || next == b'}') {
                        out.push(next as char);
                    } else if skip_depth.is_none() && next == b'~' {
                        out.push(' ');
                    } else if next == b'\n' || next == b'\r' {
                        if skip_depth.is_none() && hidden_para_depth.is_none() && slide_marker_depth.is_none() {
                            out.push('\n');
                        }
                        if next == b'\r' && i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                            i += 1;
                        }
                    }
                    i += 1;
                    continue;
                }

                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let word = std::str::from_utf8(&bytes[start..i]).unwrap_or("");
                let param_start = i;
                if i < bytes.len() && (bytes[i] == b'-' || bytes[i].is_ascii_digit()) {
                    i += 1;
                    while i < bytes.len() && bytes[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                let param = std::str::from_utf8(&bytes[param_start..i]).unwrap_or("");
                if i < bytes.len() && bytes[i] == b' ' {
                    i += 1;
                }

                if skip_depth.is_some() {
                    continue;
                }

                match word {
                    "fonttbl" | "colortbl" | "stylesheet" | "info" | "pict" | "object" => {
                        skip_depth = Some(depth);
                    }
                    "sdslidemarker" => slide_marker_depth = Some(depth),
                    "sdparawysiwghidden" => {
                        hidden_para_depth = Some(depth);
                        out.push_str("\n<<LABEL:");
                    }
                    "par" | "line" => {
                        if hidden_para_depth.is_none() && slide_marker_depth.is_none() {
                            out.push('\n');
                        }
                    }
                    "tab" => out.push(' '),
                    "uc" => {
                        if let Ok(n) = param.parse::<usize>() {
                            uc_skip = n;
                        }
                    }
                    "u" => {
                        if let Ok(code) = param.parse::<i32>() {
                            let u = if code < 0 { (code + 65536) as u32 } else { code as u32 };
                            if let Some(ch) = char::from_u32(u) {
                                out.push(ch);
                            }
                            for _ in 0..uc_skip {
                                if i < bytes.len() && bytes[i] != b'{' && bytes[i] != b'}' {
                                    i += 1;
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            b'\r' | b'\n' => i += 1,
            _ => {
                let ch_start = i;
                while i < bytes.len() && !matches!(bytes[i], b'{' | b'}' | b'\\' | b'\r' | b'\n') {
                    i += 1;
                }
                if skip_depth.is_none() {
                    out.push_str(&String::from_utf8_lossy(&bytes[ch_start..i]));
                }
            }
        }
    }
    out
}

fn cp1252_to_char(b: u8) -> char {
    match b {
        0x80 => '€', 0x85 => '…', 0x91 => '‘', 0x92 => '’', 0x93 => '“', 0x94 => '”',
        0x96 => '–', 0x97 => '—',
        _ => b as char,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ew_rtf_with_slide_markers_and_labels() {
        let rtf = r#"{\rtf1\ansi{\fonttbl{\f0 Arial;}}{\sdparawysiwghidden Verse 1}Kau Tuhan yang setia\par Menopang hidupku{\sdslidemarker}{\sdparawysiwghidden Chorus}Sungguh besar kasih-Mu}"#;
        let slides = parse_ew_rtf(rtf);
        assert_eq!(slides.len(), 2);
        assert_eq!(slides[0].label, "V1");
        assert!(slides[0].lines.contains("Kau Tuhan yang setia"));
        assert_eq!(slides[1].label, "C");
        assert!(slides[1].lines.contains("Sungguh besar kasih-Mu"));
    }

    #[test]
    fn parses_plain_text_fallback() {
        let slides = parse_ew_rtf("[Verse 1]\nLine A\n\n[Chorus]\nLine B");
        assert_eq!(slides.len(), 2);
        assert_eq!(slides[0].label, "V1");
        assert_eq!(slides[1].label, "C");
    }

    #[test]
    fn decodes_macos_cocoa_rtf_escaped_newlines() {
        let rtf = "{\\rtf1\\ansi\\cocoartf2709{\\fonttbl\\f0\\fswiss Helvetica;}\\f0 Line one\\\nLine two\\\r\nLine three}";
        assert_eq!(rtf_to_plain_text(rtf), "Line one\nLine two\nLine three");
    }
}
