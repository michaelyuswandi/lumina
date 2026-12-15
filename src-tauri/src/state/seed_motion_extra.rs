use super::models::PresentationItem;
use super::seed_motion::motion_slide;
use super::theme_models::{
    SlideTransitionType, SongStyleOverride, TextExitStyle, TextFinishStyle, TextIdleMotion,
    TextRenderMode,
};

// Di Malam Sunyi Bergema (KJ 96) — Same Midnight Champagne Palette, Complex Varying Shaders
const MSB_NIGHT: &str = "shader:sacredNightSky?c1=030714&c2=0c1d42&ac=e6d3a7&spd=0.40&int=0.86&scl=1.00&dim=0.10";
const MSB_RAYS: &str = "shader:celestialCathedral?c1=030714&c2=0c1d42&ac=e6d3a7&spd=0.42&int=0.84&scl=1.00&dim=0.10";
const MSB_VEIL: &str = "shader:angelicVeil?c1=030714&c2=0c1d42&ac=e6d3a7&spd=0.46&int=0.88&scl=1.00&dim=0.10";

/// Built-in 8-slide Slow Opening Motion Lyric showcase for KJ 96 ("Di Malam Sunyi Bergema").
pub fn di_malam_sunyi_bergema() -> PresentationItem {
    let b1 = "#60a5fa";
    let b2 = "#c084fc";

    PresentationItem {
        id: "song-di-malam-sunyi-bergema".into(),
        title: "Di Malam Sunyi Bergema (Motion)".into(),
        kind: "song".into(),
        author: "Kidung Jemaat 96 · Slow Opening".into(),
        background_preset: MSB_NIGHT.into(),
        is_favorite: true,
        collections: vec!["Worship".into(), "Motion Lyrics".into()],
        style_override: Some(SongStyleOverride {
            font_family: Some("geometric".into()),
            font_size_px: Some(72),
            font_weight: Some(700),
            text_color: Some("#f4efe6".into()),
            uppercase: Some(false),
            line_height: Some(1.30),
            shadow_strength: Some(0.80),
            scrim_opacity: Some(0.20),
            render_mode: Some(TextRenderMode::Kinetic),
            transition_type: Some(SlideTransitionType::WordBlur),
            transition_ms: Some(980),
            text_finish: Some(TextFinishStyle::Glow),
            glow_strength: Some(0.46),
            exit_style: Some(TextExitStyle::BlurOut),
            exit_ms: Some(900),
            idle_motion: Some(TextIdleMotion::Breathe),
            bg_transition_ms: Some(1350),
            ..Default::default()
        }),
        slides: vec![
            motion_slide("msb-01", "V1", "Bait 1", b1, "Di malam sunyi\nbergema", MSB_NIGHT, SlideTransitionType::WordBlur),
            motion_slide("msb-02", "V1", "Bait 1", b1, "nyanyian\nmulia", MSB_NIGHT, SlideTransitionType::WordBlur),
            motion_slide("msb-03", "V1", "Bait 1", b1, "Malaikat turun\nmendekat", MSB_RAYS, SlideTransitionType::WordBlur),
            motion_slide("msb-04", "V1", "Bait 1", b1, "dengan\nberitanya", MSB_RAYS, SlideTransitionType::WordBlur),
            motion_slide("msb-05", "C", "Reff / Bait 2", b2, "Sejaht'ra bagi\ndunia", MSB_VEIL, SlideTransitionType::WordBlur),
            motion_slide("msb-06", "C", "Reff / Bait 2", b2, "t'lah datang\nPenebus", MSB_VEIL, SlideTransitionType::WordBlur),
            motion_slide("msb-07", "V2", "Penutup", b1, "Heninglah bumi\nmendengar", MSB_NIGHT, SlideTransitionType::WordBlur),
            motion_slide("msb-08", "V2", "Penutup", b1, "nyanyian yang\nkudus", MSB_RAYS, SlideTransitionType::WordBlur),
        ],
        ..Default::default()
    }
}

// Hai Mari Berhimpun (KJ 109) — Energetic Royal Celebration Shaders
const HMB_V1_JUB: &str = "shader:royalJubilee?c1=061029&c2=142e66&ac=facc15&spd=0.84&int=0.95&scl=1.00&dim=0.08";
const HMB_V1_BARS: &str = "shader:goldVerticalBars?c1=061029&c2=142e66&ac=fde047&spd=0.88&int=0.94&scl=1.00&dim=0.08";
const HMB_C1_BURST: &str = "shader:triumphBurst?c1=18060d&c2=4a1226&ac=fbbf24&spd=0.90&int=0.98&scl=1.00&dim=0.07";
const HMB_C1_STAR: &str = "shader:gloriaStarburst?c1=18060d&c2=4a1226&ac=fde047&spd=0.92&int=0.98&scl=1.00&dim=0.07";
const HMB_V2_CATH: &str = "shader:celestialCathedral?c1=0c0821&c2=281859&ac=fde047&spd=0.78&int=0.94&scl=1.00&dim=0.08";
const HMB_V2_JUB: &str = "shader:royalJubilee?c1=0c0821&c2=281859&ac=facc15&spd=0.86&int=0.95&scl=1.00&dim=0.08";
const HMB_C2_GOLD: &str = "shader:triumphBurst?c1=120a04&c2=422808&ac=fef08a&spd=0.94&int=1.00&scl=1.00&dim=0.07";

/// Built-in 12-slide Upbeat Motion Lyric showcase for KJ 109 ("Hai Mari Berhimpun").
pub fn hai_mari_berhimpun() -> PresentationItem {
    let v1 = "#3b82f6";
    let ch = "#ec4899";
    let v2 = "#8b5cf6";

    PresentationItem {
        id: "song-hai-mari-berhimpun".into(),
        title: "Hai Mari Berhimpun (Motion)".into(),
        kind: "song".into(),
        author: "Kidung Jemaat 109 · Upbeat Celebration".into(),
        background_preset: HMB_V1_JUB.into(),
        is_favorite: true,
        collections: vec!["Praise".into(), "Motion Lyrics".into()],
        style_override: Some(SongStyleOverride {
            font_family: Some("geometric".into()),
            font_size_px: Some(62),
            font_weight: Some(800),
            text_color: Some("#ffffff".into()),
            uppercase: Some(true),
            line_height: Some(1.22),
            outline_px: Some(0.6),
            outline_color: Some("#090d16".into()),
            shadow_strength: Some(0.96),
            scrim_opacity: Some(0.26),
            render_mode: Some(TextRenderMode::Kinetic),
            transition_type: Some(SlideTransitionType::WordRise),
            transition_ms: Some(560),
            line_stagger_ms: Some(90),
            text_finish: Some(TextFinishStyle::Glow),
            glow_strength: Some(0.45),
            exit_style: Some(TextExitStyle::BlurOut),
            exit_ms: Some(300),
            idle_motion: Some(TextIdleMotion::Breathe),
            bg_transition_ms: Some(750),
            ..Default::default()
        }),
        slides: vec![
            motion_slide("hmb-01", "V1", "Verse 1", v1, "HAI MARI, BERHIMPUN\nDAN BERSUKARIA!", HMB_V1_JUB, SlideTransitionType::WordRise),
            motion_slide("hmb-02", "V1", "Verse 1", v1, "HAI MARI SEMUA\nKE BETLEHEM!", HMB_V1_JUB, SlideTransitionType::HorizonSplit),
            motion_slide("hmb-03", "V1", "Verse 1", v1, "LIHAT YANG LAHIR,\nRAJA BALASORGA!", HMB_V1_BARS, SlideTransitionType::LetterCascade),
            motion_slide("hmb-04", "C", "Chorus", ch, "SEMBAH DAN\nPUJI DIA", HMB_C1_BURST, SlideTransitionType::ChorusEcho),
            motion_slide("hmb-05", "C", "Chorus", ch, "SEMBAH DAN\nPUJI DIA", HMB_C1_BURST, SlideTransitionType::ZoomDepth),
            motion_slide("hmb-06", "C", "Chorus", ch, "SEMBAH DAN PUJI DIA,\nTUHANMU!", HMB_C1_STAR, SlideTransitionType::SlideUp),
            motion_slide("hmb-07", "V2", "Verse 2", v2, "TERANG YANG ILAHI,\nALLAH YANG SEJATI,", HMB_V2_CATH, SlideTransitionType::CinemaTracking),
            motion_slide("hmb-08", "V2", "Verse 2", v2, "T'LAH TURUN MENJADI\nMANUSIA.", HMB_V2_CATH, SlideTransitionType::WordBlur),
            motion_slide("hmb-09", "V2", "Verse 2", v2, "ALLAH SENDIRI\nDALAM RUPA INSAN!", HMB_V2_JUB, SlideTransitionType::SweepWipe),
            motion_slide("hmb-10", "C", "Chorus", ch, "SEMBAH DAN\nPUJI DIA", HMB_C1_BURST, SlideTransitionType::ChorusEcho),
            motion_slide("hmb-11", "C", "Chorus", ch, "SEMBAH DAN\nPUJI DIA", HMB_C2_GOLD, SlideTransitionType::WordRise),
            motion_slide("hmb-12", "C", "Chorus", ch, "SEMBAH DAN PUJI DIA,\nTUHANMU!", HMB_C2_GOLD, SlideTransitionType::LetterCascade),
        ],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn di_malam_sunyi_uses_symmetric_word_blur_and_same_palette() {
        let song = di_malam_sunyi_bergema();
        assert_eq!(song.slides.len(), 8);
        let ov = song.style_override.as_ref().unwrap();
        assert_eq!(ov.font_family.as_deref(), Some("geometric"));
        assert_eq!(ov.font_weight, Some(700));
        assert_eq!(ov.font_size_px, Some(72));
        assert_eq!(ov.transition_type, Some(SlideTransitionType::WordBlur));
        assert_eq!(ov.transition_ms, Some(980));
        assert_eq!(ov.exit_ms, Some(900));
        assert!(song.slides.iter().all(|s| s.background_preset.as_deref().unwrap_or("").contains("c1=030714")));
    }

    #[test]
    fn hai_mari_berhimpun_has_12_celebration_slides() {
        let song = hai_mari_berhimpun();
        assert_eq!(song.slides.len(), 12);
        assert_eq!(song.slides[0].lines, "HAI MARI, BERHIMPUN\nDAN BERSUKARIA!");
        assert!(song.slides.iter().all(|s| !s.lines.contains('_') && !s.lines.contains('—')));
        assert_eq!(
            song.slides[3].style_override.as_ref().unwrap().transition_type,
            Some(SlideTransitionType::ChorusEcho)
        );
        let json = serde_json::to_string(&song).unwrap();
        let back: PresentationItem = serde_json::from_str(&json).unwrap();
        assert_eq!(back.slides.len(), 12);
    }
}
