use super::models::{ObsBgMode, OutputPlacement, OutputScreen, ScreenRole, ScreenTransport};
use super::projection::AppState;

#[test]
fn screen_profiles_crud_persistence_and_legacy_sync_work() {
    let tmp = std::env::temp_dir().join(format!("lumina-screens-test-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&tmp);

    {
        let db = crate::db::Database::open(&tmp).unwrap();
        let state = AppState::new(Some(db));

        let snap = state.snapshot().unwrap();
        assert_eq!(snap.screens.len(), 4);
        assert!(snap.screens.iter().any(|s| s.id == "main" && s.role == ScreenRole::Main));
        assert!(snap.screens.iter().any(|s| s.id == "singer" && s.role == ScreenRole::Singer));
        assert!(snap.screens.iter().any(|s| s.id == "backstage" && s.role == ScreenRole::Backstage));
        assert!(snap.screens.iter().any(|s| s.id == "obs" && s.role == ScreenRole::Obs));

        let custom = OutputScreen {
            id: "".into(),
            name: "Lobby TV".into(),
            role: ScreenRole::Backstage,
            transport: ScreenTransport::Web,
            enabled: true,
            display_id: None,
            placement: OutputPlacement::Fullscreen,
            follow_overrides: false,
            obs_bg_mode: ObsBgMode::ChromaGreen,
            obs_lower_third: false,
            obs_show_media: true,
            font_scale_pct: 120, layout: None, ndi_stream_name: None, ndi_fps: 30,
            canvas_width: None, canvas_height: None, slice_region: None, pack_mode: None,
            content_mode: None, keystone: None, keystone_grid: false,
        };
        let (saved, after_add) = state.upsert_screen(custom).unwrap();
        assert!(saved.id.starts_with("scr-"));
        assert_eq!(after_add.screens.len(), 5);

        let after_enable = state
            .set_screen_enabled("main", true, Some("Proj-1".into()))
            .unwrap();
        assert!(after_enable.output_open);
        assert_eq!(after_enable.selected_display_name.as_deref(), Some("Proj-1"));

        let after_port = state.set_web_port(4545).unwrap();
        assert_eq!(after_port.web_server.port, 4545);

        let clamped_port = state.set_web_port(80).unwrap();
        assert_eq!(clamped_port.web_server.port, 1024);

        let _ = state.set_web_port(4545).unwrap();
    }

    // Re-open DB: custom screen & port persist, transient `enabled` resets to false
    let db2 = crate::db::Database::open(&tmp).unwrap();
    let state2 = AppState::new(Some(db2));
    let rehydrated = state2.snapshot().unwrap();
    assert_eq!(rehydrated.screens.len(), 5);
    assert_eq!(rehydrated.web_server.port, 4545);
    assert!(rehydrated.screens.iter().all(|s| !s.enabled));
    let lobby = rehydrated.screens.iter().find(|s| s.name == "Lobby TV").unwrap();
    assert_eq!(lobby.font_scale_pct, 120);

    let after_del = state2.delete_screen(&lobby.id).unwrap();
    assert_eq!(after_del.screens.len(), 4);

    // Deleting down to 0 screens is rejected
    for id in ["singer", "backstage", "obs"] {
        state2.delete_screen(id).unwrap();
    }
    assert!(state2.delete_screen("main").is_err());

    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn web_lan_ips_and_media_range_response_work() {
    let ips = crate::web::detect_lan_ips();
    assert!(!ips.is_empty());

    let tmp_dir = std::env::temp_dir().join(format!("lumina-web-media-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let video_file = tmp_dir.join("clip.mp4");
    std::fs::write(&video_file, b"0123456789ABCDEF").unwrap();

    let state = AppState::new_with_media_dir(None, Some(tmp_dir.clone()));
    let snap = state
        .import_media_paths(vec![video_file.to_string_lossy().to_string()], None)
        .unwrap();
    let asset = snap.media.last().unwrap();

    let resp_ok = crate::media::build_media_response(&state, &format!("asset/{}", asset.id), None);
    assert_eq!(resp_ok.status().as_u16(), 200);
    assert_eq!(resp_ok.body().as_slice(), b"0123456789ABCDEF");

    let resp_partial = crate::media::build_media_response(
        &state,
        &format!("asset/{}", asset.id),
        Some("bytes=4-9"),
    );
    assert_eq!(resp_partial.status().as_u16(), 206);
    assert_eq!(resp_partial.body().as_slice(), b"456789");

    let resp_404 = crate::media::build_media_response(&state, "asset/nonexistent", None);
    assert_eq!(resp_404.status().as_u16(), 404);

    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn ephemeral_pdf_schedule_deck_and_cleanup_work() {
    let tmp_root = std::env::temp_dir().join(format!("lumina-eph-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp_root);
    let media_dir = tmp_root.join("media");
    std::fs::create_dir_all(&media_dir).unwrap();
    let db = crate::db::Database::open(&tmp_root.join("lumina.db")).unwrap();

    let state = AppState::new_with_media_dir(Some(db), Some(media_dir));
    let initial_lib_len = state.snapshot().unwrap().library.len();

    let deck_id = state.begin_ephemeral_deck().unwrap();
    let s1 = state.save_ephemeral_slide(&deck_id, 0, b"JPEG_SLIDE_1").unwrap();
    let s2 = state.save_ephemeral_slide(&deck_id, 1, b"JPEG_SLIDE_2").unwrap();
    let snap = state
        .commit_ephemeral_deck(deck_id.clone(), "Sermon Notes".into(), vec![s1.clone(), s2], None)
        .unwrap();

    // Never pollutes permanent library or media list
    assert_eq!(snap.library.len(), initial_lib_len);
    assert_eq!(snap.media.len(), 0);
    let entry = snap.schedule.last().unwrap();
    assert_eq!(entry.item_id, deck_id);
    assert_eq!(entry.inline_item.as_ref().unwrap().slides.len(), 2);

    // Can preview & go live without being in library
    let live = state.go_live(Some(deck_id.clone()), Some(1)).unwrap();
    assert_eq!(live.live.item.as_ref().unwrap().title, "Sermon Notes");
    assert_eq!(live.live.slide_index, 1);

    // Media protocol & /api/media/eph/... serve slide bytes
    let resp = crate::media::build_media_response(&state, &format!("asset/{s1}"), None);
    assert_eq!(resp.status().as_u16(), 200);
    assert_eq!(resp.body().as_slice(), b"JPEG_SLIDE_1");

    // Path traversal blocked
    let bad = crate::media::build_media_response(&state, "asset/eph/../lumina.db", None);
    assert_eq!(bad.status().as_u16(), 404);

    // Removing from schedule cleans up disk folder
    let deck_folder = tmp_root.join("ephemeral").join(&deck_id);
    assert!(deck_folder.is_dir());
    let _ = state.remove_from_schedule(entry.entry_id.clone()).unwrap();
    assert!(!deck_folder.exists());

    let _ = std::fs::remove_dir_all(&tmp_root);
}

#[test]
fn temp_video_image_schedule_and_cache_clean_work() {
    let tmp_root = std::env::temp_dir().join(format!("lumina-temp-media-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp_root);
    let media_dir = tmp_root.join("media");
    let src_dir = tmp_root.join("usb_drive");
    std::fs::create_dir_all(&media_dir).unwrap();
    std::fs::create_dir_all(&src_dir).unwrap();

    let guest_vid = src_dir.join("tamu_video.mp4");
    let guest_img = src_dir.join("banner.png");
    std::fs::write(&guest_vid, b"MP4_HEADER_BYTES_123456").unwrap();
    std::fs::write(&guest_img, b"PNG_BYTES").unwrap();

    let db = crate::db::Database::open(&tmp_root.join("lumina.db")).unwrap();
    let state = AppState::new_with_media_dir(Some(db), Some(media_dir));
    let init = state.snapshot().unwrap();
    let base_lib = init.library.len();
    let base_sch = init.schedule.len();

    let after_vid = state
        .add_ephemeral_media_to_schedule(
            vec![guest_vid.to_string_lossy().to_string()],
            "video".into(),
            None,
        )
        .unwrap();
    let after_img = state
        .add_ephemeral_media_to_schedule(
            vec![guest_img.to_string_lossy().to_string()],
            "image".into(),
            None,
        )
        .unwrap();

    assert_eq!(after_img.library.len(), base_lib);
    assert_eq!(after_img.media.len(), 0);
    assert_eq!(after_img.schedule.len(), base_sch + 2);

    let vid_clip_id = after_vid
        .schedule
        .last()
        .unwrap()
        .inline_item
        .as_ref()
        .unwrap()
        .clip_media_id
        .clone()
        .unwrap();
    let range_resp = crate::media::build_media_response(
        &state,
        &format!("asset/{vid_clip_id}"),
        Some("bytes=4-9"),
    );
    assert_eq!(range_resp.status().as_u16(), 206);
    assert_eq!(range_resp.body().as_slice(), b"HEADER");

    let stats = state.storage_stats().unwrap();
    assert_eq!(stats.ephemeral_count, 2);
    assert_eq!(stats.ephemeral_size_bytes, 32);

    let cleaned = state.clear_ephemeral_cache().unwrap();
    assert_eq!(cleaned.schedule.len(), base_sch);
    let stats_after = state.storage_stats().unwrap();
    assert_eq!(stats_after.ephemeral_count, 0);
    assert_eq!(stats_after.ephemeral_size_bytes, 0);

    // Verify live safety prefs & reset screens
    let state_audio = state
        .update_audio_deck_live(Some(Some("m1".into())), Some(true), None, None, false, None)
        .unwrap();
    assert!(state_audio.audio_deck.playing);

    let prefs = state.set_live_safety_prefs(Some(true), Some(2200), Some(800), Some(400)).unwrap();
    assert!(prefs.blackout_mutes_audio);
    assert_eq!((prefs.audio_fade_ms, prefs.override_fade_ms, prefs.clear_text_fade_ms), (2200, 800, 400));

    let blacked = state.set_override(super::models::OverrideMode::Blackout).unwrap();
    assert!(!blacked.audio_deck.playing);

    state.delete_screen("obs").unwrap();
    assert_eq!(state.snapshot().unwrap().screens.len(), 3);
    let reset = state.reset_screens_to_default().unwrap();
    assert_eq!(reset.screens.len(), 4);

    // Verify audio queue lifecycle
    let q0 = state.manage_audio_queue_live("clear".into(), None, None).unwrap();
    assert!(q0.audio_deck.queue.is_empty());
    let q1 = state.manage_audio_queue_live("add".into(), Some("bgm-a".into()), None).unwrap();
    assert_eq!(q1.audio_deck.queue, vec!["bgm-a"]);
    let q2 = state.manage_audio_queue_live("add".into(), Some("bgm-b".into()), None).unwrap();
    assert_eq!(q2.audio_deck.queue, vec!["bgm-a", "bgm-b"]);
    let q3 = state.manage_audio_queue_live("playIndex".into(), None, Some(0)).unwrap();
    assert!(q3.audio_deck.playing);
    let q4 = state.manage_audio_queue_live("next".into(), None, None).unwrap();
    assert_eq!(q4.audio_deck.track_id.as_deref(), Some("bgm-b"));
    assert!(q4.audio_deck.repeat_all);
    let q5_off = state.manage_audio_queue_live("toggleRepeatAll".into(), None, None).unwrap();
    assert!(!q5_off.audio_deck.repeat_all);
    let q5 = state.manage_audio_queue_live("toggleRepeatAll".into(), None, None).unwrap();
    assert!(q5.audio_deck.repeat_all);
    let q6 = state.manage_audio_queue_live("next".into(), None, None).unwrap();
    assert_eq!(q6.audio_deck.track_id.as_deref(), Some("bgm-a"));
    let q7 = state.manage_audio_queue_live("prev".into(), None, None).unwrap();
    assert_eq!(q7.audio_deck.track_id.as_deref(), Some("bgm-b"));
    let q8 = state.manage_audio_queue_live("remove".into(), None, Some(0)).unwrap();
    assert_eq!(q8.audio_deck.queue, vec!["bgm-b"]);
    let q9 = state.manage_audio_queue_live("clear".into(), None, None).unwrap();
    assert!(q9.audio_deck.queue.is_empty());

    // Verify linked audio auto-triggers on go_live + wrapped slide loop
    let bgm_file = src_dir.join("minus_one.mp3");
    std::fs::write(&bgm_file, b"ID3_MP3_STUB").unwrap();
    let imp = state.import_media_paths(vec![bgm_file.to_string_lossy().into()], None).unwrap();
    let aud_id = imp.media[0].id.clone();
    let song_id = imp.library[0].id.clone();
    let slide_count = imp.library[0].slides.len();
    assert!(slide_count >= 2);
    let linked = state.set_item_audio(song_id.clone(), Some(aud_id.clone())).unwrap();
    assert_eq!(linked.library[0].audio_media_id.as_deref(), Some(aud_id.as_str()));
    let live = state.go_live(Some(song_id.clone()), Some(slide_count - 1)).unwrap();
    assert_eq!(live.audio_deck.track_id.as_deref(), Some(aud_id.as_str()));
    assert!(live.audio_deck.playing);
    let wrapped_fwd = state.step_live_wrapped(1, true).unwrap();
    assert_eq!(wrapped_fwd.live.slide_index, 0);
    let wrapped_back = state.step_live_wrapped(-1, true).unwrap();
    assert_eq!(wrapped_back.live.slide_index, slide_count - 1);
    let unlinked = state.set_item_audio(song_id, None).unwrap();
    assert!(unlinked.library[0].audio_media_id.is_none());

    // Direct add_audio_files_to_deck reuses already-imported file & starts playback
    state.manage_audio_queue_live("clear".into(), None, None).unwrap();
    let direct = state.add_audio_files_to_deck(vec![bgm_file.to_string_lossy().into()], true).unwrap();
    assert_eq!(direct.audio_deck.queue, vec![aud_id.clone()]);
    assert_eq!(direct.audio_deck.track_id.as_deref(), Some(aud_id.as_str()));
    assert!(direct.audio_deck.playing);

    let _ = std::fs::remove_dir_all(&tmp_root);
}
