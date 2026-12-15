use std::path::{Path, PathBuf};

use crate::import::keynote::export_keynote_to_images;
use crate::import::pptx::parse_pptx_file;
use crate::media::storage::detect_media_kind;

use super::ephemeral_ops::{ephemeral_file_path, remove_ephemeral_dir};
use super::models::{
    ElementAnimKind, ElementKind, ElementMotion, HorizontalAlign, MediaKind, PresentationItem,
    ProjectionSnapshot, Slide, SlideElement, SlideVideoSettings,
};
use super::projection::AppState;
use super::theme_models::BgFitMode;

impl AppState {
    fn alloc_deck_dir(&self) -> Result<(String, PathBuf), String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        data.next_seq += 1;
        let deck_id = format!("pres-{}", data.next_seq);
        let base = self
            .deck_media_dir
            .as_deref()
            .ok_or_else(|| "Deck media directory unavailable".to_string())?;
        let dir = base.join(&deck_id);
        std::fs::create_dir_all(&dir).map_err(|e| format!("Failed creating deck media folder: {e}"))?;
        Ok((deck_id, dir))
    }

    pub fn save_pdf_deck_to_library(
        &self,
        temp_deck_id: String,
        title: String,
        slide_media_ids: Vec<String>,
        add_to_schedule: bool,
    ) -> Result<ProjectionSnapshot, String> {
        if slide_media_ids.is_empty() {
            self.cancel_ephemeral_deck(&temp_deck_id);
            return Err("PDF has no rendered slides".into());
        }
        let eph_base = self
            .ephemeral_dir
            .as_deref()
            .ok_or_else(|| "Ephemeral directory unavailable".to_string())?;
        let (deck_id, deck_dir) = self.alloc_deck_dir()?;

        let mut slides = Vec::new();
        for (i, mid) in slide_media_ids.iter().enumerate() {
            let sub = mid.strip_prefix("eph/").unwrap_or(mid);
            let Some(src) = ephemeral_file_path(eph_base, sub) else { continue };
            let fname = format!("s{:03}.jpg", i + 1);
            std::fs::copy(&src, deck_dir.join(&fname))
                .map_err(|e| format!("Failed saving PDF slide: {e}"))?;
            slides.push(Slide {
                id: format!("p-{}", i + 1),
                label: format!("S{}", i + 1),
                background_media_id: Some(format!("deck/{deck_id}/{fname}")),
                ..Default::default()
            });
        }
        remove_ephemeral_dir(Some(eph_base), &temp_deck_id);
        if slides.is_empty() {
            remove_ephemeral_dir(self.deck_media_dir.as_deref(), &deck_id);
            return Err("Failed saving rendered PDF slides".into());
        }
        let clean_title = if title.trim().is_empty() {
            format!("PDF Deck ({})", slides.len())
        } else {
            title.trim().to_string()
        };
        let item = PresentationItem {
            id: deck_id,
            title: clean_title,
            kind: "presentation".into(),
            author: "PDF Presentation".into(),
            background_preset: "obsidian-gold".into(),
            background_media_id: slides[0].background_media_id.clone(),
            slides,
            ..Default::default()
        };
        self.upsert_presentation_deck(item, add_to_schedule, false)
    }

    pub fn import_pptx_deck(
        &self,
        file_path: String,
        add_to_schedule: bool,
    ) -> Result<ProjectionSnapshot, String> {
        let parsed = parse_pptx_file(Path::new(&file_path))?;
        let (deck_id, deck_dir) = self.alloc_deck_dir()?;

        let mut slides = Vec::with_capacity(parsed.slides.len());
        for (s_idx, ps) in parsed.slides.into_iter().enumerate() {
            let mut elements = Vec::new();
            let mut bg_media_id: Option<String> = None;

            if let Some((fname, bytes)) = ps.bg_image {
                let ext = Path::new(&fname).extension().and_then(|e| e.to_str()).unwrap_or("png");
                let safe_name = format!("s{:03}_bg.{ext}", s_idx + 1);
                if std::fs::write(deck_dir.join(&safe_name), &bytes).is_ok() {
                    bg_media_id = Some(format!("deck/{deck_id}/{safe_name}"));
                }
            }

            for (el_idx, el) in ps.elements.into_iter().enumerate() {
                if el.kind == "image" {
                    let ext = Path::new(&el.image_name).extension().and_then(|e| e.to_str()).unwrap_or("png");
                    let safe_name = format!("s{:03}_i{:02}.{ext}", s_idx + 1, el_idx + 1);
                    if std::fs::write(deck_dir.join(&safe_name), &el.image_bytes).is_ok() {
                        elements.push(SlideElement {
                            id: format!("el-img-{s_idx}-{el_idx}"),
                            kind: ElementKind::Image,
                            x_pct: el.x_pct,
                            y_pct: el.y_pct,
                            w_pct: el.w_pct,
                            h_pct: el.h_pct,
                            z_index: (el_idx + 1) as i32,
                            media_id: Some(format!("deck/{deck_id}/{safe_name}")),
                            fit: BgFitMode::Contain,
                            motion: ElementMotion {
                                entrance: ElementAnimKind::FadeIn,
                                duration_ms: 420,
                                delay_ms: 80,
                                reveal_step: 0,
                                ..Default::default()
                            },
                            ..Default::default()
                        });
                    }
                } else {
                    let align = match el.align {
                        "center" => HorizontalAlign::Center,
                        "right" => HorizontalAlign::Right,
                        _ => HorizontalAlign::Left,
                    };
                    elements.push(SlideElement {
                        id: format!("el-txt-{s_idx}-{el_idx}"),
                        kind: ElementKind::Text,
                        x_pct: el.x_pct,
                        y_pct: el.y_pct,
                        w_pct: el.w_pct,
                        h_pct: el.h_pct,
                        z_index: (el_idx + 1) as i32,
                        text: el.text,
                        font_size_px: u32::from(el.font_size_px),
                        font_weight: u32::from(el.font_weight),
                        color: el.color,
                        align,
                        motion: ElementMotion {
                            entrance: if el_idx == 0 { ElementAnimKind::RiseUp } else { ElementAnimKind::FadeIn },
                            duration_ms: 380,
                            delay_ms: if el_idx == 0 { 0 } else { 80 },
                            reveal_step: 0,
                            ..Default::default()
                        },
                        ..Default::default()
                    });
                }
            }

            slides.push(Slide {
                id: format!("pptx-{}", s_idx + 1),
                label: format!("S{}", s_idx + 1),
                background_preset: ps.bg_color,
                background_media_id: bg_media_id,
                elements,
                ..Default::default()
            });
        }

        let item = PresentationItem {
            id: deck_id,
            title: parsed.title,
            kind: "presentation".into(),
            author: "PowerPoint Import".into(),
            background_preset: "deep-ocean".into(),
            background_media_id: slides.first().and_then(|s| s.background_media_id.clone()),
            slides,
            ..Default::default()
        };
        self.upsert_presentation_deck(item, add_to_schedule, false)
    }

    pub fn import_keynote_deck(
        &self,
        file_path: String,
        add_to_schedule: bool,
    ) -> Result<ProjectionSnapshot, String> {
        let src_path = Path::new(&file_path);
        let (deck_id, deck_dir) = self.alloc_deck_dir()?;
        let tmp_dir = std::env::temp_dir().join(format!("lumina-keynote-{}-{deck_id}", std::process::id()));
        let exported = export_keynote_to_images(src_path, &tmp_dir);
        let image_paths = match exported {
            Ok(paths) => paths,
            Err(e) => {
                let _ = std::fs::remove_dir_all(&tmp_dir);
                remove_ephemeral_dir(self.deck_media_dir.as_deref(), &deck_id);
                return Err(e);
            }
        };

        let mut slides = Vec::with_capacity(image_paths.len());
        for (i, img) in image_paths.iter().enumerate() {
            let ext = img.extension().and_then(|e| e.to_str()).unwrap_or("jpg").to_ascii_lowercase();
            let fname = format!("s{:03}.{ext}", i + 1);
            if std::fs::copy(img, deck_dir.join(&fname)).is_ok() {
                slides.push(Slide {
                    id: format!("key-{}", i + 1),
                    label: format!("S{}", i + 1),
                    background_media_id: Some(format!("deck/{deck_id}/{fname}")),
                    ..Default::default()
                });
            }
        }
        let _ = std::fs::remove_dir_all(&tmp_dir);

        if slides.is_empty() {
            remove_ephemeral_dir(self.deck_media_dir.as_deref(), &deck_id);
            return Err("Failed saving exported Keynote slides".into());
        }

        let title = src_path
            .file_stem()
            .and_then(|s| s.to_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("Keynote Presentation")
            .to_string();
        let item = PresentationItem {
            id: deck_id,
            title,
            kind: "presentation".into(),
            author: "Keynote Import".into(),
            background_preset: "obsidian-gold".into(),
            background_media_id: slides[0].background_media_id.clone(),
            slides,
            ..Default::default()
        };
        self.upsert_presentation_deck(item, add_to_schedule, false)
    }

    pub fn import_deck_media_files(
        &self,
        paths: Vec<String>,
        add_to_schedule: bool,
    ) -> Result<ProjectionSnapshot, String> {
        let valid: Vec<&Path> = paths.iter().map(Path::new).filter(|p| p.is_file()).collect();
        if valid.is_empty() {
            return Err("No valid media files selected".into());
        }
        let (deck_id, deck_dir) = self.alloc_deck_dir()?;
        let mut slides = Vec::new();
        for (i, src) in valid.iter().enumerate() {
            let kind = detect_media_kind(src);
            if matches!(kind, MediaKind::Audio) {
                continue;
            }
            let is_vid = matches!(kind, MediaKind::ClipVideo | MediaKind::BgVideo);
            let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("jpg").to_ascii_lowercase();
            let fname = format!("s{:03}.{ext}", slides.len() + 1);
            std::fs::copy(src, deck_dir.join(&fname))
                .map_err(|e| format!("Failed copying deck media: {e}"))?;
            slides.push(Slide {
                id: format!("dm-{}", i + 1),
                label: format!("S{}", slides.len() + 1),
                background_media_id: Some(format!("deck/{deck_id}/{fname}")),
                video_settings: if is_vid { Some(SlideVideoSettings::default()) } else { None },
                ..Default::default()
            });
        }
        if slides.is_empty() {
            remove_ephemeral_dir(self.deck_media_dir.as_deref(), &deck_id);
            return Err("Select at least one image or video file".into());
        }
        let first_title = valid[0].file_stem().and_then(|s| s.to_str()).unwrap_or("Media Deck");
        let title = if slides.len() == 1 {
            first_title.to_string()
        } else {
            format!("{first_title} (+{})", slides.len() - 1)
        };
        let item = PresentationItem {
            id: deck_id,
            title,
            kind: "presentation".into(),
            author: "Presentation Deck".into(),
            background_preset: "obsidian-gold".into(),
            background_media_id: slides[0].background_media_id.clone(),
            slides,
            ..Default::default()
        };
        self.upsert_presentation_deck(item, add_to_schedule, false)
    }
}
