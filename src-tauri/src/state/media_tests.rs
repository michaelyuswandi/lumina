use std::fs;

use super::models::VideoTransport;
use super::projection::AppState;
use crate::db::Database;

#[test]
fn video_transport_defaults_and_rate_work() {
    let vt = VideoTransport::default();
    assert_eq!(vt.volume, 1.0);
    assert_eq!(vt.playback_rate, 1.0);
    assert!(!vt.playing);

    let state = AppState::default();
    let updated = state
        .update_video_transport_live(Some(true), Some(true), Some(false), Some(0.65), Some(12.5), Some(1.5))
        .unwrap();
    assert!(updated.video_transport.playing);
    assert!(updated.video_transport.looping);
    assert!((updated.video_transport.volume - 0.65).abs() < 0.001);
    assert!((updated.video_transport.playback_rate - 1.5).abs() < 0.001);
    assert_eq!(updated.video_transport.seek_seconds, 12.5);
    assert_eq!(updated.video_transport.seek_nonce, 1);

    // Clamps extreme playback rates cleanly
    let clamped = state
        .update_video_transport_live(None, None, None, None, None, Some(5.0))
        .unwrap();
    assert_eq!(clamped.video_transport.playback_rate, 2.0);
}

#[test]
fn managed_media_copy_dedup_collections_and_cleanup_work() {
    let base = std::env::temp_dir().join(format!("lumina-media-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();

    let src_dir = base.join("external");
    fs::create_dir_all(&src_dir).unwrap();
    let vid_file = src_dir.join("intro_clip.mp4");
    fs::write(&vid_file, b"fake-mp4-bytes-lumina-test").unwrap();

    let db_path = base.join("lumina.db");
    let db = Database::open(&db_path).unwrap();
    let media_dir = base.join("media");
    let state = AppState::new_with_media_dir(Some(db), Some(media_dir.clone()));

    let snap = state
        .import_media_paths(vec![vid_file.to_string_lossy().to_string()], None)
        .unwrap();
    assert_eq!(snap.media.len(), 1);
    let asset = &snap.media[0];
    assert!(asset.managed_copy);
    assert!(asset.file_exists);
    assert!(asset.path.starts_with(&media_dir.to_string_lossy().to_string()));
    assert!(std::path::Path::new(&asset.path).exists());

    // Duplicate import should be deduplicated
    let snap_dup = state
        .import_media_paths(vec![vid_file.to_string_lossy().to_string()], None)
        .unwrap();
    assert_eq!(snap_dup.media.len(), 1);

    // Media favorites + groups
    let asset_id = asset.id.clone();
    let fav_snap = state.toggle_media_favorite(asset_id.clone()).unwrap();
    assert!(fav_snap.media[0].is_favorite);
    let grp_snap = state.create_media_collection("Easter".into()).unwrap();
    assert!(grp_snap.media_collections.contains(&"Easter".to_string()));
    let col_snap = state
        .set_media_collections(asset_id.clone(), vec!["Easter".into()])
        .unwrap();
    assert_eq!(col_snap.media[0].collections, vec!["Easter".to_string()]);

    // Project media clip to Schedule on demand
    let sch_snap = state
        .project_media_clip(asset_id.clone(), "schedule".into(), Some(0))
        .unwrap();
    assert_eq!(sch_snap.schedule[0].item_id, format!("clip-{asset_id}"));

    // Remove deletes managed copy & removes clip from schedule
    let copied_path = col_snap.media[0].path.clone();
    let after_rm = state.remove_media(asset_id).unwrap();
    assert!(after_rm.media.is_empty());
    assert!(!std::path::Path::new(&copied_path).exists());
    assert!(vid_file.exists()); // Original file remains untouched

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn thumbnail_cache_image_deck_and_stage_control_work() {
    let base = std::env::temp_dir().join(format!("lumina-deck-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();

    let img1 = base.join("slide1.png");
    let img2 = base.join("slide2.jpg");
    fs::write(&img1, b"png-1").unwrap();
    fs::write(&img2, b"jpg-2").unwrap();

    let db = Database::open(&base.join("lumina.db")).unwrap();
    let state = AppState::new_with_media_dir(Some(db), Some(base.join("media")));

    let s1 = state
        .import_media_paths(
            vec![
                img1.to_string_lossy().to_string(),
                img2.to_string_lossy().to_string(),
            ],
            None,
        )
        .unwrap();
    assert_eq!(s1.media.len(), 2);
    let m1 = s1.media[0].id.clone();
    let m2 = s1.media[1].id.clone();

    state
        .save_media_thumbnail(&m1, &[0xff, 0xd8, 0xff, 0xd9])
        .unwrap();
    let with_thumb = state.snapshot().unwrap();
    assert!(with_thumb.media.iter().find(|m| m.id == m1).unwrap().has_thumbnail);
    assert!(state.thumbnail_file(&m1).is_some());

    let deck_snap = state
        .create_image_deck("Warta Jemaat".into(), vec![m1.clone(), m2], true)
        .unwrap();
    let deck_item = deck_snap.library.iter().find(|i| i.title == "Warta Jemaat").unwrap();
    assert_eq!(deck_item.kind, "image");
    assert_eq!(deck_item.slides.len(), 2);
    assert_eq!(deck_snap.schedule.last().unwrap().item_id, deck_item.id);

    let st1 = state
        .update_stage_control(Some("Waktu tinggal 3 menit".into()), Some(true), Some(300), Some("start".into()))
        .unwrap();
    assert!(st1.stage_control.alert_active);
    assert!(st1.stage_control.timer_running);
    assert!(st1.stage_control.timer_target_epoch_ms.is_some());

    let st2 = state
        .update_stage_control(None, Some(false), None, Some("reset".into()))
        .unwrap();
    assert!(!st2.stage_control.alert_active);
    assert!(!st2.stage_control.timer_running);
    assert_eq!(st2.stage_control.timer_remaining_sec, 300);

    let after_rm = state.remove_media(m1.clone()).unwrap();
    assert!(after_rm.thumbnail_file_missing_check(&state, &m1));

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn per_slide_background_and_theme_defaults_work() {
    let state = AppState::default();
    let s1 = state
        .set_background_media(Some("bg-vid-1".into()), Some("song-besar-setiamu".into()), Some(1))
        .unwrap();
    let song = s1.library.iter().find(|i| i.id == "song-besar-setiamu").unwrap();
    assert_eq!(song.slides[0].background_media_id, None);
    assert_eq!(song.slides[1].background_media_id.as_deref(), Some("bg-vid-1"));

    let cleared = state
        .set_background_media(None, Some("song-besar-setiamu".into()), Some(1))
        .unwrap();
    let song2 = cleared.library.iter().find(|i| i.id == "song-besar-setiamu").unwrap();
    assert_eq!(song2.slides[1].background_media_id, None);
}

#[test]
fn video_go_live_at_preserves_seek_timestamp() {
    let base = std::env::temp_dir().join(format!("lumina-vid-seek-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let vid = base.join("sermon.mp4");
    fs::write(&vid, b"fake-mp4").unwrap();

    let state = AppState::new_with_media_dir(None, Some(base.join("media")));
    let snap = state
        .import_media_paths(vec![vid.to_string_lossy().to_string()], None)
        .unwrap();
    let mid = snap.media[0].id.clone();
    let prev = state.project_media_clip(mid.clone(), "preview".into(), None).unwrap();
    let item_id = prev.preview_item_id.unwrap();

    let live1 = state.go_live_at(Some(item_id.clone()), Some(0), Some(125.5)).unwrap();
    assert!(live1.video_transport.playing);
    assert_eq!(live1.video_transport.seek_seconds, 125.5);
    assert!(live1.video_transport.seek_nonce >= 1);

    let live2 = state.go_live_at(Some(item_id), Some(0), None).unwrap();
    assert_eq!(live2.video_transport.seek_seconds, 0.0);
    assert!(live2.video_transport.seek_nonce > live1.video_transport.seek_nonce);

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn live_frozen_item_syncs_when_background_changes() {
    let state = AppState::default();
    let song_id = "song-besar-setiamu".to_string();
    let _ = state.go_live(Some(song_id.clone()), Some(0)).unwrap();

    let s_vid = state
        .set_background_media(Some("bg-vid-1".into()), Some(song_id.clone()), None)
        .unwrap();
    assert_eq!(
        s_vid.live.item.as_ref().and_then(|i| i.background_media_id.as_deref()),
        Some("bg-vid-1")
    );

    let s_shader = state
        .set_background_preset(Some("shader:livingImage?c1=000".into()), Some(song_id.clone()), None)
        .unwrap();
    let live_item = s_shader.live.item.as_ref().unwrap();
    assert_eq!(live_item.background_media_id, None);
    assert_eq!(live_item.background_preset, "shader:livingImage?c1=000");

    let s_cleared = state.set_background_media(None, Some(song_id), None).unwrap();
    let live_cleared = s_cleared.live.item.as_ref().unwrap();
    assert_eq!(live_cleared.background_media_id, None);
    assert_eq!(live_cleared.background_preset, "obsidian-gold");
}

#[test]
fn store_media_with_limit_links_large_files_without_copy() {
    let base = std::env::temp_dir().join(format!("lumina-limit-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let src = base.join("big_sermon.mp4");
    fs::write(&src, b"0123456789abcdef").unwrap();
    let media_dir = base.join("media");

    let (path, managed, hash) = crate::media::storage::store_media_file_with_limit(
        &src,
        Some(&media_dir),
        true,
        Some(8),
    )
    .unwrap();
    assert!(!managed);
    assert!(hash.is_none());
    assert_eq!(path, src.to_string_lossy());
    assert!(!media_dir.exists());

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn video_seek_delta_and_progress_report_work() {
    let state = AppState::default();
    let u1 = state.report_video_progress_live(30.0, 120.0).unwrap().unwrap();
    assert_eq!(u1.video_transport.position_seconds, 30.0);
    assert_eq!(u1.video_transport.duration_seconds, 120.0);

    let u2 = state
        .apply_video_control_live(None, Some(true), None, None, None, Some(15.0), Some(1.5))
        .unwrap();
    assert!(u2.video_transport.looping);
    assert_eq!(u2.video_transport.playback_rate, 1.5);
    assert!((u2.video_transport.seek_seconds - 45.0).abs() < 0.01);
    assert!((u2.video_transport.position_seconds - 45.0).abs() < 0.01);
    assert_eq!(u2.video_transport.seek_nonce, 1);

    let u3 = state
        .apply_video_control_live(None, None, None, None, None, Some(200.0), None)
        .unwrap();
    assert_eq!(u3.video_transport.seek_seconds, 120.0);
}

#[test]
fn live_input_projects_as_live_item_not_video() {
    let state = AppState::default();
    let snap = state
        .add_live_input("Kamera Utama".into(), "live://camera/dev-1".into(), "video/live-camera".into())
        .unwrap();
    let media_id = snap.media.iter().find(|m| m.path == "live://camera/dev-1").unwrap().id.clone();

    let prev = state.project_media_clip(media_id.clone(), "preview".into(), None).unwrap();
    let item_id = prev.preview_item_id.as_ref().unwrap();
    let item = prev.library.iter().find(|i| &i.id == item_id).unwrap();
    assert_eq!(item.kind, "live");
    assert_eq!(item.clip_media_id, None);
    assert_eq!(item.background_media_id.as_deref(), Some(media_id.as_str()));

    let after_rm = state.remove_media(media_id).unwrap();
    assert!(!after_rm.library.iter().any(|i| &i.id == item_id));
}

trait ThumbTestExt {
    fn thumbnail_file_missing_check(&self, state: &AppState, id: &str) -> bool;
}
impl ThumbTestExt for super::models::ProjectionSnapshot {
    fn thumbnail_file_missing_check(&self, state: &AppState, id: &str) -> bool {
        state.thumbnail_file(id).is_none()
    }
}
