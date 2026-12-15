//! Borland Paradox 4.x/7.x binary reader for EasyWorship 2007 / 2009 (`Songs.DB` + `Songs.MB`).
//! Supports both Type 2 (single large blob) and Type 3 (sub-allocated 16-byte unit) `.MB` memo blocks.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::state::models::PresentationItem;

use super::ew_rtf::parse_ew_rtf;
use super::helpers::make_song_item;

#[derive(Debug, Clone)]
struct ParadoxField {
    name: String,
    ftype: u8,
    size: usize,
    offset: usize,
}

/// Find `Songs.DB` + `Songs.MB` case-insensitively inside a folder.
pub fn find_paradox_song_files(folder: &Path) -> Option<(PathBuf, PathBuf)> {
    let entries = std::fs::read_dir(folder).ok()?;
    let mut db_path: Option<PathBuf> = None;
    let mut mb_path: Option<PathBuf> = None;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if name == "songs.db" {
            db_path = Some(entry.path());
        } else if name == "songs.mb" {
            mb_path = Some(entry.path());
        }
    }
    match (db_path, mb_path) {
        (Some(db), Some(mb)) => Some((db, mb)),
        _ => None,
    }
}

/// Read songs from EasyWorship 2007/2009 Paradox database (`Songs.DB` + `Songs.MB`).
pub fn read_easyworship_paradox(db_path: &Path, mb_path: &Path) -> Result<Vec<PresentationItem>, String> {
    let db_bytes = std::fs::read(db_path)
        .map_err(|e| format!("Failed reading {}: {e}", db_path.display()))?;
    let mb_bytes = std::fs::read(mb_path)
        .map_err(|e| format!("Failed reading {}: {e}", mb_path.display()))?;
    parse_paradox_bytes(&db_bytes, &mb_bytes)
}

pub fn parse_paradox_bytes(db: &[u8], mb: &[u8]) -> Result<Vec<PresentationItem>, String> {
    if db.len() < 0x80 {
        return Err("Invalid Paradox Songs.DB: file too small".into());
    }
    let record_size = u16::from_le_bytes([db[0x00], db[0x01]]) as usize;
    let header_size = u16::from_le_bytes([db[0x02], db[0x03]]) as usize;
    let max_table_size = db[0x05] as usize;
    let block_size = max_table_size.saturating_mul(1024);
    let first_block = u16::from_le_bytes([db[0x0E], db[0x0F]]) as usize;
    let num_fields = u16::from_le_bytes([db[0x21], db[0x22]]) as usize;
    let file_version = db[0x39];

    if record_size == 0 || block_size == 0 || header_size < 0x80 || header_size > db.len() || num_fields == 0 {
        return Err("Invalid Paradox Songs.DB header parameters".into());
    }

    let field_defs_offset = if file_version >= 0x05 { 0x78 } else { 0x58 };
    let field_defs_end = field_defs_offset + num_fields * 2;
    if field_defs_end > header_size {
        return Err("Paradox field definitions exceed header size".into());
    }

    // Table name pointer + field name pointers sit right after field_defs;
    // actual null-terminated field names follow after table name (at offset table_name_end).
    let names = extract_field_names(db, field_defs_end, header_size, num_fields, file_version);

    let mut fields = Vec::with_capacity(num_fields);
    let mut rec_off = 0usize;
    for i in 0..num_fields {
        let ftype = db[field_defs_offset + i * 2];
        let fsize = db[field_defs_offset + i * 2 + 1] as usize;
        let name = names
            .get(i)
            .cloned()
            .unwrap_or_else(|| format!("field_{i}"));
        fields.push(ParadoxField {
            name,
            ftype,
            size: fsize,
            offset: rec_off,
        });
        rec_off += fsize;
    }

    let title_field = fields
        .iter()
        .find(|f| f.name.eq_ignore_ascii_case("title"))
        .or_else(|| fields.iter().find(|f| f.ftype == 0x01));
    let author_field = fields
        .iter()
        .find(|f| f.name.eq_ignore_ascii_case("author"));
    let words_field = fields
        .iter()
        .find(|f| f.name.eq_ignore_ascii_case("words"))
        .or_else(|| fields.iter().find(|f| matches!(f.ftype, 0x0C | 0x0E)));

    let Some(title_f) = title_field else {
        return Err("Paradox Songs.DB missing Title column".into());
    };
    let Some(words_f) = words_field else {
        return Err("Paradox Songs.DB missing Words memo column".into());
    };

    let mut items = Vec::new();
    let mut cur_block = first_block;
    let mut visited: HashSet<usize> = HashSet::new();

    while cur_block > 0 && visited.insert(cur_block) {
        let block_off = header_size + (cur_block - 1) * block_size;
        if block_off + 6 > db.len() {
            break;
        }
        let next_block = u16::from_le_bytes([db[block_off], db[block_off + 1]]) as usize;
        let add_data_size = i16::from_le_bytes([db[block_off + 4], db[block_off + 5]]);

        if add_data_size >= 0 {
            let num_recs = (add_data_size as usize / record_size) + 1;
            for r in 0..num_recs {
                let r_off = block_off + 6 + r * record_size;
                if r_off + record_size > db.len() {
                    break;
                }
                let rec = &db[r_off..r_off + record_size];
                let title = read_alpha(rec, title_f).trim().to_string();
                if title.is_empty() {
                    continue;
                }
                let author = author_field
                    .map(|af| read_alpha(rec, af).trim().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "EasyWorship 2009".into());
                let raw_words = read_memo_field(rec, words_f, mb);
                let slides = parse_ew_rtf(&raw_words);
                let seq = items.len() + 1;
                items.push(make_song_item("ew09", &title, &author, slides, seq));
            }
        }
        cur_block = next_block;
    }

    Ok(items)
}

fn extract_field_names(
    db: &[u8],
    field_defs_end: usize,
    header_size: usize,
    num_fields: usize,
    file_version: u8,
) -> Vec<String> {
    // Paradox header layout after field_defs:
    // - table_name_ptr (4 bytes)
    // - field_name_ptrs (4 * num_fields bytes)
    // - table_name (79 bytes for v4/5/7 or 261 bytes for v7 extended, or null-terminated)
    let table_name_len = if file_version >= 0x0C { 261 } else { 79 };
    let start = field_defs_end + 4 + num_fields * 4 + table_name_len;
    if start < header_size {
        let parsed = read_null_terminated_list(db, start, header_size, num_fields);
        if parsed.len() == num_fields && parsed.iter().any(|s| s.eq_ignore_ascii_case("title")) {
            return parsed;
        }
    }

    // Fallback scan for known EasyWorship column names in header if table_name_len differs
    for alt_len in [79usize, 261, 78, 80] {
        let alt_start = field_defs_end + 4 + num_fields * 4 + alt_len;
        if alt_start < header_size {
            let parsed = read_null_terminated_list(db, alt_start, header_size, num_fields);
            if parsed.len() == num_fields && parsed.iter().any(|s| s.eq_ignore_ascii_case("title")) {
                return parsed;
            }
        }
    }
    Vec::new()
}

fn read_null_terminated_list(db: &[u8], mut pos: usize, limit: usize, count: usize) -> Vec<String> {
    let mut out = Vec::with_capacity(count);
    while out.len() < count && pos < limit {
        let start = pos;
        while pos < limit && db[pos] != 0 {
            pos += 1;
        }
        let s = decode_cp1252(&db[start..pos]);
        out.push(s);
        pos += 1; // skip NUL
    }
    out
}

fn read_alpha(rec: &[u8], f: &ParadoxField) -> String {
    if f.offset + f.size > rec.len() {
        return String::new();
    }
    let slice = &rec[f.offset..f.offset + f.size];
    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
    decode_cp1252(&slice[..end])
}

fn read_memo_field(rec: &[u8], f: &ParadoxField, mb: &[u8]) -> String {
    if f.offset + f.size > rec.len() || f.size < 10 {
        return String::new();
    }
    let field_bytes = &rec[f.offset..f.offset + f.size];
    let leader_len = f.size - 10;
    let desc = &field_bytes[leader_len..];

    let offset_and_index = u32::from_le_bytes([desc[0], desc[1], desc[2], desc[3]]);
    let blob_size = u32::from_le_bytes([desc[4], desc[5], desc[6], desc[7]]) as usize;

    // Inline-only memo when blob fits inside leader bytes and offset == 0
    if offset_and_index == 0 {
        if blob_size > 0 && blob_size <= leader_len {
            return decode_cp1252(&field_bytes[..blob_size]);
        }
        let end = field_bytes[..leader_len]
            .iter()
            .position(|&b| b == 0)
            .unwrap_or(leader_len);
        return decode_cp1252(&field_bytes[..end]);
    }

    if blob_size == 0 {
        return String::new();
    }

    let blob_index = (offset_and_index & 0xFF) as usize;
    let block_offset = (offset_and_index & 0xFFFFFF00) as usize;
    if block_offset + 9 >= mb.len() {
        return String::new();
    }

    let block_type = mb[block_offset];
    match block_type {
        2 => {
            // Single large blob block: 9-byte header, followed by raw blob_size bytes
            let start = block_offset + 9;
            let end = (start + blob_size).min(mb.len());
            decode_cp1252(&mb[start..end])
        }
        3 => {
            // Sub-allocated block: pointer table starts at block_offset + 12, 5 bytes per entry
            let ptr_off = block_offset + 12 + blob_index * 5;
            if ptr_off + 5 > mb.len() {
                return String::new();
            }
            let data_units = mb[ptr_off] as usize;
            let start = block_offset + data_units * 16;
            let end = (start + blob_size).min(mb.len());
            if start >= mb.len() {
                return String::new();
            }
            decode_cp1252(&mb[start..end])
        }
        _ => String::new(),
    }
}

fn decode_cp1252(bytes: &[u8]) -> String {
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.to_string();
    }
    bytes
        .iter()
        .map(|&b| match b {
            0x80 => '€', 0x82 => '‚', 0x83 => 'ƒ', 0x84 => '„', 0x85 => '…',
            0x91 => '‘', 0x92 => '’', 0x93 => '“', 0x94 => '”',
            0x96 => '–', 0x97 => '—',
            _ => b as char,
        })
        .collect()
}
