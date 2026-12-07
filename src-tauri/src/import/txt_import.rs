use std::path::Path;

use crate::state::models::PresentationItem;
use crate::state::song_parser::parse_lyrics_to_slides;

/// Parse one or more plain-text songs (separated by `---` lines if batched).
pub fn parse_txt_files(paths: &[String]) -> Result<Vec<PresentationItem>, String> {
    let mut items = Vec::new();
    for raw_path in paths {
        let p = Path::new(raw_path);
        let raw_content = std::fs::read_to_string(p)
            .map_err(|e| format!("Failed reading {}: {e}", p.display()))?;
        let content = raw_content.replace("\r\n", "\n").replace('\r', "\n");
        let file_stem = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .trim()
            .to_string();

        let chunks: Vec<&str> = content
            .split("\n---\n")
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .collect();

        if chunks.len() <= 1 {
            let (title, body) = split_title_and_body(&content, &file_stem);
            items.push(make_txt_item(&title, &body, items.len() + 1));
        } else {
            for (idx, chunk) in chunks.iter().enumerate() {
                let fallback = format!("{file_stem} ({})", idx + 1);
                let (title, body) = split_title_and_body(chunk, &fallback);
                items.push(make_txt_item(&title, &body, items.len() + 1));
            }
        }
    }
    Ok(items)
}

fn split_title_and_body(raw: &str, fallback_title: &str) -> (String, String) {
    let norm = raw.replace("\r\n", "\n");
    let mut lines = norm.lines();
    let first = lines.next().unwrap_or("").trim();
    if let Some(title) = first.strip_prefix("# ") {
        let rest: Vec<&str> = lines.collect();
        return (title.trim().to_string(), rest.join("\n").trim().to_string());
    }
    if let Some(title) = first.strip_prefix("Title:") {
        let rest: Vec<&str> = lines.collect();
        return (title.trim().to_string(), rest.join("\n").trim().to_string());
    }
    (fallback_title.to_string(), norm.trim().to_string())
}

fn make_txt_item(title: &str, body: &str, seq: usize) -> PresentationItem {
    let slug: String = title
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .take(36)
        .collect();
    PresentationItem {
        id: format!("txt-{slug}-{seq}"),
        title: title.to_string(),
        kind: "song".into(),
        author: "Text Import".into(),
        background_preset: "slate-amber".into(),
        slides: parse_lyrics_to_slides(body),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_crlf_batched_txt_songs() {
        let tmp = std::env::temp_dir().join(format!("sli-txt-crlf-{}.txt", std::process::id()));
        std::fs::write(&tmp, "# Lagu Satu\r\n[Verse 1]\r\nBaris 1\r\n---\r\n# Lagu Dua\r\n[Chorus]\r\nBaris 2\r\n").unwrap();
        let items = parse_txt_files(&[tmp.to_string_lossy().to_string()]).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].title, "Lagu Satu");
        assert_eq!(items[1].title, "Lagu Dua");
        let _ = std::fs::remove_file(&tmp);
    }
}
