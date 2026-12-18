use super::models::{
    HorizontalAlign, PresentationItem, PresentationTemplate, ScheduleEntry, Slide, TextAlignMode,
};
use super::theme_models::{SlideTransitionType, TextExitStyle, TextFinishStyle, TextIdleMotion, TextRenderMode};

#[allow(clippy::too_many_arguments)]
fn flat_tpl(
    id: &str, name: &str, font: &str, size: u32, color: &str, line_height: f32,
    align: TextAlignMode, outline: f32, shadow: f32, scrim: f32, margin: u32,
    lower_bg: bool, bg: &str, glow: f32, depth: f32, tilt: f32,
) -> PresentationTemplate {
    PresentationTemplate {
        id: id.into(), name: name.into(), font_family: font.into(), font_size_px: size,
        font_weight: 700, text_color: color.into(), uppercase: false, line_height,
        horizontal_align: HorizontalAlign::Center, text_align: align, outline_px: outline,
        outline_color: "#000000".into(), shadow_strength: shadow, scrim_opacity: scrim,
        safe_margin_pct: margin, lower_third_bg: lower_bg, background_media_id: None,
        background_preset: bg.into(), render_mode: TextRenderMode::Flat,
        transition_type: SlideTransitionType::Fade, text_finish: TextFinishStyle::Solid,
        glow_strength: glow, depth_3d_px: depth, perspective_tilt: tilt,
        particle_amount: 0.0, video_reactive: false, blend_mode: "normal".into(),
        transition_ms: 240, line_stagger_ms: 0, exit_style: TextExitStyle::SoftFade,
        exit_ms: 320, idle_motion: TextIdleMotion::None,
        bg_blur_px: None, bg_playback_rate: None, bg_transition_ms: None,
    }
}

pub fn default_templates() -> Vec<PresentationTemplate> {
    vec![
        flat_tpl("tpl-worship", "Default Worship", "system", 56, "#ffffff", 1.28, TextAlignMode::Center, 0.0, 0.85, 0.42, 6, false, "slate-amber", 0.35, 8.0, 0.25),
        flat_tpl("tpl-lower", "Lower Third Broadcast", "geometric", 44, "#ffffff", 1.24, TextAlignMode::Lower, 0.5, 0.9, 0.2, 5, true, "deep-ocean", 0.25, 6.0, 0.0),
        flat_tpl("tpl-lower-clean", "Lower Third Clean", "geometric", 46, "#ffffff", 1.24, TextAlignMode::Lower, 1.5, 0.95, 0.0, 5, false, "deep-ocean", 0.2, 6.0, 0.0),
        flat_tpl("tpl-classic", "Classic Hymn Serif", "serif", 52, "#f5efe6", 1.35, TextAlignMode::Center, 0.0, 0.9, 0.48, 7, false, "obsidian-gold", 0.25, 6.0, 0.0),
        PresentationTemplate {
            id: "tpl-cinema-glow".into(),
            name: "Cinema Worship Motion".into(),
            font_family: "geometric".into(),
            font_size_px: 60,
            font_weight: 700,
            text_color: "#ffffff".into(),
            uppercase: false,
            line_height: 1.26,
            horizontal_align: HorizontalAlign::Center,
            text_align: TextAlignMode::Center,
            outline_px: 0.0,
            outline_color: "#000000".into(),
            shadow_strength: 0.9,
            scrim_opacity: 0.34,
            safe_margin_pct: 6,
            lower_third_bg: false,
            background_media_id: None,
            background_preset: "deep-ocean".into(),
            render_mode: TextRenderMode::Kinetic,
            transition_type: SlideTransitionType::CinemaTracking,
            text_finish: TextFinishStyle::Glow,
            glow_strength: 0.55,
            depth_3d_px: 6.0,
            perspective_tilt: 0.15,
            particle_amount: 0.35,
            video_reactive: true,
            blend_mode: "normal".into(),
            transition_ms: 420,
            line_stagger_ms: 45,
            exit_style: TextExitStyle::BlurOut,
            exit_ms: 360,
            idle_motion: TextIdleMotion::Breathe, bg_blur_px: None, bg_playback_rate: None, bg_transition_ms: None,
        },
        PresentationTemplate {
            id: "tpl-stage-3d".into(),
            name: "3D Reflective Stage".into(),
            font_family: "geometric".into(),
            font_size_px: 64,
            font_weight: 700,
            text_color: "#f8fafc".into(),
            uppercase: false,
            line_height: 1.24,
            horizontal_align: HorizontalAlign::Center,
            text_align: TextAlignMode::Center,
            outline_px: 0.5,
            outline_color: "#0b1120".into(),
            shadow_strength: 0.9,
            scrim_opacity: 0.28,
            safe_margin_pct: 6,
            lower_third_bg: false,
            background_media_id: None,
            background_preset: "obsidian-gold".into(),
            render_mode: TextRenderMode::Stage3d,
            transition_type: SlideTransitionType::ZoomDepth,
            text_finish: TextFinishStyle::ReflectiveGlass,
            glow_strength: 0.5,
            depth_3d_px: 8.0,
            perspective_tilt: 0.25,
            particle_amount: 0.5,
            video_reactive: true,
            blend_mode: "normal".into(),
            transition_ms: 460,
            line_stagger_ms: 0,
            exit_style: TextExitStyle::BlurOut,
            exit_ms: 380,
            idle_motion: TextIdleMotion::None, bg_blur_px: None, bg_playback_rate: None, bg_transition_ms: None,
        },
    ]
}

fn s(id: &str, label: &str, lines: &str) -> Slide {
    Slide { id: id.into(), label: label.into(), lines: lines.into(), ..Default::default() }
}

/// Build initial worship songs so SLI works immediately out of the box.
pub fn default_library() -> Vec<PresentationItem> {
    let mut items = super::seed_motion::all_motion_showcases();
    items.extend(vec![
        PresentationItem {
            id: "song-besar-setiamu".into(),
            title: "Besar Setia-Mu".into(),
            kind: "song".into(),
            author: "Thomas O. Chisholm".into(),
            background_preset: "slate-amber".into(),
            is_favorite: true,
            collections: vec!["Worship".into()],
            slides: vec![
                s("bs-v1", "V1", "Besar setia-Mu, Allah Bapaku\nBesar kasih-Mu berlimpah-limpah"),
                s("bs-v2", "V2", "Tiada berubah kasih setia-Mu\nDari kekal sampai selamanya"),
                s("bs-c", "C", "Besar setia-Mu, besar setia-Mu\nTiap pagi ku melihat kasih-Mu baru\nSegala yang ku perlu t'lah Kau sediakan\nBesar setia-Mu kepadaku"),
            ],
            ..Default::default()
        },
        PresentationItem {
            id: "song-goodness-of-god".into(),
            title: "Goodness of God".into(),
            kind: "song".into(),
            author: "Bethel Music".into(),
            background_preset: "deep-ocean".into(),
            is_favorite: true,
            collections: vec!["Worship".into()],
            slides: vec![
                s("gog-v1", "V1", "I love You, Lord\nOh Your mercy never fails me\nAll my days, I've been held in Your hands"),
                s("gog-c", "C", "All my life You have been faithful\nAll my life You have been so, so good\nWith every breath that I am able\nI will sing of the goodness of God"),
                s("gog-b", "B", "Your goodness is running after\nIt's running after me\nWith my life laid down, I'm surrendered now\nI give You everything"),
            ],
            ..Default::default()
        },
        PresentationItem {
            id: "song-sungai-sukacita".into(),
            title: "Sungai Sukacita".into(),
            kind: "song".into(),
            author: "True Worshippers".into(),
            background_preset: "charcoal-emerald".into(),
            is_favorite: true,
            collections: vec!["Worship".into()],
            slides: vec![
                s("ss-v1", "V1", "Sungai sukacita-Mu mengalir dalamku\nAnggur sukacita-Mu melimpah dalamku"),
                s("ss-c", "C", "Ku menari dan bersuka puji Hu di setiap waktu\nSebab sungai sukacita-Mu ada dalamku"),
            ],
            ..Default::default()
        },
        PresentationItem {
            id: "welcome-sunday".into(),
            title: "Selamat Datang Ibadah Minggu".into(),
            kind: "announcement".into(),
            author: "Multimedia".into(),
            background_preset: "obsidian-gold".into(),
            is_favorite: true,
            collections: vec!["Worship".into()],
            slides: vec![
                s("w-1", "S1", "SELAMAT DATANG\nIbadah Minggu Raya\nMari siapkan hati untuk beribadah"),
                s("w-2", "S2", "Mohon menonaktifkan nada dering ponsel\nselama ibadah berlangsung"),
            ],
            ..Default::default()
        },
    ]);
    items
}

fn se(entry_id: &str, item_id: &str) -> ScheduleEntry {
    ScheduleEntry { entry_id: entry_id.into(), item_id: item_id.into(), inline_item: None, section_header: None, section_color: None, on_live_prop_actions: vec![] }
}

pub fn default_schedule() -> Vec<ScheduleEntry> {
    vec![
        se("sch-1", "welcome-sunday"),
        se("sch-msb", "song-di-malam-sunyi-bergema"),
        se("sch-hmb", "song-hai-mari-berhimpun"),
        se("sch-kbd", "song-kesukaan-bagi-dunia"),
        se("sch-glr", "song-gloria-natal"),
        se("sch-dpb", "song-dari-pulau-dan-benua"),
        se("sch-kct", "song-karna-cinta"),
        se("sch-2", "song-sungai-sukacita"),
        se("sch-3", "song-besar-setiamu"),
        se("sch-4", "song-goodness-of-god"),
    ]
}
