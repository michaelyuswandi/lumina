use super::models::{PresentationItem, Slide};
use super::projection::AppState;
use super::song_search::search_library_items;
use super::song_search_norm::{clean_list_line, normalize_tokens};

fn make_song(id: &str, title: &str, lines: &str) -> PresentationItem {
    PresentationItem {
        id: id.into(),
        title: title.into(),
        kind: "song".into(),
        author: "".into(),
        background_preset: "obsidian-gold".into(),
        background_media_id: None,
        clip_media_id: None,
        audio_media_id: None,
        template_id: None,
        style_override: None,
        is_favorite: false,
        collections: vec![],
        slides: vec![Slide {
            id: format!("{id}-s1"),
            label: "Verse 1".into(),
            lines: lines.into(),
            ..Default::default()
        }],
        send_to_stream: true,
        loop_enabled: false,
        loop_interval_sec: 8,
        transition: None,
    }
}

#[test]
fn cleans_numbering_slot_labels_and_keys() {
    assert_eq!(clean_list_line("1. Slamat2 datang"), "Slamat2 datang");
    assert_eq!(clean_list_line("2) Dia lahir utk kami (Do=G)"), "Dia lahir utk kami");
    assert_eq!(clean_list_line("Opening: Hai mari berhimpun - Do=F"), "Hai mari berhimpun");
    assert_eq!(clean_list_line("[3] Gita surga bergema [C]"), "Gita surga bergema");
}

#[test]
fn normalizes_indonesian_reduplication_and_abbreviations() {
    assert_eq!(normalize_tokens("Slamat2 datang"), vec!["selamat", "datang"]);
    assert_eq!(normalize_tokens("Dia lahir utk kami"), vec!["dia", "lahir", "untuk", "kami"]);
    assert_eq!(normalize_tokens("Gita sorga bergema"), vec!["gita", "surga", "bergema"]);
}

#[test]
fn matches_messy_whatsapp_worship_list() {
    let library = vec![
        make_song("s1", "Selamat Datang", "Selamat datang di rumah Tuhan"),
        make_song("s2", "Gita Sorga Bergema", "Gita sorga bergema lahir Raja mulia"),
        make_song("s3", "Dia Lahir Untuk Kami", "Dia lahir untuk kami, Dia mati untuk kami"),
        make_song("s4", "Lonceng Berbunyi", "Jingle bell, lonceng berbunyi, mari rayakan"),
        make_song("s5", "Hai Mari Berhimpun", "Hai mari berhimpun dan bersukaria"),
    ];

    let state = AppState::new(None);
    {
        let mut guard = state.inner.write().unwrap();
        guard.library = library.clone();
    }

    let raw = "1. Slamat2 datang\n2. Gita surga bergema\n3. Dia lahir utk kami\n4. Jingle bel lonceng berbunyi\n5. Hai mari berhimpun";
    let matched = state.match_schedule_list(raw, 5).unwrap();
    assert_eq!(matched.len(), 5);
    assert_eq!(matched[0].candidates[0].item_id, "s1");
    assert_eq!(matched[1].candidates[0].item_id, "s2");
    assert_eq!(matched[2].candidates[0].item_id, "s3");
    assert_eq!(matched[3].candidates[0].item_id, "s4");
    assert_eq!(matched[4].candidates[0].item_id, "s5");
}

#[test]
fn matches_by_lyric_snippet_when_title_differs() {
    let library = vec![
        make_song("k1", "Karya Terbesar", "Kasih yang terindah, hati yang mulia\nHanya kutemukan di dalamMu Yesusku"),
        make_song("k2", "Besar Setiamu", "Besar setiaMu Allah Bapaku"),
    ];
    let res = search_library_items(&library, "hati yg mulia hanya kutemukan", 5);
    assert_eq!(res[0].item_id, "k1");
    assert!(res[0].score >= 60);
    assert!(res[0].matched_snippet.as_deref().unwrap_or("").contains("Kasih yang terindah"));
}

#[test]
fn batch_add_many_to_schedule_appends_in_order() {
    let state = AppState::new(None);
    let snap = state
        .add_many_to_schedule(vec!["song-goodness-of-god".into(), "song-besar-setiamu".into()], None)
        .unwrap();
    let tail: Vec<&str> = snap.schedule.iter().rev().take(2).map(|e| e.item_id.as_str()).collect();
    assert_eq!(tail, vec!["song-besar-setiamu", "song-goodness-of-god"]);
}
