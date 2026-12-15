use std::path::Path;

use serde_json::Value;

use crate::state::bundle_zip::ZipReader;
use crate::state::models::{PresentationItem, Slide};

use super::helpers::{abbreviate_label, make_song_item, normalize_newlines, strip_bom};

/// Parse a VideoPsalm `.vpc` archive (ZIP containing UTF-8 JSON songbook) or raw VideoPsalm JSON file.
pub fn parse_videopsalm_file(path: &Path, start_seq: usize) -> Result<Vec<PresentationItem>, String> {
    if let Ok(mut zip) = ZipReader::open(path) {
        let json_entries: Vec<String> = zip
            .entry_names()
            .into_iter()
            .filter(|n| n.to_ascii_lowercase().ends_with(".json"))
            .collect();
        let mut all = Vec::new();
        for entry in json_entries {
            if let Ok(bytes) = zip.read_entry_bytes(&entry) {
                let raw = String::from_utf8_lossy(&bytes);
                if let Ok(mut songs) = parse_videopsalm_json(&raw, start_seq + all.len()) {
                    all.append(&mut songs);
                }
            }
        }
        if !all.is_empty() {
            return Ok(all);
        }
    }

    // Fallback: uncompressed JSON file
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed reading VideoPsalm file {}: {e}", path.display()))?;
    parse_videopsalm_json(&raw, start_seq)
}

pub fn parse_videopsalm_json(raw: &str, start_seq: usize) -> Result<Vec<PresentationItem>, String> {
    let clean = strip_bom(raw).trim();
    let val: Value = serde_json::from_str(clean)
        .or_else(|_| serde_json::from_str(&quote_unquoted_json_keys(clean)))
        .map_err(|e| format!("Invalid VideoPsalm JSON: {e}"))?;

    let songs_arr = val
        .get("Songs")
        .or_else(|| val.get("songs"))
        .and_then(Value::as_array)
        .ok_or_else(|| "VideoPsalm JSON missing 'Songs' array".to_string())?;

    let mut out = Vec::new();
    for (idx, song) in songs_arr.iter().enumerate() {
        let title = song
            .get("Text")
            .or_else(|| song.get("Title"))
            .or_else(|| song.get("title"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("Untitled Song");

        let author = song
            .get("Author")
            .or_else(|| song.get("Composer"))
            .or_else(|| song.get("author"))
            .and_then(Value::as_str)
            .unwrap_or("VideoPsalm");

        let ccli = song
            .get("CCLI")
            .or_else(|| song.get("ccli"))
            .and_then(|v| v.as_str().map(String::from).or_else(|| v.as_u64().map(|n| n.to_string())))
            .unwrap_or_default();

        let verses = song
            .get("Verses")
            .or_else(|| song.get("verses"))
            .and_then(Value::as_array);
        let Some(verses) = verses else { continue };

        let mut slides = Vec::new();
        for (vi, v) in verses.iter().enumerate() {
            let text_raw = v
                .get("Text")
                .or_else(|| v.get("text"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let text = normalize_newlines(text_raw).trim().to_string();
            if text.is_empty() {
                continue;
            }
            let tag_str = v
                .get("Tag")
                .and_then(|t| {
                    t.as_str()
                        .map(String::from)
                        .or_else(|| t.as_u64().map(|n| format!("V{n}")))
                })
                .unwrap_or_else(|| format!("V{}", vi + 1));
            let s_idx = slides.len() + 1;
            slides.push(Slide {
                id: format!("vp-s-{s_idx}"),
                label: abbreviate_label(&tag_str),
                lines: text,
                group_label: Some(tag_str),
                ..Default::default()
            });
        }

        if slides.is_empty() {
            continue;
        }
        if !ccli.trim().is_empty() {
            slides[0].notes = format!("CCLI #{}", ccli.trim());
        }
        out.push(make_song_item("vp", title, author, slides, start_seq + idx + 1));
    }

    if out.is_empty() {
        return Err("No songs found in VideoPsalm file".into());
    }
    Ok(out)
}

/// Convert VideoPsalm's JS-style unquoted keys (`{Songs:[{Text:"..."}]}`) to strict JSON.
/// Iterates over UTF-8 char boundaries so multi-byte lyrics are preserved intact.
fn quote_unquoted_json_keys(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 64);
    let mut iter = input.char_indices().peekable();
    let mut in_str = false;
    let mut escape = false;

    while let Some((idx, ch)) = iter.next() {
        if in_str {
            out.push(ch);
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        if ch == '"' {
            in_str = true;
            out.push('"');
            continue;
        }
        // After `{` or `,` (ignoring whitespace), an ASCII identifier followed by `:` is an unquoted key
        if ch.is_ascii_alphabetic() || ch == '_' {
            let prev_non_ws = out.trim_end().chars().last();
            if matches!(prev_non_ws, Some('{' | ',')) {
                let mut end = idx + ch.len_utf8();
                while let Some(&(next_i, next_ch)) = iter.peek() {
                    if next_ch.is_ascii_alphanumeric() || next_ch == '_' {
                        end = next_i + next_ch.len_utf8();
                        iter.next();
                    } else {
                        break;
                    }
                }
                let ident = &input[idx..end];
                let is_key = input[end..].trim_start().starts_with(':');
                if is_key {
                    out.push('"');
                    out.push_str(ident);
                    out.push('"');
                } else {
                    out.push_str(ident);
                }
                continue;
            }
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_videopsalm_standard_and_unquoted_json() {
        let js_style = r#"{Songs:[{Text:"Kudus Kudus — Tuhan’s Praise",Author:"Gereja",CCLI:"9988",Verses:[{Tag:1,Text:"Kudus kudus kuduslah\n“Tuhan semesta alam”"}]}]}"#;
        let items = parse_videopsalm_json(js_style, 0).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Kudus Kudus — Tuhan’s Praise");
        assert_eq!(items[0].author, "Gereja");
        assert_eq!(items[0].slides.len(), 1);
        assert_eq!(items[0].slides[0].label, "V1");
        assert!(items[0].slides[0].lines.contains("“Tuhan semesta alam”"));
        assert!(items[0].slides[0].notes.contains("9988"));
    }
}
