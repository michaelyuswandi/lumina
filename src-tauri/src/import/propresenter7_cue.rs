use super::ew_rtf::rtf_to_plain_text;
use super::proto_wire::{all_bytes, decode_fields, first_bool, first_bytes, first_string, WireValue};

pub(super) struct ParsedCue {
    pub uuid: String,
    pub name: String,
    pub label: String,
    pub enabled: bool,
    pub text: String,
    pub notes: String,
}

pub(super) fn extract_uuid(bytes: &[u8]) -> Option<String> {
    let fields = decode_fields(bytes).ok()?;
    first_string(&fields, 1).filter(|s| !s.trim().is_empty())
}

pub(super) fn parse_cue(bytes: &[u8], fallback_idx: usize) -> Option<ParsedCue> {
    let cf = decode_fields(bytes).ok()?;
    let uuid = first_bytes(&cf, 1)
        .and_then(extract_uuid)
        .unwrap_or_else(|| format!("cue-{fallback_idx}"));
    let name = first_string(&cf, 2).unwrap_or_default();
    let enabled = first_bool(&cf, 4).unwrap_or(true);

    let mut label = String::new();
    let mut text_blocks: Vec<String> = Vec::new();
    let mut notes_blocks: Vec<String> = Vec::new();

    for act_bytes in all_bytes(&cf, 10) {
        let Ok(af) = decode_fields(act_bytes) else { continue };
        if first_bool(&af, 4) == Some(false) {
            continue;
        }
        if label.is_empty() {
            if let Some(lbl_bytes) = first_bytes(&af, 3) {
                if let Ok(lf) = decode_fields(lbl_bytes) {
                    if let Some(lt) = first_string(&lf, 1).filter(|s| !s.trim().is_empty()) {
                        label = lt.trim().to_string();
                    }
                }
            }
        }
        if let Some(slide_type_bytes) = first_bytes(&af, 14) {
            if let Ok(stf) = decode_fields(slide_type_bytes) {
                if let Some(pres_slide_bytes) = first_bytes(&stf, 2) {
                    extract_presentation_slide(pres_slide_bytes, &mut text_blocks, &mut notes_blocks);
                }
            }
        }
    }

    if text_blocks.is_empty() {
        collect_rtf_blobs_recursive(bytes, 0, &mut text_blocks);
    }

    Some(ParsedCue {
        uuid,
        name,
        label,
        enabled,
        text: text_blocks.join("\n").trim().to_string(),
        notes: notes_blocks.join("\n").trim().to_string(),
    })
}

fn extract_presentation_slide(
    pres_slide_bytes: &[u8],
    text_blocks: &mut Vec<String>,
    notes_blocks: &mut Vec<String>,
) {
    let Ok(psf) = decode_fields(pres_slide_bytes) else { return };

    if let Some(base_slide_bytes) = first_bytes(&psf, 1) {
        if let Ok(bsf) = decode_fields(base_slide_bytes) {
            for elem_wrap_bytes in all_bytes(&bsf, 1) {
                let Ok(ewf) = decode_fields(elem_wrap_bytes) else { continue };
                let Some(gfx_bytes) = first_bytes(&ewf, 1) else { continue };
                let Ok(gf) = decode_fields(gfx_bytes) else { continue };
                let Some(txt_bytes) = first_bytes(&gf, 12) else { continue };
                let Ok(tf) = decode_fields(txt_bytes) else { continue };
                if let Some(rtf_bytes) = first_bytes(&tf, 3) {
                    let plain = rtf_to_plain_text(&String::from_utf8_lossy(rtf_bytes));
                    if !plain.is_empty() {
                        text_blocks.push(plain);
                    }
                }
            }
        }
    }

    if let Some(notes_bytes) = first_bytes(&psf, 2) {
        if let Ok(nf) = decode_fields(notes_bytes) {
            if let Some(rtf_bytes) = first_bytes(&nf, 1) {
                let plain = rtf_to_plain_text(&String::from_utf8_lossy(rtf_bytes));
                if !plain.is_empty() {
                    notes_blocks.push(plain);
                }
            }
        }
    }
}

/// Safe fallback: recursively walks valid protobuf submessages inside a Cue to find `{\rtf` payloads.
fn collect_rtf_blobs_recursive(data: &[u8], depth: u8, out: &mut Vec<String>) {
    if depth > 8 {
        return;
    }
    let Ok(fields) = decode_fields(data) else { return };
    for f in fields {
        if let WireValue::Bytes(b) = f.value {
            if b.starts_with(b"{\\rtf") {
                let plain = rtf_to_plain_text(&String::from_utf8_lossy(b));
                if !plain.is_empty() {
                    out.push(plain);
                }
            } else if b.len() >= 4 {
                collect_rtf_blobs_recursive(b, depth + 1, out);
            }
        }
    }
}
