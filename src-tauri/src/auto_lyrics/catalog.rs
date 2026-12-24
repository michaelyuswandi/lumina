use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

use super::WhisperModelStatus;

pub struct ModelSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub filename: &'static str,
    pub size_mb: u32,
    pub min_bytes: u64,
    pub recommended: bool,
    pub description: &'static str,
    pub hardware_hint: &'static str,
    pub url: &'static str,
}

pub const MODEL_CATALOG: &[ModelSpec] = &[
    ModelSpec {
        id: "base-q5_1",
        name: "Whisper Base (Q5_1)",
        filename: "ggml-base-q5_1.bin",
        size_mb: 60,
        min_bytes: 45_000_000,
        recommended: false,
        description: "Paling ringan untuk PC gereja spek rendah / CPU lama.",
        hardware_hint: "CPU i3/i5 lama • RAM 4 GB",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base-q5_1.bin",
    },
    ModelSpec {
        id: "small-q5_1",
        name: "Whisper Small (Q5_1)",
        filename: "ggml-small-q5_1.bin",
        size_mb: 190,
        min_bytes: 160_000_000,
        recommended: true,
        description: "Keseimbangan terbaik untuk Bahasa Indonesia tanpa GPU khusus.",
        hardware_hint: "CPU i5/Ryzen 5 • RAM 8 GB",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin",
    },
    ModelSpec {
        id: "large-v3-turbo-q5_0",
        name: "Whisper Large-v3 Turbo (Q5_0)",
        filename: "ggml-large-v3-turbo-q5_0.bin",
        size_mb: 574,
        min_bytes: 500_000_000,
        recommended: false,
        description: "Akurasi tertinggi saat bernyanyi/vibrato. Butuh akselerasi GPU/Metal.",
        hardware_hint: "Mac Apple Silicon / PC GPU",
        url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin",
    },
];

pub fn find_model_spec(id: &str) -> Option<&'static ModelSpec> {
    MODEL_CATALOG.iter().find(|m| m.id == id)
}

pub fn ai_root_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let base = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Gagal menentukan folder data aplikasi: {e}"))?;
    Ok(base.join("ai"))
}

pub fn bin_dir(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(ai_root_dir(app)?.join("bin"))
}

pub fn models_dir(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(ai_root_dir(app)?.join("models"))
}

pub fn model_path(app: &AppHandle, model_id: &str) -> Result<PathBuf, String> {
    let spec = find_model_spec(model_id)
        .ok_or_else(|| format!("Model tidak dikenal: {model_id}"))?;
    Ok(models_dir(app)?.join(spec.filename))
}

pub fn list_model_statuses(app: &AppHandle) -> Vec<WhisperModelStatus> {
    let mdir = models_dir(app).ok();
    MODEL_CATALOG
        .iter()
        .map(|spec| {
            let file_size = mdir
                .as_ref()
                .and_then(|d| fs::metadata(d.join(spec.filename)).ok())
                .map(|m| m.len())
                .unwrap_or(0);
            let installed = file_size >= spec.min_bytes;
            WhisperModelStatus {
                id: spec.id.to_string(),
                name: spec.name.to_string(),
                filename: spec.filename.to_string(),
                size_mb: spec.size_mb,
                recommended: spec.recommended,
                description: spec.description.to_string(),
                hardware_hint: spec.hardware_hint.to_string(),
                installed,
                file_size_bytes: file_size,
            }
        })
        .collect()
}
