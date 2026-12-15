use std::collections::HashSet;

use super::index_models::{
    AutoMatchReport, MediaBrightness, MediaCategoryTag, MediaIndexTag, SongIndexTag, WorshipMood,
    WorshipTempo,
};
use super::models::{MediaAsset, MediaKind, PresentationItem, ProjectionSnapshot};
use super::projection::{build_snapshot, AppState, EngineData};

const THEME_RULES: &[(&str, &[&str])] = &[
    ("christmas", &["natal", "christmas", "palungan", "betlehem", "bethlehem", "bintang timur", "malam kudus", "silent night", "immanuel", "emanuel", "gembala", "manger", "noel", "advent"]),
    ("easter", &["paskah", "easter", "bangkit", "kubur kosong", "empty tomb", "kebangkitan", "risen", "resurrection", "jumat agung", "maut dikalahkan"]),
    ("cross", &["salib", "cross", "golgota", "kalvari", "calvary", "darah", "blood", "mahkota duri", "tercurah"]),
    ("fire", &["api", "fire", "roh kudus", "holy spirit", "urapan", "anoint", "pencurahan", "pentecost", "menyala", "flame"]),
    ("water", &["sungai", "river", "air hidup", "laut", "ocean", "gelombang", "rusa", "hujan", "rain", "water"]),
    ("sky", &["langit", "sky", "awan", "cloud", "angkasa", "rajawali", "eagle", "heaven", "surga"]),
    ("light", &["terang", "light", "cahaya", "fajar", "dawn", "kemuliaan", "glory", "bersinar", "shine", "rays"]),
    ("nature", &["gunung", "mountain", "bukit", "lembah", "ciptaan", "creation", "semesta", "bintang", "star"]),
    ("prayer", &["doa", "prayer", "hadirat", "presence", "bersujud", "hening", "serahkan", "surrender", "pulihkan", "hatiku", "kudus", "holy"]),
    ("thanksgiving", &["syukur", "thank", "sorak", "rejoice", "menari", "dance", "tepuk tangan", "haleluya", "hallelujah", "sukacita", "joy"]),
];

const FAST_WORDS: &[&str] = &["sorak", "menari", "tepuk tangan", "bersorak", "rejoice", "dance", "celebrate", "praise", "haleluya", "hari ini harinya"];
const SLOW_WORDS: &[&str] = &["hening", "bersujud", "hadirat", "salib", "darah", "serahkan", "pulihkan", "rindu", "tenang", "surrender", "holy", "silent"];

pub(super) fn infer_song_tag_heuristic(item: &PresentationItem, now_ms: u64) -> SongIndexTag {
    let mut text = format!("{} {} ", item.title, item.author).to_lowercase();
    for s in &item.slides {
        text.push_str(&s.lines.to_lowercase());
        text.push(' ');
    }
    let cols_lower: Vec<String> = item.collections.iter().map(|c| c.to_lowercase()).collect();
    let mut themes = Vec::new();
    for (tag, kws) in THEME_RULES {
        if kws.iter().any(|k| text.contains(k)) && themes.len() < 3 {
            themes.push((*tag).to_string());
        }
    }
    let seasonal = if themes.iter().any(|t| t == "christmas") || cols_lower.iter().any(|c| c.contains("natal")) { Some("christmas".into()) }
        else if themes.iter().any(|t| t == "easter" || t == "cross") || cols_lower.iter().any(|c| c.contains("paskah")) { Some("easter".into()) }
        else { None };
    let fast_hits = FAST_WORDS.iter().filter(|k| text.contains(**k)).count();
    let slow_hits = SLOW_WORDS.iter().filter(|k| text.contains(**k)).count();
    let tempo = if cols_lower.iter().any(|c| c.contains("praise")) || fast_hits > slow_hits {
        WorshipTempo::Fast
    } else if cols_lower.iter().any(|c| c.contains("worship")) || slow_hits > fast_hits {
        WorshipTempo::Slow
    } else {
        WorshipTempo::Medium
    };
    let mood = if seasonal.as_deref() == Some("christmas") {
        WorshipMood::Celebration
    } else if themes.iter().any(|t| t == "cross" || t == "easter") {
        WorshipMood::Solemn
    } else if tempo == WorshipTempo::Fast {
        WorshipMood::Praise
    } else {
        WorshipMood::Worship
    };
    let palette = if themes.iter().any(|t| t == "cross" || t == "easter") {
        "crimson"
    } else if themes.iter().any(|t| t == "christmas" || t == "fire" || t == "light") {
        "warm_gold"
    } else if themes.iter().any(|t| t == "water" || t == "sky") {
        "deep_blue"
    } else {
        "dark"
    };
    SongIndexTag { mood, tempo, themes, palette: palette.into(), seasonal, indexed_at_ms: now_ms, source: "heuristic".into() }
}

pub(super) fn infer_media_tag_heuristic(asset: &MediaAsset, now_ms: u64) -> MediaIndexTag {
    let low = asset.name.to_lowercase();
    let category = if low.contains("karaoke") || low.contains("lyric") || low.contains("lirik") || low.contains("minus one") {
        MediaCategoryTag::Karaoke
    } else if low.contains("countdown") || low.contains("timer") {
        MediaCategoryTag::Countdown
    } else if low.contains("sermon") || low.contains("khotbah") || low.contains("bumper") {
        MediaCategoryTag::SermonClip
    } else {
        MediaCategoryTag::MotionBg
    };
    let mut themes = Vec::new();
    for (tag, kws) in THEME_RULES {
        if kws.iter().any(|k| low.contains(k)) && themes.len() < 3 {
            themes.push((*tag).to_string());
        }
    }
    if low.contains("particle") || low.contains("dust") || low.contains("bokeh") {
        if themes.len() < 3 && !themes.iter().any(|t| t == "particles") { themes.push("particles".into()); }
    }
    let tempo = if low.contains("fast") || low.contains("upbeat") || low.contains("praise") {
        WorshipTempo::Fast
    } else if low.contains("slow") || low.contains("calm") || low.contains("worship") {
        WorshipTempo::Slow
    } else {
        WorshipTempo::Medium
    };
    let mood = if themes.iter().any(|t| t == "christmas") {
        WorshipMood::Celebration
    } else if themes.iter().any(|t| t == "cross" || t == "easter") {
        WorshipMood::Solemn
    } else if tempo == WorshipTempo::Fast {
        WorshipMood::Praise
    } else {
        WorshipMood::Worship
    };
    let palette = if low.contains("gold") || low.contains("amber") || low.contains("fire") {
        "warm_gold"
    } else if low.contains("red") || low.contains("crimson") || low.contains("blood") {
        "crimson"
    } else if low.contains("blue") || low.contains("ocean") || low.contains("sky") {
        "deep_blue"
    } else if low.contains("green") || low.contains("emerald") || low.contains("forest") {
        "emerald"
    } else if low.contains("purple") || low.contains("violet") {
        "purple"
    } else {
        "dark"
    };
    MediaIndexTag { category, mood, tempo, themes, palette: palette.into(), brightness: MediaBrightness::Dark, indexed_at_ms: now_ms, source: "heuristic".into() }
}

fn push_unique_group(groups: &mut Vec<String>, registry: &mut Vec<String>, name: &str) {
    if !groups.iter().any(|g| g == name) { groups.push(name.to_string()); }
    if !registry.iter().any(|g| g == name) { registry.push(name.to_string()); }
}

fn apply_media_groups(asset: &mut MediaAsset, tag: &MediaIndexTag, registry: &mut Vec<String>) {
    let cat_group = match tag.category {
        MediaCategoryTag::MotionBg => "Motion BG",
        MediaCategoryTag::Karaoke => "Karaoke",
        MediaCategoryTag::Countdown => "Countdown",
        MediaCategoryTag::SermonClip => "Sermon Clip",
    };
    asset.collections.retain(|c| !matches!(c.as_str(), "Motion BG" | "Karaoke" | "Countdown" | "Sermon Clip"));
    push_unique_group(&mut asset.collections, registry, cat_group);
    if tag.themes.iter().any(|t| t == "christmas") { push_unique_group(&mut asset.collections, registry, "Natal"); }
    if tag.themes.iter().any(|t| t == "easter" || t == "cross") { push_unique_group(&mut asset.collections, registry, "Paskah"); }
}

fn apply_song_groups(item: &mut PresentationItem, tag: &SongIndexTag, registry: &mut Vec<String>) {
    let mood_group = match tag.mood {
        WorshipMood::Praise | WorshipMood::Celebration if tag.tempo == WorshipTempo::Fast => "Praise",
        WorshipMood::Solemn => "Salib & Perjamuan",
        _ => if tag.tempo == WorshipTempo::Fast { "Praise" } else { "Worship" },
    };
    push_unique_group(&mut item.collections, registry, mood_group);
    if tag.seasonal.as_deref() == Some("christmas") || tag.themes.iter().any(|t| t == "christmas") {
        push_unique_group(&mut item.collections, registry, "Natal");
    }
    if tag.seasonal.as_deref() == Some("easter") || tag.themes.iter().any(|t| t == "easter") {
        push_unique_group(&mut item.collections, registry, "Paskah");
    }
}

fn fallback_shader_for(tag: &SongIndexTag) -> &'static str {
    if tag.seasonal.as_deref() == Some("christmas") || tag.themes.iter().any(|t| t == "christmas") {
        return "shader:bethlehemStar?c1=0c1b2a&c2=1b4353&ac=fce3b4&spd=0.55&int=0.70&scl=1.00";
    }
    if tag.themes.iter().any(|t| t == "easter") {
        return "shader:doorway?c1=1a0e1a&c2=6b2d3b&ac=f4a261&spd=0.45&int=0.75&scl=1.00&sym=arch";
    }
    if tag.themes.iter().any(|t| t == "cross") {
        return "shader:paintedHill?c1=1a0e1a&c2=6b2d3b&ac=f4a261&spd=0.50&int=0.72&scl=1.00&sym=cross";
    }
    if tag.themes.iter().any(|t| t == "fire" || t == "light") {
        return "shader:shatteredSun?c1=0f0806&c2=36180d&ac=f59e0b&spd=0.55&int=0.78&scl=1.00&ang=28";
    }
    if tag.tempo == WorshipTempo::Fast || tag.mood == WorshipMood::Praise {
        return "shader:bokeh?c1=040814&c2=0e2a47&ac=22d3ee&spd=0.75&int=0.78&scl=1.10";
    }
    "shader:nebula?c1=0c1b2a&c2=1b4353&ac=fce3b4&spd=0.45&int=0.65&scl=1.00"
}

fn score_video_match(song: &SongIndexTag, vid: &MediaIndexTag, recent_penalty: i32) -> i32 {
    if vid.category != MediaCategoryTag::MotionBg { return -1000; }
    let theme_set: HashSet<&str> = vid.themes.iter().map(String::as_str).collect();
    let mut score = 0i32;
    for t in &song.themes {
        if theme_set.contains(t.as_str()) { score += 6; }
    }
    if song.mood == vid.mood { score += 4; }
    if song.tempo == vid.tempo { score += 3; }
    if !song.palette.is_empty() && song.palette == vid.palette { score += 2; }
    if song.seasonal.as_deref() == Some("christmas") && !theme_set.contains("christmas") { score -= 5; }
    score - recent_penalty
}

pub(super) fn persist_tags(db: Option<&crate::db::Database>, data: &EngineData) {
    let Some(db) = db else { return };
    if let Ok(raw) = serde_json::to_string(&data.media_tags) { let _ = db.save_kv("media_tags", &raw); }
    if let Ok(raw) = serde_json::to_string(&data.song_tags) { let _ = db.save_kv("song_tags", &raw); }
}

impl AppState {
    pub fn save_media_index_tags(&self, entries: Vec<(String, MediaIndexTag)>, apply_groups: bool) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let now = super::prop_ops::now_epoch_ms();
        let mut reg = data.media_collections.clone();
        for (id, mut tag) in entries {
            if tag.indexed_at_ms == 0 { tag.indexed_at_ms = now; }
            if apply_groups {
                if let Some(asset) = data.media.iter_mut().find(|m| m.id == id) {
                    apply_media_groups(asset, &tag, &mut reg);
                    if let Some(db) = &self.db { let _ = db.save_media(asset); }
                }
            }
            data.media_tags.insert(id, tag);
        }
        data.media_collections = reg;
        persist_tags(self.db.as_ref(), &data);
        if let Some(db) = &self.db {
            if let Ok(raw) = serde_json::to_string(&data.media_collections) { let _ = db.save_kv("media_collections", &raw); }
        }
        Ok(build_snapshot(&data))
    }

    pub fn save_song_index_tags(&self, entries: Vec<(String, SongIndexTag)>, apply_groups: bool) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let now = super::prop_ops::now_epoch_ms();
        let mut reg = data.collections.clone();
        for (id, mut tag) in entries {
            if tag.indexed_at_ms == 0 { tag.indexed_at_ms = now; }
            if apply_groups {
                if let Some(item) = data.library.iter_mut().find(|i| i.id == id) {
                    apply_song_groups(item, &tag, &mut reg);
                    if let Some(db) = &self.db { let _ = db.save_item(item); }
                }
            }
            data.song_tags.insert(id, tag);
        }
        data.collections = reg;
        persist_tags(self.db.as_ref(), &data);
        if let Some(db) = &self.db {
            if let Ok(raw) = serde_json::to_string(&data.collections) { let _ = db.save_kv("collections", &raw); }
        }
        Ok(build_snapshot(&data))
    }

    pub fn set_song_tempo(&self, item_id: String, tempo: WorshipTempo) -> Result<ProjectionSnapshot, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let now = super::prop_ops::now_epoch_ms();
        let mut tag = data.song_tags.get(&item_id).cloned().unwrap_or_else(|| {
            data.library.iter().find(|i| i.id == item_id).map(|i| infer_song_tag_heuristic(i, now)).unwrap_or(SongIndexTag {
                mood: WorshipMood::Worship, tempo, themes: vec![], palette: "dark".into(), seasonal: None, indexed_at_ms: now, source: "manual".into(),
            })
        });
        tag.tempo = tempo;
        tag.mood = if tempo == WorshipTempo::Fast { WorshipMood::Praise } else { WorshipMood::Worship };
        tag.source = "manual".into();
        tag.indexed_at_ms = now;
        data.song_tags.insert(item_id, tag);
        persist_tags(self.db.as_ref(), &data);
        Ok(build_snapshot(&data))
    }

    pub fn auto_match_schedule_backgrounds(&self, overwrite_existing: bool, allow_shader_fallback: bool) -> Result<AutoMatchReport, String> {
        let mut data = self.inner.write().map_err(|_| "State lock poisoned".to_string())?;
        let now = super::prop_ops::now_epoch_ms();
        let videos: Vec<(String, MediaIndexTag)> = data.media.iter()
            .filter(|m| m.file_exists && m.kind != MediaKind::LiveInput && (matches!(m.kind, MediaKind::BgVideo | MediaKind::ClipVideo) || m.mime.starts_with("video/")))
            .map(|m| (m.id.clone(), data.media_tags.get(&m.id).cloned().unwrap_or_else(|| infer_media_tag_heuristic(m, now))))
            .filter(|(_, t)| t.category == MediaCategoryTag::MotionBg)
            .collect();
        let schedule_ids: Vec<String> = data.schedule.iter().filter(|e| e.section_header.as_deref().unwrap_or("").is_empty()).map(|e| e.item_id.clone()).collect();
        let (mut matched_videos, mut matched_shaders, mut skipped) = (0usize, 0usize, 0usize);
        let mut recent: Vec<String> = Vec::new();
        for item_id in schedule_ids {
            let Some(pos) = data.library.iter().position(|i| i.id == item_id) else { continue };
            let item = &data.library[pos];
            if matches!(item.kind.as_str(), "video" | "image" | "presentation" | "announcement" | "live") { skipped += 1; continue; }
            let has_explicit = item.background_media_id.is_some() || item.background_preset.starts_with("shader:");
            if has_explicit && !overwrite_existing { skipped += 1; continue; }
            let stag = data.song_tags.get(&item_id).cloned().unwrap_or_else(|| infer_song_tag_heuristic(item, now));
            let best = videos.iter().map(|(vid, vtag)| {
                let pen = if recent.last().map(|r| r == vid).unwrap_or(false) { 8 } else if recent.contains(vid) { 4 } else { 0 };
                (vid.as_str(), score_video_match(&stag, vtag, pen))
            }).max_by_key(|x| x.1);
            if let Some((vid, _sc)) = best.filter(|(_, s)| *s >= 3) {
                let vid_id = vid.to_string();
                let item_mut = &mut data.library[pos];
                item_mut.background_media_id = Some(vid_id.clone());
                if let Some(db) = &self.db { let _ = db.save_item(item_mut); }
                recent.push(vid_id);
                if recent.len() > 2 { recent.remove(0); }
                matched_videos += 1;
            } else if allow_shader_fallback {
                let item_mut = &mut data.library[pos];
                item_mut.background_media_id = None;
                item_mut.background_preset = fallback_shader_for(&stag).to_string();
                if let Some(db) = &self.db { let _ = db.save_item(item_mut); }
                matched_shaders += 1;
            } else { skipped += 1; }
        }
        Ok(AutoMatchReport { matched_videos, matched_shaders, skipped, snapshot: build_snapshot(&data) })
    }
}
