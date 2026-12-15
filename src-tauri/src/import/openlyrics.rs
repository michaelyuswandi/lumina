use std::collections::HashMap;

use crate::state::models::{PresentationItem, Slide};

use super::helpers::{
    abbreviate_label, decode_xml_entities, extract_xml_attr, extract_xml_tag_body, make_song_item,
    strip_bom, strip_xml_tags,
};

/// Parse an OpenLyrics XML song (`.xml` with `<song xmlns="http://openlyrics.info/...">`).
pub fn parse_openlyrics(raw: &str, fallback_title: &str, seq: usize) -> Result<PresentationItem, String> {
    let xml = strip_bom(raw);

    let title = extract_xml_tag_body(xml, "titles")
        .and_then(|t| extract_xml_tag_body(t, "title"))
        .map(strip_xml_tags)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| fallback_title.to_string());

    let author = extract_xml_tag_body(xml, "authors")
        .map(extract_all_authors)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "OpenLyrics".to_string());

    let verse_order_raw = extract_xml_tag_body(xml, "verseOrder")
        .map(decode_xml_entities)
        .unwrap_or_default();
    let ccli = extract_xml_tag_body(xml, "ccliNo")
        .map(decode_xml_entities)
        .unwrap_or_default();

    let lyrics_body = extract_xml_tag_body(xml, "lyrics")
        .ok_or_else(|| "OpenLyrics XML missing <lyrics> element".to_string())?;

    let mut verses_ordered: Vec<(String, Vec<String>)> = Vec::new();
    let mut verses_map: HashMap<String, Vec<String>> = HashMap::new();

    let mut pos = 0usize;
    while let Some(rel) = lyrics_body[pos..].find("<verse") {
        let start = pos + rel;
        let Some(gt_rel) = lyrics_body[start..].find('>') else { break };
        let tag = &lyrics_body[start..start + gt_rel + 1];
        let body_start = start + gt_rel + 1;
        if tag.ends_with("/>") {
            pos = body_start;
            continue;
        }
        let Some(end_rel) = lyrics_body[body_start..].find("</verse>") else { break };
        let body = &lyrics_body[body_start..body_start + end_rel];
        pos = body_start + end_rel + "</verse>".len();

        let vname = extract_xml_attr(tag, "name")
            .unwrap_or("v1")
            .trim()
            .to_string();

        // Each <lines> inside <verse> can become a separate slide (optional break)
        let line_blocks = extract_lines_blocks(body);
        if !line_blocks.is_empty() {
            verses_map.insert(vname.to_ascii_lowercase(), line_blocks.clone());
            verses_ordered.push((vname, line_blocks));
        }
    }

    if verses_ordered.is_empty() {
        return Err("No <verse> blocks found in OpenLyrics XML".into());
    }

    let sequence: Vec<String> = verse_order_raw
        .split_whitespace()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| verses_map.contains_key(s))
        .collect();

    let mut slides: Vec<Slide> = Vec::new();
    if !sequence.is_empty() {
        for key in sequence {
            if let Some(blocks) = verses_map.get(&key) {
                for blk in blocks {
                    let idx = slides.len() + 1;
                    slides.push(Slide {
                        id: format!("ol-s-{idx}"),
                        label: abbreviate_label(&key),
                        lines: blk.clone(),
                        group_label: Some(key.to_ascii_uppercase()),
                        ..Default::default()
                    });
                }
            }
        }
    } else {
        for (vname, blocks) in verses_ordered {
            for blk in blocks {
                let idx = slides.len() + 1;
                slides.push(Slide {
                    id: format!("ol-s-{idx}"),
                    label: abbreviate_label(&vname),
                    lines: blk,
                    group_label: Some(vname.to_ascii_uppercase()),
                    ..Default::default()
                });
            }
        }
    }

    if !ccli.trim().is_empty() {
        if let Some(first) = slides.first_mut() {
            first.notes = format!("CCLI #{}", ccli.trim());
        }
    }

    Ok(make_song_item("ol", &title, &author, slides, seq))
}

fn extract_all_authors(authors_xml: &str) -> String {
    let mut names = Vec::new();
    let mut pos = 0usize;
    while let Some(rel) = authors_xml[pos..].find("<author") {
        let start = pos + rel;
        let Some(gt_rel) = authors_xml[start..].find('>') else { break };
        let body_start = start + gt_rel + 1;
        if authors_xml[start..body_start].ends_with("/>") {
            pos = body_start;
            continue;
        }
        let Some(end_rel) = authors_xml[body_start..].find("</author>") else { break };
        let name = strip_xml_tags(&authors_xml[body_start..body_start + end_rel]);
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            names.push(trimmed.to_string());
        }
        pos = body_start + end_rel + "</author>".len();
    }
    names.join(", ")
}

fn extract_lines_blocks(verse_body: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut pos = 0usize;
    while let Some(rel) = verse_body[pos..].find("<lines") {
        let start = pos + rel;
        let Some(gt_rel) = verse_body[start..].find('>') else { break };
        let body_start = start + gt_rel + 1;
        if verse_body[start..body_start].ends_with("/>") {
            pos = body_start;
            continue;
        }
        let Some(end_rel) = verse_body[body_start..].find("</lines>") else { break };
        let text = strip_xml_tags(&verse_body[body_start..body_start + end_rel]);
        let cleaned: Vec<&str> = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        if !cleaned.is_empty() {
            blocks.push(cleaned.join("\n"));
        }
        pos = body_start + end_rel + "</lines>".len();
    }
    if blocks.is_empty() {
        let fallback = strip_xml_tags(verse_body);
        let cleaned: Vec<&str> = fallback
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        if !cleaned.is_empty() {
            blocks.push(cleaned.join("\n"));
        }
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_openlyrics_xml_with_verse_order() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
        <song xmlns="http://openlyrics.info/namespace/2009/song" version="0.8">
          <properties>
            <titles><title>10,000 Reasons</title></titles>
            <authors><author>Matt Redman</author><author>Jonas Myrin</author></authors>
            <verseOrder>c1 v1 c1</verseOrder>
            <ccliNo>6016351</ccliNo>
          </properties>
          <lyrics>
            <verse name="c1"><lines>Bless the Lord O my soul<br/>O my soul</lines></verse>
            <verse name="v1"><lines>The sun comes up<br/>It's a new day dawning</lines></verse>
          </lyrics>
        </song>"#;
        let item = parse_openlyrics(xml, "fallback", 1).unwrap();
        assert_eq!(item.title, "10,000 Reasons");
        assert_eq!(item.author, "Matt Redman, Jonas Myrin");
        assert_eq!(item.slides.len(), 3);
        assert_eq!(item.slides[0].label, "C1");
        assert_eq!(item.slides[1].label, "V1");
        assert_eq!(item.slides[2].label, "C1");
    }
}
