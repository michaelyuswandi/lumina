use std::fs;

use crate::db::Database;
use crate::state::bundle_zip::ZipWriter;
use crate::state::models::{
    ElementAnimKind, ElementKind, ElementMotion, PresentationItem, Slide, SlideElement,
    TransitionConfig, TransitionSpec,
};
use crate::state::transition_models::{MotionTransitionKind, TransitionDirection};
use crate::state::AppState;

fn make_deck_with_steps() -> PresentationItem {
    let el0 = SlideElement {
        id: "e0".into(),
        kind: ElementKind::Text,
        text: "Title".into(),
        motion: ElementMotion { entrance: ElementAnimKind::FadeIn, duration_ms: 300, delay_ms: 0, reveal_step: 0, ..Default::default() },
        ..Default::default()
    };
    let el1 = SlideElement {
        id: "e1".into(),
        kind: ElementKind::Text,
        text: "Point 1".into(),
        motion: ElementMotion { entrance: ElementAnimKind::RiseUp, duration_ms: 300, delay_ms: 0, reveal_step: 1, ..Default::default() },
        ..Default::default()
    };
    let el2 = SlideElement {
        id: "e2".into(),
        kind: ElementKind::Text,
        text: "Point 2".into(),
        motion: ElementMotion { entrance: ElementAnimKind::RiseUp, duration_ms: 300, delay_ms: 0, reveal_step: 2, ..Default::default() },
        ..Default::default()
    };
    PresentationItem {
        id: "pres-steps".into(),
        title: "Sermon Points".into(),
        kind: "presentation".into(),
        slides: vec![
            Slide { id: "s1".into(), label: "S1".into(), elements: vec![el0, el1, el2], ..Default::default() },
            Slide { id: "s2".into(), label: "S2".into(), lines: "Closing".into(), ..Default::default() },
        ],
        ..Default::default()
    }
}

#[test]
fn legacy_slide_and_item_deserialize_with_defaults() {
    let slide_json = r#"{"id":"s1","label":"V1","lines":"Hello","backgroundMediaId":null,"styleOverride":null}"#;
    let slide: Slide = serde_json::from_str(slide_json).unwrap();
    assert_eq!(slide.send_to_stream, None);
    assert!(slide.elements.is_empty());

    let item_json = r#"{"id":"i1","title":"Song","kind":"song","author":"A","backgroundPreset":"p","backgroundMediaId":null,"clipMediaId":null,"slides":[]}"#;
    let item: PresentationItem = serde_json::from_str(item_json).unwrap();
    assert!(item.send_to_stream);
    assert!(!item.loop_enabled);
    assert_eq!(item.loop_interval_sec, 8);
}

#[test]
fn reveal_steps_advance_and_retreat_across_slides() {
    let state = AppState::default();
    let deck = make_deck_with_steps();
    let snap = state.upsert_presentation_deck(deck, false, true).unwrap();
    assert_eq!(snap.live.slide_index, 0);
    assert_eq!(snap.live.reveal_step, 0);

    let s1 = state.step_live_wrapped(1, false).unwrap();
    assert_eq!((s1.live.slide_index, s1.live.reveal_step), (0, 1));

    let s2 = state.step_live_wrapped(1, false).unwrap();
    assert_eq!((s2.live.slide_index, s2.live.reveal_step), (0, 2));

    let s3 = state.step_live_wrapped(1, false).unwrap();
    assert_eq!((s3.live.slide_index, s3.live.reveal_step), (1, 0));

    let back = state.step_live_wrapped(-1, false).unwrap();
    assert_eq!((back.live.slide_index, back.live.reveal_step), (0, 2));
}

#[test]
fn deck_stream_loop_transitions_and_db_roundtrip() {
    let dir = std::env::temp_dir().join(format!("sli-pres-db-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let db = Database::open(&dir.join("test.db")).unwrap();
    let state = AppState::new_with_media_dir(Some(db), Some(dir.join("media")));

    let snap = state.upsert_presentation_deck(make_deck_with_steps(), true, false).unwrap();
    assert!(snap.library.iter().any(|i| i.id == "pres-steps"));

    let tx = TransitionSpec { kind: MotionTransitionKind::Wipe, duration_ms: 650, direction: TransitionDirection::Right };
    state.update_deck_settings("pres-steps".into(), Some(false), Some(true), Some(12), Some(Some(tx.clone()))).unwrap();
    state.toggle_slide_stream("pres-steps".into(), 0, Some(true)).unwrap();
    state.set_slide_transitions("pres-steps".into(), 0, Some(Some(tx.clone())), Some(None)).unwrap();

    let mut cfg = TransitionConfig::default();
    cfg.presentations = tx.clone();
    state.update_transitions_config(cfg).unwrap();

    let db2 = Database::open(&dir.join("test.db")).unwrap();
    let state2 = AppState::new_with_media_dir(Some(db2), Some(dir.join("media")));
    let loaded = state2.snapshot().unwrap();
    let item = loaded.library.iter().find(|i| i.id == "pres-steps").unwrap();
    assert!(!item.send_to_stream);
    assert!(item.loop_enabled);
    assert_eq!(item.loop_interval_sec, 12);
    assert_eq!(item.transition, Some(tx.clone()));
    assert_eq!(item.slides[0].send_to_stream, Some(true));
    assert_eq!(item.slides[0].transition_in, Some(tx.clone()));
    assert_eq!(loaded.transitions.presentations, tx);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn import_pptx_parses_slides_and_embedded_image() {
    let dir = std::env::temp_dir().join(format!("sli-pptx-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let pptx_path = dir.join("SundayWelcome.pptx");

    let slide1 = br#"<p:sld xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:t>Welcome Home</a:t></a:r></a:p></p:txBody></p:sp><p:sp><p:txBody><a:p><a:r><a:t>Service starts at 09:00</a:t></a:r></a:p></p:txBody></p:sp><p:pic><p:blipFill><a:blip r:embed="rId2"/></p:blipFill></p:pic></p:spTree></p:cSld></p:sld>"#;
    let rels1 = br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId2" Target="../media/banner.png"/></Relationships>"#;
    let png_stub = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";

    let mut zw = ZipWriter::create(&pptx_path).unwrap();
    zw.add_deflated_bytes("ppt/slides/slide1.xml", slide1).unwrap();
    zw.add_deflated_bytes("ppt/slides/_rels/slide1.xml.rels", rels1).unwrap();
    zw.add_deflated_bytes("ppt/media/banner.png", png_stub).unwrap();
    zw.finish().unwrap();

    let state = AppState::new_with_media_dir(None, Some(dir.join("media")));
    let snap = state.import_pptx_deck(pptx_path.to_string_lossy().to_string(), true).unwrap();
    assert!(snap.media.is_empty());
    let deck = snap.library.iter().find(|i| i.title == "SundayWelcome").unwrap();
    assert_eq!(deck.slides.len(), 1);
    assert_eq!(deck.slides[0].elements.len(), 3);
    assert_eq!(deck.slides[0].elements[0].text, "Welcome Home");
    assert_eq!(deck.slides[0].elements[1].text, "Service starts at 09:00");
    assert_eq!(deck.slides[0].elements[2].kind, ElementKind::Image);
    let media_ref = deck.slides[0].elements[2].media_id.as_ref().unwrap();
    assert!(media_ref.starts_with("deck/"));
    let resp = crate::media::build_media_response(&state, &format!("asset/{media_ref}"), None);
    assert_eq!(resp.status(), 200);
    assert_eq!(resp.body(), png_stub);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn deck_media_import_skips_library_and_cleans_on_delete() {
    let dir = std::env::temp_dir().join(format!("sli-deck-media-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let img_path = dir.join("slide_bg.png");
    let png_stub = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";
    fs::write(&img_path, png_stub).unwrap();

    let state = AppState::new_with_media_dir(None, Some(dir.join("media")));
    let snap = state.import_deck_media_files(vec![img_path.to_string_lossy().to_string()], true).unwrap();
    assert!(snap.media.is_empty());
    let deck = snap.library.iter().find(|i| i.title == "slide_bg").unwrap();
    let deck_id = deck.id.clone();
    let media_ref = deck.slides[0].background_media_id.clone().unwrap();
    assert!(media_ref.starts_with(&format!("deck/{deck_id}/")));
    assert_eq!(crate::media::build_media_response(&state, &format!("asset/{media_ref}"), None).status(), 200);

    let after_del = state.delete_song(deck_id.clone()).unwrap();
    assert!(after_del.media.is_empty());
    assert!(state.deck_media_file(media_ref.strip_prefix("deck/").unwrap()).is_none());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn slide_background_preset_persists_roundtrip() {
    let dir = std::env::temp_dir().join(format!("sli-slide-preset-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let db = Database::open(&dir.join("test.db")).unwrap();
    let state = AppState::new_with_media_dir(Some(db), Some(dir.join("media")));

    let mut deck = make_deck_with_steps();
    deck.slides[0].background_preset = Some("shader:rays".into());
    deck.slides[1].background_preset = Some("obsidian-gold".into());
    state.upsert_presentation_deck(deck, false, false).unwrap();

    let db2 = Database::open(&dir.join("test.db")).unwrap();
    let state2 = AppState::new_with_media_dir(Some(db2), Some(dir.join("media")));
    let loaded = state2.snapshot().unwrap();
    let item = loaded.library.iter().find(|i| i.id == "pres-steps").unwrap();
    assert_eq!(item.slides[0].background_preset.as_deref(), Some("shader:rays"));
    assert_eq!(item.slides[1].background_preset.as_deref(), Some("obsidian-gold"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn disabled_slides_are_skipped_during_live_navigation() {
    let state = AppState::default();
    let mut deck = make_deck_with_steps();
    deck.slides.push(Slide { id: "s3".into(), label: "S3".into(), lines: "End".into(), ..Default::default() });
    deck.slides[1].disabled = true;
    state.upsert_presentation_deck(deck, false, true).unwrap();

    // Advance past s1 reveal steps -> should skip disabled s2 and land on s3 (index 2)
    state.step_live_wrapped(1, false).unwrap();
    state.step_live_wrapped(1, false).unwrap();
    let jumped = state.step_live_wrapped(1, false).unwrap();
    assert_eq!(jumped.live.slide_index, 2);

    // Step backward -> should skip disabled s2 and return to s1 (index 0)
    let back = state.step_live_wrapped(-1, false).unwrap();
    assert_eq!(back.live.slide_index, 0);
}

#[test]
fn legacy_template_json_deserializes_with_flat_defaults() {
    use super::theme_models::{PresentationTemplate, SlideTransitionType, TextFinishStyle, TextRenderMode};
    let old = r##"{
        "id": "tpl-old",
        "name": "Legacy",
        "fontFamily": "system",
        "fontSizePx": 56,
        "fontWeight": 700,
        "uppercase": false,
        "lineHeight": 1.28,
        "textAlign": "center",
        "outlinePx": 0.0,
        "shadowStrength": 0.85,
        "scrimOpacity": 0.42,
        "safeMarginPct": 6,
        "lowerThirdBg": false,
        "backgroundMediaId": null,
        "backgroundPreset": "slate-amber"
    }"##;
    let parsed: PresentationTemplate = serde_json::from_str(old).unwrap();
    assert_eq!(parsed.render_mode, TextRenderMode::Flat);
    assert_eq!(parsed.transition_type, SlideTransitionType::Fade);
    assert_eq!(parsed.text_finish, TextFinishStyle::Solid);
    assert_eq!(parsed.blend_mode, "normal");
}
