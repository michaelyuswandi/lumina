use crate::db::Database;

use super::models::{HorizontalAlign, PresentationItem, ScheduleEntry, Slide, TextAlignMode};
use super::seed_christmas::{gloria_christmas, karna_cinta, kesukaan_bagi_dunia};
use super::seed_motion_extra::{di_malam_sunyi_bergema, hai_mari_berhimpun};
use super::theme_models::{
    SlideTransitionType, SongStyleOverride, TextExitStyle, TextFinishStyle, TextIdleMotion,
    TextRenderMode,
};

const DPB_ISLANDS_1: &str = "shader:livingImage?c1=051424&c2=123854&ac=fbbf24&spd=0.90&int=1.14&scl=1.02&ang=35&dim=0.10&v=2&aud=1&img=%2Fbg%2Fdpb-islands.jpg&mot=angelicRays";
const DPB_ISLANDS_2: &str = "shader:livingImage?c1=051424&c2=123854&ac=fde047&spd=0.92&int=1.14&scl=1.02&ang=35&dim=0.10&v=2&aud=1&img=%2Fbg%2Fdpb-islands.jpg&mot=goldDust";
const DPB_C1_STAR: &str = "shader:gloriaStarburst?c1=051424&c2=123854&ac=fbbf24&spd=0.94&int=1.12&scl=1.02&dim=0.10&aud=1";
const DPB_C2_TRIUMPH: &str = "shader:triumphBurst?c1=120a04&c2=422808&ac=fde047&spd=0.96&int=1.14&scl=1.04&dim=0.10&aud=1";
const DPB_HOST_1: &str = "shader:livingImage?c1=071026&c2=19305e&ac=fde047&spd=0.92&int=1.14&scl=1.02&ang=330&dim=0.10&v=2&aud=1&img=%2Fbg%2Fdpb-heaven-host.jpg&mot=angelicRays";
const DPB_HOST_2: &str = "shader:livingImage?c1=071026&c2=19305e&ac=fbbf24&spd=0.90&int=1.14&scl=1.02&ang=330&dim=0.10&v=2&aud=1&img=%2Fbg%2Fdpb-heaven-host.jpg&mot=starlight";
const DPB_EARTH_1: &str = "shader:livingImage?c1=090b17&c2=262845&ac=fef08a&spd=0.94&int=1.14&scl=1.02&ang=0&dim=0.10&v=2&aud=1&img=%2Fbg%2Fdpb-earth-glory.jpg&mot=angelicRays";
const DPB_EARTH_2: &str = "shader:livingImage?c1=090b17&c2=262845&ac=fbbf24&spd=0.96&int=1.16&scl=1.02&ang=0&dim=0.10&v=2&aud=1&img=%2Fbg%2Fdpb-earth-glory.jpg&mot=candleGold";

pub(crate) fn motion_slide_fx(
    id: &str,
    label: &str,
    group_label: &str,
    group_color: &str,
    lines: &str,
    bg_preset: &str,
    tx: SlideTransitionType,
    transition_ms: Option<u32>,
    text_finish: Option<TextFinishStyle>,
) -> Slide {
    Slide {
        id: id.into(),
        label: label.into(),
        lines: lines.into(),
        background_preset: Some(bg_preset.into()),
        group_label: Some(group_label.into()),
        group_color: Some(group_color.into()),
        style_override: Some(SongStyleOverride {
            transition_type: Some(tx),
            transition_ms,
            text_finish,
            ..Default::default()
        }),
        ..Default::default()
    }
}

pub(crate) fn motion_slide(
    id: &str,
    label: &str,
    group_label: &str,
    group_color: &str,
    lines: &str,
    bg_preset: &str,
    tx: SlideTransitionType,
) -> Slide {
    motion_slide_fx(id, label, group_label, group_color, lines, bg_preset, tx, None, None)
}

/// Built-in 8-slide complete 3-verse Motion Lyric showcase for KJ 123 ("Dari Pulau dan Benua").
pub fn dari_pulau_dan_benua() -> PresentationItem {
    let (v1, ch, v2, v3) = ("#3b82f6", "#ec4899", "#8b5cf6", "#f59e0b");
    PresentationItem {
        id: "song-dari-pulau-dan-benua".into(),
        title: "Dari Pulau dan Benua (Motion)".into(),
        kind: "song".into(),
        author: "Kidung Jemaat 123 · Motion Lyric".into(),
        background_preset: DPB_ISLANDS_1.into(),
        is_favorite: true,
        collections: vec!["Worship".into(), "Motion Lyrics".into()],
        style_override: Some(SongStyleOverride {
            font_family: Some("geometric".into()),
            font_size_px: Some(60),
            font_weight: Some(800),
            text_color: Some("#ffffff".into()),
            uppercase: Some(true),
            line_height: Some(1.24),
            horizontal_align: Some(HorizontalAlign::Center),
            text_align: Some(TextAlignMode::Lower),
            outline_px: Some(0.4),
            outline_color: Some("#080b12".into()),
            shadow_strength: Some(0.96),
            scrim_opacity: Some(0.24),
            render_mode: Some(TextRenderMode::Kinetic),
            transition_type: Some(SlideTransitionType::WordRise),
            transition_ms: Some(300),
            line_stagger_ms: Some(40),
            text_finish: Some(TextFinishStyle::Glow),
            glow_strength: Some(0.34),
            depth_3d_px: Some(0.0),
            exit_style: Some(TextExitStyle::DriftUp),
            exit_ms: Some(160),
            idle_motion: Some(TextIdleMotion::Float),
            bg_transition_ms: Some(520),
            ..Default::default()
        }),
        slides: vec![
            motion_slide_fx("dpb-01", "V1", "Bait 1", v1, "Dari pulau dan benua\nTerdengar selalu terus", DPB_ISLANDS_1, SlideTransitionType::WordRise, Some(300), Some(TextFinishStyle::Glow)),
            motion_slide_fx("dpb-02", "V1", "Bait 1", v1, "Lagu pujian semua\nBagi nama Penebus", DPB_ISLANDS_2, SlideTransitionType::SweepWipe, Some(300), Some(TextFinishStyle::Glow)),
            motion_slide_fx("dpb-03", "C", "Chorus", ch, "Gloria\nIn Excelsis Deo", DPB_C1_STAR, SlideTransitionType::ChorusEcho, Some(330), Some(TextFinishStyle::Glow)),
            motion_slide_fx("dpb-04", "C", "Chorus", ch, "Gloria\nMuliakan Tuhan", DPB_C2_TRIUMPH, SlideTransitionType::LetterCascade, Some(340), Some(TextFinishStyle::ReflectiveGlass)),
            motion_slide_fx("dpb-05", "V2", "Bait 2", v2, "Tinggi-tinggi dalam Surga\nTentera Tuhan yang kudus", DPB_HOST_1, SlideTransitionType::StaggerLines, Some(320), Some(TextFinishStyle::Glow)),
            motion_slide_fx("dpb-06", "V2", "Bait 2", v2, "Tak lelah menyanyi juga\ndi hadapan Penebus", DPB_HOST_2, SlideTransitionType::WordRise, Some(300), Some(TextFinishStyle::Glow)),
            motion_slide_fx("dpb-07", "V3", "Bait 3", v3, "Laskar Tuhan yang perkasa\nTinggikan panglima-Nya", DPB_EARTH_1, SlideTransitionType::HorizonSplit, Some(310), Some(TextFinishStyle::ReflectiveGlass)),
            motion_slide_fx("dpb-08", "V3", "Bait 3", v3, "Pujian Surga dan dunia\nSemua diterima-Nya", DPB_EARTH_2, SlideTransitionType::LetterCascade, Some(340), Some(TextFinishStyle::ReflectiveGlass)),
        ],
        ..Default::default()
    }
}

pub fn all_motion_showcases() -> Vec<PresentationItem> {
    vec![
        di_malam_sunyi_bergema(),
        hai_mari_berhimpun(),
        kesukaan_bagi_dunia(),
        gloria_christmas(),
        dari_pulau_dan_benua(),
        karna_cinta(),
    ]
}

fn schedule_has_song_title(schedule: &[ScheduleEntry], items: &[PresentationItem], title: &str) -> bool {
    let base = title.strip_suffix(" (Motion)").unwrap_or(title).trim();
    schedule.iter().any(|e| {
        items.iter().find(|i| i.id == e.item_id).is_some_and(|it| {
            let it_base = it.title.strip_suffix(" (Motion)").unwrap_or(&it.title).trim();
            it_base.eq_ignore_ascii_case(base)
        })
    })
}

fn upsert_showcase_song(
    db: &Database,
    items: &mut Vec<PresentationItem>,
    schedule: &mut Vec<ScheduleEntry>,
    song: PresentationItem,
    entry_id: &str,
    kv_key: &str,
    schedule_idx: usize,
) {
    if db.load_kv(kv_key).ok().flatten().as_deref() == Some("1") {
        return;
    }
    let _ = db.save_item(&song);
    if let Some(pos) = items.iter().position(|i| i.id == song.id) {
        items[pos] = song.clone();
    } else {
        items.insert(0, song.clone());
    }
    if !schedule.iter().any(|e| e.item_id == song.id) && !schedule_has_song_title(schedule, items, &song.title) {
        let idx = schedule_idx.min(schedule.len());
        schedule.insert(
            idx,
            ScheduleEntry {
                entry_id: entry_id.into(),
                item_id: song.id,
                inline_item: None,
                section_header: None,
                section_color: None,
                on_live_prop_actions: vec![],
            },
        );
        let _ = db.save_schedule(schedule);
    }
    let _ = db.save_kv(kv_key, "1");
}

pub fn ensure_motion_showcase(
    db: &Database,
    items: &mut Vec<PresentationItem>,
    schedule: &mut Vec<ScheduleEntry>,
    _seed_dismissed: bool,
) {
    upsert_showcase_song(db, items, schedule, karna_cinta(), "sch-kct", "motion_showcase_karna_cinta_v1_seeded", 0);
    upsert_showcase_song(db, items, schedule, dari_pulau_dan_benua(), "sch-dpb", "motion_showcase_v5_seeded", 0);
    upsert_showcase_song(db, items, schedule, gloria_christmas(), "sch-glr", "motion_showcase_gloria_v1_seeded", 0);
    upsert_showcase_song(db, items, schedule, kesukaan_bagi_dunia(), "sch-kbd", "motion_showcase_kesukaan_v1_seeded", 0);
    upsert_showcase_song(db, items, schedule, hai_mari_berhimpun(), "sch-hmb", "motion_showcase_hai_mari_v3_seeded", 0);
    upsert_showcase_song(db, items, schedule, di_malam_sunyi_bergema(), "sch-msb", "motion_showcase_di_malam_v7_seeded", 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn showcase_song_has_8_complete_painting_slides_and_roundtrips() {
        let song = dari_pulau_dan_benua();
        assert_eq!(song.slides.len(), 8);
        assert_eq!(song.slides[2].lines, "Gloria\nIn Excelsis Deo");
        assert_eq!(song.slides[6].lines, "Laskar Tuhan yang perkasa\nTinggikan panglima-Nya");
        let ov = song.style_override.as_ref().unwrap();
        assert_eq!(ov.text_align, Some(TextAlignMode::Lower));
        assert_eq!(ov.idle_motion, Some(TextIdleMotion::Float));
        let json = serde_json::to_string(&song).unwrap();
        let back: PresentationItem = serde_json::from_str(&json).unwrap();
        assert_eq!(back.slides.len(), 8);
        assert_eq!(
            back.slides[2].style_override.as_ref().unwrap().transition_type,
            Some(SlideTransitionType::ChorusEcho)
        );
    }
}
