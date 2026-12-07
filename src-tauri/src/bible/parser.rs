use std::io::Read;
use std::path::Path;

use flate2::read::GzDecoder;
use serde_json::Value;

use super::books::{normalize_book_name, parse_reference_query, BibleVerse};

const BUNDLED_TB_GZ: &[u8] = include_bytes!("../../assets/tb.xml.gz");

pub fn starter_verses() -> Vec<BibleVerse> {
    if let Ok(xml) = decode_gzip_str(BUNDLED_TB_GZ) {
        if let Ok(verses) = parse_xml_bible(&xml, "TB") {
            return verses;
        }
    }
    Vec::new()
}

fn decode_gzip_str(bytes: &[u8]) -> Result<String, String> {
    let mut dec = GzDecoder::new(bytes);
    let mut out = String::new();
    dec.read_to_string(&mut out)
        .map_err(|e| format!("Failed to decompress gzip Bible: {e}"))?;
    Ok(out)
}

pub fn parse_bible_file(path: &Path, version: &str) -> Result<Vec<BibleVerse>, String> {
    let raw = if path.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("gz")).unwrap_or(false) {
        let bytes = std::fs::read(path).map_err(|e| format!("Failed to read Bible file: {e}"))?;
        decode_gzip_str(&bytes)?
    } else {
        std::fs::read_to_string(path).map_err(|e| format!("Failed to read Bible file: {e}"))?
    };

    let trimmed = raw.trim();
    let ver = if version.trim().is_empty() { "Custom" } else { version.trim() };

    if trimmed.starts_with('[') || trimmed.starts_with('{') {
        return parse_json_bible(trimmed, ver);
    }
    if trimmed.starts_with('<') {
        return parse_xml_bible(trimmed, ver);
    }
    parse_line_bible(trimmed, ver)
}

fn parse_json_bible(raw: &str, ver: &str) -> Result<Vec<BibleVerse>, String> {
    let val: Value = serde_json::from_str(raw).map_err(|e| format!("Invalid Bible JSON: {e}"))?;
    let mut out = Vec::new();
    if let Some(arr) = val.as_array() {
        for item in arr {
            if let (Some(b), Some(c), Some(v), Some(t)) = (
                item.get("book").and_then(|x| x.as_str()),
                item.get("chapter").and_then(|x| x.as_u64()),
                item.get("verse").and_then(|x| x.as_u64()),
                item.get("text").and_then(|x| x.as_str()),
            ) {
                let (book, order) = normalize_book_name(b);
                out.push(BibleVerse {
                    version: ver.into(),
                    book,
                    book_order: order,
                    chapter: c as u32,
                    verse: v as u32,
                    text: t.trim().to_string(),
                });
            }
        }
    } else if let Some(books) = val.get("books").and_then(|x| x.as_array()) {
        for (bi, bval) in books.iter().enumerate() {
            let bname = bval.get("name").and_then(|x| x.as_str()).unwrap_or("Book");
            let (book, order) = normalize_book_name(bname);
            let ord = if order == 99 { (bi + 1) as u32 } else { order };
            if let Some(chs) = bval.get("chapters").and_then(|x| x.as_array()) {
                for (ci, cval) in chs.iter().enumerate() {
                    let ch = cval.get("chapter").and_then(|x| x.as_u64()).unwrap_or((ci + 1) as u64) as u32;
                    if let Some(vs) = cval.get("verses").and_then(|x| x.as_array()) {
                        for (vi, vval) in vs.iter().enumerate() {
                            let vn = vval.get("verse").and_then(|x| x.as_u64()).unwrap_or((vi + 1) as u64) as u32;
                            if let Some(t) = vval.get("text").and_then(|x| x.as_str()) {
                                out.push(BibleVerse { version: ver.into(), book: book.clone(), book_order: ord, chapter: ch, verse: vn, text: t.trim().into() });
                            }
                        }
                    }
                }
            }
        }
    }
    if out.is_empty() {
        return Err("No verses parsed from JSON Bible file".into());
    }
    Ok(out)
}

fn attr_val<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    for q in ['"', '\''] {
        let needle = format!("{key}={q}");
        if let Some(pos) = tag.find(&needle) {
            let rest = &tag[pos + needle.len()..];
            return rest.split(q).next();
        }
    }
    None
}

fn decode_xml_entities(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
        .replace('\n', " ")
        .trim()
        .to_string()
}

pub fn parse_xml_bible(raw: &str, ver: &str) -> Result<Vec<BibleVerse>, String> {
    let mut out = Vec::with_capacity(32000);
    let mut cur_book = String::new();
    let mut cur_order = 99u32;
    let mut cur_chapter = 1u32;
    let mut pos = 0usize;

    while let Some(lt) = raw[pos..].find('<') {
        let start = pos + lt;
        let Some(gt) = raw[start..].find('>') else { break };
        let tag = &raw[start + 1..start + gt];
        pos = start + gt + 1;

        if tag.starts_with("BIBLEBOOK") || tag.starts_with("book") {
            if let Some(name) = attr_val(tag, "bname").or_else(|| attr_val(tag, "name")) {
                let (b, ord) = normalize_book_name(name);
                cur_book = b;
                cur_order = attr_val(tag, "bnumber")
                    .or_else(|| attr_val(tag, "id"))
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(ord);
            }
        } else if tag.starts_with("CHAPTER") || tag.starts_with("chapter") {
            if let Some(ch) = attr_val(tag, "cnumber")
                .or_else(|| attr_val(tag, "number"))
                .or_else(|| attr_val(tag, "n"))
                .and_then(|s| s.parse().ok())
            {
                cur_chapter = ch;
            }
        } else if tag.starts_with("VERS") || tag.starts_with("verse") {
            if let Some(end_tag) = raw[pos..].find("</") {
                let text = decode_xml_entities(&raw[pos..pos + end_tag]);
                let mut vn = attr_val(tag, "vnumber")
                    .or_else(|| attr_val(tag, "number"))
                    .or_else(|| attr_val(tag, "n"))
                    .and_then(|s| s.parse().ok());
                if let Some(osis) = attr_val(tag, "osisID") {
                    let parts: Vec<&str> = osis.split('.').collect();
                    if parts.len() == 3 {
                        let (b, ord) = normalize_book_name(parts[0]);
                        cur_book = b;
                        cur_order = ord;
                        cur_chapter = parts[1].parse().unwrap_or(cur_chapter);
                        vn = parts[2].parse().ok();
                    }
                }
                if let (Some(v), true) = (vn, !cur_book.is_empty() && !text.is_empty()) {
                    out.push(BibleVerse {
                        version: ver.into(),
                        book: cur_book.clone(),
                        book_order: cur_order,
                        chapter: cur_chapter,
                        verse: v,
                        text,
                    });
                }
            }
        }
    }
    if out.is_empty() {
        return Err("No verses parsed from XML Bible file".into());
    }
    Ok(out)
}

fn parse_line_bible(raw: &str, ver: &str) -> Result<Vec<BibleVerse>, String> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        let parts: Vec<&str> = if l.contains('\t') { l.splitn(2, '\t').collect() } else { l.splitn(2, '|').collect() };
        if parts.len() != 2 {
            continue;
        }
        if let Some(rq) = parse_reference_query(parts[0]) {
            let verse = rq.verse_range.map(|r| r.0).unwrap_or(1);
            let (_, ord) = normalize_book_name(&rq.book);
            out.push(BibleVerse {
                version: ver.into(),
                book: rq.book,
                book_order: ord,
                chapter: rq.chapter,
                verse,
                text: parts[1].trim().to_string(),
            });
        }
    }
    if out.is_empty() {
        return Err("Unrecognized Bible text format (use XML/.gz, JSON, or 'Book Ch:Vs<TAB>Text')".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_xml_and_line_bible_formats() {
        let xml = r#"<XMLBIBLE><BIBLEBOOK bnumber="43" bname="Yohanes"><CHAPTER cnumber="3"><VERS vnumber="16">Karena begitu besar kasih Allah &amp; karunia-Nya</VERS></CHAPTER></BIBLEBOOK></XMLBIBLE>"#;
        let v = parse_xml_bible(xml, "TB").unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].chapter, 3);
        assert_eq!(v[0].verse, 16);
        assert!(v[0].text.contains("kasih Allah & karunia-Nya"));

        let line = parse_line_bible("Yohanes 3:16\tKarena begitu besar kasih Allah", "TB").unwrap();
        assert_eq!(line.len(), 1);
        assert_eq!(line[0].verse, 16);
    }
}
