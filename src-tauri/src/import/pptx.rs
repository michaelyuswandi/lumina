use std::path::Path;

use crate::state::bundle_zip::ZipReader;

use super::pptx_xml::{
    extract_attr, extract_first_blip_rid, extract_paragraphs, extract_srgb_color,
    extract_text_style, extract_xfrm, next_shape_or_pic, parse_rels,
};

const DEFAULT_CX: f64 = 12_192_000.0;
const DEFAULT_CY: f64 = 6_858_000.0;

#[derive(Debug, Clone)]
pub struct ParsedPptxElement {
    pub kind: &'static str,
    pub text: String,
    pub x_pct: f32,
    pub y_pct: f32,
    pub w_pct: f32,
    pub h_pct: f32,
    pub font_size_px: u16,
    pub font_weight: u16,
    pub color: String,
    pub align: &'static str,
    pub image_name: String,
    pub image_bytes: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct ParsedPptxSlide {
    pub elements: Vec<ParsedPptxElement>,
    pub bg_color: Option<String>,
    pub bg_image: Option<(String, Vec<u8>)>,
}

#[derive(Debug, Clone)]
pub struct ParsedPptxDeck {
    pub title: String,
    pub slides: Vec<ParsedPptxSlide>,
}

pub fn parse_pptx_file(path: &Path) -> Result<ParsedPptxDeck, String> {
    let mut zip = ZipReader::open(path)?;
    let (slide_cx, slide_cy) = zip
        .read_entry_bytes("ppt/presentation.xml")
        .ok()
        .map(|b| parse_slide_size(&String::from_utf8_lossy(&b)))
        .unwrap_or((DEFAULT_CX, DEFAULT_CY));

    let mut slide_entries: Vec<(usize, String)> = zip
        .entry_names()
        .into_iter()
        .filter_map(|name| {
            let num_str = name.strip_prefix("ppt/slides/slide")?.strip_suffix(".xml")?;
            let num = num_str.parse::<usize>().ok()?;
            Some((num, name))
        })
        .collect();
    slide_entries.sort_by_key(|(n, _)| *n);
    if slide_entries.is_empty() {
        return Err("No slides found inside .pptx file".into());
    }

    let mut slides = Vec::with_capacity(slide_entries.len());
    for (num, slide_entry) in slide_entries {
        let xml_bytes = zip.read_entry_bytes(&slide_entry)?;
        let xml = String::from_utf8_lossy(&xml_bytes);
        let rels_entry = format!("ppt/slides/_rels/slide{num}.xml.rels");
        let rels = zip
            .read_entry_bytes(&rels_entry)
            .ok()
            .map(|b| parse_rels(&String::from_utf8_lossy(&b)))
            .unwrap_or_default();
        slides.push(parse_slide_xml(&xml, slide_cx, slide_cy, |rid| {
            let target = rels.get(rid)?;
            let bytes = zip.read_entry_bytes(target).ok()?;
            let fname = target.rsplit('/').next().unwrap_or("slide.png").to_string();
            Some((fname, bytes))
        }));
    }

    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("PowerPoint Presentation")
        .to_string();
    Ok(ParsedPptxDeck { title, slides })
}

pub fn parse_slide_size(pres_xml: &str) -> (f64, f64) {
    if let Some(idx) = pres_xml.find("<p:sldSz") {
        let after = &pres_xml[idx..];
        if let Some(end) = after.find('>') {
            let tag = &after[..end];
            let cx = extract_attr(tag, "cx").and_then(|v| v.parse::<f64>().ok()).unwrap_or(DEFAULT_CX);
            let cy = extract_attr(tag, "cy").and_then(|v| v.parse::<f64>().ok()).unwrap_or(DEFAULT_CY);
            if cx > 0.0 && cy > 0.0 {
                return (cx, cy);
            }
        }
    }
    (DEFAULT_CX, DEFAULT_CY)
}

pub fn parse_slide_xml<F>(xml: &str, slide_cx: f64, slide_cy: f64, mut load_media: F) -> ParsedPptxSlide
where
    F: FnMut(&str) -> Option<(String, Vec<u8>)>,
{
    let (bg_color, bg_image) = parse_slide_bg(xml, &mut load_media);
    let mut elements = Vec::new();
    let mut rest = xml;
    let mut txt_idx = 0usize;

    while let Some((kind, block, next_rest)) = next_shape_or_pic(rest) {
        rest = next_rest;
        if kind == "pic" {
            let Some(rid) = extract_first_blip_rid(block) else { continue };
            let Some((fname, bytes)) = load_media(&rid) else { continue };
            let (x_pct, y_pct, w_pct, h_pct) =
                extract_xfrm(block, slide_cx, slide_cy).unwrap_or((56.0, 22.0, 36.0, 52.0));
            elements.push(make_image_el(fname, bytes, x_pct, y_pct, w_pct, h_pct));
        } else {
            let text = extract_paragraphs(block);
            if text.is_empty() {
                if let Some(rid) = extract_first_blip_rid(block) {
                    if let Some((fname, bytes)) = load_media(&rid) {
                        let (x_pct, y_pct, w_pct, h_pct) =
                            extract_xfrm(block, slide_cx, slide_cy).unwrap_or((56.0, 22.0, 36.0, 52.0));
                        elements.push(make_image_el(fname, bytes, x_pct, y_pct, w_pct, h_pct));
                    }
                }
                continue;
            }
            let fallback_y = if txt_idx == 0 { 10.0 } else { (28.0 + ((txt_idx - 1) as f32) * 20.0).min(76.0) };
            let (x_pct, y_pct, w_pct, h_pct) = extract_xfrm(block, slide_cx, slide_cy)
                .unwrap_or((7.0, fallback_y, 86.0, if txt_idx == 0 { 16.0 } else { 32.0 }));
            let (font_size_px, font_weight, color, align) = extract_text_style(block, slide_cy, txt_idx == 0);
            elements.push(ParsedPptxElement {
                kind: "text",
                text,
                x_pct,
                y_pct,
                w_pct,
                h_pct,
                font_size_px,
                font_weight,
                color,
                align,
                image_name: String::new(),
                image_bytes: Vec::new(),
            });
            txt_idx += 1;
        }
    }

    ParsedPptxSlide { elements, bg_color, bg_image }
}

fn make_image_el(
    image_name: String,
    image_bytes: Vec<u8>,
    x_pct: f32,
    y_pct: f32,
    w_pct: f32,
    h_pct: f32,
) -> ParsedPptxElement {
    ParsedPptxElement {
        kind: "image",
        text: String::new(),
        x_pct,
        y_pct,
        w_pct,
        h_pct,
        font_size_px: 32,
        font_weight: 500,
        color: "#ffffff".into(),
        align: "center",
        image_name,
        image_bytes,
    }
}

fn parse_slide_bg<F>(xml: &str, load_media: &mut F) -> (Option<String>, Option<(String, Vec<u8>)>)
where
    F: FnMut(&str) -> Option<(String, Vec<u8>)>,
{
    let Some(start) = xml.find("<p:bg") else { return (None, None) };
    let after = &xml[start..];
    let Some(end) = after.find("</p:bg>") else { return (None, None) };
    let bg_xml = &after[..end];
    if let Some(rid) = extract_first_blip_rid(bg_xml) {
        if let Some(img) = load_media(&rid) {
            return (None, Some(img));
        }
    }
    (extract_srgb_color(bg_xml), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_exact_coordinates_styling_and_bg() {
        let xml = r#"<p:sld><p:cSld><p:bg><p:bgPr><a:solidFill><a:srgbClr val="102030"/></a:solidFill></p:bgPr></p:bg><p:spTree><p:sp><p:spPr><a:xfrm><a:off x="1219200" y="685800"/><a:ext cx="6096000" cy="1371600"/></a:xfrm></p:spPr><p:txBody><a:p><a:pPr algn="ctr"/><a:r><a:rPr sz="4800" b="1"><a:solidFill><a:srgbClr val="FFD700"/></a:solidFill></a:rPr><a:t>Hello Lumina</a:t></a:r></a:p></p:txBody></p:sp><p:pic><p:spPr><a:xfrm><a:off x="6096000" y="1371600"/><a:ext cx="3048000" cy="3429000"/></a:xfrm></p:spPr><p:blipFill><a:blip r:embed="rId2"/></p:blipFill></p:pic></p:spTree></p:cSld></p:sld>"#;
        let slide = parse_slide_xml(xml, DEFAULT_CX, DEFAULT_CY, |rid| {
            if rid == "rId2" { Some(("photo.png".into(), vec![1, 2, 3])) } else { None }
        });
        assert_eq!(slide.bg_color.as_deref(), Some("#102030"));
        assert_eq!(slide.elements.len(), 2);
        let txt = &slide.elements[0];
        assert_eq!(txt.kind, "text");
        assert!((txt.x_pct - 10.0).abs() < 0.1);
        assert!((txt.y_pct - 10.0).abs() < 0.1);
        assert!((txt.w_pct - 50.0).abs() < 0.1);
        assert_eq!(txt.align, "center");
        assert_eq!(txt.font_weight, 700);
        assert_eq!(txt.color, "#FFD700");
        assert_eq!(txt.font_size_px, 64);
        let pic = &slide.elements[1];
        assert_eq!(pic.kind, "image");
        assert!((pic.x_pct - 50.0).abs() < 0.1);
        assert!((pic.y_pct - 20.0).abs() < 0.1);
    }
}
