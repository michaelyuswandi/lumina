use super::projection::AppState;
use super::prop_models::{PropItem, PropRouting};
use super::prop_ops::apply_toggle_prop;

fn sample_prop(id: &str, name: &str, group: Option<&str>, auto_clear: Option<u32>) -> PropItem {
    PropItem {
        id: id.into(),
        name: name.into(),
        category: "Notice".into(),
        elements: vec![],
        enter_transition: Default::default(),
        exit_transition: None,
        auto_clear_sec: auto_clear,
        mutex_group: group.map(str::to_string),
        z_order: 10,
        routing: PropRouting::default(),
        override_policy: Default::default(),
        hotkey: None,
        updated_at_ms: 0,
    }
}

#[test]
fn props_toggle_and_mutex_group_switch() {
    let state = AppState::default();
    state.upsert_prop(sample_prop("p-a", "Speaker A", Some("lower-third"), None)).unwrap();
    state.upsert_prop(sample_prop("p-b", "Speaker B", Some("lower-third"), None)).unwrap();
    state.upsert_prop(sample_prop("p-logo", "Logo", Some("corner"), None)).unwrap();

    let s1 = state.toggle_prop("p-a", Some(true)).unwrap();
    assert!(s1.active_props.iter().any(|a| a.prop_id == "p-a"));

    let s2 = state.toggle_prop("p-logo", Some(true)).unwrap();
    assert_eq!(s2.active_props.len(), 2);

    // Turning on p-b in same mutex group "lower-third" replaces p-a while keeping p-logo
    let s3 = state.toggle_prop("p-b", Some(true)).unwrap();
    assert!(!s3.active_props.iter().any(|a| a.prop_id == "p-a"));
    assert!(s3.active_props.iter().any(|a| a.prop_id == "p-b"));
    assert!(s3.active_props.iter().any(|a| a.prop_id == "p-logo"));

    // Clear only "lower-third" group
    let s4 = state.clear_all_props(Some("lower-third".into())).unwrap();
    assert_eq!(s4.active_props.len(), 1);
    assert_eq!(s4.active_props[0].prop_id, "p-logo");
}

#[test]
fn props_auto_clear_reaper_expires_at_epoch() {
    let state = AppState::default();
    state.upsert_prop(sample_prop("p-short", "Short Notice", None, Some(5))).unwrap();
    state.upsert_prop(sample_prop("p-perm", "Permanent", None, None)).unwrap();

    {
        let mut data = state.inner.write().unwrap();
        apply_toggle_prop(&mut data, "p-short", Some(true), 10_000).unwrap();
        apply_toggle_prop(&mut data, "p-perm", Some(true), 10_000).unwrap();
    }

    assert!(state.reap_expired_props(14_999).is_none());
    let reaped = state.reap_expired_props(15_000).expect("should reap expired prop");
    assert_eq!(reaped.active_props.len(), 1);
    assert_eq!(reaped.active_props[0].prop_id, "p-perm");
}

#[test]
fn props_backward_compat_snapshot_deserialize() {
    let snap = AppState::default().snapshot().unwrap();
    let mut json = serde_json::to_value(&snap).unwrap();
    if let Some(obj) = json.as_object_mut() {
        obj.remove("props");
        obj.remove("activeProps");
    }
    let parsed: super::models::ProjectionSnapshot = serde_json::from_value(json).unwrap();
    assert!(parsed.props.is_empty());
    assert!(parsed.active_props.is_empty());
}
