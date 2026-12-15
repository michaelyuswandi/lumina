use crate::state::models::{PresentationItem, Slide};

/// Strip optional UTF-8 BOM prefix.
pub fn strip_bom(s: &str) -> &str {
    s.strip_prefix('\u{feff}').unwrap_or(s)
}

/// Normalize CRLF / CR line endings to LF.
pub fn normalize_newlines(s: &str) -> String {
    strip_bom(s).replace("\r\n", "\n").replace('\r', "\n")
}

/// Build a standardized song PresentationItem.
pub fn make_song_item(
    prefix: &str,
    title: &str,
    author: &str,
    slides: Vec<Slide>,
    seq: usize,
) -> PresentationItem {
    let clean_title = title.trim();
    let final_title = if clean_title.is_empty() {
        format!("Untitled ({seq})")
    } else {
        clean_title.to_string()
    };
    let slug: String = final_title
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .take(36)
        .collect();
    let final_slides = if slides.is_empty() {
        vec![Slide {
            id: format!("{prefix}-s-1"),
            label: "S1".into(),
            ..Default::default()
        }]
    } else {
        slides
    };
    PresentationItem {
        id: format!("{prefix}-{slug}-{seq}"),
        title: final_title,
        kind: "song".into(),
        author: if author.trim().is_empty() {
            "Imported".into()
        } else {
            author.trim().to_string()
        },
        background_preset: "slate-amber".into(),
        slides: final_slides,
        ..Default::default()
    }
}

/// Abbreviate common worship section labels (e.g. "Verse 1" -> "V1", "Chorus" -> "C").
pub fn abbreviate_label(raw: &str) -> String {
    let clean = raw
        .trim()
        .trim_matches(|c| matches!(c, '[' | ']' | '(' | ')' | ':'))
        .trim();
    if clean.is_empty() {
        return "S1".into();
    }
    let lower = clean.to_ascii_lowercase();
    let trailing_num = lower
        .split_whitespace()
        .nth(1)
        .filter(|tok| tok.chars().all(|c| c.is_ascii_digit()));

    if lower.starts_with("verse") || lower.starts_with("bait") {
        let num = trailing_num
            .or_else(|| {
                lower
                    .strip_prefix("verse")
                    .or_else(|| lower.strip_prefix("bait"))
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))
            })
            .unwrap_or("1");
        return format!("V{num}");
    }
    if lower.starts_with("pre-chorus")
        || lower.starts_with("pre chorus")
        || lower.starts_with("prechorus")
        || lower == "pc"
    {
        return match trailing_num {
            Some(n) => format!("PC{n}"),
            None => "PC".into(),
        };
    }
    if lower.starts_with("chorus") || lower.starts_with("reff") || lower.starts_with("refrain") {
        return match trailing_num {
            Some(n) => format!("C{n}"),
            None => "C".into(),
        };
    }
    if lower.starts_with("bridge") {
        return match trailing_num {
            Some(n) => format!("B{n}"),
            None => "B".into(),
        };
    }
    if lower.starts_with("tag") || lower.starts_with("ending") || lower.starts_with("outro") {
        return if lower.starts_with("outro") {
            "OUT".into()
        } else {
            "T".into()
        };
    }
    if lower.starts_with("intro") {
        return "IN".into();
    }
    if lower.starts_with("interlude") || lower.starts_with("instrumental") {
        return "INST".into();
    }
    // Already compact codes like "v1", "c1", "b", "p1"
    if clean.len() <= 4 && clean.chars().all(|c| c.is_ascii_alphanumeric()) {
        return clean.to_ascii_uppercase();
    }
    clean.chars().take(8).collect()
}

/// Decode common XML entities (named & numeric).
pub fn decode_xml_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        if let Some(semi) = after.find(';') {
            let entity = &after[..semi];
            match entity {
                "amp" => out.push('&'),
                "lt" => out.push('<'),
                "gt" => out.push('>'),
                "quot" => out.push('"'),
                "apos" => out.push('\''),
                "nbsp" => out.push(' '),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    if let Ok(code) = u32::from_str_radix(&entity[2..], 16) {
                        if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                    }
                }
                _ if entity.starts_with('#') => {
                    if let Ok(code) = entity[1..].parse::<u32>() {
                        if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                    }
                }
                _ => {
                    out.push('&');
                    out.push_str(entity);
                    out.push(';');
                }
            }
            rest = &after[semi + 1..];
        } else {
            out.push('&');
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// Extract an XML attribute value from a single tag slice (e.g. `name="v1"`).
pub fn extract_xml_attr<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    for quote in ['"', '\''] {
        let needle = format!("{key}={quote}");
        if let Some(pos) = tag.find(&needle) {
            let rest = &tag[pos + needle.len()..];
            if let Some(end) = rest.find(quote) {
                return Some(&rest[..end]);
            }
        }
    }
    None
}

/// Extract inner text of the first `<tag ...>...</tag>` occurrence.
pub fn extract_xml_tag_body<'a>(xml: &'a str, tag_name: &str) -> Option<&'a str> {
    let open_prefix = format!("<{tag_name}");
    let close_tag = format!("</{tag_name}>");
    let mut search_from = 0usize;
    while let Some(rel) = xml[search_from..].find(&open_prefix) {
        let start = search_from + rel;
        let after_name = start + open_prefix.len();
        let next_b = xml.as_bytes().get(after_name).copied();
        if !matches!(next_b, Some(b'>' | b' ' | b'\t' | b'\n' | b'\r' | b'/')) {
            search_from = after_name;
            continue;
        }
        let gt_rel = xml[after_name..].find('>')?;
        let gt_pos = after_name + gt_rel;
        if xml.as_bytes().get(gt_pos.saturating_sub(1)) == Some(&b'/') {
            return Some("");
        }
        let body_start = gt_pos + 1;
        let close_rel = xml[body_start..].find(&close_tag)?;
        return Some(&xml[body_start..body_start + close_rel]);
    }
    None
}

/// Strip `<![CDATA[...]]>` wrapper if present.
pub fn strip_cdata(s: &str) -> &str {
    let t = s.trim();
    if let Some(rest) = t.strip_prefix("<![CDATA[") {
        if let Some(inner) = rest.strip_suffix("]]>") {
            return inner;
        }
    }
    t
}

/// Strip all XML tags from a fragment, converting `<br/>` / `<br>` to newlines.
pub fn strip_xml_tags(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut pos = 0usize;
    while let Some(lt) = xml[pos..].find('<') {
        out.push_str(&xml[pos..pos + lt]);
        let start = pos + lt;
        let Some(gt) = xml[start..].find('>') else {
            break;
        };
        let tag = xml[start + 1..start + gt].trim();
        let lower = tag.to_ascii_lowercase();
        if lower == "br" || lower == "br/" || lower == "br /" || lower.starts_with("br ") {
            out.push('\n');
        }
        pos = start + gt + 1;
    }
    if pos < xml.len() {
        out.push_str(&xml[pos..]);
    }
    decode_xml_entities(&out)
}

/// Zero-dependency standard Base64 decoder (ignores ASCII whitespace).
pub fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    fn val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' | b'-' => Some(62),
            b'/' | b'_' => Some(63),
            _ => None,
        }
    }

    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;

    for &b in input.as_bytes() {
        if b.is_ascii_whitespace() || b == b'=' {
            continue;
        }
        let Some(v) = val(b) else {
            return Err(format!("Invalid base64 byte: 0x{b:02x}"));
        };
        buf = (buf << 6) | (v as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_xml_entities_and_base64() {
        assert_eq!(decode_xml_entities("A &amp; B &#x26; &quot;C&quot;"), "A & B & \"C\"");
        let raw = decode_base64("SGVsbG8gTHVtaW5hIQ==").unwrap();
        assert_eq!(String::from_utf8(raw).unwrap(), "Hello Lumina!");
    }

    #[test]
    fn abbreviates_common_labels() {
        assert_eq!(abbreviate_label("Verse 2"), "V2");
        assert_eq!(abbreviate_label("Pre-Chorus"), "PC");
        assert_eq!(abbreviate_label("Chorus"), "C");
        assert_eq!(abbreviate_label("Bridge"), "B");
    }
}
