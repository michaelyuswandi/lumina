use std::path::Path;

use crate::import::ew_db::read_easyworship_folder;
use crate::import::ew_rtf::parse_ew_rtf;

use super::models::{
    HorizontalAlign, ImportConflictMode, OutputPlacement, OverrideMode, PresentationTemplate,
    SlideTheme, SongStyleOverride, TextAlignMode,
};
use super::projection::AppState;
use super::song_parser::parse_lyrics_to_slides;

#[test]
fn preview_does_not_interrupt_live_output() {
    let state = AppState::default();
    let initial = state.snapshot().unwrap();
    let live_id = initial.live.item.as_ref().unwrap().id.clone();

    let after_preview = state
        .select_preview_item("song-goodness-of-god".into(), 1)
        .unwrap();

    assert_eq!(after_preview.preview_item_id.as_deref(), Some("song-goodness-of-god"));
    assert_eq!(after_preview.preview_slide_index, 1);
    assert_eq!(after_preview.live.item.as_ref().unwrap().id, live_id);
    assert_eq!(after_preview.live.slide_index, 0);
}

#[test]
fn go_live_and_step_slides_clamp_safely() {
    let state = AppState::default();
    let snap = state
        .go_live(Some("song-sungai-sukacita".into()), Some(0))
        .unwrap();
    assert_eq!(snap.live.item.as_ref().unwrap().id, "song-sungai-sukacita");
    assert_eq!(snap.live.slide_index, 0);
    assert_eq!(snap.override_mode, OverrideMode::Live);

    let next = state.step_live(1).unwrap();
    assert_eq!(next.live.slide_index, 1);

    let clamped_high = state.step_live(10).unwrap();
    assert_eq!(clamped_high.live.slide_index, 1);

    let clamped_low = state.step_live(-10).unwrap();
    assert_eq!(clamped_low.live.slide_index, 0);
}

#[test]
fn override_modes_and_schedule_mutations_work() {
    let state = AppState::default();
    let cleared = state.set_override(OverrideMode::ClearText).unwrap();
    assert_eq!(cleared.override_mode, OverrideMode::ClearText);

    let black = state.set_override(OverrideMode::Blackout).unwrap();
    assert_eq!(black.override_mode, OverrideMode::Blackout);

    let added = state.add_to_schedule("song-besar-setiamu".into()).unwrap();
    let added_entry = added.schedule.last().unwrap().entry_id.clone();
    assert_eq!(added.schedule.len(), 5);

    let moved = state.move_schedule_item(added_entry.clone(), -1).unwrap();
    assert_eq!(moved.schedule[3].entry_id, added_entry);

    let removed = state.remove_from_schedule(added_entry).unwrap();
    assert_eq!(removed.schedule.len(), 4);
}

#[test]
fn templates_live_safe_song_edit_and_crud_work() {
    let state = AppState::default();
    let snap = state.set_output_placement(OutputPlacement::Windowed).unwrap();
    assert_eq!(snap.output_placement, OutputPlacement::Windowed);
    assert_eq!(snap.templates.len(), 6);
    assert_eq!(
        snap.templates[0].render_mode,
        super::theme_models::TextRenderMode::Flat
    );

    // Create custom template and set it active
    let custom = PresentationTemplate {
        id: "".into(),
        name: "Youth Glow".into(),
        font_family: "geometric".into(),
        font_size_px: 62,
        font_weight: 800,
        text_color: "#fef08a".into(),
        uppercase: true,
        line_height: 1.25,
        horizontal_align: HorizontalAlign::Center,
        text_align: TextAlignMode::Center,
        outline_px: 1.5,
        outline_color: "#000000".into(),
        shadow_strength: 0.95,
        scrim_opacity: 0.5,
        safe_margin_pct: 8,
        lower_third_bg: false,
        background_media_id: None,
        background_preset: "deep-ocean".into(),
        render_mode: super::theme_models::TextRenderMode::Kinetic,
        transition_type: super::theme_models::SlideTransitionType::BlurRise,
        text_finish: super::theme_models::TextFinishStyle::Glow,
        glow_strength: 1.8,
        depth_3d_px: 30.0,
        perspective_tilt: 0.4,
        particle_amount: -0.2,
        video_reactive: true,
        blend_mode: "invalid-blend".into(),
        transition_ms: 2500,
        line_stagger_ms: 500,
    };
    let with_tpl = state.upsert_template(custom).unwrap();
    let new_tpl = with_tpl.templates.last().unwrap().clone();
    assert_eq!(new_tpl.glow_strength, 1.0);
    assert_eq!(new_tpl.depth_3d_px, 24.0);
    assert_eq!(new_tpl.particle_amount, 0.0);
    assert_eq!(new_tpl.blend_mode, "normal");
    assert_eq!(new_tpl.transition_ms, 1200);
    assert_eq!(new_tpl.line_stagger_ms, 150);
    let new_tpl_id = new_tpl.id;
    let active_snap = state.set_active_template(new_tpl_id.clone()).unwrap();
    assert_eq!(active_snap.active_template_id, new_tpl_id);
    assert_eq!(active_snap.theme.font_size_px, 62);

    // Live-safe edit: editing currently live song with apply_to_live=false must NOT change live frozen text
    let live_before = state
        .go_live(Some("song-besar-setiamu".into()), Some(0))
        .unwrap();
    let original_line = live_before.live.item.as_ref().unwrap().slides[0].lines.clone();

    let after_bg_edit = state
        .upsert_song_full(
            Some("song-besar-setiamu".into()),
            "Besar Setia-Mu".into(),
            "Thomas".into(),
            "[V1]\nEdited Safely".into(),
            None,
            Some(new_tpl_id.clone()),
            Some(SongStyleOverride {
                text_color: Some("#a7f3d0".into()),
                ..Default::default()
            }),
            None,
            None,
            false,
        )
        .unwrap();
    assert_eq!(
        after_bg_edit.live.item.as_ref().unwrap().slides[0].lines,
        original_line
    );

    // Explicit Push Live updates live projection immediately
    let after_push = state
        .upsert_song_full(
            Some("song-besar-setiamu".into()),
            "Besar Setia-Mu".into(),
            "Thomas".into(),
            "[V1]\nPushed Live Now".into(),
            None,
            Some(new_tpl_id.clone()),
            None,
            None,
            None,
            true,
        )
        .unwrap();
    assert_eq!(
        after_push.live.item.as_ref().unwrap().slides[0].lines,
        "Pushed Live Now"
    );

    let dup_snap = state.duplicate_song("song-besar-setiamu".into()).unwrap();
    assert!(dup_snap.library[0].title.contains("(Copy)"));

    let after_del_tpl = state.delete_template(new_tpl_id).unwrap();
    assert_eq!(after_del_tpl.templates.len(), 6);

    // Verify section tags never leak into slide text even with blank lines or bare headers
    let parsed = parse_lyrics_to_slides("[Verse 1]\n\nLine A\n\nChorus\nLine B\n\nReff:\nLine C");
    assert_eq!(parsed.len(), 3);
    assert_eq!(parsed[0].label, "V1");
    assert_eq!(parsed[0].lines, "Line A");
    assert_eq!(parsed[1].label, "C");
    assert_eq!(parsed[1].lines, "Line B");
    assert_eq!(parsed[2].label, "C");
    assert_eq!(parsed[2].lines, "Line C");

    let themed = state
        .update_theme(SlideTheme {
            font_size_px: 50,
            scrim_opacity: 0.4,
            shadow_strength: 0.8,
            text_align: TextAlignMode::Center,
            font_family: "system".into(),
            transition_ms: 200,
            safe_margin_pct: 6,
            ..SlideTheme::default()
        })
        .unwrap();
    assert_eq!(themed.theme.font_size_px, 50);
}

#[test]
fn easyworship_scan_and_conflict_modes_work() {
    let ew_native = r#"{\rtf1\ansi\deff0\sdeasyworship2{\fonttbl{\f0 Tahoma;}}{\pard\qc\sdfsauto Line One\par}{\pard\sdslidemarker\qc\par}{\pard\sdparawysiwghidden\qc Chorus \par}{\pard\qc\sdfsauto Reff One\par}}"#;
    let slides = parse_ew_rtf(ew_native);
    assert_eq!(slides.len(), 2);

    let data1 = Path::new("../Data-1");
    if data1.exists() {
        let imported = read_easyworship_folder(data1).unwrap();
        assert!(imported.len() >= 1700);
        let state = AppState::default();
        let report = state.scan_ew_folder("../Data-1").unwrap();
        assert_eq!(report.total_found, imported.len());
        let first_pass = state
            .import_ew_with_mode("../Data-1", ImportConflictMode::SkipExisting)
            .unwrap();
        assert_eq!(first_pass.added, report.new_count);
    }
}

#[test]
fn bible_fts_reference_and_projection_work() {
    let tmp = std::env::temp_dir().join(format!("lumina-bible-test-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&tmp);
    let db = crate::db::Database::open(&tmp).unwrap();
    let state = AppState::new(Some(db));

    let status = state.bible_status().unwrap();
    assert!(status.total_verses >= 31000);
    assert!(status.versions.contains(&"TB".to_string()));

    let books = state.list_bible_books(Some("TB".into())).unwrap();
    assert_eq!(books.len(), 66);

    let by_ref = state.search_bible("Yoh 3:16".into(), Some("TB".into()), None, None, None, None).unwrap();
    assert_eq!(by_ref.len(), 1);
    assert_eq!(by_ref[0].book, "Yohanes");
    assert_eq!(by_ref[0].verse, 16);

    let by_range = state.search_bible("yohan 3 3-7".into(), Some("TB".into()), None, None, None, None).unwrap();
    assert_eq!(by_range.len(), 5);
    assert_eq!(by_range[0].verse, 3);
    assert_eq!(by_range[4].verse, 7);

    let by_pick = state.search_bible("".into(), Some("TB".into()), Some("Yohanes".into()), Some(3), Some(3), Some(7)).unwrap();
    assert_eq!(by_pick.len(), 5);

    let by_kw = state.search_bible("gembalaku takkan kekurangan".into(), None, None, None, None, None).unwrap();
    assert!(!by_kw.is_empty());
    assert!(by_kw.iter().any(|v| v.book == "Mazmur" && v.chapter == 23));

    let sch_snap = state.project_bible_verses(by_range, "schedule".into(), Some(0)).unwrap();
    let sch_first = &sch_snap.schedule[0];
    let sch_item = sch_snap.library.iter().find(|i| i.id == sch_first.item_id).unwrap();
    assert_eq!(sch_item.title, "Yohanes 3:3-7 (TB)");
    assert_eq!(sch_item.slides.len(), 5);
    assert_eq!(sch_item.slides[0].label, "3:3");
    assert_eq!(sch_item.slides[4].label, "3:7");

    let live_snap = state.project_bible_verses(by_ref, "live".into(), None).unwrap();
    let live_item = live_snap.live.item.unwrap();
    assert_eq!(live_item.kind, "scripture");
    assert!(live_item.slides[0].lines.contains("Yohanes 3:16 (TB)"));

    // Test favorites, groups, and schedule reorder
    let fav_snap = state.toggle_favorite("song-goodness-of-god".into()).unwrap();
    assert!(!fav_snap.library.iter().find(|i| i.id == "song-goodness-of-god").unwrap().is_favorite);
    let grp_snap = state.create_collection("Natal".into()).unwrap();
    assert!(grp_snap.collections.contains(&"Natal".to_string()));
    let assigned = state.set_item_collections("song-goodness-of-god".into(), vec!["Natal".into()]).unwrap();
    assert_eq!(assigned.library.iter().find(|i| i.id == "song-goodness-of-god").unwrap().collections, vec!["Natal".to_string()]);

    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn verse3_returns_to_verse1_and_syncs_preview() {
    let state = AppState::default();
    let s3 = state.go_live_live(Some("song-besar-setiamu".into()), Some(2)).unwrap();
    assert_eq!((s3.live.slide_index, s3.preview_slide_index), (2, 2));

    let s2 = state.step_live_wrapped_live(-1, false).unwrap();
    assert_eq!((s2.live.slide_index, s2.preview_slide_index), (1, 1));

    let s1 = state.step_live_wrapped_live(-1, false).unwrap();
    assert_eq!((s1.live.slide_index, s1.preview_slide_index), (0, 0));

    let back_to_3 = state.go_live_live(Some("song-besar-setiamu".into()), Some(2)).unwrap();
    assert_eq!(back_to_3.live.slide_index, 2);
    let jump_v = state.jump_live_section_live("V").unwrap();
    assert_eq!((jump_v.live.slide_index, jump_v.preview_slide_index), (0, 0));
}
