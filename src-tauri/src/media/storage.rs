use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::state::models::MediaKind;

const FNV_OFFSET: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;

pub fn detect_media_kind(path: &Path) -> MediaKind {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "mp4" | "m4v" | "mov" | "webm" | "mkv" | "avi" | "wmv" | "ts" | "m2ts" => MediaKind::ClipVideo,
        "mp3" | "wav" | "m4a" | "aac" | "ogg" | "flac" => MediaKind::Audio,
        _ => MediaKind::BgImage,
    }
}

pub fn hash_and_size(path: &Path) -> Result<(String, u64), String> {
    let mut file = File::open(path).map_err(|e| format!("Cannot read media file: {e}"))?;
    let size = file.metadata().map(|m| m.len()).unwrap_or(0);
    let mut h1 = FNV_OFFSET;
    let mut h2 = FNV_OFFSET ^ 0x9e3779b97f4a7c15;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        for &b in &buf[..n] {
            h1 ^= u64::from(b);
            h1 = h1.wrapping_mul(FNV_PRIME);
            h2 = h2.rotate_left(7) ^ u64::from(b).wrapping_mul(0x517cc1b727220a95);
        }
    }
    Ok((format!("{h1:016x}{:08x}", (h2 & 0xffff_ffff) as u32), size))
}

fn sanitize_stem(path: &Path) -> String {
    let raw = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("media");
    let cleaned: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let trimmed = cleaned.trim_matches('-');
    let slice: String = trimmed.chars().take(40).collect();
    if slice.is_empty() {
        "media".into()
    } else {
        slice
    }
}

fn find_dedup_match(dir: &Path, prefix: &str, size: u64) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name.starts_with(prefix) && entry.metadata().map(|m| m.len() == size).unwrap_or(false) {
            return Some(p);
        }
    }
    None
}

pub const LARGE_VIDEO_LINK_THRESHOLD_BYTES: u64 = 150 * 1024 * 1024;

pub fn store_media_file(
    src: &Path,
    media_dir: Option<&Path>,
    copy_to_dir: bool,
) -> Result<(String, bool, Option<String>), String> {
    store_media_file_with_limit(src, media_dir, copy_to_dir, None)
}

pub fn store_media_file_with_limit(
    src: &Path,
    media_dir: Option<&Path>,
    copy_to_dir: bool,
    max_copy_bytes: Option<u64>,
) -> Result<(String, bool, Option<String>), String> {
    if !copy_to_dir {
        return Ok((src.to_string_lossy().to_string(), false, None));
    }
    let Some(dir) = media_dir else {
        return Ok((src.to_string_lossy().to_string(), false, None));
    };
    if src.starts_with(dir) {
        return Ok((src.to_string_lossy().to_string(), true, None));
    }
    if let Some(limit) = max_copy_bytes {
        if let Ok(meta) = fs::metadata(src) {
            if meta.len() > limit {
                return Ok((src.to_string_lossy().to_string(), false, None));
            }
        }
    }
    fs::create_dir_all(dir).map_err(|e| format!("Failed to create media dir: {e}"))?;
    let (hash, size) = hash_and_size(src)?;
    let prefix = format!("{}_", &hash[..16]);

    if let Some(existing) = find_dedup_match(dir, &prefix, size) {
        return Ok((existing.to_string_lossy().to_string(), true, Some(hash)));
    }

    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .filter(|e| !e.is_empty());
    let stem = sanitize_stem(src);
    let filename = match ext {
        Some(ext) => format!("{prefix}{stem}.{ext}"),
        None => format!("{prefix}{stem}"),
    };
    let dest = dir.join(filename);
    fs::copy(src, &dest).map_err(|e| format!("Failed copying media into Lumina folder: {e}"))?;
    Ok((dest.to_string_lossy().to_string(), true, Some(hash)))
}

pub fn remove_managed_file_if_unused(path: &str, media_dir: Option<&Path>) {
    let Some(dir) = media_dir else {
        return;
    };
    let target = Path::new(path);
    if target.starts_with(dir) && target.is_file() {
        let _ = fs::remove_file(target);
    }
}

pub fn compute_unique_file_bytes<'a, I>(paths: I) -> u64
where
    I: IntoIterator<Item = &'a str>,
{
    let mut seen = HashSet::new();
    let mut total = 0u64;
    for p in paths {
        if !seen.insert(p) {
            continue;
        }
        if let Ok(meta) = fs::metadata(p) {
            if meta.is_file() {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

pub fn thumbnail_path(thumbs_dir: &Path, media_id: &str) -> PathBuf {
    let safe_id: String = media_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    thumbs_dir.join(format!("{safe_id}.jpg"))
}

pub fn save_thumbnail_jpeg(thumbs_dir: Option<&Path>, media_id: &str, bytes: &[u8]) -> Result<(), String> {
    let Some(dir) = thumbs_dir else {
        return Ok(());
    };
    fs::create_dir_all(dir).map_err(|e| format!("Failed creating thumbnail dir: {e}"))?;
    let dest = thumbnail_path(dir, media_id);
    fs::write(dest, bytes).map_err(|e| format!("Failed saving thumbnail: {e}"))
}

pub fn remove_thumbnail(thumbs_dir: Option<&Path>, media_id: &str) {
    let Some(dir) = thumbs_dir else {
        return;
    };
    let target = thumbnail_path(dir, media_id);
    if target.is_file() {
        let _ = fs::remove_file(target);
    }
}
