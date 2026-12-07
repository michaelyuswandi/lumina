use std::path::Path;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportSlideImage {
    pub name: String,
    pub base64_png: String,
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if clean.len() % 4 != 0 {
        return Err("Invalid base64 length".into());
    }
    let val = |c: u8| -> Result<u8, String> {
        match c {
            b'A'..=b'Z' => Ok(c - b'A'),
            b'a'..=b'z' => Ok(c - b'a' + 26),
            b'0'..=b'9' => Ok(c - b'0' + 52),
            b'+' => Ok(62),
            b'/' => Ok(63),
            _ => Err("Invalid base64 char".into()),
        }
    };
    let mut out = Vec::with_capacity((clean.len() / 4) * 3);
    for chunk in clean.chunks_exact(4) {
        let a = val(chunk[0])?;
        let b = val(chunk[1])?;
        out.push((a << 2) | (b >> 4));
        if chunk[2] != b'=' {
            let c = val(chunk[2])?;
            out.push((b << 4) | (c >> 2));
            if chunk[3] != b'=' {
                let d = val(chunk[3])?;
                out.push((c << 6) | d);
            }
        }
    }
    Ok(out)
}

#[tauri::command]
pub fn save_exported_slide_images(
    folder_path: String,
    slides: Vec<ExportSlideImage>,
) -> Result<usize, String> {
    let dir = Path::new(&folder_path);
    if !dir.exists() {
        std::fs::create_dir_all(dir).map_err(|e| format!("Failed creating export folder: {e}"))?;
    }
    let mut saved = 0usize;
    for sl in slides {
        let safe_name: String = sl
            .name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '_' })
            .collect();
        let bytes = decode_base64(&sl.base64_png)?;
        std::fs::write(dir.join(safe_name), bytes)
            .map_err(|e| format!("Failed writing slide PNG: {e}"))?;
        saved += 1;
    }
    Ok(saved)
}

#[tauri::command]
pub fn save_exported_pdf(file_path: String, base64_pdf: String) -> Result<String, String> {
    let bytes = decode_base64(&base64_pdf)?;
    let path = Path::new(&file_path);
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Failed creating folder: {e}"))?;
        }
    }
    std::fs::write(path, bytes).map_err(|e| format!("Failed writing PDF: {e}"))?;
    Ok(file_path)
}
