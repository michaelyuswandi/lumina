use std::collections::HashMap;

pub fn next_shape_or_pic(xml: &str) -> Option<(&'static str, &str, &str)> {
    let sp_pos = find_exact_tag(xml, "<p:sp");
    let pic_pos = find_exact_tag(xml, "<p:pic");
    match (sp_pos, pic_pos) {
        (Some(s), Some(p)) if p < s => slice_tag_block(xml, p, "</p:pic>", "pic"),
        (Some(s), _) => slice_tag_block(xml, s, "</p:sp>", "sp"),
        (None, Some(p)) => slice_tag_block(xml, p, "</p:pic>", "pic"),
        (None, None) => None,
    }
}

pub fn find_exact_tag(xml: &str, tag: &str) -> Option<usize> {
    let mut offset = 0;
    while let Some(rel) = xml[offset..].find(tag) {
        let idx = offset + rel;
        let next = xml.as_bytes().get(idx + tag.len()).copied().unwrap_or(b'>');
        if next == b'>' || next == b' ' || next == b'\n' || next == b'\r' {
            return Some(idx);
        }
        offset = idx + tag.len();
    }
    None
}

fn slice_tag_block<'a>(
    xml: &'a str,
    start: usize,
    close_tag: &str,
    kind: &'static str,
) -> Option<(&'static str, &'a str, &'a str)> {
    let after = &xml[start..];
    let end = after.find(close_tag)?;
    Some((kind, &after[..end], &after[end + close_tag.len()..]))
}

pub fn extract_xfrm(block: &str, slide_cx: f64, slide_cy: f64) -> Option<(f32, f32, f32, f32)> {
    let x_idx = block.find("<a:xfrm")?;
    let x_after = &block[x_idx..];
    let x_end = x_after.find("</a:xfrm>").unwrap_or(x_after.len());
    let xfrm = &x_after[..x_end];
    let off = xfrm.find("<a:off").and_then(|i| xfrm[i..].find('>').map(|e| &xfrm[i..i + e]))?;
    let ext = xfrm.find("<a:ext").and_then(|i| xfrm[i..].find('>').map(|e| &xfrm[i..i + e]))?;
    let x = extract_attr(off, "x")?.parse::<f64>().ok()?;
    let y = extract_attr(off, "y")?.parse::<f64>().ok()?;
    let cx = extract_attr(ext, "cx")?.parse::<f64>().ok()?;
    let cy = extract_attr(ext, "cy")?.parse::<f64>().ok()?;
    Some((
        ((x / slide_cx) * 100.0).clamp(0.0, 98.0) as f32,
        ((y / slide_cy) * 100.0).clamp(0.0, 98.0) as f32,
        ((cx / slide_cx) * 100.0).clamp(4.0, 100.0) as f32,
        ((cy / slide_cy) * 100.0).clamp(4.0, 100.0) as f32,
    ))
}

pub fn extract_text_style(block: &str, slide_cy: f64, is_first: bool) -> (u16, u16, String, &'static str) {
    let align = match block
        .find("<a:pPr")
        .and_then(|i| {
            let s = &block[i..];
            s.find('>').and_then(|e| extract_attr(&s[..e], "algn"))
        })
        .as_deref()
    {
        Some("ctr") => "center",
        Some("r") => "right",
        _ => "left",
    };

    let mut font_size_px = if is_first { 52 } else { 32 };
    let mut font_weight = if is_first { 700 } else { 500 };
    let mut color = "#ffffff".to_string();

    for rpr_tag in ["<a:rPr", "<a:defRPr"] {
        if let Some(i) = block.find(rpr_tag) {
            let after = &block[i..];
            if let Some(gt) = after.find('>') {
                let tag = &after[..gt];
                if let Some(sz) = extract_attr(tag, "sz").and_then(|v| v.parse::<f64>().ok()) {
                    let slide_pts = slide_cy / 12_700.0;
                    font_size_px = ((sz / 100.0) * (720.0 / slide_pts)).round().clamp(14.0, 140.0) as u16;
                }
                if let Some(b) = extract_attr(tag, "b") {
                    font_weight = if b == "1" || b == "true" { 700 } else { 400 };
                }
            }
            let rpr_end = after
                .find("</a:rPr>")
                .or_else(|| after.find("</a:defRPr>"))
                .unwrap_or(after.len().min(320));
            if let Some(c) = extract_srgb_color(&after[..rpr_end]) {
                color = c;
            }
            break;
        }
    }
    (font_size_px, font_weight, color, align)
}

pub fn extract_srgb_color(xml: &str) -> Option<String> {
    let idx = xml.find("<a:srgbClr")?;
    let after = &xml[idx..];
    let end = after.find('>')?;
    let val = extract_attr(&after[..end], "val")?;
    if val.len() == 6 && val.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(format!("#{val}"))
    } else {
        None
    }
}

pub fn parse_rels(xml: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut rest = xml;
    while let Some(idx) = rest.find("<Relationship") {
        let after = &rest[idx..];
        let Some(end) = after.find('>') else { break };
        let tag = &after[..end];
        if let (Some(id), Some(target)) = (extract_attr(tag, "Id"), extract_attr(tag, "Target")) {
            let clean = target.trim().replace('\\', "/");
            let norm = if let Some(s) = clean.strip_prefix("../") {
                format!("ppt/{s}")
            } else if let Some(s) = clean.strip_prefix('/') {
                s.to_string()
            } else if clean.starts_with("media/") {
                format!("ppt/{clean}")
            } else {
                clean
            };
            if norm.starts_with("ppt/media/") {
                map.insert(id, norm);
            }
        }
        rest = &after[end + 1..];
    }
    map
}

pub fn extract_attr(tag: &str, attr: &str) -> Option<String> {
    for quote in ['"', '\''] {
        let needle = format!("{attr}={quote}");
        if let Some(pos) = tag.find(&needle) {
            let val_start = pos + needle.len();
            if let Some(val_end) = tag[val_start..].find(quote) {
                return Some(tag[val_start..val_start + val_end].to_string());
            }
        }
    }
    None
}

pub fn extract_first_blip_rid(xml: &str) -> Option<String> {
    let idx = xml.find("<a:blip")?;
    let after = &xml[idx..];
    let end = after.find('>')?;
    extract_attr(&after[..end], "r:embed")
}

pub fn extract_paragraphs(sp_xml: &str) -> String {
    let mut paras = Vec::new();
    let mut rest = sp_xml;
    while let Some(p_start) = find_exact_tag(rest, "<a:p") {
        let after = &rest[p_start..];
        let Some(p_end) = after.find("</a:p>") else { break };
        let line = extract_runs(&after[..p_end]);
        if !line.is_empty() {
            paras.push(line);
        }
        rest = &after[p_end + 6..];
    }
    paras.join("\n").trim().to_string()
}

fn extract_runs(p_xml: &str) -> String {
    let mut out = String::new();
    let mut rest = p_xml;
    while let Some(t_start) = rest.find("<a:t") {
        let after = &rest[t_start..];
        let Some(gt) = after.find('>') else { break };
        let body = &after[gt + 1..];
        let Some(t_end) = body.find("</a:t>") else { break };
        out.push_str(
            &body[..t_end]
                .replace("&amp;", "&")
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&apos;", "'"),
        );
        rest = &body[t_end + 6..];
    }
    out.trim().to_string()
}
