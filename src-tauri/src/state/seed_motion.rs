use crate::db::Database;

use super::models::{PresentationItem, ScheduleEntry, Slide};
use super::seed_motion_extra::{di_malam_sunyi_bergema, hai_mari_berhimpun};
use super::theme_models::{
    SlideTransitionType, SongStyleOverride, TextExitStyle, TextFinishStyle, TextIdleMotion,
    TextRenderMode,
};

const BG_V1_FRAME: &str = "shader:artDecoFrame?c1=041810&c2=0c3d28&ac=eab308&spd=0.80&int=0.95&scl=1.00&dim=0.06";
const BG_V1_SILK: &str = "shader:goldSparkle?c1=041810&c2=0e442c&ac=f59e0b&spd=0.78&int=0.95&scl=1.00&dim=0.08";
const BG_C1_STAR: &str = "shader:gloriaStarburst?c1=050a1c&c2=16295c&ac=fbbf24&spd=0.86&int=0.98&scl=1.00&dim=0.06";
const BG_C1_BARS: &str = "shader:goldVerticalBars?c1=050a1c&c2=14234f&ac=fde047&spd=0.88&int=0.95&scl=1.00&dim=0.06";
const BG_V2_CATH: &str = "shader:celestialCathedral?c1=04121d&c2=0d374f&ac=f5d061&spd=0.76&int=0.95&scl=1.00&dim=0.07";
const BG_V2_AUR: &str = "shader:aurora?c1=04121d&c2=0c3347&ac=fbbf24&spd=0.72&int=0.90&scl=1.00&dim=0.08";
const BG_C2_CRIMSON: &str = "shader:gloriaStarburst?c1=13060d&c2=3d1228&ac=fbbf24&spd=0.90&int=1.00&scl=1.00&dim=0.06";
const BG_C2_SOVEREIGN: &str = "shader:celestialCathedral?c1=0d0904&c2=362309&ac=fde047&spd=0.82&int=1.00&scl=1.00&dim=0.06";

pub(crate) fn motion_slide(
    id: &str,
    label: &str,
    group_label: &str,
    group_color: &str,
    lines: &str,
    bg_preset: &str,
    tx: SlideTransitionType,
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
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Built-in 16-slide Motion Lyric showcase song using multi-shader progression & staggered kinetic typography.
pub fn dari_pulau_dan_benua() -> PresentationItem {
    let v1 = "#3b82f6";
    let ch = "#ec4899";
    let v2 = "#8b5cf6";

    PresentationItem {
        id: "song-dari-pulau-dan-benua".into(),
        title: "Dari Pulau dan Benua (Motion)".into(),
        kind: "song".into(),
        author: "Kidung Jemaat 123 · Motion Lyric".into(),
        background_preset: BG_V1_FRAME.into(),
        is_favorite: true,
        collections: vec!["Worship".into(), "Motion Lyrics".into()],
        style_override: Some(SongStyleOverride {
            font_family: Some("geometric".into()),
            font_size_px: Some(66),
            text_color: Some("#faf7f0".into()),
            uppercase: Some(true),
            line_height: Some(1.16),
            shadow_strength: Some(0.94),
            scrim_opacity: Some(0.22),
            render_mode: Some(TextRenderMode::Kinetic),
            transition_type: Some(SlideTransitionType::AutoSection),
            transition_ms: Some(740),
            text_finish: Some(TextFinishStyle::Glow),
            glow_strength: Some(0.52),
            exit_style: Some(TextExitStyle::BlurOut),
            exit_ms: Some(420),
            idle_motion: Some(TextIdleMotion::Breathe),
            bg_transition_ms: Some(950),
            ..Default::default()
        }),
        slides: vec![
            motion_slide("dpb-01", "V1", "Verse 1", v1, "DARI PULAU\nDAN BENUA", BG_V1_FRAME, SlideTransitionType::KineticSplit),
            motion_slide("dpb-02", "V1", "Verse 1", v1, "TERDENGAR\n_SELALU T'RUS_", BG_V1_FRAME, SlideTransitionType::WordBlur),
            motion_slide("dpb-03", "V1", "Verse 1", v1, "LAGU PUJIAN\n— SEMUA —", BG_V1_SILK, SlideTransitionType::AccentFrame),
            motion_slide("dpb-04", "V1", "Verse 1", v1, "BAGI NAMA\n_PENEBUS_", BG_V1_SILK, SlideTransitionType::AccentFrame),
            motion_slide("dpb-05", "C", "Chorus", ch, "GLORIA", BG_C1_STAR, SlideTransitionType::ChorusEcho),
            motion_slide("dpb-06", "C", "Chorus", ch, "MULIAKAN\nTUHAN", BG_C1_STAR, SlideTransitionType::KineticSplit),
            motion_slide("dpb-07", "C", "Chorus", ch, "GLORIA", BG_C1_BARS, SlideTransitionType::ChorusEcho),
            motion_slide("dpb-08", "C", "Chorus", ch, "IN EXCELSIS\n_DEO_", BG_C1_BARS, SlideTransitionType::AccentFrame),
            motion_slide("dpb-09", "V2", "Verse 2", v2, "TINGGI-TINGGI\nDALAM SURGA", BG_V2_CATH, SlideTransitionType::KineticSplit),
            motion_slide("dpb-10", "V2", "Verse 2", v2, "TENT'RA TUHAN\n_YANG KUDUS_", BG_V2_CATH, SlideTransitionType::WordRise),
            motion_slide("dpb-11", "V2", "Verse 2", v2, "— TAK LELAH —\nMENYANYI JUGA", BG_V2_AUR, SlideTransitionType::AccentFrame),
            motion_slide("dpb-12", "V2", "Verse 2", v2, "DI HADAPAN\n_PENEBUS_", BG_V2_AUR, SlideTransitionType::AccentFrame),
            motion_slide("dpb-13", "C", "Chorus", ch, "GLORIA", BG_C2_CRIMSON, SlideTransitionType::ChorusEcho),
            motion_slide("dpb-14", "C", "Chorus", ch, "MULIAKAN\nTUHAN", BG_C2_CRIMSON, SlideTransitionType::KineticSplit),
            motion_slide("dpb-15", "C", "Chorus", ch, "GLORIA", BG_C2_SOVEREIGN, SlideTransitionType::ChorusEcho),
            motion_slide("dpb-16", "C", "Chorus", ch, "IN EXCELSIS\n_DEO_", BG_C2_SOVEREIGN, SlideTransitionType::LetterCascade),
        ],
        ..Default::default()
    }
}

pub fn all_motion_showcases() -> Vec<PresentationItem> {
    vec![
        di_malam_sunyi_bergema(),
        hai_mari_berhimpun(),
        dari_pulau_dan_benua(),
    ]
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
    if !schedule.iter().any(|e| e.item_id == song.id) {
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
    upsert_showcase_song(db, items, schedule, dari_pulau_dan_benua(), "sch-dpb", "motion_showcase_v4_seeded", 0);
    upsert_showcase_song(db, items, schedule, hai_mari_berhimpun(), "sch-hmb", "motion_showcase_hai_mari_v2_seeded", 0);
    upsert_showcase_song(db, items, schedule, di_malam_sunyi_bergema(), "sch-msb", "motion_showcase_di_malam_v4_seeded", 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn showcase_song_has_16_motion_slides_and_roundtrips() {
        let song = dari_pulau_dan_benua();
        assert_eq!(song.slides.len(), 16);
        assert_eq!(song.slides[4].lines, "GLORIA");
        assert_eq!(song.slides[6].lines, "GLORIA");
        let ov = song.style_override.as_ref().unwrap();
        assert_eq!(ov.transition_type, Some(SlideTransitionType::AutoSection));
        assert_eq!(ov.exit_style, Some(TextExitStyle::BlurOut));
        assert_eq!(ov.idle_motion, Some(TextIdleMotion::Breathe));
        let json = serde_json::to_string(&song).unwrap();
        let back: PresentationItem = serde_json::from_str(&json).unwrap();
        assert_eq!(back.slides.len(), 16);
        assert_eq!(
            back.slides[4].style_override.as_ref().unwrap().transition_type,
            Some(SlideTransitionType::ChorusEcho)
        );
    }
}
