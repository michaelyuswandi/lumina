//! Apple Keynote (`.key`) slide importer via macOS Keynote AppleScript export.
//! Exports slides to high-quality JPEG images so they import natively as a Lumina Presentation Deck.

use std::path::{Path, PathBuf};

#[cfg(target_os = "macos")]
use std::process::Command;

/// Export a `.key` presentation into sorted JPEG slide image paths inside `out_dir`.
#[cfg(target_os = "macos")]
pub fn export_keynote_to_images(key_path: &Path, out_dir: &Path) -> Result<Vec<PathBuf>, String> {
    if !key_path.exists() {
        return Err(format!("Keynote file not found: {}", key_path.display()));
    }
    std::fs::create_dir_all(out_dir)
        .map_err(|e| format!("Failed creating Keynote export folder: {e}"))?;

    let script = r#"
on run argv
    set srcFile to POSIX file (item 1 of argv)
    set outDir to POSIX file (item 2 of argv)
    tell application "Keynote"
        set doc to open srcFile
        export doc to outDir as slide images with properties {image format:JPEG, compression factor:0.92}
        close doc saving no
    end tell
end run
"#;

    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .arg("--")
        .arg(key_path)
        .arg(out_dir)
        .output()
        .map_err(|e| format!("Failed running AppleScript for Keynote: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!(
            "Apple Keynote export failed (ensure Keynote.app is installed & Automation permission is allowed): {stderr}"
        ));
    }

    let mut images: Vec<PathBuf> = std::fs::read_dir(out_dir)
        .map_err(|e| format!("Failed reading Keynote export output: {e}"))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && matches!(
                    p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref(),
                    Some("jpg" | "jpeg" | "png")
                )
        })
        .collect();

    images.sort_by_key(|p| natural_slide_key(p));

    if images.is_empty() {
        return Err("Keynote exported no slide images".into());
    }
    Ok(images)
}

#[cfg(not(target_os = "macos"))]
pub fn export_keynote_to_images(_key_path: &Path, _out_dir: &Path) -> Result<Vec<PathBuf>, String> {
    Err("Apple Keynote (.key) import requires macOS with Keynote installed. Please export to PDF or PPTX instead.".into())
}

/// Extract numeric slide index from filenames like `deck.001.jpeg` or `Slide 12.jpg` for natural ordering.
fn natural_slide_key(path: &Path) -> (u32, String) {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_string();
    let num = name
        .rsplit(|c: char| !c.is_ascii_digit())
        .find(|s| !s.is_empty())
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(u32::MAX);
    (num, name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_keynote_slide_filenames_naturally() {
        let mut paths = vec![
            PathBuf::from("deck.10.jpeg"),
            PathBuf::from("deck.2.jpeg"),
            PathBuf::from("deck.1.jpeg"),
        ];
        paths.sort_by_key(|p| natural_slide_key(p));
        assert_eq!(paths[0], PathBuf::from("deck.1.jpeg"));
        assert_eq!(paths[1], PathBuf::from("deck.2.jpeg"));
        assert_eq!(paths[2], PathBuf::from("deck.10.jpeg"));
    }
}
