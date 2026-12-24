use std::collections::HashMap;

use crate::db::Database;

use super::macro_models::{default_action_macros, ActionMacro};
use super::models::{
    default_screens, AudioDeckState, AudioPlaylist, AudioTrackMeta, CustomBackground,
    LuxoraConfig, LuxoraCue, MediaAsset, MediaIndexTag, OutputPlacement, OutputScreen,
    PresentationItem, PresentationTemplate, PropItem, RemoteConfig, ScheduleEntry, SlideTheme,
    SongIndexTag, TransitionConfig,
};
use super::prop_models::default_props;
use super::seed::{default_library, default_schedule, default_templates};

pub(super) struct HydratedData {
    pub items: Vec<PresentationItem>,
    pub media: Vec<MediaAsset>,
    pub templates: Vec<PresentationTemplate>,
    pub collections: Vec<String>,
    pub media_collections: Vec<String>,
    pub active_template_id: String,
    pub schedule: Vec<ScheduleEntry>,
    pub theme: SlideTheme,
    pub global_bg: Option<String>,
    pub global_bg_preset: Option<String>,
    pub logo_bg: Option<String>,
    pub placement: OutputPlacement,
    pub stage_placement: OutputPlacement,
    pub screens: Vec<OutputScreen>,
    pub web_port: u16,
    pub copy_media_on_import: bool,
    pub auto_open_output_on_live: bool,
    pub blackout_mutes_audio: bool, pub audio_fade_ms: u32, pub override_fade_ms: u32, pub clear_text_fade_ms: u32,
    pub remote_config: RemoteConfig,
    pub action_macros: Vec<ActionMacro>,
    pub transitions: TransitionConfig,
    pub audio_deck: AudioDeckState,
    pub audio_playlists: Vec<AudioPlaylist>,
    pub audio_meta: HashMap<String, AudioTrackMeta>,
    pub props: Vec<PropItem>,
    pub luxora_config: LuxoraConfig,
    pub luxora_cues: HashMap<String, LuxoraCue>,
    pub custom_backgrounds: Vec<CustomBackground>,
    pub media_tags: HashMap<String, MediaIndexTag>,
    pub song_tags: HashMap<String, SongIndexTag>,
}

pub(super) fn default_media_collections() -> Vec<String> {
    vec!["Motion BG".into(), "Bumper".into(), "BGM".into()]
}

fn load_bool_kv(db: &Database, key: &str, default_val: bool) -> bool {
    match db.load_kv(key).ok().flatten().as_deref() {
        Some("1") | Some("true") => true,
        Some("0") | Some("false") => false,
        _ => default_val,
    }
}

pub(super) fn hydrate_from_db(db: Option<&Database>) -> HydratedData {
    let Some(db) = db else {
        return HydratedData {
            items: default_library(),
            media: vec![],
            templates: default_templates(),
            collections: vec!["Praise".into(), "Worship".into()],
            media_collections: default_media_collections(),
            active_template_id: "tpl-worship".into(),
            schedule: default_schedule(),
            theme: SlideTheme::default(),
            global_bg: None,
            global_bg_preset: None,
            logo_bg: None,
            placement: OutputPlacement::Auto,
            stage_placement: OutputPlacement::Auto,
            screens: default_screens(OutputPlacement::Auto, OutputPlacement::Auto),
            web_port: 4242,
            copy_media_on_import: true,
            auto_open_output_on_live: true,
            blackout_mutes_audio: false, audio_fade_ms: 1400, override_fade_ms: 600, clear_text_fade_ms: 300,
            remote_config: RemoteConfig::default(),
            action_macros: default_action_macros(),
            transitions: TransitionConfig::default(),
            audio_deck: AudioDeckState::default(),
            audio_playlists: vec![],
            audio_meta: HashMap::new(),
            props: default_props(),
            luxora_config: LuxoraConfig::default(),
            luxora_cues: HashMap::new(),
            custom_backgrounds: vec![],
            media_tags: HashMap::new(),
            song_tags: HashMap::new(),
        };
    };

    let mut items = db.load_items().unwrap_or_default();
    let seed_dismissed = db.load_kv("seed_dismissed").ok().flatten().as_deref() == Some("1");
    if items.is_empty() && !seed_dismissed {
        items = default_library();
        let _ = db.save_items_bulk(&items);
    }

    let mut templates = db.load_templates().unwrap_or_default();
    if templates.is_empty() {
        templates = default_templates();
        for tpl in &templates { let _ = db.save_template(tpl); }
    } else if !load_bool_kv(db, "fx_presets_seeded", false) {
        for def_tpl in default_templates() {
            if matches!(def_tpl.id.as_str(), "tpl-cinema-glow" | "tpl-stage-3d") && !templates.iter().any(|t| t.id == def_tpl.id) {
                let _ = db.save_template(&def_tpl);
                templates.push(def_tpl);
            }
        }
        let _ = db.save_kv("fx_presets_seeded", "1");
    }
    let active_template_id = db
        .load_kv("active_template_id")
        .ok()
        .flatten()
        .filter(|id| templates.iter().any(|t| &t.id == id))
        .unwrap_or_else(|| templates[0].id.clone());

    let media = db.load_media().unwrap_or_default();
    let collections = db
        .load_kv("collections")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
        .unwrap_or_else(|| vec!["Praise".into(), "Worship".into()]);
    let media_collections = db
        .load_kv("media_collections")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
        .unwrap_or_else(default_media_collections);
    let mut schedule = db
        .load_kv("schedule")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<Vec<ScheduleEntry>>(&s).ok())
        .unwrap_or_default();
    super::seed_motion::ensure_motion_showcase(db, &mut items, &mut schedule, seed_dismissed);
    super::seed_natal_schedules::ensure_natal_2026(db, &mut items, &mut schedule);
    let theme = db
        .load_kv("theme")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<SlideTheme>(&s).ok())
        .unwrap_or_default();
    let global_bg = db.load_kv("global_bg_media_id").ok().flatten().filter(|s| !s.is_empty());
    let global_bg_preset = db.load_kv("global_bg_preset").ok().flatten().filter(|s| !s.is_empty());
    let logo_bg = db.load_kv("logo_media_id").ok().flatten().filter(|s| !s.is_empty());
    let placement = db
        .load_kv("output_placement")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<OutputPlacement>(&s).ok())
        .unwrap_or(OutputPlacement::Auto);
    let stage_placement = db
        .load_kv("stage_placement")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<OutputPlacement>(&s).ok())
        .unwrap_or(OutputPlacement::Auto);
    let mut screens = db
        .load_kv("screens")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<Vec<OutputScreen>>(&s).ok())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default_screens(placement, stage_placement));
    for s in &mut screens {
        s.enabled = false;
    }
    let web_port = db
        .load_kv("web_port")
        .ok()
        .flatten()
        .and_then(|s| s.parse::<u16>().ok())
        .filter(|&p| p >= 1024)
        .unwrap_or(4242);

    let audio_fade_ms = db.load_kv("audio_fade_ms").ok().flatten().and_then(|s| s.parse::<u32>().ok()).map(|ms| ms.clamp(300, 5000)).unwrap_or(1400);
    let override_fade_ms = db.load_kv("override_fade_ms").ok().flatten().and_then(|s| s.parse::<u32>().ok()).map(|ms| ms.clamp(0, 3000)).unwrap_or(600);
    let clear_text_fade_ms = db.load_kv("clear_text_fade_ms").ok().flatten().and_then(|s| s.parse::<u32>().ok()).map(|ms| ms.clamp(0, 2000)).unwrap_or(300);

    let remote_config = db
        .load_kv("remote_config")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<RemoteConfig>(&s).ok())
        .unwrap_or_default();

    let action_macros = db
        .load_kv("action_macros")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<Vec<ActionMacro>>(&s).ok())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(default_action_macros);
    let transitions = db
        .load_kv("transitions")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<TransitionConfig>(&s).ok())
        .unwrap_or_default();
    let audio_playlists = db
        .load_kv("audio_playlists")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<Vec<AudioPlaylist>>(&s).ok())
        .unwrap_or_default();
    let audio_meta = db
        .load_kv("audio_track_meta")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<HashMap<String, AudioTrackMeta>>(&s).ok())
        .unwrap_or_default();
    let mut audio_deck = db
        .load_kv("audio_deck_state")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<AudioDeckState>(&s).ok())
        .unwrap_or_default();
    audio_deck.queue.retain(|id| media.iter().any(|m| &m.id == id));
    audio_deck.playing = false;
    audio_deck.fade_out_nonce = 0;
    audio_deck.seek_nonce = 0;
    audio_deck.seek_seconds = 0.0;
    if let Some(ref tid) = audio_deck.track_id {
        if let Some(pos) = audio_deck.queue.iter().position(|id| id == tid) {
            audio_deck.queue_index = pos;
        } else {
            audio_deck.track_id = audio_deck.queue.first().cloned();
            audio_deck.queue_index = 0;
        }
    } else if let Some(first) = audio_deck.queue.first().cloned() {
        audio_deck.track_id = Some(first);
        audio_deck.queue_index = 0;
    }

    let props = match db.load_props().ok().flatten() {
        Some(list) => list,
        None => {
            let seeded = default_props();
            let _ = db.save_props(&seeded);
            seeded
        }
    };

    let luxora_config = db
        .load_kv("luxora_config")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<LuxoraConfig>(&s).ok())
        .unwrap_or_default();
    let luxora_cues = db
        .load_kv("luxora_cues")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<HashMap<String, LuxoraCue>>(&s).ok())
        .unwrap_or_default();
    let custom_backgrounds = db
        .load_kv("custom_backgrounds")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<Vec<CustomBackground>>(&s).ok())
        .unwrap_or_default();
    let media_tags = db
        .load_kv("media_tags")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<HashMap<String, MediaIndexTag>>(&s).ok())
        .unwrap_or_default();
    let song_tags = db
        .load_kv("song_tags")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str::<HashMap<String, SongIndexTag>>(&s).ok())
        .unwrap_or_default();

    HydratedData {
        items, media, templates, collections, media_collections, active_template_id,
        schedule, theme, global_bg, global_bg_preset, logo_bg, placement, stage_placement, screens, web_port,
        copy_media_on_import: load_bool_kv(db, "copy_media_on_import", true),
        auto_open_output_on_live: load_bool_kv(db, "auto_open_output_on_live", true),
        blackout_mutes_audio: load_bool_kv(db, "blackout_mutes_audio", false),
        audio_fade_ms, override_fade_ms, clear_text_fade_ms, remote_config, action_macros, transitions, audio_deck, audio_playlists, audio_meta, props,
        luxora_config, luxora_cues, custom_backgrounds, media_tags, song_tags,
    }
}
