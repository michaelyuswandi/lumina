use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static FONT_CACHE: OnceLock<Vec<String>> = OnceLock::new();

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
        let Some(stem) = p.file_stem().and_then(|s| s.to_str()) else { continue };
        let clean = stem
            .split('-')
            .next()
            .unwrap_or(stem)
            .split('_')
            .next()
            .unwrap_or(stem)
            .trim();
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
            dirs.push(PathBuf::from("C:\\Windows\\Fonts"));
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
