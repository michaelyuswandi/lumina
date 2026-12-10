use super::AppState;
use super::models::MediaKind;

#[test]
fn html_slide_deck_supports_step_and_meta() {
    let state = AppState::default();
    let snap = state
        .create_html_slide_deck(
            "AI Sermon Deck".into(),
            "live://html/file:/tmp/sermon.html".into(),
            true,
            false,
        )
        .unwrap();

    let item = snap.library.iter().find(|i| i.title == "AI Sermon Deck").unwrap().clone();
    let media_id = item.background_media_id.clone().unwrap();
    assert!(snap.media.iter().any(|m| m.id == media_id && m.kind == MediaKind::LiveInput));
    assert!(snap.schedule.iter().any(|s| s.item_id == item.id));

    let live1 = state.go_live_live(Some(item.id.clone()), Some(0)).unwrap();
    assert_eq!(live1.html_nav.active_media_id.as_deref(), Some(media_id.as_str()));

    let live2 = state.report_html_deck_meta_live(media_id.clone(), 5, 0).unwrap();
    assert_eq!(live2.html_nav.total_slides, 5);
    assert_eq!(live2.html_nav.current_slide, 0);

    let step1 = state.step_live_wrapped_live(1, false).unwrap();
    assert_eq!(step1.html_nav.action, "next");
    assert_eq!(step1.html_nav.current_slide, 1);

    let step_back = state.step_live_wrapped_live(-1, false).unwrap();
    assert_eq!(step_back.html_nav.action, "prev");
    assert_eq!(step_back.html_nav.current_slide, 0);

    let ctrl = state
        .control_live_html_live("goto".into(), Some(3), None, None, None, None, None)
        .unwrap();
    assert_eq!(ctrl.html_nav.current_slide, 3);
}
