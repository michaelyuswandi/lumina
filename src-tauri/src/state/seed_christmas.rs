use super::models::{PresentationItem, Slide};
use super::seed_motion::motion_slide_fx;
use super::theme_models::{
    HorizontalAlign, SlideTransitionType, SongStyleOverride, TextAlignMode, TextExitStyle,
    TextFinishStyle, TextIdleMotion, TextRenderMode,
};

// Kesukaan Bagi Dunia (Hosana no. 14 / Joy to the World)
const JOY_DAWN: &str = "shader:livingImage?c1=071826&c2=16465c&ac=fbbf24&spd=0.92&int=1.12&scl=1.02&ang=22&dim=0.10&v=2&aud=1&img=%2Fbg%2Fjoy-dawn.jpg&mot=angelicRays";
const JOY_GLORIA_1: &str = "shader:gloriaStarburst?c1=071826&c2=16465c&ac=fbbf24&spd=0.94&int=1.08&scl=1.02&dim=0.10&aud=1";
const JOY_TRIUMPH_1: &str = "shader:triumphBurst?c1=071826&c2=16465c&ac=fde047&spd=0.96&int=1.10&scl=1.04&dim=0.10&aud=1";
const JOY_CREATION: &str = "shader:livingImage?c1=061b18&c2=12423a&ac=fde047&spd=0.94&int=1.14&scl=1.02&ang=16&dim=0.10&v=2&aud=1&img=%2Fbg%2Fjoy-creation.jpg&mot=angelicRays";
const JOY_GLORIA_2: &str = "shader:gloriaStarburst?c1=061b18&c2=12423a&ac=fbbf24&spd=0.96&int=1.10&scl=1.02&dim=0.10&aud=1";
const JOY_TRIUMPH_2: &str = "shader:triumphBurst?c1=061b18&c2=12423a&ac=fef08a&spd=0.98&int=1.12&scl=1.04&dim=0.10&aud=1";
const JOY_GRACE_RAY: &str = "shader:livingImage?c1=061421&c2=143d52&ac=fef08a&spd=0.92&int=1.14&scl=1.02&ang=0&dim=0.10&v=2&aud=1&img=%2Fbg%2Fjoy-grace.jpg&mot=angelicRays";
const JOY_GRACE_GOLD: &str = "shader:livingImage?c1=061421&c2=143d52&ac=fbbf24&spd=0.94&int=1.14&scl=1.02&ang=0&dim=0.10&v=2&aud=1&img=%2Fbg%2Fjoy-grace.jpg&mot=candleGold";
const JOY_GLORIA_3: &str = "shader:gloriaStarburst?c1=120a04&c2=422808&ac=fef08a&spd=0.98&int=1.12&scl=1.04&dim=0.10&aud=1";
const JOY_TRIUMPH_3: &str = "shader:triumphBurst?c1=140804&c2=523209&ac=fef08a&spd=1.00&int=1.14&scl=1.04&dim=0.10&aud=1";

// GLORIA ("Kami datang bawa pujian")
const GLR_SANC_1: &str = "shader:livingImage?c1=0c0721&c2=29144d&ac=fbbf24&spd=0.92&int=1.14&scl=1.02&ang=330&dim=0.10&v=2&aud=1&img=%2Fbg%2Fgloria-sanctuary.jpg&mot=angelicRays";
const GLR_SANC_2: &str = "shader:livingImage?c1=0c0721&c2=29144d&ac=fde047&spd=0.94&int=1.16&scl=1.02&ang=330&dim=0.10&v=2&aud=1&img=%2Fbg%2Fgloria-sanctuary.jpg&mot=angelicRays";
const GLR_STAR_1: &str = "shader:gloriaStarburst?c1=120828&c2=3d1759&ac=fbbf24&spd=0.96&int=1.12&scl=1.02&dim=0.10&aud=1";
const GLR_CROWN_1: &str = "shader:livingImage?c1=0e0620&c2=331454&ac=fef08a&spd=0.94&int=1.14&scl=1.02&ang=18&dim=0.10&v=2&aud=1&img=%2Fbg%2Fgloria-crown.jpg&mot=angelicRays";
const GLR_STAR_2: &str = "shader:gloriaStarburst?c1=180614&c2=4a1230&ac=fde047&spd=0.98&int=1.14&scl=1.04&dim=0.10&aud=1";
const GLR_CROWN_2: &str = "shader:livingImage?c1=0e0620&c2=331454&ac=fbbf24&spd=0.96&int=1.16&scl=1.02&ang=18&dim=0.10&v=2&aud=1&img=%2Fbg%2Fgloria-crown.jpg&mot=candleGold";

// Karna Cinta
const KCT_MANGER_1: &str = "shader:livingImage?c1=080b14&c2=1a2338&ac=fbbf24&spd=0.58&int=1.08&scl=1.00&ang=16&dim=0.12&v=2&img=%2Fbg%2Fkarna-cinta-manger.jpg&mot=starlight";
const KCT_MANGER_2: &str = "shader:livingImage?c1=080b14&c2=1a2338&ac=fbbf24&spd=0.58&int=1.10&scl=1.00&ang=16&dim=0.12&v=2&img=%2Fbg%2Fkarna-cinta-manger.jpg&mot=candleGold";
const KCT_LOVE: &str = "shader:livingImage?c1=14080a&c2=3b171c&ac=fbbf24&spd=0.56&int=1.10&scl=1.00&ang=18&dim=0.12&v=2&img=%2Fbg%2Fkarna-cinta-love.jpg&mot=candleGold";
const KCT_CANDLE: &str = "shader:candlelightGlow?c1=180705&c2=48160c&ac=fbbf24&spd=0.52&int=0.92&scl=1.00&dim=0.14";
const KCT_PEACE_1: &str = "shader:livingImage?c1=0d0806&c2=291810&ac=fb923c&spd=0.52&int=1.08&scl=1.00&dim=0.12&v=2&img=%2Fbg%2Fkarna-cinta-peace.jpg&mot=candleGold";
const KCT_PEACE_2: &str = "shader:livingImage?c1=0d0806&c2=291810&ac=fbbf24&spd=0.48&int=1.10&scl=1.00&dim=0.12&v=2&img=%2Fbg%2Fkarna-cinta-peace.jpg&mot=candleGold";

fn joy_slide(id: &str, label: &str, grp: &str, col: &str, lines: &str, bg: &str, tx: SlideTransitionType, ms: u32, fin: TextFinishStyle) -> Slide {
    motion_slide_fx(id, label, grp, col, lines, bg, tx, Some(ms), Some(fin))
}

pub fn kesukaan_bagi_dunia() -> PresentationItem {
    let (v1, v2, v3) = ("#3b82f6", "#10b981", "#f59e0b");
    PresentationItem {
        id: "song-kesukaan-bagi-dunia".into(),
        title: "Kesukaan Bagi Dunia (Motion)".into(),
        kind: "song".into(),
        author: "Hosana no. 14 (Joy to the World)".into(),
        background_preset: JOY_DAWN.into(),
        is_favorite: true,
        collections: vec!["Praise".into(), "Motion Lyrics".into()],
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
            transition_ms: Some(320),
            line_stagger_ms: Some(40),
            text_finish: Some(TextFinishStyle::Gradient),
            glow_strength: Some(0.28),
            depth_3d_px: Some(0.0),
            exit_style: Some(TextExitStyle::DriftUp),
            exit_ms: Some(160),
            idle_motion: Some(TextIdleMotion::Float),
            bg_transition_ms: Some(460),
            ..Default::default()
        }),
        slides: vec![
            joy_slide("kbd-01", "S1", "Intro", v1, "Hosana no 14", JOY_DAWN, SlideTransitionType::AccentFrame, 350, TextFinishStyle::Gradient),
            joy_slide("kbd-02", "V1", "Bait 1", v1, "Kesukaan bagi dunia\nPenebus t'lah datang", JOY_DAWN, SlideTransitionType::WordRise, 320, TextFinishStyle::Gradient),
            joy_slide("kbd-03", "V1", "Bait 1", v1, "B'ri hatimu\nkepada-Nya", JOY_DAWN, SlideTransitionType::ZoomDepth, 300, TextFinishStyle::Glow),
            joy_slide("kbd-04", "V1", "Bait 1", v1, "S'kalian nyanyilah\nS'kalian nyanyilah", JOY_GLORIA_1, SlideTransitionType::ChorusEcho, 330, TextFinishStyle::Glow),
            joy_slide("kbd-05", "V1", "Bait 1", v1, "S'kalian orang\nbernyanyilah", JOY_TRIUMPH_1, SlideTransitionType::LetterCascade, 340, TextFinishStyle::ReflectiveGlass),
            joy_slide("kbd-06", "V2", "Bait 2", v2, "Kesukaan bagi dunia\nRaja Salam jadi", JOY_CREATION, SlideTransitionType::StaggerLines, 320, TextFinishStyle::Gradient),
            joy_slide("kbd-07", "V2", "Bait 2", v2, "Seg'nap alam\ndan makhluk-Nya", JOY_CREATION, SlideTransitionType::HorizonSplit, 300, TextFinishStyle::Glow),
            joy_slide("kbd-08", "V2", "Bait 2", v2, "Sembah kepada-Nya\nSembah kepada-Nya", JOY_GLORIA_2, SlideTransitionType::ChorusEcho, 330, TextFinishStyle::Glow),
            joy_slide("kbd-09", "V2", "Bait 2", v2, "Sembah-sembah\nkepada-Nya", JOY_TRIUMPH_2, SlideTransitionType::LetterCascade, 340, TextFinishStyle::ReflectiveGlass),
            joy_slide("kbd-10", "V3", "Bait 3", v3, "Yesus mem'rintahkan dunia\nDengan anug'rah-Nya", JOY_GRACE_RAY, SlideTransitionType::SweepWipe, 320, TextFinishStyle::Gradient),
            joy_slide("kbd-11", "V3", "Bait 3", v3, "Nyata kuasa\nyang mulia", JOY_GRACE_GOLD, SlideTransitionType::WordRise, 300, TextFinishStyle::Glow),
            joy_slide("kbd-12", "V3", "Bait 3", v3, "Besar kasihan-Nya\nBesar kasihan-Nya", JOY_GLORIA_3, SlideTransitionType::ChorusEcho, 330, TextFinishStyle::Glow),
            joy_slide("kbd-13", "V3", "Bait 3", v3, "Besar-besar\nkasihan-Nya", JOY_TRIUMPH_3, SlideTransitionType::LetterCascade, 360, TextFinishStyle::ReflectiveGlass),
        ],
        ..Default::default()
    }
}

pub fn gloria_christmas() -> PresentationItem {
    let (v1, ch) = ("#8b5cf6", "#ec4899");
    PresentationItem {
        id: "song-gloria-natal".into(),
        title: "GLORIA (Motion)".into(),
        kind: "song".into(),
        author: "Pujian Natal · Celebration".into(),
        background_preset: GLR_SANC_1.into(),
        is_favorite: true,
        collections: vec!["Praise".into(), "Motion Lyrics".into()],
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
            joy_slide("glr-01", "V1", "Bait 1", v1, "Kami datang bawa pujian\nBersama memujiMu Tuhan", GLR_SANC_1, SlideTransitionType::WordRise, 300, TextFinishStyle::Glow),
            joy_slide("glr-02", "V1", "Bait 1", v1, "Satukan suara dan nyanyikan\nSorak kemenangan", GLR_SANC_2, SlideTransitionType::SweepWipe, 300, TextFinishStyle::Glow),
            joy_slide("glr-03", "C", "Chorus", ch, "Glo-o-o-o-o-o-oo-ria,\nGlo-o-o-o-o-o-oo-ria", GLR_STAR_1, SlideTransitionType::ChorusEcho, 330, TextFinishStyle::Glow),
            joy_slide("glr-04", "C", "Chorus", ch, "Besar Tuhan ditinggikan\nDi atas s'galanya", GLR_CROWN_1, SlideTransitionType::StaggerLines, 320, TextFinishStyle::ReflectiveGlass),
            joy_slide("glr-05", "C", "Chorus", ch, "Glo-o-o-o-o-o-oo-ria,\nGlo-o-o-o-o-o-oo-ria", GLR_STAR_2, SlideTransitionType::ChorusEcho, 330, TextFinishStyle::ReflectiveGlass),
            joy_slide("glr-06", "C", "Chorus", ch, "Besar Tuhan ditinggikan\nPuji Dia gloria", GLR_CROWN_2, SlideTransitionType::LetterCascade, 340, TextFinishStyle::ReflectiveGlass),
        ],
        ..Default::default()
    }
}

pub fn karna_cinta() -> PresentationItem {
    let (v1, ch, v2) = ("#60a5fa", "#f43f5e", "#f59e0b");
    PresentationItem {
        id: "song-karna-cinta".into(),
        title: "Karna Cinta (Motion)".into(),
        kind: "song".into(),
        author: "Pujian Natal · Intimate Worship".into(),
        background_preset: KCT_MANGER_1.into(),
        is_favorite: true,
        collections: vec!["Worship".into(), "Motion Lyrics".into()],
        style_override: Some(SongStyleOverride {
            font_family: Some("serif".into()),
            font_size_px: Some(54),
            font_weight: Some(700),
            text_color: Some("#fffbeb".into()),
            uppercase: Some(false),
            line_height: Some(1.32),
            horizontal_align: Some(HorizontalAlign::Center),
            text_align: Some(TextAlignMode::Lower),
            outline_px: Some(0.4),
            outline_color: Some("#0c0705".into()),
            shadow_strength: Some(0.96),
            scrim_opacity: Some(0.24),
            render_mode: Some(TextRenderMode::Kinetic),
            transition_type: Some(SlideTransitionType::WordBlur),
            transition_ms: Some(580),
            line_stagger_ms: Some(70),
            text_finish: Some(TextFinishStyle::Glow),
            glow_strength: Some(0.36),
            depth_3d_px: Some(0.0),
            exit_style: Some(TextExitStyle::SoftFade),
            exit_ms: Some(320),
            idle_motion: Some(TextIdleMotion::Float),
            bg_transition_ms: Some(850),
            ..Default::default()
        }),
        slides: vec![
            joy_slide("kct-01", "V1", "Bait 1", v1, "Malam kudus, bintang pertanda\nHanya para gembala datang bersama", KCT_MANGER_1, SlideTransitionType::WordBlur, 620, TextFinishStyle::Glow),
            joy_slide("kct-02", "V1", "Bait 1", v1, "Bukan di istana, hanya kandang domba\nBayi Yesus t'lah lahir, mari sambutlah Dia", KCT_MANGER_2, SlideTransitionType::WordRise, 520, TextFinishStyle::Glow),
            joy_slide("kct-03", "C", "Chorus", ch, "Karna cinta Kau turun ke dunia\nTuk buktikan kasih kepada manusia yang penuh dosa", KCT_LOVE, SlideTransitionType::BlurRise, 560, TextFinishStyle::Glow),
            joy_slide("kct-04", "C", "Chorus", ch, "Karna cinta Bapa mengirim Anak-Nya\nHari Natal pun telah tiba", KCT_CANDLE, SlideTransitionType::ChorusEcho, 620, TextFinishStyle::Glow),
            joy_slide("kct-05", "V2", "Bait 2", v2, "Yang kupinta bukanlah harta\nHati yang sederhana lebih berharga", KCT_PEACE_1, SlideTransitionType::StaggerLines, 520, TextFinishStyle::Glow),
            joy_slide("kct-06", "V2", "Bait 2", v2, "Yang kupercaya Engkau beserta\nB'rikan damai sejahtera untuk s'lama-lamanya", KCT_PEACE_2, SlideTransitionType::WordBlur, 650, TextFinishStyle::Gradient),
        ],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn christmas_songs_have_complete_slides_and_backgrounds() {
        let joy = kesukaan_bagi_dunia();
        assert_eq!(joy.slides.len(), 13);
        assert!(joy.slides.iter().any(|s| s.background_preset.as_deref().unwrap_or("").contains("joy-grace.jpg")));

        let gloria = gloria_christmas();
        assert_eq!(gloria.slides.len(), 6);
        assert!(gloria.slides.iter().any(|s| s.background_preset.as_deref().unwrap_or("").contains("gloria-crown.jpg")));

        let karna = karna_cinta();
        assert_eq!(karna.slides.len(), 6);
        assert!(karna.slides.iter().any(|s| s.background_preset.as_deref().unwrap_or("").contains("karna-cinta-peace.jpg")));
    }
}
