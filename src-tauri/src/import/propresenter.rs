use crate::state::models::{PresentationItem, Slide};

use super::ew_rtf::rtf_to_plain_text;
use super::helpers::{
    abbreviate_label, decode_base64, decode_xml_entities, extract_xml_attr, make_song_item,
    strip_bom,
};

/// Parse ProPresenter 5 (`.pro5`) and ProPresenter 6 (`.pro6`) XML presentations.
/// Decodes base64 `RTFData` from both `.pro5` attributes and `.pro6` `<NSString rvXMLIvarName="RTFData">` nodes.
pub fn parse_propresenter_xml(
    raw: &str,
    fallback_title: &str,
    seq: usize,
) -> Result<PresentationItem, String> {
    let xml = strip_bom(raw);

    let root_tag = extract_open_tag(xml, "RVPresentationDocument").unwrap_or("");
    let title = extract_xml_attr(root_tag, "CCLISongTitle")
        .or_else(|| extract_xml_attr(root_tag, "title"))
        .map(decode_xml_entities)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| fallback_title.to_string());
    let author = extract_xml_attr(root_tag, "CCLIAuthor")
        .or_else(|| extract_xml_attr(root_tag, "CCLIArtistCredits"))
        .map(decode_xml_entities)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "ProPresenter".to_string());
    let ccli = extract_xml_attr(root_tag, "CCLISongNumber")
        .map(decode_xml_entities)
        .unwrap_or_default();

    let mut slides: Vec<Slide> = Vec::new();

    // Walk <RVSlideGrouping> blocks first so we preserve group names (Verse 1, Chorus, etc.)
    let mut gpos = 0usize;
    let mut found_groups = false;
    while let Some(rel) = xml[gpos..].find("<RVSlideGrouping") {
        found_groups = true;
        let start = gpos + rel;
        let Some(gt_rel) = xml[start..].find('>') else { break };
        let gtag = &xml[start..start + gt_rel + 1];
        let body_start = start + gt_rel + 1;
        if gtag.ends_with("/>") {
            gpos = body_start;
            continue;
        }
        let Some(end_rel) = xml[body_start..].find("</RVSlideGrouping>") else { break };
        let gbody = &xml[body_start..body_start + end_rel];
        gpos = body_start + end_rel + "</RVSlideGrouping>".len();

        let group_name = extract_xml_attr(gtag, "name")
            .map(decode_xml_entities)
            .filter(|s| !s.trim().is_empty());

        collect_display_slides(gbody, group_name.as_deref(), &mut slides);
    }

    if !found_groups {
        collect_display_slides(xml, None, &mut slides);
    }

    if slides.is_empty() {
        return Err("No text slides found in ProPresenter .pro5/.pro6 file".into());
    }
    if !ccli.trim().is_empty() {
        if let Some(first) = slides.first_mut() {
            if first.notes.is_empty() {
                first.notes = format!("CCLI #{}", ccli.trim());
            }
        }
    }

    Ok(make_song_item("pro", &title, &author, slides, seq))
}

fn extract_open_tag<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("<{name}");
    let start = xml.find(&needle)?;
    let end = xml[start..].find('>')?;
    Some(&xml[start..start + end + 1])
}

fn collect_display_slides(fragment: &str, group_name: Option<&str>, slides: &mut Vec<Slide>) {
    let mut pos = 0usize;
    while let Some(rel) = fragment[pos..].find("<RVDisplaySlide") {
        let start = pos + rel;
        let Some(gt_rel) = fragment[start..].find('>') else { break };
        let stag = &fragment[start..start + gt_rel + 1];
        let body_start = start + gt_rel + 1;
        if stag.ends_with("/>") {
            pos = body_start;
            continue;
        }
        let Some(end_rel) = fragment[body_start..].find("</RVDisplaySlide>") else { break };
        let sbody = &fragment[body_start..body_start + end_rel];
        pos = body_start + end_rel + "</RVDisplaySlide>".len();

        // Skip disabled slides if explicitly marked enabled="false" or enabled="0"
        if matches!(extract_xml_attr(stag, "enabled"), Some("false" | "0")) {
            continue;
        }

        let slide_label = extract_xml_attr(stag, "label")
            .map(decode_xml_entities)
            .filter(|s| !s.trim().is_empty());
        let notes = extract_xml_attr(stag, "notes")
            .map(decode_xml_entities)
            .unwrap_or_default();

        let text_blocks = extract_text_elements(sbody);
        let combined = text_blocks.join("\n").trim().to_string();
        if combined.is_empty() {
            continue;
        }

        let idx = slides.len() + 1;
        let raw_lbl = slide_label
            .as_deref()
            .or(group_name)
            .unwrap_or("");
        let label = if raw_lbl.is_empty() {
            format!("S{idx}")
        } else {
            abbreviate_label(raw_lbl)
        };

        slides.push(Slide {
            id: format!("pro-s-{idx}"),
            label,
            lines: combined,
            notes: notes.trim().to_string(),
            group_label: group_name.map(String::from),
            ..Default::default()
        });
    }
}

fn extract_text_elements(slide_body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while let Some(rel) = slide_body[pos..].find("<RVTextElement") {
        let start = pos + rel;
        let Some(gt_rel) = slide_body[start..].find('>') else { break };
        let el_tag = &slide_body[start..start + gt_rel + 1];
        let self_closing = el_tag.ends_with("/>");

        let el_body = if self_closing {
            pos = start + gt_rel + 1;
            ""
        } else {
            let body_start = start + gt_rel + 1;
            if let Some(end_rel) = slide_body[body_start..].find("</RVTextElement>") {
                pos = body_start + end_rel + "</RVTextElement>".len();
                &slide_body[body_start..body_start + end_rel]
            } else {
                pos = body_start;
                ""
            }
        };

        // ProPresenter 5: RTFData="..." attribute on <RVTextElement>
        let b64_opt = extract_xml_attr(el_tag, "RTFData")
            .or_else(|| extract_pro6_nsstring(el_body, "RTFData"));

        if let Some(b64) = b64_opt {
            if let Ok(bytes) = decode_base64(b64) {
                let decoded = String::from_utf8_lossy(&bytes);
                let plain = rtf_to_plain_text(&decoded);
                if !plain.is_empty() {
                    out.push(plain);
                }
            }
        } else if let Some(plain_b64) = extract_pro6_nsstring(el_body, "PlainText") {
            if let Ok(bytes) = decode_base64(plain_b64) {
                let plain = String::from_utf8_lossy(&bytes).trim().to_string();
                if !plain.is_empty() {
                    out.push(plain);
                }
            }
        }
    }
    out
}

fn extract_pro6_nsstring<'a>(body: &'a str, ivar_name: &str) -> Option<&'a str> {
    let needle = format!("rvXMLIvarName=\"{ivar_name}\"");
    let pos = body.find(&needle)?;
    let gt = body[pos..].find('>')?;
    if body[pos..pos + gt + 1].ends_with("/>") {
        return None;
    }
    let val_start = pos + gt + 1;
    let end = body[val_start..].find("</NSString>")?;
    Some(body[val_start..val_start + end].trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pro5_and_pro6_base64_rtf_slides() {
        // "{\\rtf1\\ansi Hello\\par World}" in base64: e1xydGYxXGFuc2kgSGVsbG9ccGFyIFdvcmxkfQ==
        let b64 = "e1xydGYxXGFuc2kgSGVsbG9ccGFyIFdvcmxkfQ==";
        let pro5 = format!(
            r#"<RVPresentationDocument CCLISongTitle="Pro5 Song" CCLIAuthor="Team" CCLISongNumber="12345">
                <RVSlideGrouping name="Verse 1">
                    <RVDisplaySlide label="" notes="Soft keys">
                        <RVTextElement RTFData="{b64}" />
                    </RVDisplaySlide>
                </RVSlideGrouping>
            </RVPresentationDocument>"#
        );
        let item5 = parse_propresenter_xml(&pro5, "fallback", 1).unwrap();
        assert_eq!(item5.title, "Pro5 Song");
        assert_eq!(item5.author, "Team");
        assert_eq!(item5.slides.len(), 1);
        assert_eq!(item5.slides[0].label, "V1");
        assert_eq!(item5.slides[0].lines, "Hello\nWorld");

        let pro6 = format!(
            r#"<RVPresentationDocument CCLISongTitle="Pro6 Song">
                <RVSlideGrouping name="Chorus">
                    <RVDisplaySlide label="">
                        <RVTextElement>
                            <NSString rvXMLIvarName="RTFData">{b64}</NSString>
                        </RVTextElement>
                    </RVDisplaySlide>
                </RVSlideGrouping>
            </RVPresentationDocument>"#
        );
        let item6 = parse_propresenter_xml(&pro6, "fallback", 2).unwrap();
        assert_eq!(item6.title, "Pro6 Song");
        assert_eq!(item6.slides[0].label, "C");
        assert_eq!(item6.slides[0].lines, "Hello\nWorld");
    }
}
