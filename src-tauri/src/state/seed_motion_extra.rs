use super::models::PresentationItem;
use super::seed_motion::{motion_slide, motion_slide_fx};
use super::theme_models::{
    HorizontalAlign, SlideTransitionType, SongStyleOverride, TextAlignMode, TextExitStyle,
    TextFinishStyle, TextIdleMotion, TextRenderMode,
};

// Di Malam Sunyi Bergema (KJ 96) — Impasto Oil Paintings + Tailored Motion Particles
const MSB_NIGHT: &str = "shader:livingImage?c1=030714&c2=0c1d42&ac=e6d3a7&spd=0.64&int=1.08&scl=1.00&dim=0.12&v=2&img=%2Fbg%2Fsilent-night-sky.jpg&mot=starlight";
const MSB_RAYS: &str = "shader:livingImage?c1=030714&c2=0c1d42&ac=f5d061&spd=0.66&int=1.10&scl=1.00&ang=335&dim=0.12&v=2&img=%2Fbg%2Fsilent-night-angels.jpg&mot=angelicRays";
const MSB_MANGER: &str = "shader:livingImage?c1=090704&c2=2e1e0c&ac=fbbf24&spd=0.65&int=1.12&scl=1.00&dim=0.14&v=2&img=%2Fbg%2Fsilent-night-manger.jpg&mot=candleGold";
const MSB_VILLAGE: &str = "shader:livingImage?c1=030714&c2=0d2336&ac=e6d3a7&spd=0.62&int=1.06&scl=1.00&dim=0.12&v=2&img=%2Fbg%2Fsilent-night-bethlehem.jpg&mot=starlight";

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
            font_family: Some("classicSerif".into()),
            font_size_px: Some(56),
            font_weight: Some(700),
            text_color: Some("#fef3c7".into()),
            uppercase: Some(true),
            line_height: Some(1.32),
            text_align: Some(TextAlignMode::Lower),
            outline_px: Some(0.0),
            outline_color: Some("#080a10".into()),
            shadow_strength: Some(0.95),
            scrim_opacity: Some(0.24),
            render_mode: Some(TextRenderMode::Kinetic),
            transition_type: Some(SlideTransitionType::WordBlur),
            transition_ms: Some(920),
            text_finish: Some(TextFinishStyle::Gradient),
            glow_strength: Some(0.0),
            exit_style: Some(TextExitStyle::BlurOut),
            exit_ms: Some(780),
            idle_motion: Some(TextIdleMotion::Float),
            bg_transition_ms: Some(1350),
            ..Default::default()
        }),
        slides: vec![
            motion_slide("msb-01", "V1", "Bait 1", b1, "Di malam sunyi\nbergema", MSB_NIGHT, SlideTransitionType::WordBlur),
            motion_slide("msb-02", "V1", "Bait 1", b1, "nyanyian\nmulia", MSB_NIGHT, SlideTransitionType::WordBlur),
            motion_slide("msb-03", "V1", "Bait 1", b1, "Malaikat turun\nmendekat", MSB_RAYS, SlideTransitionType::WordBlur),
            motion_slide("msb-04", "V1", "Bait 1", b1, "dengan\nberitanya", MSB_RAYS, SlideTransitionType::WordBlur),
            motion_slide("msb-05", "C", "Reff / Bait 2", b2, "Sejaht'ra bagi\ndunia", MSB_MANGER, SlideTransitionType::WordBlur),
            motion_slide("msb-06", "C", "Reff / Bait 2", b2, "t'lah datang\nPenebus", MSB_MANGER, SlideTransitionType::WordBlur),
            motion_slide("msb-07", "V2", "Penutup", b1, "Heninglah bumi\nmendengar", MSB_VILLAGE, SlideTransitionType::WordBlur),
            motion_slide("msb-08", "V2", "Penutup", b1, "nyanyian yang\nkudus", MSB_VILLAGE, SlideTransitionType::WordBlur),
        ],
        ..Default::default()
    }
}

// Hai Mari Berhimpun (KJ 109) — Hybrid Impasto Procession/Choir + Beat-Reactive Chorus Bursts
const HMB_V1_PROC: &str = "shader:livingImage?c1=060e26&c2=162d5e&ac=fbbf24&spd=0.88&int=1.12&scl=1.02&ang=28&dim=0.10&v=2&aud=1&img=%2Fbg%2Fo-come-procession.jpg&mot=candleGold";
const HMB_V1_STAR: &str = "shader:livingImage?c1=060e26&c2=162d5e&ac=fde047&spd=0.92&int=1.14&scl=1.02&ang=28&dim=0.10&v=2&aud=1&img=%2Fbg%2Fo-come-procession.jpg&mot=angelicRays";
const HMB_C1_BURST: &str = "shader:triumphBurst?c1=18060d&c2=4a1226&ac=fbbf24&spd=0.94&int=1.08&scl=1.02&dim=0.10&aud=1";
const HMB_C1_STAR: &str = "shader:gloriaStarburst?c1=18060d&c2=4a1226&ac=fde047&spd=0.96&int=1.10&scl=1.04&dim=0.10&aud=1";
const HMB_V2_CHOIR: &str = "shader:livingImage?c1=090724&c2=241954&ac=fde047&spd=0.90&int=1.14&scl=1.02&ang=330&dim=0.10&v=2&aud=1&img=%2Fbg%2Fo-come-choir.jpg&mot=angelicRays";
const HMB_V3_SANC: &str = "shader:livingImage?c1=0d081c&c2=2e1b4d&ac=fef08a&spd=0.88&int=1.12&scl=1.02&ang=0&dim=0.10&v=2&aud=1&img=%2Fbg%2Fo-come-incarnation.jpg&mot=angelicRays";
const HMB_C2_GOLD: &str = "shader:triumphBurst?c1=120a04&c2=422808&ac=fef08a&spd=0.98&int=1.12&scl=1.04&dim=0.10&aud=1";

/// Built-in 15-slide Upbeat Motion Lyric showcase for KJ 109 ("Hai Mari Berhimpun").
pub fn hai_mari_berhimpun() -> PresentationItem {
    let v1 = "#3b82f6";
    let ch = "#ec4899";
    let v2 = "#8b5cf6";
    let v3 = "#f59e0b";

    PresentationItem {
        id: "song-hai-mari-berhimpun".into(),
        title: "Hai Mari Berhimpun (Motion)".into(),
        kind: "song".into(),
        author: "Kidung Jemaat 109 · Upbeat Celebration".into(),
        background_preset: HMB_V1_PROC.into(),
        is_favorite: true,
        collections: vec!["Praise".into(), "Motion Lyrics".into()],
        style_override: Some(SongStyleOverride {
            font_family: Some("geometric".into()),
            font_size_px: Some(62),
            font_weight: Some(800),
            text_color: Some("#ffffff".into()),
            uppercase: Some(true),
            line_height: Some(1.22),
            horizontal_align: Some(HorizontalAlign::Center),
            text_align: Some(TextAlignMode::Lower),
            outline_px: Some(0.5),
            outline_color: Some("#090d16".into()),
            shadow_strength: Some(0.96),
            scrim_opacity: Some(0.24),
            render_mode: Some(TextRenderMode::Kinetic),
            transition_type: Some(SlideTransitionType::WordRise),
            transition_ms: Some(340),
            line_stagger_ms: Some(45),
            text_finish: Some(TextFinishStyle::Glow),
            glow_strength: Some(0.32),
            depth_3d_px: Some(0.0),
            exit_style: Some(TextExitStyle::BlurOut),
            exit_ms: Some(180),
            idle_motion: Some(TextIdleMotion::Float),
            bg_transition_ms: Some(520),
            ..Default::default()
        }),
        slides: vec![
            motion_slide_fx("hmb-01", "V1", "Bait 1", v1, "Hai mari berhimpun\ndan bersukaria", HMB_V1_PROC, SlideTransitionType::WordRise, Some(340), None),
            motion_slide_fx("hmb-02", "V1", "Bait 1", v1, "Turut semua ke Betlehem", HMB_V1_PROC, SlideTransitionType::WordRise, Some(340), None),
            motion_slide_fx("hmb-03", "V1", "Bait 1", v1, "Marilah pandang\nTuhan bala Sorga", HMB_V1_STAR, SlideTransitionType::LetterCascade, Some(360), None),
            motion_slide_fx("hmb-04", "C", "Chorus", ch, "Sembah dan puji Dia\nSembah dan puji Dia", HMB_C1_BURST, SlideTransitionType::ChorusEcho, Some(340), None),
            motion_slide_fx("hmb-05", "C", "Chorus", ch, "Sembah dan puji Dia\nSang Raja", HMB_C1_STAR, SlideTransitionType::WordRise, Some(320), None),
            motion_slide_fx("hmb-06", "V2", "Bait 2", v2, "Bernyanyilah kamu\ntentara malaikat", HMB_V2_CHOIR, SlideTransitionType::WordRise, Some(340), None),
            motion_slide_fx("hmb-07", "V2", "Bait 2", v2, "Turut bernyanyi manusia", HMB_V2_CHOIR, SlideTransitionType::WordRise, Some(340), None),
            motion_slide_fx("hmb-08", "V2", "Bait 2", v2, "Pujilah Tuhan\nJuruselamat dunia", HMB_V2_CHOIR, SlideTransitionType::LetterCascade, Some(360), None),
            motion_slide_fx("hmb-09", "C", "Chorus", ch, "Sembah dan puji Dia\nSembah dan puji Dia", HMB_C1_BURST, SlideTransitionType::ChorusEcho, Some(340), None),
            motion_slide_fx("hmb-10", "C", "Chorus", ch, "Sembah dan puji Dia\nSang Raja", HMB_C1_STAR, SlideTransitionType::WordRise, Some(320), None),
            motion_slide_fx("hmb-11", "V3", "Bait 3", v3, "Terang yang Ilahi\nAllah yang sejati", HMB_V3_SANC, SlideTransitionType::WordRise, Some(340), None),
            motion_slide_fx("hmb-12", "V3", "Bait 3", v3, "Telah turun menjadi manusia", HMB_V3_SANC, SlideTransitionType::WordRise, Some(340), None),
            motion_slide_fx("hmb-13", "V3", "Bait 3", v3, "Allah sendiri\ndalam rupa insani", HMB_V3_SANC, SlideTransitionType::LetterCascade, Some(360), None),
            motion_slide_fx("hmb-14", "C", "Chorus", ch, "Sembah dan puji Dia\nSembah dan puji Dia", HMB_C1_BURST, SlideTransitionType::ChorusEcho, Some(340), None),
            motion_slide_fx("hmb-15", "C", "Chorus", ch, "Sembah dan puji Dia\nSang Raja", HMB_C2_GOLD, SlideTransitionType::LetterCascade, Some(360), None),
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
        assert_eq!(ov.font_family.as_deref(), Some("classicSerif"));
        assert_eq!(ov.font_weight, Some(700));
        assert_eq!(ov.font_size_px, Some(56));
        assert_eq!(ov.text_align, Some(TextAlignMode::Lower));
        assert_eq!(ov.transition_type, Some(SlideTransitionType::WordBlur));
        assert_eq!(ov.transition_ms, Some(920));
        assert_eq!(ov.exit_ms, Some(780));
        assert!(song.slides.iter().all(|s| s.background_preset.as_deref().unwrap_or("").starts_with("shader:livingImage?")));
    }

    #[test]
    fn hai_mari_berhimpun_has_15_celebration_slides() {
        let song = hai_mari_berhimpun();
        assert_eq!(song.slides.len(), 15);
        assert_eq!(song.slides[0].lines, "Hai mari berhimpun\ndan bersukaria");
        assert_eq!(song.slides[5].lines, "Bernyanyilah kamu\ntentara malaikat");
        assert!(song.slides.iter().all(|s| !s.lines.contains('_') && !s.lines.contains('—')));
        assert_eq!(
            song.slides[3].style_override.as_ref().unwrap().transition_type,
            Some(SlideTransitionType::ChorusEcho)
        );
        let json = serde_json::to_string(&song).unwrap();
        let back: PresentationItem = serde_json::from_str(&json).unwrap();
        assert_eq!(back.slides.len(), 15);
    }
}
