use std::fs;

use super::models::CustomBackground;
use super::projection::AppState;
use super::prop_models::{PropItem, PropRouting};

fn test_prop(id: &str) -> PropItem {
    PropItem {
        id: id.into(),
        name: format!("Prop {id}"),
        category: "Notice".into(),
        elements: vec![],
        enter_transition: Default::default(),
        exit_transition: None,
        auto_clear_sec: None,
        mutex_group: None,
        z_order: 1,
        routing: PropRouting::default(),
        override_policy: Default::default(),
        hotkey: None,
        updated_at_ms: 0,
    }
}

#[test]
fn batch_delete_songs_media_bgs_props_and_templates() {
    let state = AppState::default();

    // 1. Batch delete songs (including live/preview cleanup)
    let before_songs = state.snapshot().unwrap();
    let song_ids: Vec<String> = before_songs.library.iter().take(2).map(|i| i.id.clone()).collect();
    assert_eq!(song_ids.len(), 2);
    state.go_live(Some(song_ids[0].clone()), Some(0)).unwrap();
    let after_songs = state.delete_songs_many(song_ids.clone()).unwrap();
    assert_eq!(after_songs.library.len(), before_songs.library.len() - 2);
    assert!(after_songs.live.item.is_none());
    for id in &song_ids {
        assert!(!after_songs.library.iter().any(|i| &i.id == id));
    }

    // 2. Batch delete media
    let base = std::env::temp_dir().join(format!("lumina-batch-del-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let f1 = base.join("a.png");
    let f2 = base.join("b.png");
    fs::write(&f1, b"png-a").unwrap();
    fs::write(&f2, b"png-b").unwrap();
    let imported = state
        .import_media_paths(vec![f1.to_string_lossy().into(), f2.to_string_lossy().into()], None)
        .unwrap();
    let media_ids: Vec<String> = imported.media.iter().take(2).map(|m| m.id.clone()).collect();
    assert_eq!(media_ids.len(), 2);
    state.set_background_media(Some(media_ids[0].clone()), None, None).unwrap();
    let after_media = state.remove_media_many(media_ids.clone()).unwrap();
    assert!(after_media.global_bg_media_id.is_none());
    for id in &media_ids {
        assert!(!after_media.media.iter().any(|m| &m.id == id));
    }
    let _ = fs::remove_dir_all(&base);

    // 3. Batch delete custom backgrounds
    for id in ["bg-1", "bg-2", "bg-3"] {
        state
            .upsert_custom_background(CustomBackground {
                id: id.into(),
                name: id.into(),
                category: "light".into(),
                preset: "shader:aurora".into(),
                favorite: false,
                text_color: None,
                scrim_opacity: None,
            })
            .unwrap();
    }
    let after_bgs = state.delete_custom_backgrounds_many(vec!["bg-1".into(), "bg-3".into()]).unwrap();
    assert_eq!(after_bgs.custom_backgrounds.len(), 1);
    assert_eq!(after_bgs.custom_backgrounds[0].id, "bg-2");

    // 4. Batch delete props (clears active_props too)
    let base_props = state.snapshot().unwrap().props.len();
    state.upsert_prop(test_prop("pr-1")).unwrap();
    state.upsert_prop(test_prop("pr-2")).unwrap();
    state.upsert_prop(test_prop("pr-3")).unwrap();
    state.toggle_prop("pr-1", Some(true)).unwrap();
    let after_props = state.delete_props_many(vec!["pr-1".into(), "pr-2".into()]).unwrap();
    assert_eq!(after_props.props.len(), base_props + 1);
    assert!(after_props.props.iter().any(|p| p.id == "pr-3"));
    assert!(!after_props.active_props.iter().any(|a| a.prop_id == "pr-1"));

    // 5. Batch delete templates enforces at-least-one-remains guard
    let all_tpl_ids: Vec<String> = state.snapshot().unwrap().templates.iter().map(|t| t.id.clone()).collect();
    assert!(state.delete_templates_many(all_tpl_ids.clone()).is_err());
    let to_del = all_tpl_ids[..all_tpl_ids.len() - 1].to_vec();
    let after_tpls = state.delete_templates_many(to_del).unwrap();
    assert_eq!(after_tpls.templates.len(), 1);
    assert_eq!(after_tpls.templates[0].id, *all_tpl_ids.last().unwrap());
}
