//! ProPresenter 7+ (`.pro` / `.proBundle`) binary Protocol Buffers parser.
//! Decodes `rv.data.Presentation` wire format directly via `proto_wire.rs` and decodes slide RTF via `ew_rtf.rs`.

use std::collections::HashMap;
use std::path::Path;

use crate::state::bundle_zip::ZipReader;
use crate::state::models::{PresentationItem, Slide};

use super::helpers::{abbreviate_label, make_song_item};
use super::propresenter7_cue::{extract_uuid, parse_cue, ParsedCue};
use super::proto_wire::{all_bytes, decode_fields, first_bytes, first_string};

/// Parse a ProPresenter 7 `.pro` file or `.proBundle` archive (ZIP containing `.pro` files).
pub fn parse_propresenter7_file(path: &Path, start_seq: usize) -> Result<Vec<PresentationItem>, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled")
        .trim()
        .to_string();

    if ext == "probundle" {
        let mut zip = ZipReader::open(path)?;
        let pro_entries: Vec<String> = zip
            .entry_names()
            .into_iter()
            .filter(|n| n.to_ascii_lowercase().ends_with(".pro"))
            .collect();
        let mut items = Vec::new();
        for entry in pro_entries {
            if let Ok(bytes) = zip.read_entry_bytes(&entry) {
                let entry_stem = Path::new(&entry)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&stem);
                if let Ok(item) = parse_propresenter7_bytes(&bytes, entry_stem, start_seq + items.len() + 1) {
                    items.push(item);
                }
            }
        }
        if items.is_empty() {
            return Err("No valid ProPresenter 7 (.pro) presentations found inside .proBundle".into());
        }
        return Ok(items);
    }

    let bytes = std::fs::read(path)
        .map_err(|e| format!("Failed reading {}: {e}", path.display()))?;
    parse_propresenter7_bytes(&bytes, &stem, start_seq + 1).map(|i| vec![i])
}

/// Decode a single `rv.data.Presentation` protobuf binary payload.
pub fn parse_propresenter7_bytes(
    bytes: &[u8],
    fallback_title: &str,
    seq: usize,
) -> Result<PresentationItem, String> {
    if bytes.is_empty() {
        return Err("Empty ProPresenter 7 file".into());
    }
    let root = decode_fields(bytes)?;

    // Presentation fields (rv.data.Presentation):
    // 1: application_info
    // 2: uuid (UUID)
    // 3: name (string)
    // 10: ccli (CCLI)
    // 11: arrangements (repeated Arrangement)
    // 12: cue_groups (repeated CueGroup)
    // 13: cues (repeated Cue)
    // 9 / 14 / 16: selected_arrangement (UUID, varies across PP7 schema revisions)
    let mut title = first_string(&root, 3)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| fallback_title.to_string());
    let mut author = String::new();
    let mut ccli_num = String::new();

    if let Some(ccli_bytes) = first_bytes(&root, 10) {
        if let Ok(cf) = decode_fields(ccli_bytes) {
            // CCLI: 1=author, 4=song_number, 5=song_title, 7=artist_credits
            if let Some(st) = first_string(&cf, 5).filter(|s| !s.trim().is_empty()) {
                if title == fallback_title {
                    title = st.trim().to_string();
                }
            }
            author = first_string(&cf, 1)
                .filter(|s| !s.trim().is_empty())
                .or_else(|| first_string(&cf, 7).filter(|s| !s.trim().is_empty()))
                .unwrap_or_default();
            ccli_num = first_string(&cf, 4).unwrap_or_default();
        }
    }

    // Parse Cues into a lookup map (uuid -> ParsedCue) and preserve master order
    let mut cue_map: HashMap<String, ParsedCue> = HashMap::new();
    let mut master_cue_ids: Vec<String> = Vec::new();
    for (idx, cue_bytes) in all_bytes(&root, 13).into_iter().enumerate() {
        if let Some(pc) = parse_cue(cue_bytes, idx) {
            master_cue_ids.push(pc.uuid.clone());
            cue_map.insert(pc.uuid.clone(), pc);
        }
    }

    // Parse CueGroups (12: CueGroup { 1: Group { 1: UUID, 2: name }, 2: repeated UUID cue_identifiers })
    struct ParsedGroup {
        uuid: String,
        name: String,
        cue_ids: Vec<String>,
    }
    let mut groups: Vec<ParsedGroup> = Vec::new();
    let mut group_map: HashMap<String, usize> = HashMap::new();
    for cg_bytes in all_bytes(&root, 12) {
        if let Ok(cgf) = decode_fields(cg_bytes) {
            let (guuid, gname) = first_bytes(&cgf, 1)
                .and_then(|gb| decode_fields(gb).ok())
                .map(|gf| {
                    let u = first_bytes(&gf, 1).and_then(extract_uuid).unwrap_or_default();
                    let n = first_string(&gf, 2).unwrap_or_default();
                    (u, n)
                })
                .unwrap_or_default();
            let cue_ids: Vec<String> = all_bytes(&cgf, 2)
                .into_iter()
                .filter_map(extract_uuid)
                .collect();
            let gidx = groups.len();
            if !guuid.is_empty() {
                group_map.insert(guuid.clone(), gidx);
            }
            groups.push(ParsedGroup {
                uuid: guuid,
                name: gname,
                cue_ids,
            });
        }
    }

    // Check if selected_arrangement (field 9, 14, or 16 depending on PP7 minor version) matches an Arrangement (field 11)
    let selected_arr_uuid = [9u32, 14, 16]
        .into_iter()
        .find_map(|tag| first_bytes(&root, tag).and_then(extract_uuid));
    let mut arrangement_group_uuids: Vec<String> = Vec::new();
    if let Some(sel_uuid) = selected_arr_uuid {
        for arr_bytes in all_bytes(&root, 11) {
            if let Ok(af) = decode_fields(arr_bytes) {
                let arr_uuid = first_bytes(&af, 1).and_then(extract_uuid).unwrap_or_default();
                if arr_uuid == sel_uuid {
                    arrangement_group_uuids = all_bytes(&af, 3)
                        .into_iter()
                        .filter_map(extract_uuid)
                        .collect();
                    break;
                }
            }
        }
    }

    let mut slides: Vec<Slide> = Vec::new();

    // Helper to append a cue as a Slide
    let push_cue = |slides: &mut Vec<Slide>, cue: &ParsedCue, group_name: Option<&str>| {
        if !cue.enabled || cue.text.trim().is_empty() {
            return;
        }
        let idx = slides.len() + 1;
        let raw_lbl = if !cue.label.trim().is_empty() {
            cue.label.as_str()
        } else if let Some(gn) = group_name.filter(|s| !s.trim().is_empty()) {
            gn
        } else if !cue.name.trim().is_empty() {
            cue.name.as_str()
        } else {
            ""
        };
        let label = if raw_lbl.is_empty() {
            format!("S{idx}")
        } else {
            abbreviate_label(raw_lbl)
        };
        slides.push(Slide {
            id: format!("pro7-s-{idx}"),
            label,
            lines: cue.text.clone(),
            notes: cue.notes.clone(),
            group_label: group_name
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from),
            ..Default::default()
        });
    };

    if !arrangement_group_uuids.is_empty() {
        for guuid in &arrangement_group_uuids {
            if let Some(&gidx) = group_map.get(guuid) {
                let g = &groups[gidx];
                for cid in &g.cue_ids {
                    if let Some(cue) = cue_map.get(cid) {
                        push_cue(&mut slides, cue, Some(&g.name));
                    }
                }
            }
        }
    } else if !groups.is_empty() {
        for g in &groups {
            for cid in &g.cue_ids {
                if let Some(cue) = cue_map.get(cid) {
                    push_cue(&mut slides, cue, Some(&g.name));
                }
            }
        }
    }

    // Fallback: if cue_groups had no matching cue_ids, iterate cues in master order
    if slides.is_empty() {
        for cid in &master_cue_ids {
            if let Some(cue) = cue_map.get(cid) {
                push_cue(&mut slides, cue, None);
            }
        }
    }

    if slides.is_empty() {
        return Err("No text slides found in ProPresenter 7 presentation".into());
    }
    if !ccli_num.trim().is_empty() {
        if let Some(first) = slides.first_mut() {
            if first.notes.is_empty() {
                first.notes = format!("CCLI #{}", ccli_num.trim());
            }
        }
    }

    let final_author = if author.trim().is_empty() {
        "ProPresenter 7"
    } else {
        author.trim()
    };
    Ok(make_song_item("pro7", &title, final_author, slides, seq))
}
