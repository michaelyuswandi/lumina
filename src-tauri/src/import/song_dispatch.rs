use std::path::Path;

use crate::state::models::PresentationItem;

use super::chordpro::parse_chordpro;
use super::freeshow::parse_freeshow;
use super::openlyrics::parse_openlyrics;
use super::opensong::parse_opensong;
use super::propresenter::parse_propresenter_xml;
use super::propresenter7::{parse_propresenter7_bytes, parse_propresenter7_file};
use super::songbeamer::parse_songbeamer;
use super::songselect::{looks_like_songselect_txt, parse_songselect_txt, parse_songselect_usr};
use super::txt_import::parse_txt_files;
use super::videopsalm::{parse_videopsalm_file, parse_videopsalm_json};

/// Unified multi-format song importer (Phase 1 & Phase 2).
/// Auto-detects format by file extension and content sniffing.
pub fn parse_song_files(paths: &[String]) -> Result<Vec<PresentationItem>, String> {
    let mut items: Vec<PresentationItem> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    for raw_path in paths {
        let p = Path::new(raw_path);
        let ext = p
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let stem = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .trim()
            .to_string();

        let seq = items.len() + 1;
        let result: Result<Vec<PresentationItem>, String> = match ext.as_str() {
            "vpc" => parse_videopsalm_file(p, items.len()),
            "usr" => read_text_lossy(p)
                .and_then(|raw| parse_songselect_usr(&raw, &stem, seq).map(|i| vec![i])),
            "cho" | "chopro" | "chordpro" | "crd" => read_text_lossy(p)
                .and_then(|raw| parse_chordpro(&raw, &stem, seq).map(|i| vec![i])),
            "show" => read_text_lossy(p)
                .and_then(|raw| parse_freeshow(&raw, &stem, seq).map(|i| vec![i])),
            "opensong" => read_text_lossy(p)
                .and_then(|raw| parse_opensong(&raw, &stem, seq).map(|i| vec![i])),
            "sng" => read_text_lossy(p)
                .and_then(|raw| parse_songbeamer(&raw, &stem, seq).map(|i| vec![i])),
            "pro5" | "pro6" => read_text_lossy(p)
                .and_then(|raw| parse_propresenter_xml(&raw, &stem, seq).map(|i| vec![i])),
            "probundle" => parse_propresenter7_file(p, items.len()),
            "pro" => std::fs::read(p)
                .map_err(|e| format!("Failed reading {}: {e}", p.display()))
                .and_then(|bytes| {
                    let trimmed = bytes.iter().position(|&b| !b.is_ascii_whitespace()).map(|i| &bytes[i..]).unwrap_or(&[]);
                    if trimmed.starts_with(b"<?xml") || trimmed.starts_with(b"<RVPresentationDocument") {
                        let raw = String::from_utf8_lossy(&bytes);
                        parse_propresenter_xml(&raw, &stem, seq).map(|i| vec![i])
                    } else {
                        parse_propresenter7_bytes(&bytes, &stem, seq).map(|i| vec![i])
                    }
                }),
            "xml" => read_text_lossy(p).and_then(|raw| dispatch_xml(&raw, &stem, seq)),
            "json" => read_text_lossy(p).and_then(|raw| dispatch_json(&raw, &stem, seq)),
            "txt" => read_text_lossy(p).and_then(|raw| {
                if looks_like_songselect_txt(&raw) {
                    parse_songselect_txt(&raw, &stem, seq).map(|i| vec![i])
                } else {
                    parse_txt_files(&[raw_path.clone()])
                }
            }),
            "" => {
                // OpenSong files often have no file extension
                read_text_lossy(p).and_then(|raw| {
                    if raw.trim_start().starts_with('<') {
                        dispatch_xml(&raw, &stem, seq)
                    } else {
                        parse_txt_files(&[raw_path.clone()])
                    }
                })
            }
            _ => Err(format!("Unsupported song format '.{ext}'")),
        };

        match result {
            Ok(mut parsed) => items.append(&mut parsed),
            Err(e) => errors.push(format!("{}: {e}", p.file_name().and_then(|n| n.to_str()).unwrap_or(raw_path))),
        }
    }

    if items.is_empty() && !errors.is_empty() {
        return Err(errors.join(" | "));
    }
    Ok(items)
}

fn read_text_lossy(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path)
        .map_err(|e| format!("Failed reading {}: {e}", path.display()))?;
    match String::from_utf8(bytes) {
        Ok(s) => Ok(s),
        Err(e) => {
            // Fallback for Windows-1252 / Latin-1 legacy SongSelect / SongBeamer files
            let raw = e.into_bytes();
            Ok(raw.into_iter().map(cp1252_to_char).collect())
        }
    }
}

fn cp1252_to_char(b: u8) -> char {
    match b {
        0x80 => '€', 0x82 => '‚', 0x83 => 'ƒ', 0x84 => '„', 0x85 => '…',
        0x86 => '†', 0x87 => '‡', 0x88 => 'ˆ', 0x89 => '‰', 0x8A => 'Š',
        0x8B => '‹', 0x8C => 'Œ', 0x8E => 'Ž', 0x91 => '‘', 0x92 => '’',
        0x93 => '“', 0x94 => '”', 0x95 => '•', 0x96 => '–', 0x97 => '—',
        0x98 => '˜', 0x99 => '™', 0x9A => 'š', 0x9B => '›', 0x9C => 'œ',
        0x9E => 'ž', 0x9F => 'Ÿ',
        _ => b as char,
    }
}

fn dispatch_xml(raw: &str, stem: &str, seq: usize) -> Result<Vec<PresentationItem>, String> {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("<rvpresentationdocument") {
        return parse_propresenter_xml(raw, stem, seq).map(|i| vec![i]);
    }
    if lower.contains("openlyrics.info") || lower.contains("<verse name=") {
        return parse_openlyrics(raw, stem, seq).map(|i| vec![i]);
    }
    if lower.contains("<song") && lower.contains("<lyrics") {
        return parse_opensong(raw, stem, seq).map(|i| vec![i]);
    }
    parse_openlyrics(raw, stem, seq)
        .or_else(|_| parse_opensong(raw, stem, seq))
        .map(|i| vec![i])
}

fn dispatch_json(raw: &str, stem: &str, seq: usize) -> Result<Vec<PresentationItem>, String> {
    parse_freeshow(raw, stem, seq)
        .map(|i| vec![i])
        .or_else(|_| parse_videopsalm_json(raw, seq.saturating_sub(1)))
}
