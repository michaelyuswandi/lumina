use std::time::{SystemTime, UNIX_EPOCH};

use crate::db::Database;
use super::audio_models::{AudioChannelMode, AudioCueMarker, AudioEndMode, AudioTrackMeta};
use super::AppState;

#[test]
fn audio_playlists_reorder_shuffle_and_persistence_work() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let root = std::env::temp_dir().join(format!("sli_audio_test_{nonce}"));
    let src_dir = root.join("src");
    let media_dir = root.join("media");
    std::fs::create_dir_all(&src_dir).unwrap();
    std::fs::create_dir_all(&media_dir).unwrap();

    let f1 = src_dir.join("walkin_a.mp3");
    let f2 = src_dir.join("walkin_b.mp3");
    let f3 = src_dir.join("walkin_c.mp3");
    std::fs::write(&f1, b"MP3_DATA_A").unwrap();
    std::fs::write(&f2, b"MP3_DATA_B").unwrap();
    std::fs::write(&f3, b"MP3_DATA_C").unwrap();

    let db_path = root.join("lumina.db");
    {
        let db = Database::open(&db_path).unwrap();
        let state = AppState::new_with_media_dir(Some(db), Some(media_dir.clone()));
        let imp = state
            .import_media_paths(
                vec![
                    f1.to_string_lossy().into(),
                    f2.to_string_lossy().into(),
                    f3.to_string_lossy().into(),
                ],
                None,
            )
            .unwrap();
        let ids: Vec<String> = imp.media.iter().rev().map(|m| m.id.clone()).collect();
        assert_eq!(ids.len(), 3);

        // Save named playlist & load it
        let saved = state
            .save_audio_playlist(None, "Pre-Service".into(), ids.clone(), Some(1500))
            .unwrap();
        assert_eq!(saved.audio_playlists.len(), 1);
        let pl_id = saved.audio_playlists[0].id.clone();

        let loaded = state.load_audio_playlist(pl_id.clone(), true).unwrap();
        assert_eq!(loaded.audio_deck.queue, ids);
        assert_eq!(loaded.audio_deck.track_id.as_deref(), Some(ids[0].as_str()));
        assert!(loaded.audio_deck.playing);
        assert_eq!(loaded.audio_deck.crossfade_ms, 1500);

        // Reorder track 0 -> 2 and verify active queue_index follows track_id
        let reordered = state.reorder_audio_queue_live(0, 2).unwrap();
        assert_eq!(reordered.audio_deck.queue, vec![ids[1].clone(), ids[2].clone(), ids[0].clone()]);
        assert_eq!(reordered.audio_deck.queue_index, 2);

        // Shuffle keeps active track at index 0
        let shuffled = state.shuffle_audio_queue_live().unwrap();
        assert_eq!(shuffled.audio_deck.queue.len(), 3);
        assert_eq!(shuffled.audio_deck.queue[0], ids[0]);
        assert_eq!(shuffled.audio_deck.queue_index, 0);

        // End mode + crossfade clamp
        let prefs = state.set_audio_deck_prefs_live(Some(AudioEndMode::Stop), Some(9000)).unwrap();
        assert_eq!(prefs.audio_deck.end_mode, AudioEndMode::Stop);
        assert!(!prefs.audio_deck.looping);
        assert_eq!(prefs.audio_deck.crossfade_ms, 6000);

        // Track metadata trim/fade/cue/channel validation
        let meta_up = state
            .set_audio_track_meta(
                ids[0].clone(),
                AudioTrackMeta {
                    duration_sec: Some(180.0),
                    trim_start_sec: Some(10.0),
                    trim_end_sec: Some(170.0),
                    fade_in_ms: Some(1200),
                    fade_out_ms: Some(2000),
                    cue_markers: vec![AudioCueMarker {
                        id: "c1".into(),
                        time_sec: 45.0,
                        label: "WL Masuk".into(),
                        color: "#38bdf8".into(),
                    }],
                    channel_mode: AudioChannelMode::Mono,
                    gain_l: Some(0.9),
                    gain_r: Some(1.1),
                    ..Default::default()
                },
            )
            .unwrap();
        let m0 = meta_up.audio_meta.get(&ids[0]).unwrap();
        assert_eq!(m0.trim_start_sec, Some(10.0));
        assert_eq!(m0.trim_end_sec, Some(170.0));
        assert_eq!(m0.cue_markers.len(), 1);
        assert_eq!(m0.channel_mode, AudioChannelMode::Mono);

        // Schedule JSON v2 roundtrip preserves audioQueue, playlists & meta
        let sch_json = root.join("service.json");
        state.save_schedule_to_file(sch_json.to_str().unwrap()).unwrap();
        let state_sch = AppState::new_with_media_dir(None, Some(media_dir.clone()));
        state_sch
            .import_media_paths(vec![f1.to_string_lossy().into()], None)
            .unwrap();
        let loaded_sch = state_sch.load_schedule_from_file(sch_json.to_str().unwrap()).unwrap();
        assert_eq!(loaded_sch.audio_playlists.len(), 1);
        assert!(!loaded_sch.audio_meta.is_empty());
    }

    // Re-open DB and verify persistence & safe startup (playing = false)
    {
        let db = Database::open(&db_path).unwrap();
        let state2 = AppState::new_with_media_dir(Some(db), Some(media_dir));
        let snap2 = state2.snapshot().unwrap();
        assert_eq!(snap2.audio_playlists.len(), 1);
        assert_eq!(snap2.audio_playlists[0].name, "Pre-Service");
        assert_eq!(snap2.audio_deck.queue.len(), 3);
        assert!(!snap2.audio_deck.playing);
        assert_eq!(snap2.audio_deck.end_mode, AudioEndMode::Stop);
        assert_eq!(snap2.audio_deck.crossfade_ms, 6000);
        assert_eq!(snap2.audio_meta.len(), 1);

        let pl_id = snap2.audio_playlists[0].id.clone();
        let after_del = state2.delete_audio_playlist(pl_id).unwrap();
        assert!(after_del.audio_playlists.is_empty());
        assert!(after_del.audio_deck.active_playlist_id.is_none());
    }

    let _ = std::fs::remove_dir_all(&root);
}
