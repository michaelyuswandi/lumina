use super::index_models::{MediaCategoryTag, MediaIndexTag, SongIndexTag, WorshipMood, WorshipTempo};
use super::models::{MediaAsset, MediaKind, PresentationItem, Slide};
use super::projection::AppState;

fn make_song(id: &str, title: &str, lines: &str) -> PresentationItem {
    PresentationItem {
        id: id.into(),
        title: title.into(),
        kind: "song".into(),
        author: "Test".into(),
        background_preset: "obsidian-gold".into(),
        slides: vec![Slide { id: "s1".into(), label: "V1".into(), lines: lines.into(), ..Default::default() }],
        ..Default::default()
    }
}

fn make_video(id: &str, name: &str) -> MediaAsset {
    MediaAsset {
        id: id.into(),
        name: name.into(),
        kind: MediaKind::ClipVideo,
        path: format!("/tmp/{name}"),
        mime: "video/mp4".into(),
        is_favorite: false,
        collections: vec![],
        managed_copy: false,
        content_hash: None,
        file_exists: true,
        has_thumbnail: true,
    }
}

#[test]
fn heuristic_and_auto_match_skip_karaoke_and_match_themes() {
    let state = AppState::default();
    let xmas_song = make_song("song-xmas", "Malam Kudus", "Malam kudus di Betlehem palungan suci");
    let cross_song = make_song("song-cross", "Di SalibMu", "DarahMu tercurah di Golgota salib suci");
    let vid_kar = make_video("m-kar", "Malam Kudus (Karaoke Lirik).mp4");
    let vid_xmas = make_video("m-xmas", "Bethlehem Star Slow.mp4");
    let vid_cross = make_video("m-cross", "Calvary Cross Crimson.mp4");

    {
        let mut d = state.inner.write().unwrap();
        d.schedule.clear();
        d.library.push(xmas_song);
        d.library.push(cross_song);
        d.media.extend([vid_kar, vid_xmas, vid_cross]);
    }
    state.add_to_schedule("song-xmas".into()).unwrap();
    state.add_to_schedule("song-cross".into()).unwrap();

    // Save explicit AI-like index tags with karaoke classification + grouping
    let snap = state
        .save_media_index_tags(
            vec![
                (
                    "m-kar".into(),
                    MediaIndexTag {
                        category: MediaCategoryTag::Karaoke,
                        mood: WorshipMood::Celebration,
                        tempo: WorshipTempo::Slow,
                        themes: vec!["christmas".into()],
                        palette: "warm_gold".into(),
                        ..Default::default()
                    },
                ),
                (
                    "m-xmas".into(),
                    MediaIndexTag {
                        category: MediaCategoryTag::MotionBg,
                        mood: WorshipMood::Celebration,
                        tempo: WorshipTempo::Slow,
                        themes: vec!["christmas".into()],
                        palette: "warm_gold".into(),
                        ..Default::default()
                    },
                ),
                (
                    "m-cross".into(),
                    MediaIndexTag {
                        category: MediaCategoryTag::MotionBg,
                        mood: WorshipMood::Solemn,
                        tempo: WorshipTempo::Slow,
                        themes: vec!["cross".into()],
                        palette: "crimson".into(),
                        ..Default::default()
                    },
                ),
            ],
            true,
        )
        .unwrap();

    let kar_asset = snap.media.iter().find(|m| m.id == "m-kar").unwrap();
    assert!(kar_asset.collections.contains(&"Karaoke".to_string()));

    let report = state.auto_match_schedule_backgrounds(false, true).unwrap();
    assert_eq!(report.matched_videos, 2);
    let s1 = report.snapshot.library.iter().find(|i| i.id == "song-xmas").unwrap();
    let s2 = report.snapshot.library.iter().find(|i| i.id == "song-cross").unwrap();
    assert_eq!(s1.background_media_id.as_deref(), Some("m-xmas"));
    assert_eq!(s2.background_media_id.as_deref(), Some("m-cross"));

    // Song tag saving + 1-click tempo override
    let tagged = state
        .save_song_index_tags(
            vec![(
                "song-xmas".into(),
                SongIndexTag {
                    mood: WorshipMood::Celebration,
                    tempo: WorshipTempo::Slow,
                    themes: vec!["christmas".into()],
                    palette: "warm_gold".into(),
                    seasonal: Some("christmas".into()),
                    ..Default::default()
                },
            )],
            true,
        )
        .unwrap();
    assert!(tagged.library.iter().find(|i| i.id == "song-xmas").unwrap().collections.contains(&"Natal".to_string()));
    let tempo_upd = state.set_song_tempo("song-xmas".into(), WorshipTempo::Fast).unwrap();
    assert_eq!(tempo_upd.song_tags.get("song-xmas").unwrap().tempo, WorshipTempo::Fast);
}
