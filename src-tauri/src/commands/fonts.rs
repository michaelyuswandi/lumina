use std::collections::BTreeSet;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static FONT_CACHE: OnceLock<Vec<String>> = OnceLock::new();

fn read_u16_be(b: &[u8], off: usize) -> Option<u16> {
    b.get(off..off + 2).map(|s| u16::from_be_bytes([s[0], s[1]]))
}

fn read_u32_be(b: &[u8], off: usize) -> Option<u32> {
    b.get(off..off + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

fn decode_name_bytes(raw: &[u8], platform_id: u16) -> Option<String> {
    if platform_id == 3 || platform_id == 0 {
        let units: Vec<u16> = raw.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        String::from_utf16(&units).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    } else if platform_id == 1 {
        let s: String = raw.iter().filter(|&&c| (0x20..0x7f).contains(&c)).map(|&c| c as char).collect();
        let trimmed = s.trim().to_string();
        if trimmed.is_empty() { None } else { Some(trimmed) }
    } else {
        None
    }
}

fn read_sfnt_family_name(path: &Path) -> Option<String> {
    let mut f = File::open(path).ok()?;
    let mut hdr = [0u8; 16];
    f.read_exact(&mut hdr).ok()?;
    let sfnt_off: u64 = if &hdr[0..4] == b"ttcf" {
        u64::from(read_u32_be(&hdr, 12)?)
    } else {
        0
    };
    f.seek(SeekFrom::Start(sfnt_off)).ok()?;
    let mut sfnt = [0u8; 12];
    f.read_exact(&mut sfnt).ok()?;
    let num_tables = read_u16_be(&sfnt, 4)?.min(64) as usize;
    let mut dir = vec![0u8; num_tables * 16];
    f.read_exact(&mut dir).ok()?;

    let mut name_rec: Option<(u64, usize)> = None;
    for rec in dir.chunks_exact(16) {
        if &rec[0..4] == b"name" {
            let off = u64::from(read_u32_be(rec, 8)?);
            let len = (read_u32_be(rec, 12)? as usize).min(256 * 1024);
            name_rec = Some((off, len));
            break;
        }
    }
    let (off, len) = name_rec?;
    if len < 6 { return None; }
    f.seek(SeekFrom::Start(off)).ok()?;
    let mut buf = vec![0u8; len];
    f.read_exact(&mut buf).ok()?;

    let count = read_u16_be(&buf, 2)? as usize;
    let storage = read_u16_be(&buf, 4)? as usize;
    let mut best: Option<(u8, String)> = None;
    for i in 0..count {
        let base = 6 + i * 12;
        if base + 12 > buf.len() { break; }
        let plat = read_u16_be(&buf, base)?;
        let name_id = read_u16_be(&buf, base + 6)?;
        if name_id != 1 && name_id != 16 { continue; }
        let slen = read_u16_be(&buf, base + 8)? as usize;
        let soff = storage + read_u16_be(&buf, base + 10)? as usize;
        if soff + slen > buf.len() || slen == 0 { continue; }
        if let Some(decoded) = decode_name_bytes(&buf[soff..soff + slen], plat) {
            if decoded.starts_with('.') || decoded.starts_with("LastResort") { continue; }
            let score = match (name_id, plat) {
                (16, 3) => 4,
                (1, 3) => 3,
                (16, _) => 2,
                _ => 1,
            };
            if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
                best = Some((score, decoded));
            }
        }
    }
    best.map(|(_, name)| name)
}

fn collect_fonts_in_dir(dir: &Path, out: &mut BTreeSet<String>, depth: u8) {
    if depth > 2 || !dir.is_dir() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_fonts_in_dir(&p, out, depth + 1);
            continue;
        }
        let Some(ext) = p.extension().and_then(|e| e.to_str()).map(|s| s.to_ascii_lowercase()) else {
            continue;
        };
        if !matches!(ext.as_str(), "ttf" | "otf" | "ttc") {
            continue;
        }
        if let Some(family) = read_sfnt_family_name(&p) {
            out.insert(family);
            continue;
        }
        let Some(stem) = p.file_stem().and_then(|s| s.to_str()) else { continue };
        let clean = stem.split(['-', '_']).next().unwrap_or(stem).trim();
        if clean.len() >= 2 && !clean.starts_with('.') && !clean.starts_with("LastResort") {
            out.insert(clean.to_string());
        }
    }
}

fn scan_system_fonts() -> Vec<String> {
    let mut set = BTreeSet::new();
    let mut dirs: Vec<PathBuf> = Vec::new();
    #[cfg(target_os = "macos")]
    {
        dirs.push(PathBuf::from("/System/Library/Fonts"));
        dirs.push(PathBuf::from("/Library/Fonts"));
        if let Ok(home) = std::env::var("HOME") {
            dirs.push(PathBuf::from(home).join("Library/Fonts"));
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(win) = std::env::var("WINDIR") {
            dirs.push(PathBuf::from(win).join("Fonts"));
        } else {
            dirs.push(PathBuf::from(r"C:\Windows\Fonts"));
        }
        if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
            dirs.push(PathBuf::from(local_app).join(r"Microsoft\Windows\Fonts"));
        }
    }
    #[cfg(target_os = "linux")]
    {
        dirs.push(PathBuf::from("/usr/share/fonts"));
        if let Ok(home) = std::env::var("HOME") {
            dirs.push(PathBuf::from(home).join(".local/share/fonts"));
        }
    }
    for d in dirs {
        collect_fonts_in_dir(&d, &mut set, 0);
    }
    set.into_iter().take(180).collect()
}

#[tauri::command]
pub fn list_system_fonts() -> Vec<String> {
    FONT_CACHE.get_or_init(scan_system_fonts).clone()
}
